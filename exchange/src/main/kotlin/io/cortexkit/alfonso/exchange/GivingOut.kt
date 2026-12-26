package io.cortexkit.alfonso.exchange

import android.content.ClipData
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import io.cortexkit.alfonso.bridge.Offers
import java.io.File
import java.util.concurrent.Executor

/** The most of a text that goes to another app as a text. Android ends an app that hands over more than about a megabyte. */
private const val LONGEST_TEXT = 100 * 1024

/**
 * "Share" and "Open with…". What comes back is Android's own page on which the person chooses an app, to be opened by the page that they
 * have tapped on. Nothing leaves before that choice.
 *
 * @param ourShare the entry of this app in Android's share sheet. It's left out: nobody shares from Alfonso to Alfonso that way.
 */
class GivingOut internal constructor(
    private val context: Context,
    private val ourShare: ComponentName,
    private val files: HandedOut,
    private val worker: Executor,
    private val main: Executor,
) {
    sealed interface Result {
        /** To be given to `startActivity`. */
        data class Opens(val page: Intent) : Result
        data class Not(val why: NotHanded) : Result
    }

    /**
     * "Share" a file.
     *
     * @param path the copy that the core has made (`CopyIs.There`), or a file in one of its folders.
     * @param offers from the same page. Without it, the file keeps its name and gets no type.
     * @param then on the main thread.
     */
    fun share(path: File, offers: Offers?, then: (Result) -> Unit) = give(path, offers, then) { handed, address ->
        Intent(Intent.ACTION_SEND).setType(handed.type).putExtra(Intent.EXTRA_STREAM, address)
    }

    /** "Share" a text. A long one goes as a file with this name. */
    fun share(text: String, name: String, then: (Result) -> Unit) = worker.execute {
        val intent = Intent(Intent.ACTION_SEND).setType("text/plain")
        val result = if (isShort(text, LONGEST_TEXT)) Result.Opens(chooser(intent.putExtra(Intent.EXTRA_TEXT, text)))
        else opens(files.text(text, name)) { _, address -> intent.putExtra(Intent.EXTRA_STREAM, address) }
        main.execute { then(result) }
    }

    /** "Open with…". Never for an app package, whatever the page says. */
    fun open(path: File, offers: Offers, then: (Result) -> Unit) = give(path, offers, then, isOpened = true) { handed, address ->
        Intent(Intent.ACTION_VIEW).setDataAndType(address, handed.type)
    }

    private fun give(path: File, offers: Offers?, then: (Result) -> Unit, isOpened: Boolean = false, intent: (Handed, Uri) -> Intent) = worker.execute {
        val isPackage = isOpened && (offers?.mayBeOpened == false || path.exists() && installs(path))
        val result = if (isPackage) Result.Not(NotHanded.IsAPackage)
        else opens(files.file(path, offers?.name ?: path.name, offers?.mime ?: "application/octet-stream"), intent)
        main.execute { then(result) }
    }

    private fun opens(handed: Handed?, intent: (Handed, Uri) -> Intent): Result {
        if (handed == null) return Result.Not(NotHanded.NotMade)
        val address = HandedOutFiles.address(context, handed)
        // Android gives the right to read this one address to the app that is chosen, and to nobody else. In the clip it also shows a
        // small picture of it.
        val its = intent(handed, address).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        its.clipData = ClipData.newUri(context.contentResolver, null, address)
        return Result.Opens(chooser(its))
    }

    private fun chooser(intent: Intent) = Intent.createChooser(intent, null).putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(ourShare))

    /** For the start of the app, and when the phone has left its account. */
    internal fun clear(all: Boolean) = worker.execute { if (all) files.clear() else files.clearOld() }
}

/** Whether a text has at most so many bytes. It stops counting as soon as it knows. */
internal fun isShort(text: String, bytes: Int): Boolean {
    if (text.length > bytes) return false
    var count = 0
    for (sign in text) {
        // Half of a sign that has four bytes counts as three. That is a little too much and does no harm.
        count += if (sign.code < 0x80) 1 else if (sign.code < 0x800) 2 else 3
        if (count > bytes) return false
    }
    return true
}
