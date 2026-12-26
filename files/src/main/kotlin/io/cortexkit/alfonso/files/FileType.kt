package io.cortexkit.alfonso.files

import java.util.Locale

/** So many bytes from the start of a file are enough to know its type. */
internal const val FIRST_BYTES = 64

internal const val JPEG = "image/jpeg"
internal const val PNG = "image/png"
private const val GIF = "image/gif"
private const val WEBP = "image/webp"
private const val HEIC = "image/heic"
private const val HEIF = "image/heif"
private const val AVIF = "image/avif"
private const val PDF = "application/pdf"
private const val UNKNOWN = "application/octet-stream"

/** The types that [typeInside] always recognizes. */
private val RECOGNIZED = setOf(JPEG, "image/jpg", PNG, GIF, WEBP, HEIC, HEIF, AVIF, PDF)

private val WELL_FORMED = Regex("[a-z0-9][a-z0-9!#$&^_.+-]{0,62}/[a-z0-9][a-z0-9!#$&^_.+-]{0,62}")

/**
 * The type of a file. What its first bytes say counts. Only when they say nothing, it's what the other app claims,
 * and then what the ending of its name stands for ([byName]).
 *
 * A claim that the bytes disprove counts for nothing: a file whose bytes aren't those of a PNG is none, whatever its
 * name says, and a model that gets it as one refuses the whole message.
 */
internal fun typeOf(first: ByteArray, claimed: String?, byName: String?): String =
    typeInside(first)
        ?: listOf(claimed, byName).firstNotNullOfOrNull { it?.let(::plainType)?.takeIf { type -> type !in RECOGNIZED } }
        ?: UNKNOWN

/** Without additions like "; charset=utf-8". Null when it says nothing or isn't written as a type is. */
private fun plainType(claimed: String): String? =
    claimed.substringBefore(';').trim().lowercase(Locale.ROOT).takeIf { it != UNKNOWN && WELL_FORMED.matches(it) }

/**
 * Only types that need no second look. A ZIP isn't among them, because text documents and tables are ZIP files
 * inside, and neither is a film, because its container is used for sound as well. There, the other app knows more.
 */
private fun typeInside(first: ByteArray): String? = when {
    first.has(0, 0xff, 0xd8, 0xff) -> JPEG
    first.has(0, 0x89, 'P'.code, 'N'.code, 'G'.code, 0x0d, 0x0a, 0x1a, 0x0a) -> PNG
    first.has(0, "GIF87a") || first.has(0, "GIF89a") -> GIF
    first.has(0, "RIFF") && first.has(8, "WEBP") -> WEBP
    first.has(0, "%PDF-") -> PDF
    first.has(4, "ftyp") -> stillPictureIn(first)
    else -> null
}

/**
 * HEIC and AVIF files start with a list of marks of four letters, which the format calls brands. The first one says
 * what is inside, and the following ones what else it can be read as.
 */
private fun stillPictureIn(first: ByteArray): String? {
    val length = first[3].toInt() and 0xff
    // The four bytes after the first brand are its version.
    val brands = listOf(8) + (16..length - 4 step 4)
    for (at in brands.filter { it + 4 <= first.size }) {
        when (String(first, at, 4, Charsets.ISO_8859_1)) {
            "avif", "avis" -> return AVIF
            "heic", "heix", "heim", "heis", "hevc", "hevx" -> return HEIC
        }
    }
    return if (first.has(8, "mif1") || first.has(8, "msf1")) HEIF else null
}

internal fun ByteArray.has(at: Int, text: String) = has(at, *text.map(Char::code).toIntArray())

internal fun ByteArray.has(at: Int, vararg expected: Int) =
    size >= at + expected.size && expected.indices.all { (this[at + it].toInt() and 0xff) == expected[it] }
