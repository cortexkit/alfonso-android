package io.cortexkit.alfonso.flows

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.GroupKey
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.LineKey
import io.cortexkit.alfonso.bridge.automations.More
import io.cortexkit.alfonso.bridge.automations.Note
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.RemovedOn
import io.cortexkit.alfonso.bridge.automations.Shows
import io.cortexkit.alfonso.bridge.automations.TemplatePage
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.automations.Which
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.OnAutomations
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Badge
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Found
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Menu
import io.cortexkit.alfonso.ui.MenuItem
import io.cortexkit.alfonso.ui.NamedFact
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Picker
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignedNote
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Facts
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.rememberMenuPlace
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.ui.Empty as NothingThere

/**
 * All flows in their groups, or the templates.
 *
 * @param view what the person looks at. [page] can be some letters of the search behind it.
 * @param looks they look at something else in this same list.
 * @param opens a page behind the card of a computer that was brought back.
 */
@Composable
internal fun FlowsScreen(view: View, page: AutomationsPage?, names: Names, state: PageState, actions: TroubleActions?, looks: (View) -> Unit, opens: (OpenReview) -> Unit, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) {
    var isChoosing by remember { mutableStateOf(false) }
    val place = rememberMenuPlace()
    val longest = page?.longestSearch?.toInt() ?: Int.MAX_VALUE
    Page(say(R.string.flows_title), { goes(ToFlows.Back) }, say(R.string.page_back), state = state) {
        item("tabs") {
            Tabs(listOf(say(R.string.flows_title), say(R.string.flows_templates)), if (view is View.Groups) 0 else 1, { looks(if (it == 0) allFlows else View.Templates("")) })
        }
        when (view) {
            is View.Groups -> item("search") {
                SearchField(say(R.string.flows_search), view.search, { looks(view.copy(search = it)) }, longest) {
                    Picker(say(names.words.filter(view.filter)), { isChoosing = true }, place, sign = Sign.Filter, isHigh = true)
                }
            }
            is View.Templates -> item("search templates") { SearchField(say(R.string.flows_search_templates), view.search, { looks(View.Templates(it)) }, longest) }
            is View.Group, is View.Template, View.Removed -> Unit
        }
        if (page == null) return@Page
        if (view is View.Groups) reviews(page, actions, does, opens)
        above(page, names)
        lines(page, names, does, goes)
        val removed = (page.facts.head as? Head.Groups)?.let { names.words.removedRow(it.removed) }
        if (removed != null) item("removed") { RowsCard { Row(say(removed), end = End.Arrow, onTap = { goes(ToFlows.Deeper(View.Removed)) }) } }
    }
    if (isChoosing && view is View.Groups) {
        val chooses = { filter: Filter -> looks(view.copy(filter = filter)) }
        Menu(
            Which.entries.map { MenuItem(say(names.words.which(it)), isOn = view.filter.which == it) { chooses(view.filter.copy(which = it)) } } +
                MenuItem(say(R.string.flow_every_fonso), isOn = view.filter.fonso == null, isApart = true) { chooses(view.filter.copy(fonso = null)) } +
                page?.fonsos.orEmpty().map { MenuItem(say(fonsoName(it.name)), isOn = view.filter.fonso == it.id, face = it.face.shown()) { chooses(view.filter.copy(fonso = it.id)) } },
            place, { isChoosing = false },
        )
    }
}

/** The copies of one thing. */
@Composable
internal fun GroupScreen(page: AutomationsPage?, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) {
    val group = (page?.facts?.head as? Head.Group)?.groupCard
    Page(group?.let { own(it.title.text) } ?: say(R.string.flows_title), { goes(ToFlows.Back) }, say(R.string.page_back), hasCome = page != null) {
        if (page == null) return@Page
        if (group != null) item("group") {
            Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) {
                names.words.kind(group)?.let { Badge(say(it)) }
                group.does.shown()?.let { Column(Modifier.padding(top = 8.dp)) { Paragraph(own(it), Letters.Second) } }
            }
        }
        above(page, names)
        lines(page, names, does, goes)
    }
}

/** Something of which copies can be made: what it asks for, who may do it, and its newest copies. Nobody makes one here, because only a Fonso does. */
@Composable
internal fun TemplateScreen(page: AutomationsPage?, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) {
    val template = (page?.facts?.head as? Head.Template)?.templatePage
    Page(template?.let { own(it.card.title.text) } ?: say(R.string.flow_template), { goes(ToFlows.Back) }, say(R.string.page_back), hasCome = page != null) {
        if (page == null) return@Page
        if (template != null) {
            template.card.does.shown()?.let { does -> item("does") { Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 14.dp)) { Paragraph(own(does), Letters.Second) } } }
            above(page, names)
            asksFor(template, names)
            section(say(R.string.template_newest))
        } else above(page, names)
        lines(page, names, does, goes)
        if (template != null && template.groups.isNotEmpty()) item("copies") {
            RowsCard {
                for (group in template.groups) {
                    // Nearly always there's one. The copies that a persona brings along stand in a group of their own.
                    val title = if (template.groups.size == 1) say(names.words.made(template.card)) else say(if (group is GroupKey.Persona) R.string.flow_a_persona else R.string.flow_template)
                    Row(title, end = End.Arrow, onTap = { goes(ToFlows.Deeper(View.Group(group))) })
                }
            }
        }
    }
}

private fun PageScope.asksFor(template: TemplatePage, names: Names) {
    val words = names.words
    if (template.asksFor.isNotEmpty()) {
        section(say(R.string.template_asks_for))
        rowsCard(template.asksFor.withIndex().toList(), { "asks ${it.index}" }) { (_, asks) ->
            val kind = words.asksFor(asks)
            val label = say(kind.label)
            val second = if (asks.kind is ParamKind.Choice) label + own(kind.things.joinToString(" · ")) else label
            Row(own(asks.title.text), second, note = words.optional(asks)?.let { say(it) }, noteTone = Tone.Soft)
        }
    }
    val card = template.card
    note(say(words.makers(card.makers)))
    if (card.version != null || card.computer != null) item("template facts") {
        Facts(
            listOfNotNull(
                card.version?.let { NamedFact(say(R.string.flow_version_label), own(it.toString())) }, card.computer?.let { NamedFact(say(R.string.flow_computer), named(it)) },
            ),
        )
    }
}

/** What was uninstalled, for each computer by itself. */
@Composable
internal fun RemovedScreen(page: AutomationsPage?, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) =
    Page(say(R.string.flow_removed), { goes(ToFlows.Back) }, say(R.string.page_back), hasCome = page != null) {
        if (page == null) return@Page
        above(page, names)
        lines(page, names, does, goes)
    }

/** What has to be known about all of the lines. It stands above them, because below three hundred cards nobody would find it. */
private fun PageScope.above(page: AutomationsPage, names: Names) {
    page.facts.checkedAt?.let { at ->
        item("checked") { timed(isSteady = true) { now -> names.words.checked(at, now) }?.let { SignedNote(Sign.Clock, it) } }
    }
    page.facts.notes.forEachIndexed { at, note ->
        val filter = (page.view as? View.Groups)?.filter?.fonso
        item("computer note $at") {
            val title = timed { now -> names.words.note(note, filter, now).let { Timed(it.title, it.changesAt) } } ?: return@item
            val text = timed { now -> names.words.note(note, filter, now).let { heading -> heading.text?.let { Timed(it, heading.changesAt) } } }
            SignedNote(signOf(note), if (text == null) title else together(listOf(Found(title), Found(own("\n")), Found(text))).words)
        }
    }
}

private fun signOf(note: Note): Sign = when (note) {
    is Note.NotYetRead -> Sign.Clock
    is Note.Silent -> Sign.Away
    is Note.NotAllowed, is Note.NotOffered -> Sign.Lock
    is Note.Unreadable, is Note.NoTemplates, is Note.TemplatesUnreadable, is Note.MayReach -> Sign.Warning
}

private fun PageScope.lines(page: AutomationsPage, names: Names, does: (OnAutomations) -> Unit, goes: (ToFlows) -> Unit) {
    /** The computer whose removed ones are being listed. What is said about all of them stands below the last one. */
    var on: RemovedOn? = null
    val isInGroups = page.view.let { it is View.Groups && it.search.isBlank() && it.filter == allFlows.filter }
    for (line in page.lines) {
        val key = keyOf(line)
        when (val shows = line.shows) {
            is Shows.Group -> item(key, "group") { GroupOfFlows(shows.groupCard, names) { goes(ToFlows.Deeper(View.Group(shows.groupCard.key))) } }
            is Shows.Heading -> item(key, "heading") {
                val heading = shows.heading
                val found = (page.view as? View.Groups)?.let { names.words.found(heading, it.filter) }
                Heading(own(heading.title.text), found?.let { say(it) })
            }
            is Shows.Automation -> item(key, "flow") { OneFlow(shows.card, shows.marks, names, isInGroups) { does(OnAutomations.OpenSheet(shows.card.key)) } }
            is Shows.Template -> item(key, "template") { OneTemplate(shows.templateCard, shows.marks, names) { goes(ToFlows.Deeper(View.Template(shows.templateCard.key))) } }
            is Shows.Removed -> {
                on?.let { removedEnd(it, names, does) }
                on = shows.removedOn
                item(key, "computer") { Heading(named(shows.removedOn.computer), shows.removedOn.total?.let { own(it.toString()) }) }
            }
        }
    }
    on?.let { removedEnd(it, names, does) }
    page.facts.empty?.let { empty ->
        item("empty") {
            val words = say(names.words.empty(empty, page.view))
            if (empty == Empty.Reading) Waiting(words) else NothingThere(words, if (empty == Empty.NoHits) Sign.Search else Sign.Flow)
        }
    }
}

/** The name of a group or a computer over what is listed of it, as it is and not in capitals, and how many that is. */
@Composable
private fun Heading(name: Words, count: Words?) = FlowRow(
    Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 6.dp, bottom = 8.dp).semantics(mergeDescendants = true) { heading() }, Arrangement.SpaceBetween,
) {
    Paragraph(name, Letters.Title)
    if (count != null) Box(Modifier.align(Alignment.CenterVertically)) { Paragraph(count, Letters.Meta, Tone.Soft) }
}

private fun PageScope.removedEnd(on: RemovedOn, names: Names, does: (OnAutomations) -> Unit) {
    names.words.removed(on)?.let { note(say(it)) }
    val more = names.words.more(on.more) ?: return
    val asks = { does(OnAutomations.MoreRemoved(on.computer.key)) }
    item("more ${on.computer.key.text}") {
        when (on.more) {
            More.NotRead -> RowsCard { ActionRow(say(more), Action.Button(say(R.string.try_again), onPress = asks)) }
            else -> MainButton(say(more), asks, if (on.more == More.OnItsWay) Press.UnderWay else Press.Yes, ButtonLook.Plain)
        }
    }
}

/** Everything that tells one line from the others, as a text, because Android keeps the keys of a list. */
private fun keyOf(line: Line): String = when (val key = line.key) {
    is LineKey.Group -> "group ${keyOf(key.group)}"
    is LineKey.Automation -> "flow ${key.automation.computer.text} ${key.automation.id}"
    is LineKey.Template -> "template ${key.text}"
    is LineKey.Computer -> "computer ${key.computer.text}"
}

private fun keyOf(group: GroupKey): String = when (group) {
    is GroupKey.Persona -> "persona ${group.id} ${group.`package`}"
    is GroupKey.Template -> "template ${group.template}"
    is GroupKey.Single -> "single ${group.automation.computer.text} ${group.automation.id}"
}
