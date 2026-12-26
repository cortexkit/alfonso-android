package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.ui.DiscardChanges
import io.cortexkit.alfonso.words.HiringWords

/** The result lies over the same form so closing a refusal doesn't reset its fields or scroll. */
@Composable
fun HiringWork(
    page: HiringAt.Form, number: Long, faces: List<FaceOf>, does: (OnHiring) -> Unit, openChat: (FonsoId) -> Unit,
    back: () -> Unit, closes: () -> Unit, showsResult: Boolean, opensPersona: (() -> Unit)? = null,
    handlesBack: HiringBack? = null,
    opensProgram: (ComputerKey, Program) -> Unit = { _, _ -> },
) {
    val form = page.form
    val firstName = rememberSaveable { form.name.text.text }
    val firstPurpose = rememberSaveable { form.purpose.text.text }
    // Typing alone needn't produce a new page. A new field number means the form sent a replacement for the text.
    var name by rememberSaveable(form.name.number) { mutableStateOf(form.name.text.text) }
    var purpose by rememberSaveable(form.purpose.number) { mutableStateOf(form.purpose.text.text) }
    val persona = arrayListOf(form.persona.isProposed.toString(), form.personas.firstOrNull { it.isChosen }?.persona?.id)
    val head = arrayListOf(form.reportsTo?.now?.text)
    val runner = form.runners.firstOrNull { it.isChosen }?.runner?.harness
    val model = form.models.firstOrNull { it.isChosen }?.model
    val runtime = arrayListOf(runner, model?.provider, model?.model ?: form.model)
    // Compare a choice only after a tap. Fresh replies from the computer can fill in choices by themselves.
    var firstPersona by rememberSaveable { mutableStateOf<List<String?>?>(null) }
    var firstHead by rememberSaveable { mutableStateOf<List<String?>?>(null) }
    var firstRunner by rememberSaveable { mutableStateOf<String?>(null) }
    var firstModel by rememberSaveable { mutableStateOf<List<String?>?>(null) }
    var anotherCreature by rememberSaveable { mutableStateOf(false) }
    var leave by rememberSaveable { mutableStateOf<Leave?>(null) }
    var refusedName by rememberSaveable { mutableStateOf<String?>(null) }
    fun leaves(where: Leave) {
        val changed = name != firstName || purpose != firstPurpose || anotherCreature ||
            firstPersona?.let { it != persona } == true || firstHead?.let { it != head } == true ||
            firstRunner?.let { it != runner } == true || firstModel?.let { it[0] == runner && it != runtime } == true
        if (form.hire == null && changed) leave = where else if (where == Leave.Places) back() else closes()
    }
    val goesBack = { leaves(Leave.Places) }
    if (showsResult && form.hire == null) handlesBack?.Listens(goesBack)
    HiringForm(page, number, faces, { what ->
        when (what) {
            is OnHiring.Typed -> when (what.field) {
                Field.Name -> {
                    name = what.text.text
                    if (name != refusedName) refusedName = null
                }
                Field.Purpose -> purpose = what.text.text
            }
            is OnHiring.Persona, OnHiring.ProposedPersona -> if (firstPersona == null) firstPersona = persona
            is OnHiring.ReportsTo -> if (firstHead == null) firstHead = head
            is OnHiring.Runner -> if (firstRunner == null) firstRunner = runner
            is OnHiring.Model -> if (firstModel == null || firstModel?.first() != runner) firstModel = runtime
            OnHiring.Another -> anotherCreature = true
            else -> Unit
        }
        does(what)
    }, goesBack, { leaves(Leave.Hire) }, refusedName, opensPersona, opensProgram)
    val result = form.hire
    if (showsResult && result != null) HiringResult(result, form.computer, does, openChat, closes) {
        if (HiringWords.nameWasTaken(result)) refusedName = form.name.text.text
        does(OnHiring.Back)
    }
    if (showsResult && leave != null && result == null) DiscardChanges({ leave = null }) {
        val where = leave
        leave = null
        when (where) {
            Leave.Places -> back()
            Leave.Hire -> closes()
            null -> Unit
        }
    }
}

private enum class Leave { Places, Hire }

/** Lets the app route Android Back through the same check as the form's Back button. */
fun interface HiringBack {
    @Composable
    fun Listens(back: () -> Unit)
}
