package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.Comparison
import io.cortexkit.alfonso.bridge.install.Content
import io.cortexkit.alfonso.bridge.install.FileChange
import io.cortexkit.alfonso.bridge.install.TextContent
import io.cortexkit.alfonso.bridge.install.TextOf
import io.cortexkit.alfonso.bridge.install.TextState
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MayRow
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Revealed
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.rememberPieces
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.InstallWords
import io.cortexkit.alfonso.words.R

// What can be read behind a row of the review. Each lies over it, and the review stays where it was.

/** The author's longer account of a flow. */
@Composable
internal fun DetailsSheet(of: OfSheet, name: String, onClose: () -> Unit) {
    val flow = of.sheet.review?.sections?.firstNotNullOfOrNull { section -> (section.content as? Content.Flows)?.flows?.find { it.`package` == name } } ?: return
    ListSheet(onClose, say(InstallWords.detailsLabel()), { RoundButton(Sign.Close, say(R.string.page_close), onClose) }, isAboutOne = true) {
        section(InstallWords.prose(flow.title).firstOrNull()?.let { say(it) } ?: exact(name))
        item("details") {
            RowsCard {
                if (flow.purpose.paragraphs.isNotEmpty()) Told(flow.purpose)
                if (flow.runs.paragraphs.isNotEmpty()) MayRow(say(R.string.pkg_runs), InstallWords.prose(flow.runs).map { say(it) }, Sign.Clock)
                if (flow.explanation.paragraphs.isNotEmpty()) MayRow(say(R.string.pkg_explanation), InstallWords.prose(flow.explanation).map { say(it) }, Sign.Text)
                MayRow(say(R.string.pkg_aspect_package), listOf(exact(flow.`package`), say(InstallWords.versionLine(flow.version))), Sign.Box)
            }
        }
    }
}

/**
 * The program of a flow, or what an update changes in the files of a package. Both can be very long, so only the lines in sight are made.
 */
@Composable
internal fun TextSheet(of: OfSheet) {
    val its = of.sheet.text ?: return
    val closes = { of.does(OnCatalog.CloseText) }
    val state = rememberPage(its.id.number)
    val content = of.page.text?.takeIf { it.id == its.id && its.state == TextState.Ready }?.content
    val lines = remember(content) { (content as? TextContent.Source)?.text?.shown() }
    val pieces = lines?.let { rememberPieces(it, state) }
    ListSheet(closes, say(InstallWords.textTitle(its.of)), { RoundButton(Sign.Close, say(R.string.page_close), closes) }, state, isAboutOne = true) {
        item("name") {
            Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) {
                val name = when (val what = its.of) {
                    is TextOf.Source -> what.`package`
                    is TextOf.Files -> what.`package`
                }
                Paragraph(exact(name), Letters.Code, Tone.Soft)
                content?.let { InstallWords.textLanguage(it) }?.let { Paragraph(say(it), Letters.Small) }
            }
        }
        when {
            its.state == TextState.Failed -> item("failed") {
                Wash(null) {
                    InstallWords.textState(its)?.let { Paragraph(say(it), tone = Tone.Ink) }
                    SmallButton(say(InstallWords.tryAgain()), { of.does(OnCatalog.ReadAgain) })
                }
            }
            content is TextContent.Files -> files(content.comparison, of)
            pieces != null -> textCard("source", pieces)
            else -> item("loading") {
                RowsCard { Row(say(InstallWords.textState(TextState.Loading(0, 0), its.of)!!), InstallWords.textLoaded(its.state)?.let { say(it) }, Start.AWheel) }
            }
        }
    }
}

private fun PageScope.files(comparison: Comparison, of: OfSheet) {
    // Said first: whoever has seen a part must not take it for all.
    InstallWords.comparisonCut(comparison)?.let { item("cut") { Wash(null) { Paragraph(say(it), tone = Tone.Ink) } } }
    for ((at, file) in comparison.files.withIndex()) {
        item("file $at", "file") { AFile(file) }
        val lines = file.lines?.shown()
        if (lines == null) note(say(R.string.pkg_no_diff_lines))
        else if (lines.isNotEmpty()) textCard("lines $at", lines)
    }
    InstallWords.usedByCutNote(comparison.usedBy, of.computer)?.let { note(say(it)) }
}

/** One file, with its size and digest on both sides. */
@Composable
private fun AFile(file: FileChange) = RowsCard {
    Row(exact(file.path), say(InstallWords.changed(file.change)))
    file.before?.let { MayRow(say(InstallWords.beforeLabel()), InstallWords.fileSide(it).map { line -> exactly(line) }) }
    file.after?.let { MayRow(say(InstallWords.afterLabel()), InstallWords.fileSide(it).map { line -> exactly(line) }) }
}

/** A digest has no spaces at which its line could break. */
@Composable
private fun exactly(line: io.cortexkit.alfonso.words.Line) = if (line is io.cortexkit.alfonso.words.Line.Own) broken(line.text) else say(line)

private fun broken(digest: String) = own(digest.chunked(16).joinToString(" "))
