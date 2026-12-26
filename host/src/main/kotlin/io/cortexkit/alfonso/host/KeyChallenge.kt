package io.cortexkit.alfonso.host

import java.io.ByteArrayInputStream
import java.security.cert.CertificateFactory
import java.security.cert.X509Certificate

/** The part of a key's certificate in which Android's secure hardware says how the key was made. */
private const val KEY_DESCRIPTION = "1.3.6.1.4.1.11129.2.1.17"

private const val SEQUENCE = 0x30
private const val OCTET_STRING = 0x04

/** Two versions, each with the place where it runs, stand before the challenge. */
private const val MEMBERS_BEFORE_THE_CHALLENGE = 4

/**
 * Whether the key of this certificate (DER) was made with this challenge. Android writes the challenge into the certificate when it
 * makes the key and never later.
 *
 * False also when the certificate has no such part, because then the key was made without any challenge. **True when that part can't be
 * read:** the caller destroys a key after a "no", and a form of the certificate that is new to this app is no reason for that.
 */
internal fun wasMadeWith(challenge: ByteArray, certificate: ByteArray): Boolean {
    val read = CertificateFactory.getInstance("X.509").generateCertificate(ByteArrayInputStream(certificate)) as X509Certificate
    val part = read.getExtensionValue(KEY_DESCRIPTION) ?: return false
    return try {
        // Java gives the part as it stands in the certificate: inside an octet string of its own.
        val members = Der(Der(part).take(OCTET_STRING)).take(SEQUENCE).let(::Der)
        repeat(MEMBERS_BEFORE_THE_CHALLENGE) { members.skip() }
        members.take(OCTET_STRING).contentEquals(challenge)
    } catch (_: IllegalArgumentException) {
        true
    }
}

/** Reads values of DER, one after the other. Anything unexpected is an [IllegalArgumentException]. */
private class Der(private val bytes: ByteArray) {
    private var at = 0

    /** The content of the next value, which has to be of this sort. */
    fun take(tag: Int): ByteArray {
        require(at < bytes.size && bytes[at].toInt() and 0xFF == tag) { "another sort of value" }
        return next()
    }

    fun skip() {
        next()
    }

    private fun next(): ByteArray {
        // The tag. None of the values up to the challenge has a longer one.
        byte()
        var length = byte()
        if (length >= 0x80) {
            // So many bytes of length follow. Three are enough for any certificate.
            val count = length and 0x7F
            require(count in 1..3) { "a length that no certificate has" }
            length = 0
            repeat(count) { length = (length shl 8) or byte() }
        }
        require(length <= bytes.size - at) { "a value that is cut off" }
        return bytes.copyOfRange(at, at + length).also { at += length }
    }

    private fun byte(): Int {
        require(at < bytes.size) { "a value that is cut off" }
        return bytes[at++].toInt() and 0xFF
    }
}
