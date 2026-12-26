package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.BellFacts
import io.cortexkit.alfonso.bridge.BellOrder
import io.cortexkit.alfonso.bridge.BellPart
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.SilentComputer
import io.cortexkit.alfonso.bridge.UnreadableComputer
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.approval.GlanceAsker
import io.cortexkit.alfonso.bridge.approval.GlanceLine
import io.cortexkit.alfonso.bridge.approval.SecretGlance
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.bridge.signed.Decision
import io.cortexkit.alfonso.bridge.signed.Who as VaultWho
import java.math.BigDecimal

/** The words for the bell, and for the cards of what waits on the page of a Fonso. */
object BellWords {
    /** What a row is about, in large letters. The words of a question are the Fonso's own. */
    fun question(row: NeedsRow): Line = when (val words = row.words) {
        is Words.Text -> Line.Own(words.text)
        is Words.Approval -> when (val line = words.line) {
            is GlanceLine.Question -> Line.Own(line.question.text)
            else -> Line.Ours(approval(line, row))
        }
        Words.Missing -> Line.Ours(
            when (val key = row.key) {
                is NeedsKey.Question -> say(R.string.bell_unreadable_ask)
                is NeedsKey.Approval -> say(R.string.bell_unreadable_approval)
                is NeedsKey.Feature -> waits(key.waits)
            },
        )
    }

    private fun approval(line: GlanceLine, row: NeedsRow): Sentence = when (line) {
        is GlanceLine.Question, GlanceLine.Unreadable -> say(R.string.bell_request_unreadable)
        GlanceLine.Sandbox -> say(R.string.escape_title)
        GlanceLine.Spending -> say(R.string.voice_spending_limit)
        GlanceLine.RecoveryFile -> say(R.string.recovery_title)
        GlanceLine.Settings -> say(R.string.bell_settings_changed)
        is GlanceLine.Install -> quoted(line.flow)?.let { say(R.string.install_title, it) } ?: say(R.string.permission_install)
        is GlanceLine.VaultAccess -> access(line)
        is GlanceLine.Permission -> permission(line)
        is GlanceLine.Secret -> secret(line.secret, row)
        is GlanceLine.Media -> media(line, row)
    }

    private fun access(line: GlanceLine.VaultAccess): Sentence {
        val who = line.who
        return if (line.newPlugin && who is VaultWho.Plugin) {
            say(R.string.access_add, quoted(who.name) ?: Filling.Quoted("…"))
        } else SignedWords.moreAccess(who)
    }

    private fun permission(line: GlanceLine.Permission): Sentence {
        if (line.count <= 1) return SignedWords.decision(line.decision)
        val title = when (line.decision) {
            Decision.Use -> R.string.bell_permissions_allow
            Decision.KeepExisting -> R.string.bell_permissions_keep
            Decision.Install, Decision.InstallAndUse -> R.string.bell_permissions_install
        }
        return say(title, number(line.count))
    }

    private fun media(line: GlanceLine.Media, row: NeedsRow): Sentence {
        val cost = money(line.estimateNanos)
        val reserved = line.reservationNanos?.takeIf { it.toULong() > line.estimateNanos.toULong() }?.let(::money)
        val output = quoted(line.output.text) ?: return say(R.string.bell_request_unreadable)
        val name = nameOf(row.fonso?.name) ?: words(R.string.a_fonso_first)
        return if (reserved == null) say(R.string.bell_media_cost, cost, name, output)
        else say(R.string.bell_media_estimate, cost, reserved, name, output)
    }

    private fun money(nanos: Long): Filling {
        val amount = BigDecimal(nanos.toULong().toString()).movePointLeft(9).stripTrailingZeros()
        return words(R.string.money_dollars, Filling.Amount(amount.setScale(maxOf(2, amount.scale()))))
    }

    private fun secret(line: SecretGlance, row: NeedsRow): Sentence {
        val who = nameOf(row.fonso?.name) ?: words(R.string.a_fonso_first)
        return when (line) {
            is SecretGlance.Use -> if (line.count == 1L) say(R.string.wants_secret, who)
                else say(R.string.wants_secrets, who, number(line.count))
            is SecretGlance.Login -> SignedWords.login(line.name, line.origins) ?: say(R.string.wants_secret, who)
            is SecretGlance.Sudo -> if (line.user == "root") say(R.string.wants_sudo, who)
                else quoted(line.user)?.let { say(R.string.wants_sudo_as, who, it) } ?: say(R.string.wants_sudo, who)
            is SecretGlance.Ssh -> say(R.string.wants_ssh, who, quoted(line.host) ?: Filling.Quoted("…"))
        }
    }

    /** What waits at another page of the app, by its code. A code that this version doesn't know can only come from a newer core. */
    private fun waits(key: WaitsKey): Sentence = when (key.code) {
        "file-unsaved" -> say(R.string.bell_recovery_unsaved)
        "file-unfinished" -> say(R.string.bell_recovery_unfinished)
        else -> say(R.string.bell_unreadable_ask)
    }

    /** Why a row can't be opened. Null when it can. */
    fun cantOpen(row: NeedsRow): Sentence? = if (row.readable) null else say(R.string.bell_unreadable_do)

    /** The line above an approval: who asks, and on which computer. */
    fun byline(row: NeedsRow): Sentence {
        val name = nameOf(row.fonso?.name)
        val asker = (row.words as? Words.Approval)?.asker
        if (asker == GlanceAsker.Computer) return say(R.string.bell_approval_from, row.computerName.inside())
        val cardWho = if (asker is GlanceAsker.Person) asker.person else null
        val who = when {
            asker is GlanceAsker.Issuer -> say(R.string.bell_approval_issuer, partFirst(asker.module))
            cardWho is Who.QuickSession -> say(R.string.bell_quick_session)
            cardWho is Who.Program -> quoted(cardWho.text.text)?.let { say(R.string.quoted, it) } ?: say(R.string.approval_needed)
            row.fonso == null -> say(R.string.approval_needed)
            row.byWorker -> say(R.string.bell_worker, name ?: words(R.string.a_fonso))
            else -> fonsoName(row.fonso?.name)
        }
        return if (row.computerName == null) who else who.then(computerName(row.computerName))
    }

    /** The heading above the questions of one Fonso, or above those that belong to no Fonso that the computers list. */
    fun group(row: NeedsRow): Sentence = row.fonso?.let { fonsoName(it.name) } ?: say(R.string.bell_heading_others)

    /** "One of Juniper's workers", for a question. Null when the Fonso asks itself. */
    fun worker(row: NeedsRow): Sentence? =
        if (row.byWorker) say(R.string.bell_worker, aFonso(row.fonso?.name)) else null

    /** The small marks at the foot of a card. The name of a draft is the last one, and it's somebody's own word. */
    fun marks(row: NeedsRow): List<Line> = buildList {
        if (row.kept) add(Line.Ours(say(R.string.item_parked)))
        if (row.stops) add(Line.Ours(say(R.string.bell_blocking)))
        if (row.hardToUndo) add(Line.Ours(say(R.string.bell_hard_to_undo)))
        if (row.moving) add(Line.Ours(say(R.string.bell_moving)))
        row.draft?.let { add(Line.Own(it)) }
    }

    /** How long it has waited. */
    fun age(row: NeedsRow, now: Long): Timed? = row.askedAt?.let { Ages.short(it, now) }

    /** What time does to it: when it ends, or when the Fonso goes on by itself. Null when it simply waits. */
    fun end(row: NeedsRow, now: Long): Timed? {
        // The core has said that it's over, or the clock says so a moment earlier.
        if (row.ended) return say(R.string.approval_expired).always()
        row.endsAt?.let { end ->
            return Spans.countdown(end, now, seconds = false)?.inside { say(R.string.approval_expires_in, it) }
                ?: say(R.string.approval_expired).always()
        }
        return row.decidesAt?.let { at ->
            Spans.until(at, now)?.inside { say(R.string.bell_goes_ahead, it) } ?: say(R.string.ask_ahead_any_time).always()
        }
    }

    /** "Asks from studio can't be read". Something may wait in a list that can't be read as a whole. */
    fun unreadable(computer: UnreadableComputer): Sentence = say(
        when {
            BellPart.Questions !in computer.parts -> R.string.bell_unread_approvals
            BellPart.Approvals !in computer.parts -> R.string.bell_unread_asks
            else -> R.string.bell_unread_both
        },
        computer.name.inside(),
    )

    /** Below it: that nothing of it stands in the bell. */
    fun unreadableText(computer: UnreadableComputer): Sentence = say(
        when {
            BellPart.Questions !in computer.parts -> R.string.bell_none_of_approvals
            BellPart.Approvals !in computer.parts -> R.string.bell_none_of_asks
            else -> R.string.bell_none_of_both
        },
    )

    /** The card of a computer that doesn't answer or doesn't accept this phone any more. */
    fun silent(computer: SilentComputer, now: Long): Heading {
        if (computer.refused) return Heading(say(R.string.standing_refused, computer.name.first()), say(R.string.bell_computer_shows_last))
        computer.tooOld?.let { return Heading(HomeWords.tooOld(it, computer.name), say(R.string.bell_computer_shows_last)) }
        val title = say(R.string.bell_computer_silent, computer.name.first())
        val age = computer.lastAnswer?.let { Ages.ago(it, now) }
        val text = if (age == null || age.words == say(R.string.age_now)) say(R.string.bell_computer_shows_last)
        else say(R.string.bell_computer_last_seen, Filling.Words(age.words))
        return Heading(title, text, age?.changesAt)
    }

    /** "Approvals 2". All together are as many as the badge says: a computer that doesn't answer is nothing that waits for the person. */
    fun tab(tab: BellTab, facts: BellFacts): Sentence = when (tab) {
        BellTab.All -> say(R.string.bell_tab_all, number(facts.account + facts.approvals + facts.questions + facts.features + facts.notices))
        BellTab.Approvals -> say(R.string.bell_tab_approvals, number(facts.account + facts.approvals))
        BellTab.Asks -> say(R.string.bell_tab_asks, number(facts.questions))
        BellTab.Notices -> say(R.string.bell_tab_notices, number(facts.notices))
    }

    /**
     * What stands on a part of the bell that has no row. It says that nothing waits only when the core is sure of it. The core knows
     * that for all parts together, so an empty part beside a full one is only said to be empty as far as the phone knows.
     */
    fun empty(tab: BellTab, facts: BellFacts): Sentence = when {
        facts.nothingWaits -> when (tab) {
            BellTab.All -> say(R.string.bell_nothing)
            BellTab.Approvals -> say(R.string.bell_no_approvals)
            BellTab.Asks -> say(R.string.bell_no_asks)
            BellTab.Notices -> say(R.string.notices_none)
        }
        facts.offline -> say(R.string.home_offline)
        else -> when (tab) {
            // Nobody is asking a computer that doesn't answer, so "Checking" would stand there for ever.
            BellTab.All -> say(if (facts.silent.isEmpty() && facts.unreadable.isEmpty()) R.string.bell_reading else R.string.bell_none_known)
            BellTab.Approvals, BellTab.Asks, BellTab.Notices -> say(R.string.bell_none_known)
        }
    }

    fun order(order: BellOrder): Sentence = when (order) {
        BellOrder.OldestFirst -> say(R.string.bell_oldest_first)
        BellOrder.NewestFirst -> say(R.string.bell_newest_first)
    }
}

/** The parts of the bell. */
enum class BellTab { All, Approvals, Asks, Notices }
