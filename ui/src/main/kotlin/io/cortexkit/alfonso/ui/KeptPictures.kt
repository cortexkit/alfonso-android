package io.cortexkit.alfonso.ui

import android.util.LruCache
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import java.lang.ref.WeakReference

/**
 * Pictures that are read away from the main thread. Those that were shown last stay in memory. One that somebody still shows is never read a
 * second time, however many others have come since. Only for the main thread.
 *
 * @param most how many bytes of them stay.
 */
class KeptPictures<K : Any>(most: Int) {
    private class Picture : State<ImageBitmap?> {
        override var value by mutableStateOf<ImageBitmap?>(null)
    }

    private val kept = object : LruCache<K, Picture>(most) {
        override fun sizeOf(key: K, value: Picture) = value.value?.let { it.width * it.height * 4 } ?: 1
    }

    /** Every picture that somebody holds. The dock holds those of all Fonsos, and the page above it has to have the same one at once. */
    private val inUse = HashMap<K, WeakReference<Picture>>()

    /** What stays in memory, as the cache counts it. */
    internal val bytes: Int get() = kept.size()

    /**
     * The picture, or null until it's there.
     *
     * @param read begins to read it and says on the main thread what has come of it. After a null, the next one who asks has it read again.
     */
    fun picture(key: K, read: (then: (ImageBitmap?) -> Unit) -> Unit): State<ImageBitmap?> {
        kept[key]?.let { return it }
        inUse[key]?.get()?.let { return it }
        val new = Picture()
        kept.put(key, new)
        inUse.values.removeAll { it.get() == null }
        inUse[key] = WeakReference(new)
        read { image ->
            // The cache asks a picture for its weight when it comes and when it goes, and stops the app when the two aren't equal. So it's outside
            // while its weight changes.
            if (kept[key] === new) kept.remove(key)
            // After [forget] it's nobody's any more, and mustn't come back.
            val isAskedFor = inUse[key]?.get() === new
            new.value = image
            if (isAskedFor && image != null) kept.put(key, new)
            if (isAskedFor && image == null) inUse.remove(key)
        }
        return new
    }

    fun forget() {
        kept.evictAll()
        inUse.clear()
    }
}
