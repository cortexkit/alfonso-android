// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.alerts.Gone as GoneOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Show as ShowOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Target as TargetOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Tells as TellsOfAlerts
import io.cortexkit.alfonso.bridge.flat.InAlertsGone as FlatInAlertsGone
import io.cortexkit.alfonso.bridge.flat.InAlertsShow as FlatInAlertsShow
import io.cortexkit.alfonso.bridge.flat.InAlertsTarget as FlatInAlertsTarget
import io.cortexkit.alfonso.bridge.flat.InAlertsTargetVariant as FlatInAlertsTargetVariant
import io.cortexkit.alfonso.bridge.flat.InAlertsTells as FlatInAlertsTells
import io.cortexkit.alfonso.bridge.flat.InAlertsTellsVariant as FlatInAlertsTellsVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class AlertsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inAlertsGone(from: GoneOfAlerts): Int {
        val tag = text(from.tag)
        val ticket = text(from.ticket.text)
        FlatInAlertsGone.startInAlertsGone(to)
        FlatInAlertsGone.addTag(to, tag)
        FlatInAlertsGone.addTicket(to, ticket)
        return FlatInAlertsGone.endInAlertsGone(to)
    }

    fun inAlertsShow(from: ShowOfAlerts): Int {
        val tag = text(from.tag)
        val title = text(from.title)
        val text = text(from.text)
        val publicText = text(from.publicText)
        val face = from.face?.let { text(it) } ?: 0
        val ticket = from.ticket?.let { text(it.text) } ?: 0
        val target = from.target?.let { inAlertsTarget(it) } ?: 0
        FlatInAlertsShow.startInAlertsShow(to)
        FlatInAlertsShow.addTag(to, tag)
        FlatInAlertsShow.addGroup(to, from.group.ordinal)
        FlatInAlertsShow.addTitle(to, title)
        FlatInAlertsShow.addText(to, text)
        FlatInAlertsShow.addPublicText(to, publicText)
        FlatInAlertsShow.addFace(to, face)
        FlatInAlertsShow.addTicket(to, ticket)
        FlatInAlertsShow.addTarget(to, target)
        from.timeout?.let { present { FlatInAlertsShow.addTimeout(to, it) } }
        FlatInAlertsShow.addQuiet(to, from.quiet)
        return FlatInAlertsShow.endInAlertsShow(to)
    }

    fun inAlertsTarget(from: TargetOfAlerts): Int = when (from) {
        is TargetOfAlerts.Question -> {
            val computer = text(from.computer.text)
            val id = text(from.id.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Question)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addId(to, id)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Approval -> {
            val computer = text(from.computer.text)
            val id = text(from.id.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Approval)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addId(to, id)
            FlatInAlertsTarget.addRound(to, from.round)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Review -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Review)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addId(to, id)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Room -> {
            val computer = text(from.computer.text)
            val id = text(from.id.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Room)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addId(to, id)
            FlatInAlertsTarget.addPost(to, from.post)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Message -> {
            val computer = text(from.computer.text)
            val fonso = text(from.fonso.text)
            val chat = text(from.chat)
            val call = text(from.call)
            val runner = text(from.runner)
            val harness = text(from.harness)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Message)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addFonso(to, fonso)
            FlatInAlertsTarget.addChat(to, chat)
            FlatInAlertsTarget.addCall(to, call)
            FlatInAlertsTarget.addEventAtMs(to, from.eventAtMs)
            FlatInAlertsTarget.addRunner(to, runner)
            FlatInAlertsTarget.addHarness(to, harness)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Chat -> {
            val fonso = text(from.fonso.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Chat)
            FlatInAlertsTarget.addFonso(to, fonso)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Confirmation -> {
            val computer = text(from.computer.text)
            val reference = text(from.reference)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Confirmation)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addReference(to, reference)
            FlatInAlertsTarget.addExpiresAt(to, from.expiresAt)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        is TargetOfAlerts.Notice -> {
            val computer = text(from.computer.text)
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Notice)
            FlatInAlertsTarget.addComputer(to, computer)
            FlatInAlertsTarget.addNoticeId(to, from.id)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        TargetOfAlerts.Notices -> {
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Notices)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        TargetOfAlerts.Bell -> {
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Bell)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
        TargetOfAlerts.Account -> {
            FlatInAlertsTarget.startInAlertsTarget(to)
            FlatInAlertsTarget.addVariant(to, FlatInAlertsTargetVariant.Account)
            FlatInAlertsTarget.endInAlertsTarget(to)
        }
    }

    fun inAlertsTells(from: TellsOfAlerts): Int = when (from) {
        TellsOfAlerts.Account -> {
            FlatInAlertsTells.startInAlertsTells(to)
            FlatInAlertsTells.addVariant(to, FlatInAlertsTellsVariant.Account)
            FlatInAlertsTells.endInAlertsTells(to)
        }
        is TellsOfAlerts.Review -> {
            val review = text(from.review)
            FlatInAlertsTells.startInAlertsTells(to)
            FlatInAlertsTells.addVariant(to, FlatInAlertsTellsVariant.Review)
            FlatInAlertsTells.addReview(to, review)
            FlatInAlertsTells.endInAlertsTells(to)
        }
    }
}
