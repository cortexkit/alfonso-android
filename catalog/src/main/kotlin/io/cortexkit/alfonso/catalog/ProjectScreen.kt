package io.cortexkit.alfonso.catalog

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.OnProject
import io.cortexkit.alfonso.bridge.features.ProjectPage
import io.cortexkit.alfonso.bridge.project.Choice
import io.cortexkit.alfonso.bridge.project.Ending
import io.cortexkit.alfonso.bridge.project.FactOfFolders
import io.cortexkit.alfonso.bridge.project.FactOfListOfMember
import io.cortexkit.alfonso.bridge.project.Mark
import io.cortexkit.alfonso.bridge.project.Meaning
import io.cortexkit.alfonso.bridge.project.Pack
import io.cortexkit.alfonso.bridge.project.Step
import io.cortexkit.alfonso.bridge.project.Subject
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.PackageHead
import io.cortexkit.alfonso.ui.PackageSign
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.fonso
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.ProjectWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

/**
 * One project on one computer: its folders, who works there, its kind and the memory pack that looks after what it remembers.
 *
 * A tap on a kind or a pack changes nothing. It asks the computer what it would mean, and the sheet says that before the yes.
 *
 * @param page null while the core has said nothing.
 * @param onFonso leads to the page of a Fonso that works there.
 */
@Composable
fun ProjectScreen(page: ProjectPage?, means: Means, does: (OnProject) -> Unit, onFonso: (FonsoId) -> Unit, onBack: () -> Unit) {
    val its = page?.page
    val words = page?.let(::ProjectWords)
    var chooses by rememberSaveable { mutableStateOf(Chooses.Nothing) }
    // A step that came back from the computer opens its sheet by itself. One that was put aside stays closed until somebody asks for it.
    var isAside by rememberSaveable { mutableStateOf(false) }
    Page(words?.let { say(it.title()) }, onBack, say(R.string.page_back), hasCome = page != null) {
        if (page == null || its == null || words == null) return@Page
        words.gone()?.let { return@Page item("gone") { Empty(say(it), Sign.Folder) } }
        if (its.step != null && isAside) words.status()?.let { status ->
            item("status") { NeedsAttention(say(status)) { isAside = false } }
        }
        section(say(R.string.scope_project))
        item("project") {
            RowsCard {
                Line(say(R.string.flow_computer), say(ComputerName(its.computer, page.mark).named().name))
                val kinds = its.kinds
                Line(say(R.string.project_kind), say(words.kind()), if (kinds == null) null else ({ chooses = Chooses.Kind }))
                val under = listOf(words.pack()).map { say(it) } + words.packNotes().map { say(it) }
                Row(say(R.string.project_pack), under.first(), end = if (its.packs == null) null else End.Arrow, onTap = if (its.packs == null) null else ({ chooses = Chooses.Pack }), note = lines(under.drop(1)), noteTone = Tone.Soft)
            }
        }
        words.isKindOld()?.let { note(say(it)) }
        words.onlyThere()?.let { note(say(it)) }
        words.back()?.let { back -> item("back") { MainButton(say(back), { its.back?.let { does(OnProject.Choose(it)); isAside = false } }, if (its.mayChoose) Press.Yes else Press.UnderWay, ButtonLook.Plain) } }
        folders(its.folders, words)
        members(page, words, onFonso)
    }
    if (page == null || its == null || words == null || its.isGone) return
    val chooseFrom = when (chooses) {
        Chooses.Nothing -> null
        Chooses.Kind -> its.kinds
        Chooses.Pack -> its.packs
    }
    if (chooseFrom != null) ChooseSheet(chooses, chooseFrom, words, its.mayChoose, { chooses = Chooses.Nothing }) {
        chooses = Chooses.Nothing
        isAside = false
        does(OnProject.Choose(it))
    }
    val step = its.step
    if (step != null && !isAside && (step as? Step.Ended)?.ending != Ending.Saved) ChangeSheet(step, words, means, does) { isAside = true }
}

private enum class Chooses { Nothing, Kind, Pack }

@Composable
private fun NeedsAttention(title: Words, onTap: () -> Unit) =
    RowsCard { Row(title, start = Start.ASign(Sign.Warning, Tone.Amber), end = End.Value(say(R.string.project_show), Tone.Link), onTap = onTap) }

private fun PageScope.folders(folders: FactOfFolders, words: ProjectWords) {
    val paths = when (folders) {
        FactOfFolders.Reading -> emptyList()
        is FactOfFolders.Is -> folders.value.paths
        is FactOfFolders.CantRead -> folders.last?.paths.orEmpty()
    }
    section(say(R.string.project_folders))
    rowsCard(paths, { "folder $it" }) { Row(exact(it)) }
    words.folders()?.let { note(say(it)) }
}

private fun PageScope.members(page: ProjectPage, words: ProjectWords, onFonso: (FonsoId) -> Unit) {
    val members = when (val fact = page.page.members) {
        FactOfListOfMember.Reading -> emptyList()
        is FactOfListOfMember.Is -> fact.value
        is FactOfListOfMember.CantRead -> fact.last.orEmpty()
    }
    section(say(R.string.project_fonsos))
    rowsCard(members, { "member ${it.id.text}" }) { member ->
        val known = page.fonsos.find { it.id == member.id }
        Row(fonso(member.name, known?.face ?: Face(null, null)), words.role(member)?.let { say(it) }, End.Arrow, { onFonso(member.id) })
    }
    words.fonsos()?.let { note(say(it)) }
}

/** The kinds, or the packs. The one that counts now is marked, and a tap on it does nothing. */
@Composable
private fun ChooseSheet(what: Chooses, from: List<Choice>, words: ProjectWords, mayChoose: Boolean, onClose: () -> Unit, onChoose: (Subject) -> Unit) = ListSheet(
    onClose, say(if (what == Chooses.Kind) R.string.project_change_kind else R.string.project_change_pack), { RoundButton(Sign.Close, say(R.string.page_close), onClose) }, isAboutOne = true,
) {
    note(say(R.string.project_pick))
    rowsCard(from.withIndex().toList(), { "choice ${it.index}" }) { (_, choice) ->
        val pack = (choice.subject as? Subject.Pack)?.pack
        val notes = words.choiceNotes(choice).map { say(it) }
        Row(
            say(words.choice(choice.subject)), notes.firstOrNull(), Start.AChoice(choice.isCurrent), onTap = { if (!choice.isCurrent) onChoose(choice.subject) },
            press = if (mayChoose) Press.Yes else Press.UnderWay, note = lines(notes.drop(1)), noteTone = Tone.Soft, seal = pack?.let { words.mark(it.mark) }?.let { say(it) },
        )
    }
}

/** What a change means, the yes, and what became of it. Nothing has changed before the computer has said so. */
@Composable
private fun ChangeSheet(step: Step, words: ProjectWords, means: Means, does: (OnProject) -> Unit, onAside: () -> Unit) {
    val question = when (step) {
        is Step.Ask -> step.question
        is Step.Sending -> step.question
        is Step.NotKnown -> step.question
        else -> null
    }
    val subject = question?.subject ?: when (step) {
        is Step.Checking -> step.subject
        is Step.CantCheck -> step.subject
        is Step.Ended -> step.subject
        else -> null
    }
    // While a yes is on its way it can't be taken back, but the page can be used. What is over is put away for good.
    val isUnderWay = step is Step.Sending || step is Step.NotKnown
    val closes = { if (isUnderWay) onAside() else does(OnProject.Dismiss) }
    val title = subject?.let { words.title(it) }
    Sheet(closes, say(title ?: Sentence(R.string.project_change_pack, null, emptyList())), foot = { Buttons(step, words, means, does, closes) }) {
        packOf(subject, question?.meaning)?.let { pack ->
            PackageHead(PackageSign(Sign.Brain), say(words.name(pack)), publisher(words.version(pack), pack.mark == Mark.Certified), exact(pack.id.name))
        }
        if (question != null) {
            val told = words.meaning(question)
            if (told.isNotEmpty()) Wash(null) { for (one in told) Paragraph(say(one), tone = Tone.Ink) }
        }
        val how = words.step(step) ?: return@Sheet
        when {
            step is Step.Checking || step is Step.Sending || step is Step.NotKnown && step.isLooking -> RowsCard { Row(say(how), start = Start.AWheel) }
            else -> Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp), Arrangement.spacedBy(5.dp)) { Paragraph(say(how), Letters.Second, Tone.Ink) }
        }
    }
}

/** The pack that looks after the project after the change. The title of the question names a kind already. */
private fun packOf(subject: Subject?, meaning: Meaning?): Pack? = (subject as? Subject.Pack)?.pack ?: when (meaning) {
    is Meaning.Uses -> meaning.pack
    is Meaning.PackStays -> meaning.pack
    is Meaning.StopsSaving, Meaning.NotKnown, null -> null
}

@Composable
private fun Buttons(step: Step, words: ProjectWords, means: Means, does: (OnProject) -> Unit, onClose: () -> Unit) {
    when (step) {
        is Step.Ask -> Seen(step.question.id) { seen -> MainButton(say(words.yes(step.question.subject, means)), { does(OnProject.Confirm(seen())) }, sign = Sign.Finger) }
        is Step.Sending -> MainButton(say(words.yes(step.question.subject, means)), {}, Press.UnderWay, sign = Sign.Finger)
        is Step.CantCheck -> MainButton(say(R.string.pkg_check_again), { does(OnProject.Choose(step.subject)) })
        is Step.NotKnown -> MainButton(say(R.string.project_check_status), { does(OnProject.CheckStatus) }, if (step.isLooking) Press.UnderWay else Press.Yes)
        is Step.Checking, Step.NoReplacement, is Step.Ended -> Unit
    }
    val closes = if (step is Step.Ask || step is Step.Checking) R.string.cancel else R.string.page_close
    MainButton(say(closes), onClose, look = ButtonLook.Plain)
}
