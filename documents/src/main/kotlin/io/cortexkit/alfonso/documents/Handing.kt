package io.cortexkit.alfonso.documents

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.StepWords

/**
 * "Share", "Open with…" and "Save". The first two need a copy that the core makes for the other app, so between the tap and Android's page there is a
 * moment, in which the button says that it's at it.
 */
@Stable
internal class Handing(private val wantedNow: () -> Wanted?, private val want: (Wanted?) -> Unit, private val goes: (ToPaper) -> Unit) {
    enum class Wanted { Share, OpenWith }

    var paper: Paper? = null

    /** The page at the moment of the tap. What it says about a copy is about an earlier one. */
    var askedAt: Paper? = null

    fun share() = asks(Wanted.Share)
    fun openWith() = asks(Wanted.OpenWith)

    private fun asks(what: Wanted) {
        askedAt = paper
        want(what)
    }

    fun save() {
        val offers = paper?.news?.offers ?: return
        fileOf(paper)?.let { goes(ToPaper.Save(it, offers)) }
    }

    fun press(of: Wanted) = if (wantedNow() == of) Press.UnderWay else Press.Yes
}

/** The file on the phone, once all of it is there and it's one. */
internal fun fileOf(paper: Paper?): Stored? = (paper?.news?.page?.state as? State.Ready)?.file?.takeIf { it != Stored.Memory }

@Composable
internal fun rememberHanding(paper: Paper, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit): Handing {
    var wanted by rememberSaveable(paper.opening) { mutableStateOf<Handing.Wanted?>(null) }
    var hasFailed by remember { mutableStateOf(false) }
    val handing = remember(goes, does) {
        Handing({ wanted }, {
            wanted = it
            if (it != null) does(OnPaper.Document(OnDocument.Copy))
        }, goes)
    }
    handing.paper = paper
    val copy = paper.news.copy
    LaunchedEffect(wanted, paper) {
        val which = wanted ?: return@LaunchedEffect
        when (copy) {
            CopyIs.None, CopyIs.Coming -> return@LaunchedEffect
            CopyIs.NotMade -> if (paper === handing.askedAt) return@LaunchedEffect else hasFailed = true
            is CopyIs.There -> {
                val offers = paper.news.offers
                if (which == Handing.Wanted.Share) goes(ToPaper.Share(copy.path, offers)) else if (offers != null) goes(ToPaper.OpenWith(copy.path, offers))
            }
        }
        wanted = null
    }
    if (hasFailed) StepWords.copy(CopyIs.NotMade)?.let { Said(say(it)) { hasFailed = false } }
    return handing
}

/** The menu of a page with more to do than its bar has room for. */
@Composable
internal fun Handing.items(paper: Paper): List<MenuItem> = listOfNotNull(
    MenuItem(say(R.string.doc_open_with), Sign.Out, onPress = ::openWith).takeIf { paper.news.offers?.mayBeOpened == true },
    MenuItem(say(R.string.written_share), Sign.Share, onPress = ::share).takeIf { paper.news.offers != null },
    MenuItem(say(R.string.document_save), Sign.Save, onPress = ::save).takeIf { paper.news.offers != null && fileOf(paper) != null },
)
