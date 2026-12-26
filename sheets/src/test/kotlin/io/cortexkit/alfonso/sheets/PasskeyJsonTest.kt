package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.PasskeyGave
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test
import java.util.Base64

/** What Android is asked and what it answers, letter by letter. The bytes are those of the samples that the vault and the iPhone use, too. */
class PasskeyJsonTest {
    /** The first text or number after this name in a sample. */
    private fun sample(file: String, name: String): String {
        val text = checkNotNull(javaClass.getResource("/$file")) { file }.readText()
        return checkNotNull(Regex("\"$name\"\\s*:\\s*\"([^\"]*)\"").find(text)) { name }.groupValues[1]
    }

    private fun hex(text: String) = text.chunked(2).map { it.toInt(16).toByte() }.toByteArray()
    private fun base64(bytes: ByteArray) = Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)

    private val id = sample("recovery-passkey-phone-android-v1/seal.request.json", "credential_id_b64url")
    private val input = sample("recovery-passkey-phone-v2/statement.json", "prf_input_b64url")
    private val value = hex(sample("recovery-passkey-phone-v2/transport-vector.json", "prf_output_hex"))

    private fun bytes(of: String) = Base64.getUrlDecoder().decode(of)
    private fun valueOf(answer: PasskeyAnswer?) = (answer?.gave as PasskeyGave.Value).bytes.bytes.array

    @Test
    fun `a new passkey is asked for by exactly these words`() {
        val asked = newPasskey("CortexKit recovery \"3f9c\\a1d2\"\n", bytes(input), challenge = ByteArray(32) { 1 }, user = ByteArray(32) { 2 })
        val name = "\"CortexKit recovery \\\"3f9c\\\\a1d2\\\"\\u000a\""
        assertEquals(
            "{\"rp\":{\"id\":\"recovery.cortexkit.io\",\"name\":\"CortexKit\"}," +
                "\"user\":{\"id\":\"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI\",\"name\":$name,\"displayName\":$name}," +
                "\"challenge\":\"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE\"," +
                "\"pubKeyCredParams\":[{\"type\":\"public-key\",\"alg\":-7},{\"type\":\"public-key\",\"alg\":-257}]," +
                "\"authenticatorSelection\":{\"residentKey\":\"required\",\"requireResidentKey\":true,\"userVerification\":\"required\"}," +
                "\"extensions\":{\"prf\":{\"eval\":{\"first\":\"QEFCQ0RFRkdISUpLTE1OT1BRUlNUVVZXWFlaW1xdXl8\"}}}}",
            asked,
        )
    }

    @Test
    fun `an old passkey is asked for by exactly these words`() {
        fun asked(only: String) = "{\"rpId\":\"recovery.cortexkit.io\",\"challenge\":\"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE\",$only" +
            "\"userVerification\":\"required\",\"extensions\":{\"prf\":{\"eval\":{\"first\":\"QEFCQ0RFRkdISUpLTE1OT1BRUlNUVVZXWFlaW1xdXl8\"}}}}"
        val challenge = ByteArray(32) { 1 }
        assertEquals(asked(""), existingPasskey(null, bytes(input), challenge))
        assertEquals(
            asked("\"allowCredentials\":[{\"type\":\"public-key\",\"id\":\"AID_Q0s\"}],"),
            existingPasskey(bytes(id), bytes(input), challenge),
        )
    }

    /** The other members are what a password manager answers, too. Some of them have the same names, one level away. */
    private fun answer(extensions: String) = """
        { "id" : "$id", "rawId":"$id", "type":"public-key", "authenticatorAttachment":"platform", "n": -1.5e3, "nothing": null,
          "response":{"rawId":"AAAA","clientDataJSON":"e30\"}","attestationObject":"o2","transports":["internal","hybrid",["}"],{}],
            "clientExtensionResults":{"prf":{"results":{"first":"AAAA"}}}},
          "clientExtensionResults" : $extensions }
    """

    @Test
    fun `the id and the value are read out of everything that stands around them`() {
        for (extensions in listOf(
            "{\"credProps\":{\"rk\":true},\"prf\":{\"enabled\":true,\"results\":{\"first\":\"${base64(value)}\"}}}",
            "{\"prf\" : { \"results\" : { \"second\":\"AAAA\", \"first\" : \"${base64(value)}\" } } , \"other\":[] }",
            // A password manager that takes the other alphabet, with an escaped "/".
            "{\"prf\":{\"results\":{\"first\":\"${Base64.getEncoder().encodeToString(value).replace("/", "\\/")}\"}}}",
        )) {
            val read = readAnswer(answer(extensions))
            assertArrayEquals(hex(sample("recovery-passkey-v1/vectors.json", "credential_id_hex")), read?.credential)
            assertArrayEquals(extensions, value, valueOf(read))
        }
    }

    @Test
    fun `every byte comes through, in both alphabets`() {
        val all = ByteArray(256) { it.toByte() }
        for (length in listOf(1, 2, 3, 31, 32, 33, 256)) for (encoder in listOf(Base64.getUrlEncoder(), Base64.getEncoder())) {
            val bytes = all.copyOfRange(256 - length, 256)
            val json = "{\"id\":\"AQ\",\"clientExtensionResults\":{\"prf\":{\"results\":{\"first\":\"${encoder.encodeToString(bytes)}\"}}}}"
            assertArrayEquals(bytes, valueOf(readAnswer(json)))
        }
    }

    @Test
    fun `a passkey that says it can't is another one than one that says nothing`() {
        fun gave(extensions: String) = readAnswer(answer(extensions))?.gave
        assertEquals(PasskeyGave.CannotLock, gave("{\"prf\":{\"enabled\":false}}"))
        for (extensions in listOf(
            "{\"prf\":{\"enabled\":true}}", "{\"prf\":{}}", "{}", "null", "[]", "{\"prf\":{\"results\":{}}}", "{\"prf\":{\"results\":null}}",
            "{\"prf\":{\"results\":{\"first\":null}}}", "{\"prf\":{\"results\":{\"first\":12}}}", "{\"prf\":{\"results\":{\"first\":\"a b\"}}}",
            "{\"prf\":{\"results\":{\"first\":\"AAAAA\"}}}",
        )) {
            assertEquals(extensions, PasskeyGave.Nothing, gave(extensions))
        }
    }

    @Test
    fun `an answer without an id is none, and one that ends anywhere does no harm`() {
        for (json in listOf("", " ", "{", "{}", "[]", "null", "\"id\"", "{\"id\":\"\"}", "{\"id\":7}", "{\"id\":\"*\"}", "{\"id\"", "{\"id\":\"AQ")) {
            assertNull(json, readAnswer(json))
        }
        assertNotNull("without the raw one", readAnswer("{\"id\":\"AQ\"}"))
        val whole = answer("{\"prf\":{\"enabled\":false}}")
        for (length in whole.indices) readAnswer(whole.take(length))
    }
}
