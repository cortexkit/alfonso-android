package io.cortexkit.alfonso.exchange

/** What a link in a mail address may fill in. Some mail apps also know "attach", with which it could take a file along. */
private val OF_A_MAIL = setOf("to", "cc", "bcc", "subject", "body")

/**
 * The address that may be opened for a link, or null when none may. Whoever has written a link can write anything into it. So only the web
 * and mail are possible, and never something that an app understands as a command, such as `intent:`, `javascript:`, `file:` or
 * `content:`.
 */
internal fun addressToOpen(link: String): String? {
    if (link.any { it.isWhitespace() || Character.isISOControl(it) }) return null
    val scheme = link.substringBefore(':', "").lowercase()
    val rest = link.substringAfter(':')
    return when (scheme) {
        "http", "https" -> {
            // A browser takes a backslash for a slash, and Android doesn't.
            val hasHost = rest.startsWith("//") && rest.length > 2 && rest[2] !in "/?#\\"
            if (hasHost) "$scheme:$rest" else null
        }
        "mailto" -> {
            val filled = rest.substringAfter('?', "").split('&').filter { it.substringBefore('=').lowercase() in OF_A_MAIL }
            val to = rest.substringBefore('?')
            if (to.isEmpty() && filled.isEmpty()) null else "mailto:$to" + if (filled.isEmpty()) "" else "?" + filled.joinToString("&")
        }
        else -> null
    }
}
