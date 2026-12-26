package io.cortexkit.alfonso.home

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.artifacts.Kind
import io.cortexkit.alfonso.bridge.artifacts.Opens
import io.cortexkit.alfonso.bridge.artifacts.Page
import io.cortexkit.alfonso.bridge.artifacts.Row as Artifact
import io.cortexkit.alfonso.bridge.features.OnArtifacts
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Ages
import io.cortexkit.alfonso.words.ArtifactWords
import io.cortexkit.alfonso.words.R

/**
 * What the Fonso has made, and the files that the person and it have notes on.
 *
 * @param page null while the core hasn't spoken of this Fonso. Then nothing stands there: it's a moment, and the dock may go on to the next one.
 */
internal fun PageScope.artifacts(page: Page?, does: (OnHome) -> Unit, goes: (ToHome) -> Unit) {
    if (page == null) return
    if (page.newReplies.isEmpty()) item("above") { Spacer(Modifier.height(18.dp)) }
    else {
        section(say(R.string.artifacts_new))
        rowsCard(page.newReplies, { "artifact ${it.key}" }) { ArtifactRow(it, isNew = true, goes) }
        if (page.recent.isNotEmpty()) section(say(R.string.artifacts_recent))
    }
    rowsCard(page.recent, { "artifact ${it.key}" }) { ArtifactRow(it, isNew = false, goes) }
    ArtifactWords.empty(page)?.let { note(say(it)) }
    if (page.hasMore) item("older artifacts") {
        MainButton(say(R.string.artifacts_older), { does(OnHome.WithArtifacts(OnArtifacts.Older)) }, if (page.isLoadingOlder) Press.UnderWay else Press.Yes, ButtonLook.Plain)
    }
    ArtifactWords.failed(page)?.let { note(say(it)) }
    // With rows on the page it's read again by itself, and a button would only be in the way.
    if (page.hasFailed && page.count == 0L) item("try again") {
        Box(Modifier.padding(start = 24.dp)) { SmallButton(say(R.string.try_again), { does(OnHome.WithArtifacts(OnArtifacts.TryAgain)) }) }
    }
}

@Composable
private fun ArtifactRow(row: Artifact, isNew: Boolean, goes: (ToHome) -> Unit) {
    val at = row.at
    val age = if (at == null) null else timed { now -> Ages.spelled(at, now) }
    Row(
        own(row.title), say(ArtifactWords.about(row)), Start.ACircle(row.kind.sign), age?.let { End.Value(it, Tone.Faint) },
        onTap = if (row.opens == Opens.Nothing) null else ({ goes(ToHome.Artifact(row.opens)) }),
        note = ArtifactWords.withoutNotes(row.withoutNotes)?.let { say(it) }, noteTone = Tone.Soft, secondDot = if (isNew) Stands.Waits else null,
    )
}

private val Kind.sign: Sign get() = when (this) {
    Kind.Markdown, Kind.Text -> Sign.Text
    Kind.Picture -> Sign.Picture
    Kind.Pdf -> Sign.File
    Kind.Video -> Sign.Film
    Kind.CodeChange -> Sign.Terminal
    Kind.Link -> Sign.Link
    Kind.Other -> Sign.File
}
