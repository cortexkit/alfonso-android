package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.ui.FaceOf as ShownFace
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.R

internal enum class Choice(val title: Int) {
    Persona(R.string.hire_persona), Head(R.string.reports_to_label), Runner(R.string.hire_runner_label), Model(R.string.model_label),
}

/** The form supplies whether a row is selected and the ID to send back when it is tapped. */
@Composable
internal fun HiringChoices(choice: Choice, form: FormPage, faces: List<FaceOf>, picks: (OnHiring) -> Unit, closes: () -> Unit) {
    val byFonso = remember(faces) { faces.associate { it.fonso to it.face.shown() } }
    ListSheet(closes, say(choice.title), actions = { RoundButton(Sign.Close, say(R.string.page_close), closes) }) {
        when (choice) {
            Choice.Persona -> {
                val proposed = HiringWords.proposedPersonaTitle(form.proposedPersona)
                val personas = if (proposed == null) form.personas else listOf(null) + form.personas
                rowsCard(personas, { it?.let { "persona:${it.persona.id}" } ?: "proposed" }) { row ->
                    if (row == null) {
                        Row(say(checkNotNull(proposed)), start = Start.AChoice(form.persona.isProposed), onTap = { picks(OnHiring.ProposedPersona) })
                    } else {
                        val persona = row.persona
                        Row(
                            say(HiringWords.personaTitle(persona)), second = HiringWords.personaSummary(persona)?.let { say(it) },
                            note = HiringWords.personaFrom(persona.from)?.let { say(it) }, noteTone = Tone.Soft,
                            start = Start.AChoice(row.isChosen), onTap = if (persona.canBeChosen) ({ picks(OnHiring.Persona(persona.id)) }) else null,
                            press = if (persona.canBeChosen) Press.Yes else Press.Not(say(R.string.hire_why_not_head)),
                        )
                    }
                }
            }
            Choice.Head -> form.reportsTo?.let { reports ->
                rowsCard(listOf(null) + reports.heads, { it?.let { "head:${it.fonso.text}" } ?: "you" }) { head ->
                    Row(
                        head?.let { say(HiringWords.headChoice(it)) } ?: say(R.string.talk_you),
                        start = Start.AChoice(reports.now == head?.fonso, head?.let { byFonso[it.fonso] ?: ShownFace(null) }),
                        onTap = { picks(OnHiring.ReportsTo(head?.fonso)) },
                    )
                }
            }
            Choice.Runner -> rowsCard(form.runners, { it.runner.harness }) { row ->
                Row(say(HiringWords.runnerName(row.runner)), start = Start.AChoice(row.isChosen), onTap = { picks(OnHiring.Runner(row.runner.harness)) })
            }
            Choice.Model -> rowsCard(form.models, { "${it.model.provider}/${it.model.model}" }) { row ->
                val model = row.model
                Row(
                    say(HiringWords.modelTitle(model)), second = HiringWords.modelNote(model)?.let { say(it) },
                    start = Start.AChoice(row.isChosen), onTap = { picks(OnHiring.Model(model.provider, model.model)) },
                )
            }
        }
    }
}
