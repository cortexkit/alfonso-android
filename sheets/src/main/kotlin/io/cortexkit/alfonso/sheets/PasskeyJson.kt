package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.PasskeyGave
import io.cortexkit.alfonso.bridge.WipedBytes
import java.util.Base64

// What Android's passkeys are asked for, and what they answer, in the JSON of WebAuthn: https://w3c.github.io/webauthn/#dictdef-prfvalues.
// The parts of Android for JSON would make a text of each value on the way, and nobody can overwrite a text. So the value is cut out here.

/** The name for which every passkey of a recovery file is made, `PASSKEY_NAME` in rust/phone-recovery. */
private const val NAME = "recovery.cortexkit.io"

/**
 * Asks for a new passkey that gives a value for [input].
 *
 * @param user has to be new and random each time. A password manager replaces the passkey that it has for the same user, and the files
 *   that the old one opens would be lost.
 */
internal fun newPasskey(shownAs: String, input: ByteArray, challenge: ByteArray, user: ByteArray): String {
    val name = quoted(shownAs)
    return """{"rp":{"id":"$NAME","name":"CortexKit"},""" +
        """"user":{"id":"${base64(user)}","name":$name,"displayName":$name},""" +
        """"challenge":"${base64(challenge)}",""" +
        """"pubKeyCredParams":[{"type":"public-key","alg":-7},{"type":"public-key","alg":-257}],""" +
        // The second one is an older word for the first.
        """"authenticatorSelection":{"residentKey":"required","requireResidentKey":true,"userVerification":"required"},""" +
        """${valueFor(input)}}"""
}

/** Asks for a passkey that is there already. @param credential which one, or null for any. */
internal fun existingPasskey(credential: ByteArray?, input: ByteArray, challenge: ByteArray): String {
    val only = credential?.let { """"allowCredentials":[{"type":"public-key","id":"${base64(it)}"}],""" }.orEmpty()
    return """{"rpId":"$NAME","challenge":"${base64(challenge)}",$only"userVerification":"required",${valueFor(input)}}"""
}

private fun valueFor(input: ByteArray) = """"extensions":{"prf":{"eval":{"first":"${base64(input)}"}}}"""

private fun base64(bytes: ByteArray) = Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)

private fun quoted(text: String) = buildString {
    append('"')
    for (sign in text) when {
        sign == '"' || sign == '\\' -> append('\\').append(sign)
        sign < ' ' -> append("\\u").append(sign.code.toString(16).padStart(4, '0'))
        else -> append(sign)
    }
    append('"')
}

/** @property gave holds bytes that somebody has to overwrite. */
internal class PasskeyAnswer(val credential: ByteArray, val gave: PasskeyGave)

/** Reads the answer of a new passkey or an old one, and nothing of it but these two. Null when it has no id. */
internal fun readAnswer(json: String): PasskeyAnswer? {
    val credential = (bytesAt(json, "rawId") ?: bytesAt(json, "id"))?.takeIf { it.isNotEmpty() } ?: return null
    val value = bytesAt(json, "clientExtensionResults", "prf", "results", "first")
    val isEnabled = placeOf(json, "clientExtensionResults", "prf", "enabled")
    return PasskeyAnswer(
        credential,
        when {
            value != null -> PasskeyGave.Value(WipedBytes(Bytes(value)))
            isEnabled != null && json.startsWith("false", isEnabled) -> PasskeyGave.CannotLock
            else -> PasskeyGave.Nothing
        },
    )
}

/** Where the value begins to which these names lead, one inside the other. Null without one, or when the text isn't JSON. */
private fun placeOf(json: String, vararg names: String): Int? = try {
    names.fold(Reader(json).begin() as Int?) { at, name -> at?.let { Reader(json, it).member(name) } }
} catch (_: IndexOutOfBoundsException) {
    // It ends in the middle.
    null
}

/** Goes over a JSON text without taking anything out. It throws an [IndexOutOfBoundsException] where the text ends too early. */
private class Reader(private val json: String, private var at: Int = 0) {
    private fun space() {
        while (json[at] in " \t\r\n") at++
    }

    fun begin(): Int {
        space()
        return at
    }

    /** Where the value of this member begins, or null when there's no such one or no object at all. */
    fun member(name: String): Int? {
        if (json[at] != '{') return null
        at++
        while (true) {
            space()
            if (json[at] != '"') return null
            val begins = at + 1
            text()
            val isIt = at - 1 - begins == name.length && json.startsWith(name, begins)
            space()
            if (json[at] != ':') return null
            at++
            space()
            if (isIt) return at
            value()
            space()
            if (json[at] != ',') return null
            at++
        }
    }

    /** To the end of a value, whatever it is. */
    private fun value() {
        var depth = 0
        do {
            when (json[at]) {
                '"' -> text()
                '{', '[' -> {
                    depth++
                    at++
                }
                '}', ']' -> {
                    depth--
                    at++
                }
                // Between two members of it.
                ',', ':', ' ', '\t', '\r', '\n' -> at++
                else -> while (json[at] !in ",:}] \t\r\n") at++
            }
        } while (depth > 0)
    }

    /** From its first quote to behind its last one. */
    private fun text() {
        at++
        while (json[at] != '"') at += if (json[at] == '\\') 2 else 1
        at++
    }
}

/** The bytes that stand there in Base64. Null when something else stands there. */
private fun bytesAt(json: String, vararg names: String): ByteArray? {
    val begins = (placeOf(json, *names) ?: return null) + 1
    if (json[begins - 1] != '"') return null
    val ends = json.indexOf('"', begins)
    if (ends < 0) return null
    // First everything is looked at, so that no half of a value stays behind. The "=" at the end say nothing.
    var signs = 0
    var isOver = false
    for (at in begins until ends) when {
        json[at] == '=' -> isOver = true
        json[at] == '\\' && json[at + 1] == '/' -> {}
        isOver || sixBits(json[at]) < 0 -> return null
        else -> signs++
    }
    if (signs % 4 == 1) return null
    val bytes = ByteArray(signs * 6 / 8)
    var held = 0
    var count = 0
    var next = 0
    for (at in begins until ends) {
        val six = sixBits(json[at])
        if (six < 0) continue
        held = held shl 6 or six
        count += 6
        if (count >= 8) {
            count -= 8
            bytes[next++] = (held shr count).toByte()
        }
    }
    return bytes
}

/** In both alphabets of Base64: WebAuthn wants the one for addresses, and a password manager could take the other one. */
private fun sixBits(sign: Char): Int = when (sign) {
    in 'A'..'Z' -> sign - 'A'
    in 'a'..'z' -> sign - 'a' + 26
    in '0'..'9' -> sign - '0' + 52
    '-', '+' -> 62
    '_', '/' -> 63
    else -> -1
}
