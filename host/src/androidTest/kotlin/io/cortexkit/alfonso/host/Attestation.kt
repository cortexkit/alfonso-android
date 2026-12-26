package io.cortexkit.alfonso.host

import java.io.ByteArrayInputStream
import java.security.cert.CertificateFactory
import java.security.cert.X509Certificate

private const val ATTESTATION = "1.3.6.1.4.1.11129.2.1.17"

internal fun certificate(der: ByteArray): X509Certificate =
    CertificateFactory.getInstance("X.509").generateCertificate(ByteArrayInputStream(der)) as X509Certificate

/**
 * What the certificates say about their key. The schema is at
 * https://source.android.com/docs/security/features/keystore/attestation#schema.
 */
internal class Attestation private constructor(val challenge: ByteArray, private val properties: List<DerElement>) {
    val purposes get() = numbers(1)
    val algorithm get() = number(2)
    val keySize get() = number(3)
    val digests get() = numbers(5)
    val curve get() = number(10)
    val needsNoPerson get() = value(503) != null
    val origin get() = number(702)

    private fun value(tag: Int): DerElement? =
        properties.filter { it.tagClass == CONTEXT && it.tagNumber == tag }.map { it.children().single() }.singleOrNull()

    private fun number(tag: Int): Int? = value(tag)?.integer()?.intValueExact()

    private fun numbers(tag: Int): List<Int>? = value(tag)?.set()?.map { it.integer().intValueExact() }

    companion object {
        /** [chain] starts with the certificate of the key and ends with the root. */
        fun of(chain: List<ByteArray>): Attestation {
            // Only the certificate nearest to the root counts: an attested key could sign one more.
            val value = chain.map(::certificate).last { it.getExtensionValue(ATTESTATION) != null }
                .getExtensionValue(ATTESTATION)
            // Java keeps the extension wrapped in an OCTET STRING.
            val parts = DerElement.read(DerElement.read(value).octets()).sequence()
            check(parts.size == 8) { "${parts.size} parts" }
            // A simulated phone has no secure hardware, so there the properties stand in the
            // software's list (6) and not in the hardware's (7).
            return Attestation(parts[4].octets(), parts[6].sequence() + parts[7].sequence())
        }
    }
}
