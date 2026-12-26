package io.cortexkit.alfonso.host

import java.math.BigInteger
import java.security.KeyPair
import java.security.Signature

/** The small part of DER that a certificate needs, written for the tests alone. */
internal fun der(tag: Int, vararg parts: ByteArray): ByteArray {
    val content = parts.fold(ByteArray(0), ByteArray::plus)
    val length = when {
        content.size < 0x80 -> byteArrayOf(content.size.toByte())
        content.size < 0x100 -> byteArrayOf(0x81.toByte(), content.size.toByte())
        else -> byteArrayOf(0x82.toByte(), (content.size shr 8).toByte(), content.size.toByte())
    }
    return byteArrayOf(tag.toByte()) + length + content
}

/** The object identifier 1.2.840.10045.4.3.2, a signature with ECDSA over SHA-256. */
private val ECDSA_SHA256 = der(0x30, der(0x06, "2a8648ce3d040302".bytes()))

/** The object identifier 1.3.6.1.4.1.11129.2.1.17, in which Android describes a key. */
private val KEY_DESCRIPTION = der(0x06, "2b06010401d679020111".bytes())

private fun String.bytes() = chunked(2).map { it.toInt(16).toByte() }.toByteArray()

/** What the secure hardware says of a key, up to the challenge and a little more, in the order of Android's documentation. */
internal fun description(challenge: ByteArray) = der(
    0x30,
    der(0x02, byteArrayOf(4)), der(0x0A, byteArrayOf(1)),
    der(0x02, byteArrayOf(41)), der(0x0A, byteArrayOf(1)),
    der(0x04, challenge), der(0x04), der(0x30), der(0x30),
)

/** A certificate that this key has signed for itself. Without a [description] it's one of a key that was made without a challenge. */
internal fun certificate(pair: KeyPair, description: ByteArray?): ByteArray {
    val name = der(0x30, der(0x31, der(0x30, der(0x06, "550403".bytes()), der(0x0C, "A key".toByteArray()))))
    val times = der(0x30, der(0x17, "200101000000Z".toByteArray()), der(0x17, "400101000000Z".toByteArray()))
    val more = description?.let { der(0xA3, der(0x30, der(0x30, KEY_DESCRIPTION, der(0x04, it)))) } ?: ByteArray(0)
    val said = der(
        0x30, der(0xA0, der(0x02, byteArrayOf(2))), der(0x02, BigInteger.ONE.toByteArray()), ECDSA_SHA256, name, times, name,
        pair.public.encoded, more,
    )
    val signature = Signature.getInstance("SHA256withECDSA").run { initSign(pair.private); update(said); sign() }
    return der(0x30, said, ECDSA_SHA256, der(0x03, byteArrayOf(0), signature))
}
