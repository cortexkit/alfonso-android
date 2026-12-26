package io.cortexkit.alfonso.page

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.ParcelFileDescriptor
import java.io.FileNotFoundException
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException

/** How long a page waits for a file that is still on its way. */
private const val SECONDS = 30L

/**
 * Hands the files of the open page to the process that shows it, as `page/<number of the opening>/<number of the file>`.
 * No name and no path crosses, so nothing can be asked for that isn't in the page's list. Other apps can't reach it.
 */
class PageFileProvider : ContentProvider() {
    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        val parts = uri.pathSegments
        val opening = parts.getOrNull(1)?.toLongOrNull()
        val number = parts.getOrNull(2)?.toLongOrNull()
        if (mode != "r" || parts.size != 3 || parts[0] != "page" || opening == null || number == null) throw FileNotFoundException()
        val file = Pages.file(opening, number)
        val open = try {
            file.get(SECONDS, TimeUnit.SECONDS)
        } catch (_: TimeoutException) {
            // From here on, a file that still comes is closed by the one who brings it. It may have come just now.
            if (file.cancel(false)) null else file.getNow(null)
        }
        return open ?: throw FileNotFoundException()
    }

    override fun onCreate() = true
    override fun getType(uri: Uri): String? = null
    override fun query(uri: Uri, projection: Array<out String>?, selection: String?, selectionArgs: Array<out String>?, sortOrder: String?) = null
    override fun insert(uri: Uri, values: ContentValues?) = null
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?) = 0

    companion object {
        fun address(context: Context, opening: Long, number: Long): Uri =
            Uri.parse("content://${context.packageName}.page/page/$opening/$number")
    }
}
