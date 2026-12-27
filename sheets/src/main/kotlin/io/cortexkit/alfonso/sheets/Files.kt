package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.AndroidEnd
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.WipedBytes

/** Android's dialogs for files. Tests play them. */
internal interface FileDialogs<in S> {
    /**
     * [says] hears how it has ended, once.
     *
     * @return closes it.
     */
    fun open(screen: S, ask: FileAsk, says: (DialogSays) -> Unit): () -> Unit
}

internal sealed interface FileAsk {
    /** A place for a new file. The dialog itself makes an empty one there. */
    class New(val name: String) : FileAsk

    /** A file that is there. */
    data object Existing : FileAsk
}

internal sealed interface DialogSays {
    class Chosen(val file: ChosenFile) : DialogSays
    data object Closed : DialogSays

    /** This phone has none. */
    data object NoDialog : DialogSays
}

/** The file that the person has chosen. Everything is done on another thread, and each `then` comes on the main one. */
internal interface ChosenFile {
    /** The name the provider shows in the dialog. Only ask on a worker thread. */
    fun displayName(): String? = null

    /**
     * Writes all of it. [then] hears whether it's really saved. If not, nothing is left of it.
     *
     * @return gives it up: when it's finished after that, it's deleted. False when it's saved already.
     */
    fun save(bytes: ByteArray, then: (Boolean) -> Unit): () -> Boolean

    /** At most one byte more than [most]. Null when it can't be read. */
    fun read(most: Long, then: (ByteArray?) -> Unit)

    /** Deletes the empty file that the dialog has made. */
    fun forget()
}

/** What saving and opening a file have in common. Nothing of the name or the file is in the record. */
internal abstract class FileErrand<S>(
    override val number: Long,
    private val ask: FileAsk,
    private val android: FileDialogs<S>,
    protected val answer: (AndroidEnd) -> Unit,
) : Errand<S> {
    override fun open(screen: S, opening: Opening) {
        if (!opening.mayShow()) return opening.ended(End.NotShown)
        val close = android.open(screen, ask) { says ->
            when (says) {
                is DialogSays.Chosen -> if (opening.isWaitedFor()) {
                    chosen(says.file, opening::ended)
                } else {
                    // The core has taken it back while the dialog was open, or has given it up.
                    if (ask is FileAsk.New) says.file.forget()
                    opening.ended(takenBack())
                }
                DialogSays.Closed -> opening.ended(End.Decided("closed") { answer(AndroidEnd.Cancelled) })
                DialogSays.NoDialog -> opening.ended(gaveUp("no dialog"))
            }
        }
        opening.shown(Shown.LivesOn, close)
    }

    protected abstract fun chosen(file: ChosenFile, ended: (End) -> Unit)

    override fun gaveUp(name: String) = End.Decided(name) { answer(AndroidEnd.Failed) }
    override fun takenBack(): End = End.Decided("taken back") { answer(AndroidEnd.Cancelled) }
}

/** @param bytes are overwritten after the answer, by the sheet that takes it. */
internal class SaveErrand<S>(number: Long, name: String, private val bytes: ByteArray, android: FileDialogs<S>, answer: (AndroidEnd) -> Unit) :
    FileErrand<S>(number, FileAsk.New(name), android, answer) {
    override val kind = "file to save"

    /** Gives up what is being written now. */
    private var giveUp: (() -> Boolean)? = null

    override fun chosen(file: ChosenFile, ended: (End) -> Unit) {
        giveUp = file.save(bytes) { isSaved ->
            giveUp = null
            ended(if (isSaved) isSaved() else gaveUp("not saved"))
        }
    }

    private fun isSaved() = End.Decided("saved") { answer(AndroidEnd.Saved) }

    /** The place doesn't come back. What the core hears now has to stay true, so a file that is finished later is deleted. */
    override fun silent() = if (giveUp?.invoke() == false) isSaved() else super.silent()

    /** What is being written is written to its end, because half a file helps nobody. Then the core hears what came of it. */
    override fun takenBack() = if (giveUp != null) End.Late else super.takenBack()
}

internal class OpenErrand<S>(number: Long, private val most: Long, android: FileDialogs<S>, answer: (AndroidEnd) -> Unit) :
    FileErrand<S>(number, FileAsk.Existing, android, answer) {
    override val kind = "file to open"

    override fun chosen(file: ChosenFile, ended: (End) -> Unit) = file.read(most) { bytes ->
        ended(
            if (bytes == null) {
                gaveUp("not read")
            } else {
                // The sheet overwrites them once the core has them.
                End.Decided("read", unheard = { bytes.fill(0) }) { answer(AndroidEnd.Opened(WipedBytes(Bytes(bytes)))) }
            },
        )
    }
}
