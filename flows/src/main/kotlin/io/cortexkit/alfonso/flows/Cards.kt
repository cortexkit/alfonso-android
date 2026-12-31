package io.cortexkit.alfonso.flows

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.ComputerName as PairedName
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.GroupCard
import io.cortexkit.alfonso.bridge.automations.Mark
import io.cortexkit.alfonso.bridge.automations.Marks
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.automations.TemplateCard
import io.cortexkit.alfonso.bridge.automations.TheirWords
import io.cortexkit.alfonso.ui.CardLine
import io.cortexkit.alfonso.ui.CardMark
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Found
import io.cortexkit.alfonso.ui.Standing as HowItStands
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.ThingCard
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.things.troubleBrief
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.computerName

/** Several flows that came from the same thing. */
@Composable
internal fun GroupOfFlows(card: GroupCard, names: Names, onTap: () -> Unit) {
    val words = names.words
    ThingCard(
        Found(own(card.title.text)), onTap, Start.AnIcon(card.icon), leads = true, words = card.does?.let { Found(own(it.text)) },
        marks = listOfNotNull(words.kind(card)?.let { CardMark(say(it)) }, words.failed(card)?.let { CardMark(say(it), Tone.Brick) }), beside = say(words.count(card)),
        standing = names.heldGroups[card.key]?.let { HowItStands(Stands.Idle, say(it.label)) }, lines = listOfNotNull(card.computer?.let { CardLine(named(it)) }),
    )
}

/**
 * One flow.
 *
 * @param isAlone it stands among the groups, with its own sign as they have theirs. Among others of its sort the face says whom it reaches.
 * @param offSince how one that waits for a restore review stands, in place of how it stood before.
 */
@Composable
internal fun OneFlow(card: Card, marks: Marks, names: Names, isAlone: Boolean, offSince: Words? = names.held[card.key]?.let { say(it.label) }, onTap: () -> Unit) {
    val words = names.words
    val reaches = card.reaches as? Reaches.Fonso
    val start = if (isAlone || reaches == null) Start.AnIcon(card.icon) else Start.AFace(names.face(reaches.fonso), FaceSize.Small)
    val line = timed { now -> words.line(card, now) } ?: return
    val hold = card.hold?.let { hold -> timed { now -> words.hold(hold, card.key.computer, now).let { Timed(it.title, it.changesAt) } } }
    val installed = words.installedBy(card)
    // As on the card of a group, that it runs as written needs no words. Everything else does, because there's no "1 failed" here that would say it.
    val isOrdinary = installed != null && card.standing == Standing.Running && card.hold == null
    ThingCard(
        nameOf(card.name, marks.name, names), onTap, start, words = saysOf(card, marks), marks = listOfNotNull(installed?.let { CardMark(say(it)) }),
        standing = if (offSince != null) HowItStands(Stands.Idle, offSince) else if (isOrdinary) null else HowItStands(standsOf(card.standing), line),
        lines = listOfNotNull(
            names.removedExplanations[card.key]?.let { CardLine(troubleBrief(it)) },
            card.computer?.let { CardLine(named(it)) }, card.update?.let { CardLine(say(words.update(it)), Tone.Amber) }, hold?.let { CardLine(it, Tone.Amber) },
            card.tapped?.let {
                val why = names.changeExplanations[card.key]?.let { troubleBrief(it.trouble) }
                CardLine(why ?: say(words.tapped(it, card.key.computer)), if (it is Tapped.UnderWay) Tone.Soft else Tone.Amber)
            },
        ),
    )
}

@Composable
internal fun OneTemplate(card: TemplateCard, marks: Marks, names: Names, onTap: () -> Unit) {
    val words = names.words
    ThingCard(
        Found(own(card.title.text), marks.name.places()), onTap, Start.AnIcon(card.icon), end = say(words.made(card)), words = card.does?.let { Found(own(it.text), marks.does.places()) },
        lines = listOfNotNull(CardLine(say(words.makers(card.makers))), card.computer?.let { CardLine(named(it)) }),
    )
}

/** A name as it's written now. Only where something was found in it is it put together here, because then its parts have to be told apart. */
@Composable
internal fun nameOf(name: Name, marks: List<Mark>, names: Names): Found {
    if (marks.isEmpty()) return Found(timed { now -> names.words.name(name, now) } ?: own(""))
    return together(
        name.parts.mapIndexed { at, part ->
            when (part) {
                is NamePart.Text -> Found(own(part.theirWords.text), marks.places(at))
                is NamePart.At -> Found(timed { now -> names.words.moment(part.at, now) } ?: own(""))
            }
        },
    )
}

/** What somebody has written into this copy, and otherwise what it does. When a search has found something in what it does, both stand there. */
@Composable
private fun saysOf(card: Card, marks: Marks): Found? = remember(card, marks) {
    val does = card.does?.let { Found(own(it.text), marks.does.places()) }
    val copy = card.words.mapIndexed { at, its -> Found(own(its.text), marks.words.places(at)) }
    val all = if (copy.isEmpty() || marks.does.isNotEmpty()) listOfNotNull(does) + copy else copy
    if (all.isEmpty()) null else together(all.flatMapIndexed { at, one -> if (at == 0) listOf(one) else listOf(Found(own("\n")), one) })
}

private fun List<Mark>.places(text: Int = 0): List<IntRange> = filter { it.text == text.toLong() }.map { it.from.toInt()..<it.to.toInt() }

/** The dot beside the words. They say the same. */
internal fun standsOf(standing: Standing): Stands = when (standing) {
    Standing.Running -> Stands.Well
    Standing.Waiting, Standing.WaitsAfterMove, Standing.WaitsForKey, Standing.WaitsForApproval -> Stands.Waits
    Standing.LastRunFailed, Standing.NeedsReconciling -> Stands.Wrong
    is Standing.Paused, is Standing.AfterMove, is Standing.TurnedOff -> Stands.Idle
    Standing.Removed, is Standing.NotInstalled, is Standing.Other -> Stands.Off
}

@Composable
internal fun named(computer: ComputerName): Words = say(computerName(PairedName(computer.name, computer.mark)))

/** Somebody's words, or nothing when there are none. */
internal fun TheirWords?.shown(): String? = this?.text?.takeIf { it.isNotBlank() }
