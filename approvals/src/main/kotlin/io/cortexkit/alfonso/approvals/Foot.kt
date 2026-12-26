package io.cortexkit.alfonso.approvals

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.approval.AtVault
import io.cortexkit.alfonso.bridge.approval.Ending
import io.cortexkit.alfonso.bridge.approval.FieldState
import io.cortexkit.alfonso.bridge.approval.Kind
import io.cortexkit.alfonso.bridge.approval.Line
import io.cortexkit.alfonso.bridge.approval.NoYes
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approval.Offer
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.Settled
import io.cortexkit.alfonso.bridge.approval.State
import io.cortexkit.alfonso.bridge.approval.TextIs
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.packagesOf
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Ages
import io.cortexkit.alfonso.words.ApprovalWords
import io.cortexkit.alfonso.words.Heading
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SettingsWords
import io.cortexkit.alfonso.words.SignedWords

/**
 * Everything at the foot of an approval: the answers, or how it stands once one was given.
 *
 * **What was pressed stays where it was.** The buttons stand on the lower edge, so whatever comes above them, such as what has just happened, moves
 * none of them. After a yes they go away, because nobody may press it twice, and a no beside an answer that is on its way would be a lie.
 *
 * @param wasSeen everything that a yes allows was on the screen, down to its end. The foot stands before the end of a long page, so without this
 *   somebody could allow a command of which they have seen the beginning. A no never waits.
 * @param goesOn scrolls one screen further.
 * @param opensRows shows everything that a yes with this option allows, before it can be given.
 */
@Immutable
internal class Foot(
    private val page: Page, private val means: Means, private val taps: Taps, private val goes: (ToApproval) -> Unit, private val wasSeen: Boolean, private val goesOn: () -> Unit,
    private val opensRows: (String) -> Unit, private val answers: (String) -> Unit,
) {
    /** While a newer card is on its way the page stands as it was, and the core does nothing with what is pressed. */
    private val isOpen = page.state is State.Open || page.state == State.GivesWay
    private val offers = if (isOpen) page.options else emptyList()

    /** What reaches much further than what was asked for stands apart, in the page. */
    private val yeses = offers.filter { it.allows && !it.isDangerous }
    val dangerous = offers.filter { it.isDangerous }
    val noes = offers.filter { !it.allows && !it.isDangerous }
    private val heading = ApprovalWords.state(page)
    private val waits = page.text?.takeIf { isOpen && offers.any { one -> one.allows } }?.`is`
    private val signed = page.signed?.takeIf { isOpen }

    val hasFoot = page.line != null || heading != null || yeses.isNotEmpty() || page.onlyDecline != null || signed?.let { it.yes != null || it.noYes != null } == true || waits != null

    @Composable
    fun Answers() {
        val line = page.line?.takeUnless { it == Line.NotSent && page.what?.field?.cleared == true }
            ?.let { ApprovalWords.line(it, page) }?.takeIf { it != heading?.title }
        if (line != null) News { Noted(Sign.Warning, say(line), Tone.Amber) }
        if (heading != null) return Stands(heading)
        page.onlyDecline?.takeUnless { page.saysNothing }?.let { why -> Because(say(ApprovalWords.onlyDecline(why, page.who))) }
        when (waits) {
            TextIs.Opening -> return MainButton(say(R.string.text_opening), {}, Press.UnderWay, ButtonLook.Quiet)
            // Without the text there's only the no. The page says why, where the text would stand.
            TextIs.Failed, TextIs.NotOnThisPhone -> return
            is TextIs.Here -> if (!waits.wasRead) return GoesOn()
            null -> Unit
        }
        // What they allow stands further down on the page. When there are too many rows for the page, the button opens a sheet with them, and the
        // yes on that sheet waits until its last row was seen. So only options whose rows stand on this page wait here.
        val (unread, others) = yeses.partition { !wasSeen || it.waitsForTheEnd && it.signs?.rows?.onASheet == false }
        val signsLater = !wasSeen && signed?.yes != null
        if (unread.isNotEmpty() || signsLater) {
            Noted(Sign.Down, say(R.string.ticks_to_the_end), Tone.Soft)
            GoesOn()
        }
        others.forEachIndexed { at, one -> key(one.id) { Yes(one, isFirst = at == 0 && unread.isEmpty()) } }
        if (signed != null && !signsLater) Signs(signed)
    }

    /** Never out of sight, whatever the size of the letters. */
    @Composable
    fun Noes() {
        for (one in noes) key(one.id) {
            MainButton(noOf(one), { taps.option(one.id) }, look = if (one.isArmed) ButtonLook.Armed else ButtonLook.Plain, below = belowOf(one))
        }
    }

    /** In the place of the yes, and another button: a finger that went down on it can't be lifted on the yes. */
    @Composable
    private fun GoesOn() = key("goes on") { MainButton(say(R.string.text_scroll), goesOn, look = ButtonLook.Quiet) }

    @Composable
    private fun Yes(one: Offer, isFirst: Boolean) {
        val press = press(one)
        val look = when {
            one.isArmed -> ButtonLook.Armed
            isFirst && press is Press.Not && press.isSaidElsewhere -> ButtonLook.Quiet
            isFirst -> ButtonLook.Dark
            else -> ButtonLook.Plain
        }
        MainButton(
            titleOf(one), { if (one.opensRows) opensRows(one.id) else answers(one.id) }, press, look,
            if (one.needsCheck) Sign.Finger else null, below = belowOf(one),
        )
        if ((one.pale as? Pale.NotHere)?.why == NotHere.NoScreenLock) SetsUpLock()
    }

    /** The yes itself, on the sheet with everything that it allows. */
    @Composable
    fun YesOnSheet(one: Offer) = key(one.id) {
        MainButton(titleOf(one), { answers(one.id) }, if (one.isReady) Press.Yes else press(one), if (one.isArmed) ButtonLook.Armed else ButtonLook.Dark, if (one.needsCheck) Sign.Finger else null, below = listOfNotNull(hintOf(one), ApprovalWords.thenATap(one)?.let { say(it) }))
    }

    /** One that stands apart. The first press only arms it, and then its words say what the next one does. */
    @Composable
    fun Dangerous(one: Offer) = key(one.id) {
        Column {
            MainButton(
                titleOf(one), { if (one.opensRows) opensRows(one.id) else answers(one.id) }, press(one), if (one.isArmed) ButtonLook.Armed else if (one.allows) ButtonLook.DangerPlain else ButtonLook.Plain,
                if (one.needsCheck) Sign.Finger else null, below = listOfNotNull(one.detail?.text?.let(::own)) + allowedBy(one),
            )
            // Below the button and not on it: so nothing moves under a finger that is about to press again.
            hintOf(one)?.let { News { Box(Modifier.padding(horizontal = 24.dp).padding(bottom = 10.dp)) { Paragraph(it, Letters.Second, if (one.isArmed) Tone.Amber else Tone.Soft) } } }
        }
    }

    private val Offer.opensRows get() = signs?.rows?.let { it.onASheet && !it.wasRead } == true

    @Composable
    private fun titleOf(one: Offer): Words {
        if (ApprovalWords.isRunOnce(page, one)) return say(R.string.escape_run_once)
        val lasting = one.signs?.choice ?: return own(one.label.text)
        val clock = clock()
        return timed { ApprovalWords.forGood(lasting, it, clock) } ?: say(R.string.choice_always)
    }

    @Composable
    private fun belowOf(one: Offer) = listOfNotNull(one.detail?.text?.let(::own)) + allowedBy(one) + listOfNotNull(hintOf(one), ApprovalWords.thenATap(one)?.let { say(it) })

    /** The sentences are made of the bytes that this press signs, and the computers stand there with their names, all of them. */
    @Composable
    private fun allowedBy(one: Offer): List<Words> {
        val lasting = one.signs?.choice ?: return emptyList()
        return lasting.lines.flatMap { line -> listOf(own(line.text)) + line.leavesOut.map(::own) } + packagesOf(lasting) +
            listOfNotNull(SignedWords.replaces(lasting.permission)?.let { say(it) }, ApprovalWords.computers(lasting, areAll = true)?.let { say(it) })
    }

    @Composable
    private fun hintOf(one: Offer) = ApprovalWords.hint(one)?.let { say(it) }

    @Composable
    private fun noOf(one: Offer): Words {
        if (one.label.text.isNotBlank()) return own(one.label.text)
        val changes = (page.signed?.facts as? Facts.Settings)?.settings?.changes?.size?.toLong() ?: 0
        return say(if (page.what?.kind == Kind.Settings && changes > 0) SettingsWords.undo(changes) else ApprovalWords.no())
    }

    /** Why an option can't be pressed. The core says that it can't, and each reason has its place on the page. */
    @Composable
    private fun press(one: Offer): Press {
        val pale = one.pale
        val missing = page.sections.firstOrNull { !it.fits }?.let(ApprovalWords::missing)
        val ticks = page.ticksAllow?.let(ApprovalWords::ticks)
        val unread = page.text?.let(ApprovalWords::text)
        return when {
            one.isReady || page.state == State.GivesWay || !one.allows -> Press.Yes
            pale is Pale.NotReadYet || (pale as? Pale.NotHere)?.why == NotHere.Preparing -> Press.Unsure(say(ApprovalWords.pale(pale, page)))
            pale != null -> Press.Not(say(ApprovalWords.pale(pale, page)))
            missing != null -> Press.Not(say(missing))
            ticks != null -> if (page.ticksAllow == TicksAllow.Reading) Press.Unsure(say(ticks)) else Press.Not(say(ticks))
            unread != null -> Press.Not(say(unread))
            // It opens the sheet with everything that it allows, and the yes stands there.
            one.opensRows -> Press.Yes
            page.what?.field?.state == FieldState.Empty -> Press.Not(say(R.string.approval_type_first), isSaidElsewhere = true)
            page.what?.field?.state == FieldState.TooLong -> Press.Not(say(R.string.approval_field_too_long), isSaidElsewhere = true)
            else -> Press.UnderWay
        }
    }

    @Composable
    private fun Signs(signed: io.cortexkit.alfonso.bridge.approval.Signed) {
        val yes = signed.yes
        val noYes = signed.noYes
        if (yes != null) key("yes ${yes.choice.id}") {
            MainButton(say(SignedWords.yes(yes, signed, means)), taps::allow, look = if (yes.isArmed) ButtonLook.Armed else ButtonLook.Dark, sign = Sign.Finger)
        } else if (noYes != null) {
            val isWorking = noYes == NoYes.NotReadYet || (noYes as? NoYes.NotHere)?.why == NotHere.Preparing
            if (noYes == NoYes.OnlyNo && signed.onlyNo.isNotEmpty()) signed.onlyNo.map(SignedWords::onlyNo).distinct().forEach { Because(say(it)) }
            else Because(say(SignedWords.noYes(noYes, signed, page.computer)), isWorking)
            when (val why = (noYes as? NoYes.NotHere)?.why) {
                NotHere.NoScreenLock -> SetsUpLock()
                // The sentence above speaks of the command below it.
                is NotHere.VaultWantsAWord -> {
                    val command = "ck callosum vault-hold clear ${why.phone}"
                    Card { CodeBox(command, say(R.string.copy), isWhole = true) { goes(ToApproval.Copy(command)) } }
                }
                else -> Unit
            }
        }
    }

    @Composable
    private fun SetsUpLock() = MainButton(say(R.string.open_settings), { goes(ToApproval.LockSettings) }, look = ButtonLook.Plain)

    /** How it stands once there's nothing to answer any more, or not at the moment. */
    @Composable
    private fun Stands(heading: Heading) {
        val state = page.state
        val settled = (state as? State.Settled)?.settled
        News {
            RowsCard {
                Row(
                    say(heading.title), heading.text?.let { say(it) }, start = startOf(state),
                    note = settled?.at?.let { at -> timed { Ages.spelled(at, it) } }, noteTone = Tone.Faint,
                )
                // What it allows from now on, and nothing about where: only the page of the permissions knows that.
                if (settled != null && settled.lasting.isNotEmpty()) Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
                    Paragraph(say(R.string.approval_always_allowed), Letters.Title)
                    for (line in settled.lasting) for (one in listOf(line.text) + line.leavesOut) Paragraph(own(one))
                }
            }
        }
        if (settled != null) Newer(settled)
        if (state == State.Away || state == State.NotKnown) MainButton(say(R.string.try_again), taps::lookAgain, look = ButtonLook.Plain)
        val hasPermissions = rememberOffers().has(AppPart.Permissions)
        val isAllowedSomehow = state == State.AtTheVault(AtVault.NotHeard) || state == State.AtTheVault(AtVault.MayBeAllowed)
        if (hasPermissions && (isAllowedSomehow || settled?.lasting?.isNotEmpty() == true)) MainButton(say(R.string.approval_open_permissions), { goes(ToApproval.Permissions) }, look = ButtonLook.Plain)
    }

    @Composable
    private fun Newer(settled: Settled) {
        val newer = settled.replacedBy ?: return
        ApprovalWords.replaced(settled)?.let { Because(say(it)) }
        MainButton(say(R.string.approval_open_newer), { goes(ToApproval.Newer(newer)) })
    }

    private fun startOf(state: State): Start = when (state) {
        State.Looking, is State.Checking, is State.Sending, is State.Signing, State.Unsure, State.Over, State.GivesWay -> Start.AWheel
        is State.AtTheVault -> when (state.step) {
            AtVault.Asking, AtVault.Unsure, AtVault.Telling -> Start.AWheel
            AtVault.NotHeard -> Start.ASign(Sign.Good, Tone.Moss)
            AtVault.MayBeAllowed -> Start.ASign(Sign.Warning, Tone.Amber)
        }
        State.Away -> Start.ASign(Sign.Away, Tone.Soft)
        State.NotKnown -> Start.ASign(Sign.Warning, Tone.Amber)
        is State.Settled -> when (state.settled.how) {
            is Ending.Allowed, Ending.AccessAdded -> Start.ASign(Sign.Good, Tone.Moss)
            is Ending.Declined -> Start.ASign(Sign.Bad, Tone.Soft)
            is Ending.Unclear, Ending.Expired, Ending.Withdrawn -> Start.ASign(Sign.Clock, Tone.Soft)
        }
        is State.Open -> Start.ASign(Sign.Devices, Tone.Soft)
        is State.Gone, State.HasItsOwnPage, State.Unreadable -> Start.ASign(Sign.Devices, Tone.Soft)
    }
}

@Composable
internal fun SealedNotSent() = Box(Modifier.padding(horizontal = 22.dp)) {
    Paragraph(say(R.string.approval_sealed_not_sent), Letters.Second, Tone.Brick)
}

/** TalkBack says it by itself when it comes or changes. */
@Composable
internal fun News(content: @Composable () -> Unit) = Box(Modifier.semantics { liveRegion = LiveRegionMode.Polite }) { content() }

/** Why there's no yes, in the place where it would stand. */
@Composable
internal fun Because(why: Words, isWorking: Boolean = false) {
    if (isWorking) return News { RowsCard { Row(why, start = Start.AWheel) } }
    Card { Fact(Sign.Warning, why, Tone.Ink) }
}


/** What has just happened, above the buttons: there it's seen however far the page is scrolled, and nothing in the page moves for it. */
@Composable
internal fun Noted(sign: Sign, words: Words, tone: Tone) = Box(Modifier.padding(horizontal = 24.dp).padding(bottom = 8.dp)) { Fact(sign, words, tone) }
