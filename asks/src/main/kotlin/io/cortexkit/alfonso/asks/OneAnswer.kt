package io.cortexkit.alfonso.asks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.features.OpenAnswer
import io.cortexkit.alfonso.bridge.history.Detail
import io.cortexkit.alfonso.bridge.history.Who
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.ValueLine
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HistoryWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.then
import io.cortexkit.alfonso.bridge.approval.Paragraph as CardParagraph
import io.cortexkit.alfonso.ui.Row as RowPart

/** One answer in full: what was asked and by whom, exactly what was allowed, and who allowed it from where. It's only to be read. */
@Composable
internal fun AnswerPage(open: OpenAnswer, onClose: () -> Unit, goes: (ToHistory) -> Unit) {
    val clock = clock()
    val words = remember(clock) { HistoryWords(clock) }
    val its = open.its
    val leadsToPermissions = rememberOffers().has(AppPart.Permissions, its.computer.key)
    Page(say(R.string.history_page), onClose, say(R.string.page_back), state = rememberPage(its.key.text)) {
        item("head") {
            Column(Modifier.padding(start = 20.dp, end = 20.dp, top = 6.dp, bottom = 14.dp), Arrangement.spacedBy(8.dp)) {
                Paragraph(say(words.asked(its)), Letters.Large)
                Row(horizontalArrangement = Arrangement.spacedBy(9.dp), verticalAlignment = Alignment.CenterVertically) {
                    open.face?.let { Face(it.shown(), FaceSize.Small) }
                    Paragraph(say(words.head(its).then(words.forWhom(its))))
                }
                (its.who as? Who.Worker)?.title?.text?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it)) }
            }
        }
        if (its.prompt.isNotEmpty()) item("prompt") { Card { Column(verticalArrangement = Arrangement.spacedBy(6.dp)) { for (one in its.prompt) Paragraph(one.shown(), Letters.Body) } } }
        val target = its.target
        // The title names it nearly always, and then once is enough.
        if (target != null && its.title?.text?.contains(target.label.text) != true) item("target") {
            RowsCard { RowPart(own(target.label.text), start = Start.ASign(if (target.kind == "site") Sign.Globe else Sign.Box, Tone.Soft)) }
        }
        details("facts", its.facts)
        details("details", its.details)
        if (its.refused.isNotEmpty()) section(say(R.string.history_not_allowed))
        details("refused", its.refused)
        section(say(words.heading(its)))
        item("given") {
            RowsCard {
                ValueLine(say(R.string.history_answer), say(words.answer(its.given)))
                for (one in its.picked) RowPart(own(one.text), start = Start.ASign(Sign.Tick, Tone.Soft))
                ValueLine(say(R.string.history_when), say(words.exactly(its)))
                ValueLine(say(R.string.history_from), say(words.from(its)))
                words.verified(its)?.let { ValueLine(say(R.string.history_verify), say(it)) }
            }
        }
        for (line in words.notWhole(its)) note(say(line))
        if (leadsToPermissions) for (one in its.permissionsOf) item("permissions ${one.id.text}") {
            MainButton(say(words.permissions(one)), { goes(ToHistory.Permissions(one.id)) }, look = ButtonLook.Plain)
        }
    }
}

private fun PageScope.details(key: String, details: List<Detail>) {
    val (commands, facts) = details.partition { it.isCommand }
    if (facts.isNotEmpty()) item(key) {
        RowsCard {
            for (one in facts) {
                val label = one.label?.text?.takeIf { it.isNotBlank() }
                if (one.text.any { it.parts.any { part -> part is Part.Code } }) Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
                    if (label != null) Paragraph(own(label), Letters.Small)
                    for (line in one.text) Paragraph(line.shown(), Letters.Body)
                } else if (label != null) ValueLine(own(label), own(one.text.plain())) else RowPart(own(one.text.plain()))
            }
        }
    }
    for ((at, one) in commands.withIndex()) item("$key command $at") {
        Card {
            one.label?.text?.takeIf { it.isNotBlank() }?.let { Paragraph(own(it), Letters.Small) }
            CodeBox(one.text.plain(), isWhole = true)
        }
    }
}

/** A fact in one line. The code of a character that nobody could see stands among the words. */
private fun List<CardParagraph>.plain(): String = joinToString("\n") { one ->
    one.parts.joinToString("") { part ->
        when (part) {
            is Part.Words -> part.text
            is Part.Code -> part.text
            is Part.Lookalike -> part.text
        }
    }
}
