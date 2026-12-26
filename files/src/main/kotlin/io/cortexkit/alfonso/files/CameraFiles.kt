package io.cortexkit.alfonso.files

import android.content.Context
import android.net.Uri
import androidx.core.content.FileProvider
import java.io.File

/**
 * Gives the phone's camera app its file. It is a class of its own because an app can declare each class only once, and
 * a library that is added later may bring FileProvider itself along.
 */
class CameraFiles : FileProvider(R.xml.camera_files) {
    internal companion object {
        private fun authority(context: Context) = "${context.packageName}.camera"

        private fun folder(context: Context) = File(context.filesDir, "camera")

        /**
         * An empty file for the next photo of the camera app. There is only one at a time: an older one belongs to
         * a photo that was never taken, or that nobody came back for.
         */
        fun next(context: Context): Uri {
            val folder = folder(context)
            folder.listFiles()?.forEach { it.delete() }
            folder.mkdirs()
            val file = File(folder, "${newName()}.jpg")
            file.createNewFile()
            return getUriForFile(context, authority(context), file)
        }

        /** The file behind an address that [next] has given, or null when it is anything else. */
        fun fileOf(context: Context, uri: Uri): File? =
            if (uri.authority == authority(context)) File(folder(context), uri.lastPathSegment!!.substringAfterLast('/')) else null
    }
}
