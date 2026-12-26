package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.Utf8
import io.cortexkit.alfonso.bridge.AlertSays
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.Content
import io.cortexkit.alfonso.bridge.Down
import io.cortexkit.alfonso.bridge.Given
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.documents.Stored
import java.nio.ByteBuffer
import io.cortexkit.alfonso.bridge.flat.AlertSays as FlatAlertSays
import io.cortexkit.alfonso.bridge.flat.Down as FlatDown
import io.cortexkit.alfonso.bridge.flat.InAlertsTarget as FlatTarget
import io.cortexkit.alfonso.bridge.flat.InDocumentsStored as FlatStored

// The package `bytes` is the only one in Kotlin that knows how the bytes look. Everything else sees Kotlin's types. The readers and
// writers of all types are generated, see `scripts/mirror.sh`.

/** The bytes aren't what the Rust side writes. Both sides are built together, so it's always a mistake of ours. */
internal class BadBytes(what: String) : RuntimeException(what)

/** Reads what the core gives. Only one thread may use it, see [DownReader]. */
internal class Reader {
    init {
        PlatformUtf8.use()
    }

    private val reader = DownReader()

    /**
     * The newest page of each feature, by its place in the list of the features. When something in the next page of it hasn't changed, Rust
     * says only that, and it's taken from here.
     */
    private val lasts = HashMap<Byte, Down>()

    /** Whatever is wrong with the bytes ends as an exception. Rust's side checks what comes to it; here nobody does. */
    fun next(bytes: ByteArray): Down {
        val from = FlatDown.getRootAsDown(ByteBuffer.wrap(bytes))
        val feature = from.feature()?.page()?.variant()?.toByte() ?: return reader.down(from)
        // When this page can't be read, Rust has to send it whole, and then nothing of an older one may be left.
        val last = lasts.remove(feature)
        val follows = if (from.feature()!!.hasFollows()) from.feature()!!.follows() else null
        if (follows != null && follows != last?.batch?.revision) throw BadBytes("a page that follows another one than the last")
        return reader.down(from, last).also { lasts[feature] = it }
    }

    /** The page of a feature with this number is closed. */
    fun forget(page: Long) {
        lasts.values.removeAll { (it.batch?.content as? Content.Feature)?.number == page }
    }

    private val Down.batch get() = (next.given as? Given.Batch)?.batch

    /** Where a file lies, see [io.cortexkit.alfonso.bridge.Core.pageFile]. */
    fun stored(bytes: ByteArray): Stored = reader.inDocumentsStored(FlatStored.getRootAsInDocumentsStored(ByteBuffer.wrap(bytes)))

    /** What to do about an alert, see [io.cortexkit.alfonso.bridge.AlertFile.arrived]. */
    fun alertSays(bytes: ByteArray): AlertSays = reader.alertSays(FlatAlertSays.getRootAsAlertSays(ByteBuffer.wrap(bytes)))

    /** What a tapped alert opens. */
    fun target(bytes: ByteArray): Target = reader.inAlertsTarget(FlatTarget.getRootAsInAlertsTarget(ByteBuffer.wrap(bytes)))

    /** The page that the bytes are about, as far as that can still be said. */
    fun viewOf(bytes: ByteArray): View? = try {
        FlatDown.getRootAsDown(ByteBuffer.wrap(bytes)).next().given().batch()?.let { reader.view(it.view()) }
    } catch (_: RuntimeException) {
        null
    }
}

/** The page before this one, of which Rust says that something is still the same. */
internal fun <T : Any> before(last: T?): T = last ?: throw BadBytes("a piece of a page that isn't there")

/** A list without a new object for an empty one, which is the most frequent. */
internal inline fun <T> list(size: Int, item: (Int) -> T): List<T> = if (size == 0) emptyList() else List(size, item)

internal fun bytes(from: ByteBuffer) = Bytes(ByteArray(from.remaining()).also(from::get))

/**
 * Android's own way from UTF-8 to a text, which is native code in newer versions. The library's decoder is a loop in
 * Java over single bytes.
 */
internal object PlatformUtf8 : Utf8() {
    override fun decodeUtf8(buffer: ByteBuffer, offset: Int, length: Int) =
        String(buffer.array(), buffer.arrayOffset() + offset, length, Charsets.UTF_8)

    // The library's own encoder throws at half of a surrogate pair. `Writing` hands over finished bytes instead.
    override fun encodedLength(text: CharSequence) = throw UnsupportedOperationException("see Writing.text")
    override fun encodeUtf8(text: CharSequence, buffer: ByteBuffer) = throw UnsupportedOperationException("see Writing.text")

    /** To be called before the first accessor is made, because each keeps the decoder that it finds. */
    fun use() = setDefault(this)
}
