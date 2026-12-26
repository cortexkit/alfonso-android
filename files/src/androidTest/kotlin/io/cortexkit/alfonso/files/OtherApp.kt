package io.cortexkit.alfonso.files

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import java.io.File
import java.util.concurrent.ConcurrentHashMap

/** What the other app says about a file, and how it hands it over. */
internal class Given(
    val name: String? = null,
    val size: Long? = null,
    val type: String? = null,
    val open: () -> ParcelFileDescriptor,
)

/** Plays the app from which a person picks a file. */
class OtherApp : ContentProvider() {
    override fun query(uri: Uri, columns: Array<String>?, s: String?, a: Array<String>?, o: String?): Cursor {
        val given = files.getValue(uri.lastPathSegment!!)
        return MatrixCursor(arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)).apply { addRow(arrayOf<Any?>(given.name, given.size)) }
    }

    override fun getType(uri: Uri) = files.getValue(uri.lastPathSegment!!).type
    override fun openFile(uri: Uri, mode: String) = files.getValue(uri.lastPathSegment!!).open()
    override fun onCreate() = true
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun delete(uri: Uri, s: String?, a: Array<String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, s: String?, a: Array<String>?) = 0

    internal companion object {
        private val files = ConcurrentHashMap<String, Given>()

        fun give(given: Given): Uri {
            val id = newName()
            files[id] = given
            return Uri.parse("content://io.cortexkit.alfonso.files.test.other/$id")
        }

        fun give(file: File, name: String? = file.name, type: String? = null) =
            give(Given(name, file.length(), type) { ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY) })

        /** Sends the bytes one after the other, as an app does that gets them from the network. */
        fun send(name: String? = null, size: Long? = null, write: (ParcelFileDescriptor) -> Unit) = give(
            Given(name, size) {
                val (from, to) = ParcelFileDescriptor.createReliablePipe()
                Thread { write(to) }.start()
                from
            },
        )
    }
}
