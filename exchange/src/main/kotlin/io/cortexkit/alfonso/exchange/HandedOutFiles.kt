package io.cortexkit.alfonso.exchange

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import java.io.File
import java.io.FileNotFoundException

/**
 * Gives other apps the files that a person shares with them, as `<number>/<name>`. Android lets an app in only for the one address that
 * it was given, only for reading, and only the app that the person has chosen. Whoever asks for another one gets nothing.
 */
class HandedOutFiles : ContentProvider() {
    private val files by lazy { handedOut(context!!) }

    private fun find(uri: Uri): Handed? {
        val parts = uri.pathSegments
        return if (parts.size == 2) files.find(parts[0], parts[1]) else null
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        val handed = if (mode == "r") find(uri) else null
        return ParcelFileDescriptor.open((handed ?: throw FileNotFoundException()).file, ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun getType(uri: Uri): String? = find(uri)?.type

    /** Other apps ask for the name and the size and nothing else. */
    override fun query(uri: Uri, projection: Array<out String>?, selection: String?, selectionArgs: Array<out String>?, sortOrder: String?): Cursor? {
        val file = find(uri)?.file ?: return null
        val known = arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)
        val columns = projection?.filter { it in known }?.toTypedArray() ?: known
        return MatrixCursor(columns).apply { addRow(columns.map { if (it == OpenableColumns.SIZE) file.length() else file.name }) }
    }

    override fun onCreate() = true
    override fun insert(uri: Uri, values: ContentValues?) = null
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?) = 0

    internal companion object {
        fun address(context: Context, handed: Handed): Uri =
            Uri.Builder().scheme("content").authority("${context.packageName}.out").appendPath(handed.number).appendPath(handed.file.name).build()
    }
}

internal fun handedOut(context: Context) = HandedOut(
    folder = File(context.cacheDir, "out"),
    // Named in `rust/phone-core/src/documents/reading.rs`.
    copies = File(context.cacheDir, "handed"),
    // The documents of the core, and the photos of the person.
    sources = listOf(File(context.cacheDir, "documents"), File(context.filesDir, "outgoing")),
    timeOfDay = System::currentTimeMillis,
)
