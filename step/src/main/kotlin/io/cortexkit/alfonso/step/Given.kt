package io.cortexkit.alfonso.step

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.documents.Shows
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.PhotoTile
import io.cortexkit.alfonso.ui.Photos
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.size

// The pictures and files that a call has given back.

/** Where the small pictures come from. There is one for all pages of the app. */
@Stable
interface StepPictures {
    /** The picture, or null until it's there. It never waits for the storage. */
    fun picture(stored: Stored): State<ImageBitmap?>
}

internal fun Pieces.given(step: ShownStep, around: AroundStep, goes: (ToStep) -> Unit) {
    val its = step.step
    pictures(step, its.pictures.indices.distinctBy { its.pictures[it].key }, around, goes)
    if (its.files.isNotEmpty()) one("files") {
        RowsCard {
            for (file in its.files) {
                val opens = file.opens
                Row(
                    own(file.name), file.bytes?.let { say(size(it)) }, Start.ASign(Sign.File), if (opens == null) null else End.Arrow,
                    onTap = if (opens == null) null else ({ goes(ToStep.Document(OpenDocument.InChat(step.news.number, opens))) }),
                )
            }
        }
    }
}

/** @param which places in [Step.pictures][io.cortexkit.alfonso.bridge.chat.Step.pictures]. */
internal fun Pieces.pictures(step: ShownStep, which: List<Int>, around: AroundStep, goes: (ToStep) -> Unit) {
    if (which.isNotEmpty()) one("pictures") {
        Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) {
            Photos {
                for (at in which) {
                    val shows = step.news.pictures.getOrNull(at)
                    APicture(shows, around) { shows?.let { goes(ToStep.Document(OpenDocument.Named(it.opens))) } }
                }
            }
        }
    }
}

/** @param shows null as long as nobody has asked for it. Its place is there from the beginning. */
@Composable
internal fun APicture(shows: PictureShows?, around: AroundStep, onTap: () -> Unit) {
    val name = say(R.string.doc_picture)
    when (val small = shows?.small?.shows) {
        null, Shows.Nothing -> PhotoTile(null, name, name, null)
        is Shows.Picture -> PhotoTile(around.pictures?.picture(small.stored), name, name, null, open = say(R.string.written_open), onOpen = onTap)
        // The computer can't make a small one. The picture itself can still be opened.
        is Shows.Large -> RowsCard { Row(name, say(size(small.bytes)), Start.ASign(Sign.Picture), End.Arrow, onTap = onTap) }
        Shows.NotThere -> RowsCard { Row(name, start = Start.ASign(Sign.Picture), end = End.Arrow, onTap = onTap) }
    }
}
