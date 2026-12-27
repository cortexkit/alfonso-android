package io.cortexkit.alfonso.sheets

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ContentResolver
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import io.cortexkit.alfonso.exchange.FilesInMemory
import io.cortexkit.alfonso.exchange.dialogForOpening
import io.cortexkit.alfonso.exchange.dialogForSaving
import java.lang.ref.WeakReference

/**
 * The first of the numbers under which Android gives the results of these dialogs back. Each dialog has one of its own, so that the late
 * result of a closed one is never taken for that of the next. The kind can be told from the number, also after Android has ended the app.
 */
private const val NEW = 0x5A00
private const val EXISTING = 0x5B00
private const val EACH = 0x100

/** Android's own dialogs. Their results come to the screen that lay below, and it hands them on, see [AndroidPages.result]. */
internal class AndroidFiles(private val files: FilesInMemory, private val resolver: ContentResolver) : FileDialogs<Activity> {
    val leftBehind get() = files.leftBehind

    fun areKnown() = files.areKnown()

    private class Waiting(val number: Int, val says: (DialogSays) -> Unit)

    private var waiting: Waiting? = null
    private var count = 0

    override fun open(screen: Activity, ask: FileAsk, says: (DialogSays) -> Unit): () -> Unit {
        val (first, dialog) = when (ask) {
            is FileAsk.New -> NEW to dialogForSaving(ask.name)
            FileAsk.Existing -> EXISTING to dialogForOpening()
        }
        val number = first + count++ % EACH
        try {
            screen.startActivityForResult(dialog, number)
        } catch (_: ActivityNotFoundException) {
            says(DialogSays.NoDialog)
            return {}
        }
        waiting = Waiting(number, says)
        // A screen that Android has made anew can close it, too: for Android it's the same one. Nothing may hold one that is gone.
        val below = WeakReference(screen)
        return { below.get()?.finishActivity(number) }
    }

    /** @return false when it's the result of something else. */
    fun result(number: Int, result: Int, data: Intent?): Boolean {
        if (number !in NEW until EXISTING + EACH) return false
        val address = data?.data?.takeIf { result == Activity.RESULT_OK }
        val its = waiting?.takeIf { it.number == number }
        if (its != null) {
            waiting = null
            its.says(if (address == null) DialogSays.Closed else DialogSays.Chosen(AndroidFile(address, files, resolver)))
        } else if (address != null && number < EXISTING) {
            // Android has ended the app while the dialog was open, and this one has never asked. An empty file would look like a saved one.
            files.forget(address)
        }
        return true
    }
}

private class AndroidFile(private val address: Uri, private val files: FilesInMemory, private val resolver: ContentResolver) : ChosenFile {
    override fun displayName(): String? = resolver.query(address, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { names ->
        val at = names.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        if (at >= 0 && names.moveToFirst()) names.getString(at) else null
    }

    override fun save(bytes: ByteArray, then: (Boolean) -> Unit): () -> Boolean = files.save(address, bytes, then)::giveUp
    override fun read(most: Long, then: (ByteArray?) -> Unit) = files.read(address, most, then)
    override fun forget() = files.forget(address)
}
