package io.cortexkit.alfonso.flows

import io.cortexkit.alfonso.bridge.ChatOf
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.Fonso
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.WhereNow
import io.cortexkit.alfonso.bridge.automations.AsksFor
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Facts
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.GroupCard
import io.cortexkit.alfonso.bridge.automations.GroupKey
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.Hold
import io.cortexkit.alfonso.bridge.automations.LastRun
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.LineKey
import io.cortexkit.alfonso.bridge.automations.Makers
import io.cortexkit.alfonso.bridge.automations.Mark
import io.cortexkit.alfonso.bridge.automations.Marks
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Note
import io.cortexkit.alfonso.bridge.automations.Offer
import io.cortexkit.alfonso.bridge.automations.PersonaName
import io.cortexkit.alfonso.bridge.automations.Question
import io.cortexkit.alfonso.bridge.automations.QuestionId
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Shows
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.automations.TemplateCard
import io.cortexkit.alfonso.bridge.automations.TheirWords
import io.cortexkit.alfonso.bridge.automations.Update
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.automations.Which
import io.cortexkit.alfonso.bridge.features.AutomationsPage

// The invented flows of the approved pictures. No name, text or id of them belongs to anybody.

internal const val AT = 1_798_034_760_000L
internal const val MINUTE = 60_000L
internal const val HOUR = 60 * MINUTE
internal const val DAY = 24 * HOUR
internal val pc = ComputerKey("home-pc")
internal val studio = ComputerKey("studio")
internal val onPc = ComputerName(pc, "home-pc", null)
internal val onStudio = ComputerName(studio, "studio", null)

private fun fonso(name: String, color: Int) =
    Fonso(FonsoId(name), name, name, Face("$name.png", Rgb(color)), null, WhereNow(null, null), ChatOf.At(pc, "claude-code", "session-of-$name"), null, null, false, null, pause = null, nextModel = null)

internal val fonsos = listOf(fonso("Harbour", 0x2bb5a0), fonso("Juniper", 0x4f9c8a), fonso("Moss", 0x7f8fb5), fonso("Tally", 0x8f7fd0))
internal fun computers(key: ComputerKey) = io.cortexkit.alfonso.bridge.ComputerName(key.text, null)

internal fun their(text: String) = TheirWords(text)
internal fun named(text: String) = Name(listOf(NamePart.Text(their(text))))
internal fun remind(who: String, at: Long) = Name(listOf(NamePart.Text(their("Remind $who at ")), NamePart.At(at)))
internal val nothing = Marks(emptyList(), emptyList(), emptyList())

internal fun flow(
    id: String, name: Name, standing: Standing, reaches: String?, words: List<String> = emptyList(), does: String? = null, computer: ComputerName? = null, lastRun: LastRun? = null,
    update: Update? = null, hold: Hold? = null, offer: Offer = Offer(pause = true, resume = false, uninstall = true), tapped: Tapped? = null, icon: String? = "workflow", version: Long? = 1,
    on: ComputerKey = pc, installer: String? = null,
) = Card(
    AutomationKey(on, id), computer, name, icon, does?.let(::their), words.map(::their), reaches?.let { Reaches.Fonso(FonsoId(it)) } ?: Reaches.EveryFonso, installer?.let(::FonsoId), installer, standing,
    standing == Standing.LastRunFailed || standing == Standing.NeedsReconciling, version, lastRun, update, hold, offer, tapped,
)

internal fun line(card: Card, marks: Marks = nothing) = Line(LineKey.Automation(card.key), Shows.Automation(card, marks))
internal fun line(card: GroupCard) = Line(LineKey.Group(card.key), Shows.Group(card))
internal fun line(card: TemplateCard, marks: Marks = nothing) = Line(LineKey.Template(card.key), Shows.Template(card, marks))

private fun template(key: String, title: String, icon: String, does: String, copies: Long, failed: Long = 0) =
    GroupCard(GroupKey.Template(key), their(title), null, icon, their(does), copies, copies, failed, null)

internal val reminders = template("reminder", "Reminders", "alarm-clock", "Each wakes one Fonso once, at a time it chose.", 12)
internal val github = template("github-watch", "GitHub watches", "git-pull-request", "Each wakes one Fonso when a pull request, an issue or a run changes.", 5, failed = 1)
internal val files = template("file-watch", "File watches", "file-search", "Each wakes one Fonso when a file changes.", 2)
internal val board = GroupCard(
    GroupKey.Persona("alfonso", "board-tidy"), their("Tidy this Fonso’s board"), their("Alfonso"), "layers", their("Keeps each board’s forgotten work and dates in order."), 7, 7, 0, null,
)
internal val tides = flow("tide-table", named("Tide table every morning"), Standing.Running, "Harbour", does = "Fetches the tides for the harbour walk and tells Harbour when they change.", installer = "Harbour")

private const val EIGHTEEN = AT + 3 * HOUR + 54 * MINUTE
internal val atSix = flow("reminder_1", remind("Juniper", EIGHTEEN), Standing.Waiting, "Juniper", listOf("Ask the printer whether the handout is ready."))
internal val copies = listOf(
    atSix,
    flow("reminder_2", remind("Harbour", EIGHTEEN + 13 * HOUR + 30 * MINUTE), Standing.Waiting, "Harbour", listOf("Check the wind before the walk.")),
    flow("reminder_3", remind("Moss", EIGHTEEN + 3 * DAY + 15 * HOUR), Standing.Paused(FonsoId("Moss")), "Moss", listOf("Order the paper for the new signs.")),
    flow("reminder_4", remind("Juniper", EIGHTEEN + 9 * DAY + 16 * HOUR), Standing.Waiting, "Juniper", listOf("Send the invoice to the harbour office.")),
    flow("reminder_5", remind("Tally", EIGHTEEN + 10 * DAY + 15 * HOUR), Standing.Waiting, "Tally", listOf("Close the books of December.")),
)

internal val walk = flow(
    "github-watch_1d40e2f9a7b3", named("harbour-walk #14"), Standing.Running, "Juniper", does = "Wakes Juniper when somebody comments on the pull request or its checks end.",
    computer = onPc, version = 3,
)

private fun made(key: String, title: String, icon: String, copies: Long, does: String) =
    TemplateCard(key, their(title), icon, their(does), Makers.Personas(listOf(PersonaName("alfonso", their("Alfonso")))), copies, 4, null)

internal val templates = listOf(
    made("reminder", "Reminders", "alarm-clock", 12, "Wakes one Fonso once, at a time it picks, with words it chooses."),
    made("github-watch", "GitHub watches", "git-pull-request", 5, "Wakes one Fonso when a pull request, an issue or a run changes."),
    made("git-watch", "Git watches", "git-branch", 0, "Wakes one Fonso when a branch or a tag moves in a repository on this computer."),
    made("file-watch", "File watches", "file-search", 2, "Wakes one Fonso when a file appears, changes or holds a line."),
    made("review", "Review findings", "list-checks", 0, "Wakes one Fonso when a review it asked for files findings."),
)

internal fun page(
    view: View, lines: List<Line>, head: Head = Head.Groups(0), notes: List<Note> = emptyList(), empty: Empty? = null, checkedAt: Long? = null,
    sheet: io.cortexkit.alfonso.bridge.automations.Sheet? = null,
) = AutomationsPage(view, lines, Facts(head, checkedAt, notes, empty), sheet, null, null, emptyList(), emptyList(), 200, fonsos, emptyList(), emptyList(), emptyList(), emptyList())

internal val groups = page(allFlows, listOf(line(board), line(reminders), line(github), line(files), line(tides)))
internal val oneGroup = page(View.Group(reminders.key), copies.map { line(it) }, Head.Group(reminders))

/** Only the core gives out the number of a question. */
internal fun question(about: Card, isForAll: Boolean = false): Question {
    val id = QuestionId::class.java.getDeclaredMethod("box-impl", Long::class.java).apply { isAccessible = true }.invoke(null, 7L) as QuestionId
    return Question(id, about.key, about.name, onPc, isForAll)
}

internal fun mark(text: String, word: String, inText: Int = 0) = text.indexOf(word).let { Mark(inText.toLong(), it.toLong(), it.toLong() + word.length) }
internal fun filter(which: Which = Which.All, fonso: String? = null) = Filter(which, fonso?.let(::FonsoId))
internal fun asks(title: String, kind: io.cortexkit.alfonso.bridge.automations.ParamKind, required: Boolean = true) = AsksFor(their(title), kind, required)
