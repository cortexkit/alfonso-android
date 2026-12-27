// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.causes.Command as CommandOfCauses
import io.cortexkit.alfonso.bridge.causes.Leads as LeadsOfCauses
import io.cortexkit.alfonso.bridge.causes.Quoted as QuotedOfCauses
import io.cortexkit.alfonso.bridge.causes.Trouble as TroubleOfCauses
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSentence as FlatInApprovalwordsSentence
import io.cortexkit.alfonso.bridge.flat.InCausesCommand as FlatInCausesCommand
import io.cortexkit.alfonso.bridge.flat.InCausesLeads as FlatInCausesLeads
import io.cortexkit.alfonso.bridge.flat.InCausesLeadsVariant as FlatInCausesLeadsVariant
import io.cortexkit.alfonso.bridge.flat.InCausesQuoted as FlatInCausesQuoted
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CausesReader(private val all: DownReader) {
    private val inCausesCommandTitle = FlatInApprovalwordsSentence()
    private val inCausesTroubleCommand = FlatInCausesCommand()
    private val inCausesTroubleDoubt = FlatInApprovalwordsSentence()
    private val inCausesTroubleHelp = FlatInApprovalwordsSentence()
    private val inCausesTroubleQuotes = FlatInCausesQuoted()
    private val inCausesTroubleReason = FlatInApprovalwordsSentence()
    private val inCausesTroubleSays = FlatInApprovalwordsSentence()
    private val inCausesTroubleShortIt = FlatInApprovalwordsSentence()
    private val inCausesTroubleStep = FlatInCausesLeads()

    fun inCausesTrouble(from: FlatInCausesTrouble): TroubleOfCauses = TroubleOfCauses(
        says = all.approvalwords.inApprovalwordsSentence(from.says(inCausesTroubleSays)),
        short = from.shortIt(inCausesTroubleShortIt)?.let { all.approvalwords.inApprovalwordsSentence(it) },
        help = from.help(inCausesTroubleHelp)?.let { all.approvalwords.inApprovalwordsSentence(it) },
        doubt = from.doubt(inCausesTroubleDoubt)?.let { all.approvalwords.inApprovalwordsSentence(it) },
        reason = from.reason(inCausesTroubleReason)?.let { all.approvalwords.inApprovalwordsSentence(it) },
        command = from.command(inCausesTroubleCommand)?.let { inCausesCommand(it) },
        link = from.link(),
        quotes = list(from.quotesLength()) { inCausesQuoted(from.quotes(inCausesTroubleQuotes, it)) },
        step = from.step(inCausesTroubleStep)?.let { inCausesLeads(it) },
        canTryAgain = from.canTryAgain(),
        code = from.code(),
        details = from.details(),
    )

    fun inCausesCommand(from: FlatInCausesCommand): CommandOfCauses = CommandOfCauses(
        title = all.approvalwords.inApprovalwordsSentence(from.title(inCausesCommandTitle)),
        text = from.text(),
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
        FlatInCausesLeadsVariant.Provider -> LeadsOfCauses.Provider(page = from.page())
        FlatInCausesLeadsVariant.InstallProgram -> LeadsOfCauses.InstallProgram(program = from.program())
        FlatInCausesLeadsVariant.ChooseModel -> LeadsOfCauses.ChooseModel(fonso = from.fonso())
        else -> throw BadBytes("LeadsOfCauses $variant")
    }
}
