package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.deletion.For
import io.cortexkit.alfonso.bridge.deletion.Line
import io.cortexkit.alfonso.bridge.deletion.Page
import io.cortexkit.alfonso.bridge.deletion.Step
import io.cortexkit.alfonso.bridge.join.Trouble

/** The words for the computers of this phone and for its settings. What always stands on these pages is in `strings.xml` alone. */
object PhoneWords {
    /**
     * How a computer is, in the list of all of them: "Connected · 2 Fonsos". When it doesn't answer, that alone is long enough for a line, and
     * [below] has the rest.
     */
    fun computer(row: PairedRow, now: Long): Timed {
        val reach = HomeWords.reach(row.reach, row.name, now)
        return if (row.reach == Reach.Answering) Timed(reach.words.then(rest(row)), reach.changesAt) else reach
    }

    /** "5 Fonsos · Alerts off". Null when [computer] has said it already. */
    fun below(row: PairedRow): Sentence? = if (row.reach == Reach.Answering) null else rest(row)

    private fun rest(row: PairedRow): Sentence =
        HomeWords.fonsos(row.fonsos).then(if (row.alerts) null else say(R.string.computers_alerts_off))

    /**
     * "2 Fonsos: Moss and Tally".
     *
     * @param names of the Fonsos that this phone knows there. When it doesn't know all of them, or when they are many, only their number is said.
     */
    fun fonsos(row: PairedRow, names: List<String?>): Sentence {
        val count = HomeWords.fonsos(row.fonsos)
        val known = names.mapNotNull(::nameOf)
        if (known.size > MOST_NAMES || known.size.toLong() != row.fonsos) return count
        return listed(known)?.let { say(R.string.computer_which_fonsos, Filling.Words(count), it) } ?: count
    }

    /** "On studio", below the title of a page about something on this computer. */
    fun on(computer: ComputerName?): Sentence = say(R.string.approval_on, computer.calledComputer())

    /** The card with the command and the camera, for a computer that would trust this phone after another look at it. */
    fun confirm(computer: ComputerName?): Heading = Heading(say(R.string.proof_not_yet_title, computer.calledComputer()), JoinWords.confirmWith(computer))

    /** What it means when the bell isn't to say that this computer has stopped answering. */
    fun withoutAlerts(computer: ComputerName?): Sentence = say(R.string.computer_alerts_text, computer.calledComputer())

    /** "Alfonso 1.0 (12)" */
    fun version(version: String): Sentence? = nameOf(version)?.let { say(R.string.set_version, it) }

    // ---- Asking for the deletion of the account ----

    /** What the last step on the page came to, and what can be done. Null when there's nothing to say. */
    fun deleting(page: Page, now: Long, clock: Clock): Timed? {
        val line = page.line ?: return null
        val what = when (val step = page.step) {
            is Step.SignIn -> step.what
            is Step.Hold -> step.what
            is Step.Sending -> step.what
            is Step.Asked -> For.Apple
            Step.Overview, is Step.Unsure, Step.OnlyAdmin, Step.Finished -> For.Deletion
        }
        // Telling Apple is a second request, after the account has taken the first. The deletion is under way already, so a sentence with
        // "Nothing was deleted" would be wrong.
        if (what == For.Apple) return say(R.string.del_apple_failed).always()
        return when (line) {
            Line.OtherAccount -> say(R.string.del_other_account)
            is Line.AddressHasAccount -> JoinWords.trouble(Trouble.AddressHasAccount(line.ways))
            Line.TookTooLong -> say(R.string.del_too_long)
            Line.SignInAgain -> say(R.string.del_sign_in_again)
            Line.NotArrived -> say(R.string.del_unreachable)
            Line.CancelledMeanwhile -> say(R.string.del_cancelled_meanwhile)
            Line.NotAvailable -> say(R.string.del_not_now)
            is Line.TooManyRequests -> return clock.atOrOn(line.againAt, now).let { Timed(say(R.string.del_too_often, it.filling), it.changesAt) }
            is Line.NotNow -> say(R.string.del_wait)
            Line.AppTooOld -> say(R.string.app_too_old)
            Line.Refused -> say(R.string.del_refused)
        }.always()
    }

    private const val MOST_NAMES = 4
}
