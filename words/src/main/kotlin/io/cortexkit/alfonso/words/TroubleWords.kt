package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.approvalwords.Moment
import io.cortexkit.alfonso.bridge.approvalwords.Part
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Piece
import io.cortexkit.alfonso.bridge.causes.Quoted
import io.cortexkit.alfonso.bridge.causes.Sentence as CauseSentence

object TroubleWords {
    fun sentence(cause: CauseSentence, moment: (Moment) -> Sentence?): Sentence =
        say(R.string.name_alone, Filling.Pieces(cause.parts.mapNotNull { piece ->
            when (piece) {
                is Piece.Approval -> piece.part.filling(moment)
                is Piece.Duration -> Filling.Words(Spans.length(piece.millis))
                is Piece.Size -> sized(piece.bytes.coerceAtLeast(0))
                is Piece.Money -> amount(piece.nanos, 9L, piece.currency)?.let(Filling::Words)
            }
        }))

    fun moments(cause: CauseSentence): List<Moment> = cause.parts.mapNotNull { ((it as? Piece.Approval)?.part as? Part.Moment)?.moment }

    fun quote(quote: Quoted): Sentence = say(R.string.quoted, Filling.Quoted(quote.text))

    fun step(step: Leads): Sentence? = when (step) {
        is Leads.SignIns -> say(R.string.trouble_open_sign_ins)
        Leads.Permissions -> say(R.string.approval_open_permissions)
        Leads.Automations -> say(R.string.trouble_open_automations)
        is Leads.InstallProgram -> say(R.string.programs_install)
        is Leads.ChooseModel -> say(R.string.trouble_choose_model)
        is Leads.Provider -> say(R.string.trouble_open_provider, Filling.Name(step.company))
        Leads.UnlockVault -> null
    }
}
