package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.files.File
import java.util.concurrent.atomic.AtomicBoolean

/** Makes a photo smaller that is too large for the model of its Fonso. See [Core.photoMaker]. */
fun interface PhotoMaker {
    /**
     * Has to return at once, because it's called on the thread that reads for all pages.
     *
     * @param then gets the smaller photo, on any thread: a new file in [Core.outgoingFolder] with the same id. The old one stays. Or
     *   null, when it can't be made smaller. Then it goes as it is. The message waits five minutes for this.
     */
    fun make(photo: SmallerPhoto, then: (File?) -> Unit)
}

/** One answer in any case: without any, the message would wait for minutes. */
internal fun PhotoMaker?.makeOnce(photo: SmallerPhoto, then: (File?) -> Unit) {
    if (this == null) return then(null)
    val isAnswered = AtomicBoolean()
    val once = { made: File? -> if (isAnswered.compareAndSet(false, true)) then(made) }
    try {
        make(photo, once)
    } catch (_: RuntimeException) {
        once(null)
    }
}
