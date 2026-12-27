// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.alerts.Gone as GoneOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Group as GroupOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Show as ShowOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Target as TargetOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Tells as TellsOfAlerts
import io.cortexkit.alfonso.bridge.alerts.Ticket as TicketOfAlerts
import io.cortexkit.alfonso.bridge.flat.InAlertsGone as FlatInAlertsGone
import io.cortexkit.alfonso.bridge.flat.InAlertsShow as FlatInAlertsShow
import io.cortexkit.alfonso.bridge.flat.InAlertsTarget as FlatInAlertsTarget
import io.cortexkit.alfonso.bridge.flat.InAlertsTargetVariant as FlatInAlertsTargetVariant
import io.cortexkit.alfonso.bridge.flat.InAlertsTells as FlatInAlertsTells
import io.cortexkit.alfonso.bridge.flat.InAlertsTellsVariant as FlatInAlertsTellsVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class AlertsReader(private val all: DownReader) {
    private val inAlertsShowTarget = FlatInAlertsTarget()

    fun inAlertsGone(from: FlatInAlertsGone): GoneOfAlerts = GoneOfAlerts(
        tag = from.tag(),
        ticket = TicketOfAlerts(from.ticket()),
    )

    fun inAlertsShow(from: FlatInAlertsShow): ShowOfAlerts = ShowOfAlerts(
        tag = from.tag(),
        group = inAlertsGroup(from.group()),
        title = from.title(),
        text = from.text(),
        publicText = from.publicText(),
        face = from.face(),
        ticket = from.ticket()?.let { TicketOfAlerts(it) },
        target = from.target(inAlertsShowTarget)?.let { inAlertsTarget(it) },
        timeout = if (from.hasTimeout()) from.timeout() else null,
        quiet = from.quiet(),
    )

    fun inAlertsGroup(number: Int): GroupOfAlerts = GroupOfAlerts.entries[number]

    fun inAlertsTarget(from: FlatInAlertsTarget): TargetOfAlerts = when (val variant = from.variant()) {
        FlatInAlertsTargetVariant.Question -> TargetOfAlerts.Question(computer = ComputerKey(from.computer()), id = QuestionId(from.id()))
        FlatInAlertsTargetVariant.Approval -> TargetOfAlerts.Approval(
            computer = ComputerKey(from.computer()),
            id = ApprovalId(from.id()),
            round = from.round(),
        )
        FlatInAlertsTargetVariant.Review -> TargetOfAlerts.Review(computer = ComputerKey(from.computer()), id = from.id())
        FlatInAlertsTargetVariant.Room -> TargetOfAlerts.Room(
            computer = ComputerKey(from.computer()),
            id = RoomId(from.id()),
            post = from.post(),
        )
        FlatInAlertsTargetVariant.Message -> TargetOfAlerts.Message(
            computer = ComputerKey(from.computer()),
            fonso = FonsoId(from.fonso()),
            chat = from.chat(),
            call = from.call(),
            eventAtMs = from.eventAtMs(),
            runner = from.runner(),
            harness = from.harness(),
        )
        FlatInAlertsTargetVariant.Chat -> TargetOfAlerts.Chat(fonso = FonsoId(from.fonso()))
        FlatInAlertsTargetVariant.Confirmation -> TargetOfAlerts.Confirmation(
            computer = ComputerKey(from.computer()),
            reference = from.reference(),
            expiresAt = from.expiresAt(),
        )
        FlatInAlertsTargetVariant.Notice -> TargetOfAlerts.Notice(computer = ComputerKey(from.computer()), id = from.noticeId())
        FlatInAlertsTargetVariant.Notices -> TargetOfAlerts.Notices
        FlatInAlertsTargetVariant.Bell -> TargetOfAlerts.Bell
        FlatInAlertsTargetVariant.Account -> TargetOfAlerts.Account
        else -> throw BadBytes("TargetOfAlerts $variant")
    }

    fun inAlertsTells(from: FlatInAlertsTells): TellsOfAlerts = when (val variant = from.variant()) {
        FlatInAlertsTellsVariant.Account -> TellsOfAlerts.Account
        FlatInAlertsTellsVariant.Review -> TellsOfAlerts.Review(review = from.review())
        else -> throw BadBytes("TellsOfAlerts $variant")
    }
}
