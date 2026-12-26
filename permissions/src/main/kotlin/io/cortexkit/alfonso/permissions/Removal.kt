package io.cortexkit.alfonso.permissions

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.Choice
import io.cortexkit.alfonso.bridge.permissions.Effect
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.LeftOut
import io.cortexkit.alfonso.bridge.permissions.Question
import io.cortexkit.alfonso.bridge.permissions.Sheet as ToSign
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.permissions.WhyLeftOut
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Option
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Wheel
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberSheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.id
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.PermissionWords
import io.cortexkit.alfonso.words.R
import kotlinx.coroutines.launch

/**
 * What stands between a tap and a change: the question before something is taken back, what is signed for "Confirm…" and "Allow again…", or
 * why there's nothing to ask. It lies over whichever page the tap was on, also one of another area.
 *
 * It's one sheet from the reading to the end, so it comes up once and only its content changes.
 *
 * @param cannotSign why this phone can't sign what stands there. Then there's no button for it.
 * @param means how Android checks the person on this phone.
 */
@Composable
fun AskingSheet(asking: Asking, cannotSign: NotHere?, means: Means, does: (OnPermissions) -> Unit) {
    OnlyThisWindow()
    val question = (asking as? Asking.Ask)?.question
    val toSign = (asking as? Asking.Sign)?.sheet
    // Another question begins with its own first choice.
    var chosen by rememberSaveable(question?.id?.number) { mutableIntStateOf(0) }
    val state = rememberSheet(toSign?.id)
    var isRead by remember(state) { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val closes = { does(OnPermissions.Dismiss) }
    val clock = clock()
    val title = when (asking) {
        is Asking.Ask -> say(PermissionWords.title(asking.question))
        is Asking.Sign -> say(PermissionWords.title(asking.sheet))
        else -> timed { now -> PermissionWords.asking(asking, now, clock) }
    }
    val words = when (asking) {
        is Asking.Ask -> PermissionWords.holder(asking.question)
        is Asking.Sign -> PermissionWords.some(asking.sheet)
        else -> null
    }
    Sheet(
        closes, title ?: say(R.string.perm_sheet_none), words?.let { say(it) }, state = state, onEnd = { isRead = true },
        foot = {
            when (asking) {
                is Asking.Ask -> asking.question.choices.getOrNull(chosen)?.let { Yes(it, asking.question, does) }
                is Asking.Sign -> if (cannotSign == null) {
                    if (isRead || asking.sheet.state == SheetState.Signing) Yes(asking.sheet, means, does)
                    // Whoever signs has had every line in front of them.
                    else MainButton(say(PermissionWords.scroll(asking.sheet)), { scope.launch { state.goOn() } }, look = ButtonLook.Quiet)
                }
                else -> if (asking.canBeTriedAgain) MainButton(say(R.string.try_again), { does(OnPermissions.Again) })
            }
            // When it's over already or can't be done here, there's nothing to cancel.
            val isEnd = question == null && toSign == null && asking != Asking.Reading
            MainButton(say(if (isEnd) R.string.done else R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        when (asking) {
            Asking.Reading -> Box(Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 32.dp), Alignment.Center) { Wheel(24.dp) }
            is Asking.Ask -> About(asking.question, chosen) { chosen = it }
            is Asking.Sign -> About(asking.sheet, cannotSign)
            // With one reason for all of them it's the title.
            is Asking.NothingLeft -> if (title == null) NotNow(asking.list)
            Asking.CantSign, Asking.Over, Asking.NotHere, is Asking.NoAnswer, is Asking.NotAllowed, is Asking.CantRead -> Unit
        }
    }
}

/** Something didn't answer, and it can be another way in a moment. Everything else stays as it is, however often it's asked. */
private val Asking.canBeTriedAgain get() = when (this) {
    is Asking.NoAnswer, is Asking.CantRead -> true
    is Asking.NothingLeft -> list.any { it.why is WhyLeftOut.ModuleAway || it.why == WhyLeftOut.NotReady }
    Asking.Reading, is Asking.Ask, is Asking.Sign, Asking.CantSign, Asking.Over, Asking.NotHere, is Asking.NotAllowed -> false
}

@Composable
private fun Yes(choice: Choice, question: Question, does: (OnPermissions) -> Unit) = MainButton(
    say(PermissionWords.yes(choice, question)), { does(OnPermissions.Confirm(question.id, (choice as? Choice.Only)?.computer?.key)) },
    look = if (question.change == Change.Revoke) ButtonLook.Danger else ButtonLook.Dark,
)

@Composable
private fun Yes(sheet: ToSign, means: Means, does: (OnPermissions) -> Unit) = MainButton(
    say(PermissionWords.yes(sheet, means)), { does(OnPermissions.Sign(sheet.id)) }, if (sheet.state == SheetState.Signing) Press.UnderWay else Press.Yes, sign = Sign.Finger,
)

/** What would be taken back, and what follows from it. */
@Composable
private fun ColumnScope.About(question: Question, chosen: Int, chooses: (Int) -> Unit) {
    Id(question.holder, question.needsId)
    Card {
        Paragraph(own(question.subject.text), Letters.Title)
        question.heldBy?.let { Paragraph(own(it.text)) }
        Says(null, question.sentence, question.mail, isAsked = true)
    }
    val effect = if (question.change == Change.AllowAgain) Effect.Refused else Effect.Allowed
    val afterwards = listOfNotNull(question.removalNote?.let { own(it.text) }) + PermissionWords.afterwards(question).map { say(it) } +
        question.elsewhere.map { say(PermissionWords.elsewhere(it, effect, isAsked = true)) }
    Below(afterwards)
    if (question.choices.size > 1) question.choices.forEachIndexed { at, choice ->
        val heading = PermissionWords.choice(choice, question)
        Option(say(heading.title), at == chosen, { chooses(at) }, heading.text?.let { say(it) })
    }
}

/** Everything that is signed, line by line, and nothing that the computer has only said about it. */
@Composable
private fun ColumnScope.About(sheet: ToSign, cannotSign: NotHere?) {
    Id(sheet.holder, sheet.needsId)
    val clock = clock()
    for (part in sheet.parts) Card {
        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            for (line in part.lines) {
                Paragraph(own(line.text), Letters.Second, Tone.Ink)
                for (rest in line.leavesOut) Paragraph(exact(rest), Letters.Code, Tone.Soft)
            }
            timed { now -> PermissionWords.where(part, now, clock) }?.let { Paragraph(it, Letters.Meta, Tone.Soft) }
        }
    }
    if (sheet.leftOut.isNotEmpty()) NotNow(sheet.leftOut)
    Below(listOfNotNull(sheet.removalNote?.let { own(it.text) }) + PermissionWords.afterwards(sheet).map { say(it) })
    val why = cannotSign?.let { PermissionWords.cannotSign(it, sheet) } ?: PermissionWords.notSigned(sheet)
    if (why != null) Wash(null) { Paragraph(say(why), tone = Tone.Ink) }
}

/** What isn't on the sheet although the person has pressed on it, each with its reason. */
@Composable
private fun NotNow(all: List<LeftOut>) = Card {
    val clock = clock()
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (one in all) Column {
            Paragraph(own(one.row.words.text), Letters.Second, Tone.Ink)
            timed { now -> PermissionWords.leftOut(one, now, clock) }?.let { Paragraph(it, Letters.Small, Tone.Amber) }
        }
    }
}

/** The id of the holder, where the name doesn't say who it is. */
@Composable
private fun Id(holder: HolderKey, isNeeded: Boolean) {
    val id = (if (isNeeded) holder.id else null) ?: return
    Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(exact(id), Letters.Code, Tone.Soft) }
}

@Composable
private fun Below(words: List<Words>) {
    if (words.isEmpty()) return
    Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp), Arrangement.spacedBy(6.dp)) { for (one in words) Paragraph(one) }
}
