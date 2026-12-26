package io.cortexkit.alfonso

import android.content.Intent
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Offers
import io.cortexkit.alfonso.bridge.OnRecord
import io.cortexkit.alfonso.exchange.GivingOut
import io.cortexkit.alfonso.settings.PieceOfRecord
import io.cortexkit.alfonso.settings.Sharing
import java.io.File
import java.util.concurrent.Executor

/**
 * What was read of the connection log since its page was opened.
 *
 * @param number the page's. The core gives a piece only to the page that is open.
 */
@Stable
internal class RecordRead(private val core: Core, private val number: Long, private val givingOut: GivingOut, private val worker: Executor, private val main: Executor) {
    private val read = mutableStateMapOf<Long, PieceOfRecord>()
    private val asked = HashSet<Long>()

    var sharing by mutableStateOf(Sharing.No)
        private set

    /** Android's page on which the person chooses the other app. It's to be opened once. */
    var opens by mutableStateOf<Intent?>(null)
        private set

    fun isOpened() {
        opens = null
    }

    /** @param count of how many pieces the log is. Null stands for each that nobody has come to. */
    fun pieces(count: Long): List<PieceOfRecord?> = List(count.toInt()) { read[it.toLong()] }

    fun does(what: OnRecord) {
        when (what) {
            is OnRecord.Piece -> if (asked.add(what.number)) core.command(Kind.OnRecord(number, what)) { end -> has(what.number, end) }
            OnRecord.Share -> {
                sharing = Sharing.UnderWay
                core.command(Kind.OnRecord(number, what)) { end -> if (end is End.Shared) gives(File(end.file)) else sharing = Sharing.Failed }
            }
        }
    }

    private fun has(piece: Long, end: End) {
        if (end !is End.RecordPiece) return read.set(piece, PieceOfRecord.Failed)
        // Some hundred lines, and each becomes a row of its own.
        worker.execute {
            val lines = PieceOfRecord.Lines(end.text.trimEnd('\n').split('\n'))
            main.execute { read[piece] = lines }
        }
    }

    private fun gives(file: File) = givingOut.share(file, Offers(file.name, "text/plain", mayBeOpened = false)) { result ->
        when (result) {
            is GivingOut.Result.Opens -> {
                sharing = Sharing.No
                opens = result.page
            }
            is GivingOut.Result.Not -> sharing = Sharing.Failed
        }
    }
}
