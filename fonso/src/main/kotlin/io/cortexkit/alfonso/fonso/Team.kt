package io.cortexkit.alfonso.fonso

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.setup.Member
import io.cortexkit.alfonso.bridge.setup.Page
import io.cortexkit.alfonso.bridge.setup.ReportsTo
import io.cortexkit.alfonso.bridge.setup.Sign as Quieted
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.fonso
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.SetupWords

/**
 * Whom the Fonso works with. A card with nothing in it isn't there.
 *
 * @param hasProject the Fonso's computer offers the page of a project.
 * @param hires one more Fonso can be hired from here.
 */
internal fun PageScope.team(page: SetupPage, its: Page, hasProject: Boolean, hires: Boolean, goes: (ToBehind) -> Unit) {
    val hire = if (hires) ({ goes(ToBehind.Hire) }) else null
    val team = its.team
    readAt(page, its)
    // The computer can have said the name before it says the id, and without that there's no page to go to. And some say only the id: then the page
    // that opens has the name.
    val to = team.projectId?.takeIf { hasProject }?.let { project -> its.computer?.let { computer -> ToBehind.Project(computer, project) } }
    val project = team.project
    if (project != null || to != null) item("project") {
        val kind = say(R.string.programs_project)
        RowsCard { Row(project?.let(::own) ?: kind, if (project == null) null else kind, end = if (to == null) null else End.Arrow, onTap = if (to == null) null else ({ goes(to) })) }
    }
    SetupWords.purpose(team)?.let {
        item("purpose") {
            Card {
                Paragraph(say(R.string.setup_purpose), Letters.Small)
                Paragraph(say(it), Letters.Second, Tone.Ink)
            }
        }
    }
    team.reportsTo?.let { to ->
        section(say(R.string.reports_to_label))
        item("reports to") {
            RowsCard {
                when (to) {
                    ReportsTo.You -> Row(say(SetupWords.reportsTo(to)), start = Start.ASign(Sign.Person, Tone.Soft, isAsWideAsFace = true))
                    is ReportsTo.Fonso -> MemberRow(to.member, page, goes)
                }
            }
        }
        note(say(SetupWords.changeReportsTo(page.on)))
    }
    if (team.reports.isNotEmpty()) {
        section(say(R.string.setup_reports), team.reports.size.toLong())
        members("reports", team.reports, page, SetupWords.hireUnder(page.name), goes, hire)
    }
    SetupWords.workspaceMemory(team.workspaceMemory)?.let { item("memory") { RowsCard { Row(say(R.string.setup_workspace_memory_label), say(it)) } } }
    if (team.inProject.isNotEmpty()) {
        section(say(R.string.setup_in_project))
        members("project", team.inProject, page, Sentence(R.string.setup_hire_fonso, null, emptyList()), goes, hire)
    }
}

/** That what stands here is older, or that nothing of it could be read. */
internal fun PageScope.readAt(page: SetupPage, its: Page) = item("read at") {
    val clock = clock()
    timed { now -> SetupWords.detailsNote(its, page.isStarting, page.on, now, clock) }?.let { Note(it) }
}

/** Fonsos, and below them the way to one more. @param hires null when nobody can be hired from here. */
private fun PageScope.members(card: String, members: List<Member>, page: SetupPage, hire: Sentence, goes: (ToBehind) -> Unit, hires: (() -> Unit)?) =
    rowsCard(if (hires == null) members else members + null, { "$card ${it?.fonso?.text ?: "hire"}" }) { member: Member? ->
        if (member != null) MemberRow(member, page, goes)
        else Row(say(hire), start = Start.ASign(Sign.Plus, Tone.Link, isAsWideAsFace = true), onTap = hires, tone = Tone.Link)
    }

/** One of the team. The one whose page this is leads nowhere. */
@Composable
private fun MemberRow(member: Member, page: SetupPage, goes: (ToBehind) -> Unit) {
    val leads = member.fonso != page.its?.fonso
    val quiet = member.sign?.let { End.ASign(if (it == Quieted.Asleep) Sign.Quiet else Sign.BellOff, say(SetupWords.sign(it))) }
    val face = page.faces.find { it.fonso == member.fonso }?.face ?: Face(null, null)
    Row(fonso(member.name, face), SetupWords.memberSubtitle(member)?.let { say(it) }, if (leads) End.Arrow else null, if (leads) ({ goes(ToBehind.Fonso(member.fonso)) }) else null, mark = quiet)
}
