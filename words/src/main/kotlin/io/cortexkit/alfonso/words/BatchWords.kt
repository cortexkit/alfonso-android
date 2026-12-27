package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.join.LeftOut
import io.cortexkit.alfonso.bridge.join.OfferRow
import io.cortexkit.alfonso.bridge.join.OfferSheet
import io.cortexkit.alfonso.bridge.join.OfferState
import io.cortexkit.alfonso.bridge.join.OfferStep
import io.cortexkit.alfonso.bridge.join.WhyNotPaired

/** The words for the sheet on which a paired computer offers to pair the phone with others, too. */
object BatchWords {
    /** The title, and the words below it. */
    fun offer(offer: OfferSheet): Heading {
        val count = offer.computers.size.toLong()
        return when (val step = offer.step) {
            OfferStep.Asks -> Heading(count(R.plurals.batch_title, count), count(R.plurals.batch_from, count, offer.from.calledComputer()))
            OfferStep.Pairs -> Heading(count(R.plurals.batch_pairs, count), say(R.string.batch_keep_open))
            is OfferStep.Over ->
                if (count > 0 && step.paired >= count) Heading(count(R.plurals.batch_all, count), say(R.string.batch_all_text))
                else Heading(count(R.plurals.batch_some, count, number(step.paired)), null)
            OfferStep.Ended, OfferStep.NothingToPair -> Heading(say(R.string.batch_ended), null)
        }
    }

    /** The button that pairs with all that stand there. */
    fun yes(offer: OfferSheet): Sentence = count(R.plurals.batch_yes, offer.computers.size.toLong())

    /**
     * What the person has to read before everything else: each computer whose connection may have been intercepted, and each that was left out
     * because the account's list doesn't have its key.
     */
    fun warnings(offer: OfferSheet): List<Sentence> =
        offer.computers.filter { it.isIntercepted }.map { say(R.string.batch_intercepted, it.name.calledComputer()) } + offer.leftOut.map { leftOut(it, offer.from) }

    private val OfferRow.isIntercepted get() = (state as? OfferState.NotPaired)?.why == WhyNotPaired.Intercepted

    private fun leftOut(one: LeftOut, from: String): Sentence {
        val key = nameOf(one.fingerprint) ?: Filling.Plain("?")
        // The name is only what the other computer claims.
        return quoted(one.claimed)?.let { say(R.string.batch_left_out, from.calledComputer(), it, key) } ?: say(R.string.batch_left_out_unnamed, from.calledComputer(), key)
    }

    /** How far one of them is, in a word or two at the end of its row. Null when only [why] says it. */
    fun state(state: OfferState): Sentence? = when (state) {
        OfferState.Waiting -> say(R.string.batch_waiting)
        OfferState.Pairing -> say(R.string.batch_pairing)
        OfferState.Paired -> say(R.string.batch_paired)
        OfferState.NoAnswer -> say(R.string.batch_no_answer)
        is OfferState.NotPaired -> if (state.why == WhyNotPaired.PairedAlready) null else say(R.string.account_not_paired)
    }

    /** Below its name: why it wasn't paired, or that nobody knows. */
    fun why(row: OfferRow, from: String): Sentence? = when (val state = row.state) {
        OfferState.Waiting, OfferState.Pairing, OfferState.Paired -> null
        OfferState.NoAnswer -> say(R.string.batch_answer_missing, row.name.calledComputer())
        is OfferState.NotPaired -> when (state.why) {
            WhyNotPaired.Intercepted -> say(R.string.batch_mismatch)
            WhyNotPaired.NotAllowed -> say(R.string.batch_not_allowed, from.calledComputer(), row.name.calledComputer(), row.name.calledComputer())
            WhyNotPaired.PhonesNotAccepted -> say(R.string.confirm_no_phones, row.name.calledComputer())
            WhyNotPaired.NotReached -> say(R.string.batch_not_reached, from.calledComputer(), row.name.calledComputer())
            WhyNotPaired.RanOutOfTime -> say(R.string.batch_out_of_time, from.calledComputer(), row.name.calledComputer())
            WhyNotPaired.NotInAccount -> say(R.string.batch_not_in_account, row.name.calledComputer())
            WhyNotPaired.PairedAlready -> say(R.string.batch_already, row.name.calledComputer())
            WhyNotPaired.Failed -> say(R.string.confirm_failed, row.name.calledComputer())
        }
    }

    private fun String.calledComputer() = ComputerName(this, null).calledComputer()
}
