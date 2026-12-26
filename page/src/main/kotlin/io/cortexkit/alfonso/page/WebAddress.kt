package io.cortexkit.alfonso.page

/**
 * The parts of an address that a rule asks for. The browser hands over addresses that it has already put into its own
 * form. This reads them once more, by hand, because Android's Uri takes nearly everything and can't be tried without a phone.
 */
internal class WebAddress private constructor(val scheme: String, val host: String, val hasSignIn: Boolean) {
    companion object {
        /** Null for everything without a host, and for everything that isn't clear. */
        fun read(text: String): WebAddress? {
            if (text.any { it.isISOControl() || it.isWhitespace() || Character.isSpaceChar(it) }) return null
            val end = text.indexOf("://")
            if (end < 1) return null
            val scheme = text.substring(0, end)
            if (!scheme[0].isAsciiLetter() || !scheme.all { it.isAsciiLetter() || it in '0'..'9' || it in "+-." }) return null
            val authority = text.substring(end + 3).takeWhile { it !in "/?#\\" }
            val place = authority.substringAfterLast('@')
            // In brackets stands an address of the newer kind (IPv6), which has colons of its own.
            val host = if (place.startsWith("[")) place.substringBefore("]") + "]" else place.substringBefore(":")
            val rest = place.removePrefix(host)
            if (host.isEmpty() || !(rest.isEmpty() || rest[0] == ':' && rest.drop(1).all { it in '0'..'9' })) return null
            return WebAddress(scheme.lowercase(), host, hasSignIn = '@' in authority)
        }

        private fun Char.isAsciiLetter() = this in 'a'..'z' || this in 'A'..'Z'
    }
}

/** A web address that a person has tapped in the page, as the sheet shows it. */
internal data class PageTarget(
    /** Exactly as the browser gave it. Nothing is taken away. */
    val address: String,
    /** The host in plain letters. A foreign letter that looks like one of ours would otherwise pass for a familiar name. */
    val host: String,
) {
    companion object {
        /** Null for everything that no browser should be asked to open. */
        fun of(address: String): PageTarget? {
            val read = WebAddress.read(address) ?: return null
            if (read.scheme != "http" && read.scheme != "https") return null
            // A name in front of the host ("bank.example@other.example") makes the wrong part look like the place.
            if (read.hasSignIn) return null
            val host = PlainHost.of(read.host) ?: return null
            // Every page of ours has an address in this ending, and it exists nowhere else.
            if (host.isBelow("invalid")) return null
            return PageTarget(address, host)
        }
    }
}

/** Whether this host is [name] or stands below it. A dot at the end of a host changes nothing about where it leads. */
internal fun String.isBelow(name: String): Boolean = removeSuffix(".").let { it == name || it.endsWith(".$name") }

/** Endings that home networks and phones use for their own devices. */
private val NAMES_AT_HOME = listOf("local", "lan", "internal", "home.arpa", "localhost")

/**
 * Whether a page with network may load from [host]. The page runs inside the person's home network, where routers,
 * printers and other computers trust everybody who asks. So a host needs a name, and one that belongs to the web.
 *
 * It judges what is written, and not where the name leads. A name of the web can lead into the home network, too.
 */
internal fun isOnTheWeb(host: String): Boolean {
    val plain = PlainHost.of(host)?.removeSuffix(".") ?: return false
    if ('.' !in plain || plain.startsWith("[")) return false
    // When the last part is a number, browsers read the whole as an address of the older kind (IPv4), also "0x7f.1".
    val last = plain.substringAfterLast('.')
    if (last.isEmpty() || last[0] in '0'..'9') return false
    return NAMES_AT_HOME.none(plain::isBelow) && !plain.isBelow("invalid")
}

/**
 * Writes a host in plain letters: small ones, and each part with a foreign letter as `xn--` and its code (punycode,
 * RFC 3492). It leaves out the tables that the full standard (IDNA) has for allowed letters. For showing that a name
 * is foreign, this is enough.
 */
internal object PlainHost {
    /** Null when it holds a character that no host may have. */
    fun of(host: String): String? {
        if (host.isEmpty() || host.any { it.isISOControl() || it.isWhitespace() || Character.isSpaceChar(it) || it in "/\\@?#%" }) return null
        return host.split('.').map { part ->
            val small = part.lowercase()
            if (small.all { it.code < 128 }) small else "xn--" + (punycode(small) ?: return null)
        }.joinToString(".")
    }

    fun punycode(input: String): String? {
        val letters = input.codePoints().toArray()
        val output = StringBuilder().apply { letters.filter { it < 128 }.forEach { append(it.toChar()) } }
        val plain = output.length
        if (plain > 0) output.append('-')

        var next = 128
        var delta = 0
        var bias = 72
        var handled = plain
        while (handled < letters.size) {
            val smallest = letters.filter { it >= next }.minOrNull() ?: return null
            val step = (smallest - next).toLong() * (handled + 1) + delta
            if (step > Int.MAX_VALUE) return null
            delta = step.toInt()
            next = smallest
            for (letter in letters) {
                if (letter < next) delta++
                if (letter != next) continue
                var rest = delta
                var k = BASE
                while (true) {
                    val threshold = (k - bias).coerceIn(T_MIN, T_MAX)
                    if (rest < threshold) break
                    output.append(digit(threshold + (rest - threshold) % (BASE - threshold)))
                    rest = (rest - threshold) / (BASE - threshold)
                    k += BASE
                }
                output.append(digit(rest))
                bias = adapt(delta, handled + 1, first = handled == plain)
                delta = 0
                handled++
            }
            delta++
            next++
        }
        return output.toString()
    }

    private fun digit(value: Int): Char = if (value < 26) 'a' + value else '0' + (value - 26)

    private fun adapt(change: Int, points: Int, first: Boolean): Int {
        var delta = if (first) change / DAMP else change / 2
        delta += delta / points
        var k = 0
        while (delta > (BASE - T_MIN) * T_MAX / 2) {
            delta /= BASE - T_MIN
            k += BASE
        }
        return k + (BASE - T_MIN + 1) * delta / (delta + SKEW)
    }

    // The numbers of RFC 3492, section 5.
    private const val BASE = 36
    private const val T_MIN = 1
    private const val T_MAX = 26
    private const val SKEW = 38
    private const val DAMP = 700
}
