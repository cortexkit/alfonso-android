package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.PhotoMaker
import io.cortexkit.alfonso.bridge.SmallerPhoto
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.PhotoResult

/** Makes a photo smaller for a Fonso whose model takes no larger one. */
internal class SmallerPhotos(private val outgoing: Outgoing) : PhotoMaker {
    override fun make(photo: SmallerPhoto, then: (File?) -> Unit) {
        val old = photo.file
        val kept = KeptFile(old.storedAs, old.name, old.mime, old.size, old.sha256, width = null, height = null)
        val longest = (photo.maxSide ?: Long.MAX_VALUE).coerceIn(1, Int.MAX_VALUE.toLong()).toInt()
        outgoing.makeAnew(kept, longest, photo.maxBytes ?: old.size, STILL) { result ->
            val made = result as? PhotoResult.MadeAnew
            // The person has sent a picture that moves. As a file in the project it still does.
            if (made?.onlyFirstPicture == true) outgoing.delete(made.photo.file.name)
            then(made?.takeUnless { it.onlyFirstPicture }?.photo?.file?.forCore(old.id))
        }
    }

    private companion object {
        val STILL = setOf("image/jpeg", "image/png")
    }
}
