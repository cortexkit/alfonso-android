package io.cortexkit.alfonso.documents

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.ui.BlackPage
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.BlackButton
import io.cortexkit.alfonso.ui.NameOnBlack
import io.cortexkit.alfonso.ui.OnPicture
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.WordsOnBlack
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.viewer.video.VideoBytes
import io.cortexkit.alfonso.viewer.video.VideoNames
import io.cortexkit.alfonso.viewer.video.VideoPlace
import io.cortexkit.alfonso.viewer.video.VideoState
import io.cortexkit.alfonso.viewer.video.VideoView
import io.cortexkit.alfonso.words.DocumentWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** A video. It plays while it's still on its way, and Android's own processes read and decode it. */
@Composable
internal fun VideoPage(paper: Paper, around: AroundPaper, files: PaperFiles, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit) {
    var state by remember { mutableStateOf<VideoState>(VideoState.Loading) }
    var areControlsShown by remember { mutableStateOf(true) }
    // After "Try again" it's another video for the core, and the player begins with it anew.
    var tries by remember { mutableIntStateOf(0) }
    VideoFrame(paper, state, areControlsShown, around, { tries++; does(OnPaper.Document(OnDocument.TryAgain)) }, does, goes) {
        key(tries) { VideoItself(paper.news.page.size ?: -1, files, { state = it }) { areControlsShown = it } }
    }
}

/** Everything around the video itself. */
@Composable
internal fun VideoFrame(
    paper: Paper, state: VideoState, areControlsShown: Boolean, around: AroundPaper, onAgain: () -> Unit, does: (OnPaper) -> Unit, goes: (ToPaper) -> Unit, video: @Composable () -> Unit,
) {
    val page = paper.news.page
    val handing = rememberHanding(paper, does, goes)
    val offers = paper.news.offers
    BlackPage(
        start = { if (areControlsShown) BlackButton(Sign.Close, say(R.string.page_close), { goes(ToPaper.Close) }) },
        end = { if (areControlsShown && offers != null) FileButtons(handing, isWhole = fileOf(paper) != null) },
        foot = {},
    ) {
        video()
        val isStuck = (page.state as? State.Playing)?.isStuck == true
        when (state) {
            is VideoState.NotPlayable -> WordsOnBlack(
                say(if (state.why == VideoState.Why.Broken) R.string.video_broken else R.string.video_unknown),
                button = if (offers?.mayBeOpened != true) null else ({ SmallButton(say(R.string.doc_open_with), handing::openWith, handing.press(Handing.Wanted.OpenWith), ButtonLook.Plain) }),
            )
            VideoState.StoppedLoading -> WordsOnBlack(say(R.string.doc_video_stopped), button = { SmallButton(say(R.string.try_again), onAgain) })
            // While the computer doesn't answer, that is what somebody has to know, and not that it's loading.
            VideoState.Waiting, VideoState.Loading, VideoState.Closed -> if (!isStuck) ComesOnBlack(say(R.string.doc_loading))
            VideoState.Playing, VideoState.Standing, VideoState.Ended -> Unit
        }
        if (isStuck) DocumentWords.state(page, around.computer)?.let { Box(Modifier.fillMaxSize().padding(top = 130.dp, start = 24.dp, end = 24.dp), Alignment.TopCenter) { OnPicture(say(it)) } }
        if (areControlsShown) SourceIsGoneOnBlack(page)
        val name = page.name
        val isThere = state !is VideoState.NotPlayable && state != VideoState.StoppedLoading
        if (areControlsShown && isThere && name != null) {
            Box(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.navigationBars).padding(start = 20.dp, end = 20.dp, bottom = ABOVE_LINE), Alignment.BottomStart) { NameOnBlack(own(name)) }
        }
    }
}

/** So high the line of time and the two times below it reach. */
private val ABOVE_LINE = 74.dp

@Composable
private fun VideoItself(length: Long, files: PaperFiles, onState: (VideoState) -> Unit, onControls: (Boolean) -> Unit) {
    var kept by rememberSaveable { mutableStateOf<String?>(null) }
    val states by rememberUpdatedState(onState)
    val controls by rememberUpdatedState(onControls)
    var view by remember { mutableStateOf<VideoView?>(null) }
    val names = VideoNames(
        text(say(R.string.video_play)), text(say(R.string.video_pause)), text(say(R.string.video_back)), text(say(R.string.video_on)), text(say(R.string.video_place)),
    )
    val density = LocalDensity.current
    val bars = WindowInsets.navigationBars
    AndroidView(
        { context ->
            VideoView(context).apply {
                listener = object : VideoView.Listener {
                    override fun onState(state: VideoState) = states(state)
                    override fun onControls(areShown: Boolean) = controls(areShown)
                }
                view = this
            }
        },
        Modifier.fillMaxSize(),
        onRelease = { it.close() },
    ) {
        it.names = names
        it.setPadding(0, 0, 0, bars.getBottom(density))
    }
    val shown = view ?: return
    // Android may end the app from here on, or make the page anew because the phone was turned.
    LifecycleEventEffect(Lifecycle.Event.ON_PAUSE) { kept = shown.place.written() }
    LaunchedEffect(shown) {
        val bytes = withContext(Dispatchers.IO) { files.video() }
        if (bytes != null) shown.open(VideoBytes(bytes::fill), length, VideoPlace.read(kept) ?: VideoPlace()) else states(VideoState.StoppedLoading)
    }
}
