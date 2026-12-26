package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.makeup.SignSheet
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ApprovalWords
import io.cortexkit.alfonso.words.MakeupWords
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.PermissionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SignedWords
import kotlinx.coroutines.launch

/**
 * The question before plugins are turned on for all computers. It has exactly the lines that are signed, and none that a computer has only said.
 *
 * Whoever signs has had every line in front of them: until the end was in sight, the button only leads to it.
 *
 * @param cannotSign why this phone can't sign it. Then there's no button for it.
 */
@Composable
internal fun PluginSheet(asked: SignSheet, cannotSign: NotHere?, computer: ComputerName?, words: MakeupWords, means: Means, does: (OnMakeup) -> Unit) {
    OnlyThisWindow()
    val sheet = asked.sheet
    val state = rememberSheet(sheet.id)
    var isRead by remember(state) { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val clock = clock()
    val closes = { does(OnMakeup.ClosesSheet(sheet.id)) }
    val isSigning = sheet.state == SheetState.Signing
    Sheet(
        closes, say(words.turnOn(sheet.parts.size)), PermissionWords.some(sheet)?.let { say(it) }, state = state, onEnd = { isRead = true },
        foot = {
            if (cannotSign == null) {
                if (isSigning) MainButton(say(R.string.approval_verifying), {}, Press.UnderWay)
                else if (isRead) MainButton(say(ApprovalWords.allowWith(means)), { does(OnMakeup.Signs(sheet.id)) }, sign = Sign.Finger)
                else MainButton(say(R.string.text_scroll), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet)
            }
            MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        if (asked.hasChanged) Wash(null) { Paragraph(say(R.string.perm_ask_changed), tone = Tone.Ink) }
        for (part in sheet.parts) Card {
            Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                for (line in part.lines) {
                    Paragraph(own(line.text), Letters.Title)
                    // The plugin's exact id is among them. It's signed, and the name in the sentence isn't.
                    for (rest in line.leavesOut) Paragraph(exact(rest), Letters.Code, Tone.Soft)
                }
                timed { now -> PermissionWords.where(part, now, clock) }?.let { Fact(Sign.Computer, it) }
            }
        }
        Paragraphs(PermissionWords.afterwards(sheet).map { say(it) })
        val why = cannotSign?.let { SignedWords.notHere(it, computer, computer) } ?: PermissionWords.notSigned(sheet)
        if (why != null) Wash(null) { Paragraph(say(why), tone = Tone.Ink) }
    }
}
