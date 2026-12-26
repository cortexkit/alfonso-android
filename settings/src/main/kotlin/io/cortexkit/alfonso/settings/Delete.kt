package io.cortexkit.alfonso.settings

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnDeleting
import io.cortexkit.alfonso.bridge.deletion.Apple
import io.cortexkit.alfonso.bridge.deletion.For
import io.cortexkit.alfonso.bridge.deletion.Page as Asking
import io.cortexkit.alfonso.bridge.deletion.Step
import io.cortexkit.alfonso.bridge.devices.Cancelled
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.bridge.join.AgainPage
import io.cortexkit.alfonso.bridge.join.SignInWith
import io.cortexkit.alfonso.bridge.join.Way
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.HoldButton
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.ALL_WAYS
import io.cortexkit.alfonso.ui.things.AddressSheet
import io.cortexkit.alfonso.ui.things.CodeFromMail
import io.cortexkit.alfonso.ui.things.WaysToSignIn
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.DeviceWords
import io.cortexkit.alfonso.words.JoinWords
import io.cortexkit.alfonso.words.PhoneWords
import io.cortexkit.alfonso.words.R

/**
 * Asking for the deletion of the account, one step after the other. The core knows where the person is, and only a finger that was held for its
 * whole time sends the request. After that it waits for 48 hours.
 *
 * @param asking null while the core has said nothing about it.
 * @param address of the account, if this phone knows it.
 * @param deletion what is known of the deletion itself, once it was asked for.
 */
@Composable
fun DeletingScreen(asking: Asking?, address: String?, deletion: Deletion?, does: (OnAccount) -> Unit) {
    fun tells(what: OnDeleting) = does(OnAccount.Delete(what))
    val back = { tells(OnDeleting.Back) }
    val step = asking?.step
    // While the request is on its way, "back" does nothing: the person would leave without knowing whether their account goes.
    BackHandler { if (step !is Step.Sending) back() }
    val clock = clock()
    val line = asking?.let { page -> timed { now -> PhoneWords.deleting(page, now, clock) } }
    when (step) {
        null -> Page(say(R.string.set_delete), back, say(R.string.page_back), hasCome = false) {}
        Step.Overview -> Overview(address, line, back) { tells(OnDeleting.Continue) }
        is Step.SignIn -> SignsIn(step, address, line, back, ::tells)
        is Step.Hold -> Hold(step.what, line, back) { key(step.hold) { HoldToSend(step.what, Press.Yes) { tells(OnDeleting.Held(step.hold)) } } }
        is Step.Sending -> Hold(step.what, line, null) { HoldToSend(step.what, Press.UnderWay) {} }
        is Step.Unsure -> Page(
            say(R.string.set_delete), back, say(R.string.page_back),
            foot = { MainButton(say(R.string.device_check_again), { tells(OnDeleting.LookAgain) }, if (step.isChecking) Press.UnderWay else Press.Yes) },
        ) { item("words") { Says(R.string.del_unsure) } }
        Step.OnlyAdmin -> {
            Hold(For.Deletion, null, back) {}
            Sheet(back, say(R.string.set_delete), say(R.string.del_only_admin), foot = { MainButton(say(R.string.del_ok), back) })
        }
        is Step.Asked -> Asked(step.apple, line, deletion, does, back) { tells(OnDeleting.SignIn(SignInWith.Apple)) }
        Step.Finished -> Page(
            say(R.string.set_delete), back, say(R.string.page_back),
            foot = { MainButton(say(R.string.del_ok), back) },
        ) { item("words") { line?.let { Paragraph(it) } } }
    }
}

@Composable
private fun Overview(address: String?, line: Words?, back: () -> Unit, continues: () -> Unit) = Page(
    say(R.string.set_delete), back, say(R.string.page_back),
    foot = {
        Failure(line)
        MainButton(say(R.string.network_continue), continues)
    },
) {
    item("title") { Title(say(R.string.del_title), address?.let(::exact)) }
    item("words") { Says(R.string.del_what, R.string.del_not, R.string.del_stays, R.string.del_when) }
}

/** @param back null while the request is on its way, because nobody can take it back. */
@Composable
private fun Hold(what: For, line: Words?, back: (() -> Unit)?, button: @Composable () -> Unit) = Page(
    say(R.string.set_delete), back, say(R.string.page_back),
    foot = {
        Failure(line)
        button()
    },
) {
    when (what) {
        For.Deletion -> {
            item("title") { Title(say(R.string.del_hold_title), null) }
            // Once more what is lost, because this is the last page before it.
            item("words") { Says(R.string.del_what, R.string.del_when) }
        }
        For.Apple -> {
            item("title") { Title(say(R.string.del_apple_title), null) }
            item("words") { Says(R.string.del_apple_ready) }
        }
    }
}

@Composable
private fun HoldToSend(what: For, press: Press, sends: () -> Unit) = when (what) {
    For.Deletion -> HoldButton(say(R.string.del_hold), sends, press)
    For.Apple -> HoldButton(say(R.string.del_apple_hold), sends, press)
}

/** The account has taken it. */
@Composable
private fun Asked(apple: Apple, line: Words?, deletion: Deletion?, does: (OnAccount) -> Unit, back: () -> Unit, signsIn: () -> Unit) = Page(
    say(R.string.set_delete), back, say(R.string.page_back),
    foot = {
        Failure(line)
        MainButton(say(R.string.done), back)
    },
) {
    item("title") { Title(titleOf(deletion), null) }
    // The request was answered a moment before the account has told everybody.
    if (deletion != null && deletion.stands != DeletionStands.Cancelled(Cancelled.ByThisPhone)) item("deletion") { Card { AboutDeletion(deletion, does) } }
    when (apple) {
        Apple.Nothing -> Unit
        Apple.Offered -> item("apple") {
            Card {
                Paragraph(say(R.string.del_apple))
                SmallButton(say(R.string.sign_in_apple), signsIn)
            }
        }
        Apple.Ready -> note(say(R.string.del_apple_ready))
    }
}

/** @param deletion null in the first moment after it was asked for. */
@Composable
internal fun titleOf(deletion: Deletion?) = say(if (deletion?.stands is DeletionStands.Cancelled) R.string.del_cancelled else R.string.deletion_title)

/** When the account goes, how it stands with cancelling that, and the button for it. To stand below [titleOf]. */
@Composable
internal fun AboutDeletion(deletion: Deletion, does: (OnAccount) -> Unit) {
    val stands = deletion.stands
    if (stands is DeletionStands.Cancelled) {
        // For a deletion that was cancelled here, the title says it all.
        if (stands.by != Cancelled.ByThisPhone) DeviceWords.stands(deletion)?.let { Paragraph(say(it), tone = Tone.Ink) }
        return
    }
    val clock = clock()
    timed { now -> DeviceWords.starts(deletion, now, clock) }?.let { Paragraph(it, tone = Tone.Ink) }
    DeviceWords.stands(deletion)?.let { Paragraph(say(it), tone = Tone.Brick) }
    DeviceWords.line(deletion)?.let { Paragraph(say(it), tone = Tone.Brick) }
    InLine {
        if (stands == DeletionStands.Unsure) SmallButton(say(R.string.device_check_again), { does(OnAccount.LookAgain) })
        val press = if (stands == DeletionStands.BeingCancelled) Press.UnderWay else Press.Yes
        SmallButton(say(R.string.del_cancel), { does(OnAccount.CancelDeletion(deletion.id)) }, press)
    }
}

/** The person shows once more who they are. The parts are those of the first sign-in, and what's said around them is about the deletion. */
@Composable
private fun SignsIn(step: Step.SignIn, address: String?, line: Words?, back: () -> Unit, tells: (OnDeleting) -> Unit) {
    var isAtAddress by rememberSaveable { mutableStateOf(false) }
    val page = step.page
    val isForApple = step.what == For.Apple
    val signsIn = { way: SignInWith -> tells(OnDeleting.SignIn(way)) }
    Page(say(R.string.set_delete), back, say(R.string.page_back)) {
        val sentTo = (page as? AgainPage.EmailCode)?.let { JoinWords.sentTo(it.address) }
        item("title") {
            // Which account it is, because another one is refused.
            Title(say(if (isForApple) R.string.del_apple_title else R.string.del_code_title), sentTo?.let { say(it) } ?: address?.let(::exact))
        }
        // Above the buttons, because it's why the person sees them once more.
        if (line != null) item("line") { Wash(null) { Paragraph(line, tone = Tone.Ink) } }
        item("ways") {
            when (page) {
                is AgainPage.SignIn -> WaysToSignIn(page, isAtAddress, { isAtAddress = true }, signsIn, if (isForApple) listOf(Way.Apple) else ALL_WAYS)
                is AgainPage.EmailCode -> CodeFromMail(page, { tells(OnDeleting.EnterCode(it)) }, { tells(OnDeleting.SendAgain) }, back)
            }
        }
    }
    when (page) {
        is AgainPage.SignIn -> if (isAtAddress) AddressSheet(page, { isAtAddress = false }, signsIn)
        // "Wrong address?" leads back to the ways, and the sheet opens only for who asks for it.
        is AgainPage.EmailCode -> SideEffect { isAtAddress = false }
    }
}

@Composable
private fun Says(vararg paragraphs: Int) = Card { Column(verticalArrangement = Arrangement.spacedBy(13.dp)) { for (one in paragraphs) Paragraph(say(one), tone = Tone.Ink) } }

@Composable
private fun Title(title: Words, below: Words?) = Box(Modifier.padding(start = 22.dp, end = 22.dp, top = 8.dp, bottom = 14.dp)) {
    Column {
        Box(Modifier.semantics(mergeDescendants = true) { heading() }) { Paragraph(title, Letters.Full) }
        if (below != null) Box(Modifier.padding(top = 4.dp)) { Paragraph(below) }
    }
}
