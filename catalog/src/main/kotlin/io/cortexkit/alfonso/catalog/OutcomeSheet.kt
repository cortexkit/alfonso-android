package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.install.Computer
import io.cortexkit.alfonso.bridge.install.Here
import io.cortexkit.alfonso.bridge.install.Refusal
import io.cortexkit.alfonso.bridge.install.State
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.InstallWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

/** What became of a yes. "Installed" stands here only when a computer has said it. */
@Composable
internal fun OutcomeSheet(of: OfSheet) {
    val state = of.sheet.state
    val closes = { of.does(OnCatalog.CloseSheet) }
    val lines = InstallWords.state(state, of.computer, of.sheet.asked.kind, of.sheet.asked.what)
    Sheet(closes, say(InstallWords.progressTitle()), foot = { Buttons(of, closes) }) {
        Head(of, withSummary = false)
        when (state) {
            State.Saving -> {
                RowsCard { Row(say(lines.first()), start = Start.AWheel) }
                Said(lines.drop(1))
            }
            is State.Saved -> {
                Said(lines)
                Section(say(R.string.cat_on_computers))
                RowsCard { for ((computer, here) in state.saved.computers) OnOne(of, computer, here) }
            }
            is State.NoReply, State.NeverArrived, is State.Refused, is State.NotSent, State.Checking, State.Reviewing, State.Signing, is State.Failed -> {
                Wash(null) {
                    Paragraph(say(lines.first()), tone = Tone.Ink)
                    (state as? State.Refused)?.let { Packages(it.refusal, of) }
                }
                Said(lines.drop(1))
            }
        }
    }
}

@Composable
private fun Said(lines: List<Sentence>) {
    if (lines.isEmpty()) return
    Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) { for (words in lines) Paragraph(say(words), Letters.Second) }
}

@Composable
private fun OnOne(of: OfSheet, computer: Computer, here: Here) {
    val name = of.page.computers.nameOf(computer.id)
    Row(say(io.cortexkit.alfonso.words.computerName(name ?: io.cortexkit.alfonso.bridge.ComputerName(computer.name, null))), say(InstallWords.here(here)), startOf(here))
}

private fun startOf(here: Here): Start = when (here) {
    Here.Ready -> Start.ASign(Sign.Good, Tone.Moss)
    is Here.Waiting -> Start.ASign(Sign.Clock, Tone.Amber)
    Here.NeedsApproval -> Start.ASign(Sign.Shield, Tone.Amber)
    Here.NotAvailable -> Start.ASign(Sign.Bad, Tone.Soft)
    Here.NotKnown -> Start.ASign(Sign.Ring, Tone.Soft)
    Here.Offline -> Start.ASign(Sign.Away, Tone.Soft)
}

/** The packages that a refusal is about. */
@Composable
private fun Packages(refusal: Refusal, of: OfSheet) {
    when (refusal) {
        is Refusal.Incomplete -> for (one in refusal.packages) Paragraph(say(InstallWords.notCheckedLine(one, of.page.computers.nameOf(of.sheet.computer.id))))
        is Refusal.TooLarge -> for (one in InstallWords.refusalPackages(refusal.packages)) Paragraph(say(one))
        is Refusal.ModuleRefused -> for (one in refusal.packages) Paragraph(exact(one), Letters.Code, Tone.Soft)
        is Refusal.ModuleBroken -> refusal.`package`?.let { Paragraph(exact(it), Letters.Code, Tone.Soft) }
        is Refusal.HeldByAnother -> for (one in refusal.by) Paragraph(exact(one), Letters.Code, Tone.Soft)
        else -> Unit
    }
}

@Composable
private fun Buttons(of: OfSheet, onClose: () -> Unit) {
    val state = of.sheet.state
    if (state is State.Saved) return MainButton(say(InstallWords.doneLabel()), onClose)
    val isAsking = state is State.NoReply && state.isAsking
    if (of.sheet.canCheckAgain || isAsking) {
        val words = if (state is State.NoReply) InstallWords.checkStatus() else InstallWords.checkAgain()
        MainButton(say(words), { of.does(OnCatalog.CheckAgain) }, if (isAsking) Press.UnderWay else Press.Yes)
    }
    MainButton(say(InstallWords.close()), onClose, look = ButtonLook.Plain)
}
