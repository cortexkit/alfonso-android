// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.causes.Command as CommandOfCauses
import io.cortexkit.alfonso.bridge.causes.Leads as LeadsOfCauses
import io.cortexkit.alfonso.bridge.causes.Quoted as QuotedOfCauses
import io.cortexkit.alfonso.bridge.causes.Trouble as TroubleOfCauses
import io.cortexkit.alfonso.bridge.flat.InCausesCommand as FlatInCausesCommand
import io.cortexkit.alfonso.bridge.flat.InCausesLeads as FlatInCausesLeads
import io.cortexkit.alfonso.bridge.flat.InCausesLeadsVariant as FlatInCausesLeadsVariant
import io.cortexkit.alfonso.bridge.flat.InCausesQuoted as FlatInCausesQuoted
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble

/** Each function puts one value into the buffer and returns its place there. */
internal class CausesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inCausesTrouble(from: TroubleOfCauses): Int {
        val says = all.approvalwords.inApprovalwordsSentence(from.says)
        val shortIt = from.short?.let { all.approvalwords.inApprovalwordsSentence(it) } ?: 0
        val help = from.help?.let { all.approvalwords.inApprovalwordsSentence(it) } ?: 0
        val doubt = from.doubt?.let { all.approvalwords.inApprovalwordsSentence(it) } ?: 0
        val reason = from.reason?.let { all.approvalwords.inApprovalwordsSentence(it) } ?: 0
        val command = from.command?.let { inCausesCommand(it) } ?: 0
        val link = from.link?.let { text(it) } ?: 0
        val quotes = places(from.quotes) { inCausesQuoted(it) }
        val step = from.step?.let { inCausesLeads(it) } ?: 0
        val code = from.code?.let { text(it) } ?: 0
        val details = from.details?.let { text(it) } ?: 0
        FlatInCausesTrouble.startInCausesTrouble(to)
        FlatInCausesTrouble.addSays(to, says)
        FlatInCausesTrouble.addShortIt(to, shortIt)
        FlatInCausesTrouble.addHelp(to, help)
        FlatInCausesTrouble.addDoubt(to, doubt)
        FlatInCausesTrouble.addReason(to, reason)
        FlatInCausesTrouble.addCommand(to, command)
        FlatInCausesTrouble.addLink(to, link)
        FlatInCausesTrouble.addQuotes(to, quotes)
        FlatInCausesTrouble.addStep(to, step)
        FlatInCausesTrouble.addCanTryAgain(to, from.canTryAgain)
        FlatInCausesTrouble.addCode(to, code)
        FlatInCausesTrouble.addDetails(to, details)
        return FlatInCausesTrouble.endInCausesTrouble(to)
    }

    fun inCausesCommand(from: CommandOfCauses): Int {
        val title = all.approvalwords.inApprovalwordsSentence(from.title)
        val text = text(from.text)
        FlatInCausesCommand.startInCausesCommand(to)
        FlatInCausesCommand.addTitle(to, title)
        FlatInCausesCommand.addText(to, text)
        return FlatInCausesCommand.endInCausesCommand(to)
    }

    fun inCausesQuoted(from: QuotedOfCauses): Int {
        val text = text(from.text)
        val itsFrom = from.from?.let { text(it) } ?: 0
        FlatInCausesQuoted.startInCausesQuoted(to)
        FlatInCausesQuoted.addText(to, text)
        FlatInCausesQuoted.addFrom(to, itsFrom)
        return FlatInCausesQuoted.endInCausesQuoted(to)
    }

    fun inCausesLeads(from: LeadsOfCauses): Int = when (from) {
        is LeadsOfCauses.SignIns -> {
            val provider = from.provider?.let { text(it) } ?: 0
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.SignIns)
            FlatInCausesLeads.addProvider(to, provider)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        LeadsOfCauses.UnlockVault -> {
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.UnlockVault)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        LeadsOfCauses.Permissions -> {
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.Permissions)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        LeadsOfCauses.Automations -> {
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.Automations)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        is LeadsOfCauses.Provider -> {
            val page = text(from.page)
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.Provider)
            FlatInCausesLeads.addPage(to, page)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        is LeadsOfCauses.InstallProgram -> {
            val program = text(from.program)
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.InstallProgram)
            FlatInCausesLeads.addProgram(to, program)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        is LeadsOfCauses.ChooseModel -> {
            val fonso = text(from.fonso)
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.ChooseModel)
            FlatInCausesLeads.addFonso(to, fonso)
            FlatInCausesLeads.endInCausesLeads(to)
        }
    }
}
