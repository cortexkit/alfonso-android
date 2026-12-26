package io.cortexkit.alfonso.exchange

import android.net.Uri
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.InField
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.files.Limits
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.outbox.FileTrouble
import io.cortexkit.alfonso.bridge.question.NoPhoto
import io.cortexkit.alfonso.files.KeepResult
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.Trouble
import java.util.UUID
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update

/**
 * One file that the person has put into a field.
 *
 * @property number says which one it is, until the app ends.
 */
data class Added(val number: Long, val field: FileField, val state: State) {
    sealed interface State {
        /** It's being copied and made ready. "Send" has to wait for it. */
        data object Coming : State

        /**
         * It's in the field, and the core has it on the storage. Only now is there a [file] at all.
         *
         * @property onlyFirstPicture it was a picture that moves, and only the first one is left: "Only the first picture is sent."
         * @property instead the photo whose place it takes, because it was drawn on that one.
         */
        data class There(val file: File, val onlyFirstPicture: Boolean, val instead: FileId? = null) : State

        /** It isn't in the field, and nothing of it is left. */
        data class Not(val why: NotThere) : State
    }
}

/**
 * The way of a picked photo or file into the field of a message, an answer or a question back.
 *
 * It goes on when the page is gone: whoever comes back to the field finds the file there. The files of one field get into it in the
 * order in which they were picked, whichever is ready first, and each one hears by itself what has become of it.
 *
 * All of it belongs to the main thread, and nothing of it waits.
 */
class IntoFields internal constructor(private val core: Commands, private val outgoing: Outgoing, private val ourPackage: String) {
    /** On its way to a field. */
    private class OnTheWay(val number: Long, val field: FileField, val computer: ComputerKey?, val instead: File? = null) {
        var copying: Cancel? = null
        var kept: KeptFile? = null
        var trouble: NotThere? = null

        /** Its turn has come. */
        var isBusy = false

        /** Nobody wants it any more. Whatever still comes of it is deleted. */
        var isOut = false
    }

    private val shown = MutableStateFlow(emptyList<Added>())

    /**
     * What was put into the fields, of all of them and in the order of picking. A page shows those of its field. One that is there or
     * couldn't come stays until the page says [forget].
     */
    val files: StateFlow<List<Added>> get() = shown

    /** For each field in which something is under way, all of it in its order. Only the first one is made ready and given to the core. */
    private val lines = HashMap<FileField, ArrayDeque<OnTheWay>>()
    private var last = 0L

    /**
     * The person has picked these, in Android's picker, or their keyboard has given them. To be said at once: Android takes the right
     * to read them back when the activity ends.
     *
     * @param computer the computer of the Fonso's row. None beside a question.
     */
    fun add(field: FileField, computer: ComputerKey?, files: List<Uri>) = addAll(field, computer, files.map(Uri::address))

    /** The camera app has taken a photo into the address that [Exchange.prepareCamera] has given. */
    fun addFromCamera(field: FileField, computer: ComputerKey?, address: Uri) = addAll(field, computer, listOf(address.address()), fromCamera = true)

    /**
     * The person has drawn a picture.
     *
     * @param name of its file in the folder for what goes to a computer, where it's whole already.
     * @param instead the photo in this field on which they have drawn. It goes as soon as the new one is there, and stays when that one can't
     *   come.
     */
    fun addDrawn(field: FileField, computer: ComputerKey?, name: String, instead: File?) {
        val one = OnTheWay(++last, field, computer, instead)
        lines.getOrPut(field, ::ArrayDeque) += one
        shown.update { all -> all + Added(one.number, field, Added.State.Coming) }
        outgoing.keepDrawn(name, instead?.name) { copied(one, it) }
    }

    internal fun addAll(field: FileField, computer: ComputerKey?, addresses: List<Address>, fromCamera: Boolean = false) {
        // The core takes no files for a room, and no page offers it.
        if (field is FileField.Draft && field.field is Field.Room) return
        val line = lines.getOrPut(field, ::ArrayDeque)
        val added = addresses.map { OnTheWay(++last, field, computer) }
        line += added
        shown.update { all -> all + added.map { Added(it.number, field, Added.State.Coming) } }
        for ((one, address) in added.zip(addresses)) {
            val isAllowed = if (fromCamera) address.authority == "$ourPackage.camera" else address.isFromOutside(ourPackage)
            if (isAllowed) one.copying = outgoing.keep(address) { copied(one, it) }
            else one.trouble = NotThere.Phone(Trouble.NotAllowed)
        }
        goOn(field)
    }

    /** The person takes it out again, or has read why it isn't there. One that is in the field is taken out of it. */
    fun takeOut(number: Long) {
        val added = shown.value.find { it.number == number } ?: return
        (added.state as? Added.State.There)?.let { core.give(Kind.RemoveFile(added.field, it.file.id), null) {} }
        forget(number)
        val line = lines[added.field] ?: return
        val one = line.find { it.number == number } ?: return
        one.isOut = true
        one.copying?.cancel()
        // The first one may be with the core or in the hands of whoever makes photos. It goes when it comes back from there.
        if (one !== line.first()) line.remove(one).also { one.kept?.let { kept -> outgoing.delete(kept.name) } }
        else if (one.kept == null) next(one)
    }

    /** The page shows the file by itself now, or has said why it isn't there. */
    fun forget(number: Long) = shown.update { all -> all.filterNot { it.number == number } }

    /** The phone has left its account. The core has deleted all files, but one that is only just being made has to go, too. */
    internal fun left() {
        for (one in lines.values.flatten()) {
            one.isOut = true
            one.copying?.cancel()
        }
        lines.clear()
        shown.value = emptyList()
    }

    private fun copied(one: OnTheWay, result: KeepResult) {
        when (result) {
            is KeepResult.Kept -> if (one.isOut) return outgoing.delete(result.file.name) else one.kept = result.file
            is KeepResult.NotKept -> one.trouble = NotThere.Phone(result.why)
        }
        if (one === lines[one.field]?.first()) goOn(one.field)
    }

    /** Looks at the first one of a field. It's called once for each: when it becomes the first, or when it's copied after that. */
    private fun goOn(field: FileField) {
        val one = lines[field]?.firstOrNull() ?: return
        if (one.isBusy) return
        val kept = one.kept
        val trouble = one.trouble
        if (trouble != null) isNot(one, trouble, MOST_OF_A_FILE)
        else if (kept != null) {
            one.isBusy = true
            if (field is FileField.Draft) core.give(Kind.ReadDraft(field.field), null) { end -> fits(one, kept, (end as? End.Draft)?.draft) }
            else makeReady(one, kept, null)
        }
    }

    /**
     * Compares with what stands in the field at this very moment and with what its chat takes, both in the words of the core. It checks
     * all of it once more when the person sends.
     */
    private fun fits(one: OnTheWay, kept: KeptFile, field: InField?) {
        val takes = field?.takes
        // Without an answer nobody knows more. The core then says it at "Send".
        if (one.isOut || takes == null) return makeReady(one, kept, takes)
        val (photos, others) = field.files.filter { it.id != one.instead?.id }.partition { isPicture(it.mime) }
        val limit = takes.filesBytes
        val trouble = when {
            kept.isPicture -> FileTrouble.TooMany.takeIf { photos.size >= takes.photos }
            others.size >= takes.files -> FileTrouble.TooMany
            limit != null && kept.size > limit -> FileTrouble.TooLarge(limit)
            limit != null && kept.size + others.sumOf { it.size } > limit -> FileTrouble.TooLargeTogether(limit)
            else -> null
        }
        if (trouble == null) return makeReady(one, kept, takes)
        outgoing.delete(kept.name)
        isNot(one, NotThere.Core(Refused.Files(trouble)), MOST_OF_A_FILE)
    }

    private fun makeReady(one: OnTheWay, kept: KeptFile, takes: Limits?) {
        if (one.isOut) {
            outgoing.delete(kept.name)
            return next(one)
        }
        val longest = takes?.photoSide?.coerceIn(1, Int.MAX_VALUE.toLong())?.toInt() ?: Int.MAX_VALUE
        val most = minOf(takes?.photoBytes ?: MOST_OF_A_FILE, MOST_OF_A_FILE)
        outgoing.makeReady(kept, longest, most) { ready ->
            when (ready) {
                is Ready.Is -> give(one, kept, ready)
                is Ready.Not -> {
                    outgoing.delete(kept.name)
                    isNot(one, ready.why, most)
                }
            }
        }
    }

    private fun give(one: OnTheWay, kept: KeptFile, ready: Ready.Is) {
        if (one.isOut) {
            setOf(kept.name, ready.file.name).forEach(outgoing::delete)
            return next(one)
        }
        val file = ready.file.forCore(FileId(UUID.randomUUID().toString()))
        core.give(Kind.AddFile(one.field, file), one.computer) { end ->
            val isThere = end == End.Done
            // The old one can still say where the photo was taken, and nobody names it any more.
            if (ready.file.name != kept.name) outgoing.delete(kept.name)
            if (!isThere) outgoing.delete(ready.file.name)
            when {
                isThere && one.isOut -> core.give(Kind.RemoveFile(one.field, file.id), null) {}
                isThere -> {
                    // Only now, so that at no moment neither of the two is there.
                    if (one.instead != null) core.give(Kind.RemoveFile(one.field, one.instead.id), null) {}
                    says(one, Added.State.There(file, ready.onlyFirstPicture, one.instead?.id))
                }
                else -> says(one, Added.State.Not(NotThere.Core((end as? End.Refused)?.why ?: Refused.Storage)))
            }
            next(one)
        }
    }

    private fun isNot(one: OnTheWay, why: NotThere, limit: Long) {
        says(one, Added.State.Not(why.inWordsOf(one.field, limit)))
        next(one)
    }

    private fun next(one: OnTheWay) {
        val line = lines[one.field] ?: return
        if (line.firstOrNull() !== one) return
        line.removeFirst()
        if (line.isEmpty()) lines.remove(one.field)
        goOn(one.field)
    }

    private fun says(one: OnTheWay, state: Added.State) =
        shown.update { all -> all.map { if (it.number == one.number) it.copy(state = state) else it } }
}

/** Some troubles have a sentence already, because the core knows them, too. */
private fun NotThere.inWordsOf(field: FileField, limit: Long): NotThere = when ((this as? NotThere.Phone)?.why) {
    Trouble.NoSpace -> NotThere.Core(Refused.StorageFull)
    Trouble.TooLarge -> NotThere.Core(if (field is FileField.Question) Refused.Photo(NoPhoto.TooLarge(limit)) else Refused.Files(FileTrouble.TooLarge(limit)))
    else -> this
}
