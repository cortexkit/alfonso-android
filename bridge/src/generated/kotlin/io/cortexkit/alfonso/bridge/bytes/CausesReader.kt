// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.causes.Command as CommandOfCauses
import io.cortexkit.alfonso.bridge.causes.Leads as LeadsOfCauses
import io.cortexkit.alfonso.bridge.causes.Link as LinkOfCauses
import io.cortexkit.alfonso.bridge.causes.Piece as PieceOfCauses
import io.cortexkit.alfonso.bridge.causes.Quoted as QuotedOfCauses
import io.cortexkit.alfonso.bridge.causes.Sentence as SentenceOfCauses
import io.cortexkit.alfonso.bridge.causes.Trouble as TroubleOfCauses
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPart as FlatInApprovalwordsPart
import io.cortexkit.alfonso.bridge.flat.InCausesCommand as FlatInCausesCommand
import io.cortexkit.alfonso.bridge.flat.InCausesLeads as FlatInCausesLeads
import io.cortexkit.alfonso.bridge.flat.InCausesLeadsVariant as FlatInCausesLeadsVariant
import io.cortexkit.alfonso.bridge.flat.InCausesLink as FlatInCausesLink
import io.cortexkit.alfonso.bridge.flat.InCausesPiece as FlatInCausesPiece
import io.cortexkit.alfonso.bridge.flat.InCausesPieceVariant as FlatInCausesPieceVariant
import io.cortexkit.alfonso.bridge.flat.InCausesQuoted as FlatInCausesQuoted
import io.cortexkit.alfonso.bridge.flat.InCausesSentence as FlatInCausesSentence
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CausesReader(private val all: DownReader) {
    private val inCausesCommandTitle = FlatInCausesSentence()
    private val inCausesLinkTitle = FlatInCausesSentence()
    private val inCausesPieceApprovalPart = FlatInApprovalwordsPart()
    private val inCausesSentenceParts = FlatInCausesPiece()
    private val inCausesTroubleCommand = FlatInCausesCommand()
    private val inCausesTroubleDoubt = FlatInCausesSentence()
    private val inCausesTroubleHelp = FlatInCausesSentence()
    private val inCausesTroubleLink = FlatInCausesLink()
    private val inCausesTroubleQuotes = FlatInCausesQuoted()
    private val inCausesTroubleReason = FlatInCausesSentence()
    private val inCausesTroubleSays = FlatInCausesSentence()
    private val inCausesTroubleShortIt = FlatInCausesSentence()
    private val inCausesTroubleStep = FlatInCausesLeads()

    fun inCausesTrouble(from: FlatInCausesTrouble): TroubleOfCauses = TroubleOfCauses(
        says = inCausesSentence(from.says(inCausesTroubleSays)),
        short = from.shortIt(inCausesTroubleShortIt)?.let { inCausesSentence(it) },
        help = from.help(inCausesTroubleHelp)?.let { inCausesSentence(it) },
        doubt = from.doubt(inCausesTroubleDoubt)?.let { inCausesSentence(it) },
        reason = from.reason(inCausesTroubleReason)?.let { inCausesSentence(it) },
        command = from.command(inCausesTroubleCommand)?.let { inCausesCommand(it) },
        link = from.link(inCausesTroubleLink)?.let { inCausesLink(it) },
        quotes = list(from.quotesLength()) { inCausesQuoted(from.quotes(inCausesTroubleQuotes, it)) },
        step = from.step(inCausesTroubleStep)?.let { inCausesLeads(it) },
        canTryAgain = from.canTryAgain(),
        code = from.code(),
        details = from.details(),
        computer = from.computer(),
    )

    fun inCausesSentence(from: FlatInCausesSentence): SentenceOfCauses = SentenceOfCauses(
        parts = list(from.partsLength()) { inCausesPiece(from.parts(inCausesSentenceParts, it)) },
    )

    fun inCausesPiece(from: FlatInCausesPiece): PieceOfCauses = when (val variant = from.variant()) {
        FlatInCausesPieceVariant.Approval -> PieceOfCauses.Approval(
            part = all.approvalwords.inApprovalwordsPart(from.part(inCausesPieceApprovalPart)),
        )
        FlatInCausesPieceVariant.Duration -> PieceOfCauses.Duration(millis = from.millis())
        FlatInCausesPieceVariant.Size -> PieceOfCauses.Size(bytes = from.bytes())
        FlatInCausesPieceVariant.Money -> PieceOfCauses.Money(nanos = from.nanos(), currency = from.currency())
        else -> throw BadBytes("PieceOfCauses $variant")
    }

    fun inCausesCommand(from: FlatInCausesCommand): CommandOfCauses = CommandOfCauses(
        title = inCausesSentence(from.title(inCausesCommandTitle)),
        text = from.text(),
    )

    fun inCausesLink(from: FlatInCausesLink): LinkOfCauses = LinkOfCauses(
        title = inCausesSentence(from.title(inCausesLinkTitle)),
        address = from.address(),
    )

    fun inCausesQuoted(from: FlatInCausesQuoted): QuotedOfCauses = QuotedOfCauses(
        text = from.text(),
        from = from.from(),
    )

    fun inCausesLeads(from: FlatInCausesLeads): LeadsOfCauses = when (val variant = from.variant()) {
        FlatInCausesLeadsVariant.SignIns -> LeadsOfCauses.SignIns(provider = from.provider())
        FlatInCausesLeadsVariant.UnlockVault -> LeadsOfCauses.UnlockVault
        FlatInCausesLeadsVariant.Permissions -> LeadsOfCauses.Permissions
        FlatInCausesLeadsVariant.Automations -> LeadsOfCauses.Automations
        FlatInCausesLeadsVariant.Provider -> LeadsOfCauses.Provider(company = from.company(), page = from.page())
        FlatInCausesLeadsVariant.InstallProgram -> LeadsOfCauses.InstallProgram(program = from.program())
        FlatInCausesLeadsVariant.ChooseModel -> LeadsOfCauses.ChooseModel(fonso = from.fonso())
        else -> throw BadBytes("LeadsOfCauses $variant")
    }
}
