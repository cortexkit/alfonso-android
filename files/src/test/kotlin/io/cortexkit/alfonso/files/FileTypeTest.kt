package io.cortexkit.alfonso.files

import org.junit.Assert.assertEquals
import org.junit.Test

class FileTypeTest {
    private fun bytes(vararg parts: Any) = parts.flatMap { part ->
        when (part) {
            is Int -> listOf(part.toByte())
            else -> (part as String).toByteArray(Charsets.ISO_8859_1).toList()
        }
    }.toByteArray()

    private val png = bytes(0x89, "PNG\r\n", 0x1a, "\n")
    private val nothing = ByteArray(FIRST_BYTES)

    @Test
    fun theFirstBytesCount() {
        val files = mapOf(
            bytes(0xff, 0xd8, 0xff, 0xe1) to "image/jpeg",
            png to "image/png",
            bytes("GIF89a") to "image/gif",
            bytes("RIFF", 1, 2, 3, 4, "WEBPVP8X") to "image/webp",
            bytes("%PDF-1.7") to "application/pdf",
            bytes(0, 0, 0, 24, "ftypheic", 0, 0, 0, 0, "mif1heic") to "image/heic",
            bytes(0, 0, 0, 24, "ftypmif1", 0, 0, 0, 0, "mif1avif") to "image/avif",
            bytes(0, 0, 0, 20, "ftypmif1", 0, 0, 0, 0, "mif1") to "image/heif",
        )
        for ((first, type) in files) assertEquals(type, typeOf(first, claimed = "video/mp4", byName = "text/plain"))
    }

    @Test
    fun aFilmIsNoPicture() {
        val film = bytes(0, 0, 0, 24, "ftypmp42", 0, 0, 0, 0, "mp42isom")
        assertEquals("video/mp4", typeOf(film, "video/mp4", null))
    }

    @Test
    fun whenTheBytesSayNothingTheOtherAppIsAsked() {
        assertEquals("text/markdown", typeOf(nothing, "Text/Markdown; charset=utf-8", "text/plain"))
        assertEquals("text/plain", typeOf(nothing, null, "text/plain"))
        for (empty in listOf("image/*", "*/*", "application/octet-stream", "", "nonsense", "a/b\nc")) {
            assertEquals("text/plain", typeOf(nothing, empty, "text/plain"))
            assertEquals("application/octet-stream", typeOf(nothing, empty, null))
        }
    }

    @Test
    fun aTextDocumentDoesNotBecomeAZip() {
        val document = "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        assertEquals(document, typeOf(bytes("PK", 3, 4), document, null))
    }

    @Test
    fun aClaimThatTheBytesDisproveCountsForNothing() {
        assertEquals("application/octet-stream", typeOf(bytes("<html>"), "image/png", "image/png"))
        assertEquals("text/html", typeOf(bytes("<html>"), "image/png", "text/html"))
    }

    @Test
    fun aFileMayBeShorterThanItsMark() {
        for (length in 0 until png.size) assertEquals("text/plain", typeOf(png.copyOf(length), "text/plain", null))
        assertEquals("application/octet-stream", typeOf(bytes(0, 0, 0, 200, "ftypmi"), null, null))
    }
}
