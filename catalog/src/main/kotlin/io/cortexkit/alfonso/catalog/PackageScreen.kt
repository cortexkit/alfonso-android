package io.cortexkit.alfonso.catalog

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.Button
import io.cortexkit.alfonso.bridge.catalog.Kind
import io.cortexkit.alfonso.bridge.catalog.Newer
import io.cortexkit.alfonso.bridge.catalog.NoButton
import io.cortexkit.alfonso.bridge.catalog.OnComputer
import io.cortexkit.alfonso.bridge.catalog.OneVersion
import io.cortexkit.alfonso.bridge.catalog.Package
import io.cortexkit.alfonso.bridge.catalog.Published
import io.cortexkit.alfonso.bridge.catalog.State
import io.cortexkit.alfonso.bridge.catalog.Used
import io.cortexkit.alfonso.bridge.catalog.Users
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.features.PackagePage
import io.cortexkit.alfonso.bridge.install.State as RunState
import io.cortexkit.alfonso.bridge.install.UnderWay
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Facts
import io.cortexkit.alfonso.ui.FonsoChips
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NamedFact
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.PackageHead
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.revealed
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.CatalogWords
import io.cortexkit.alfonso.words.InstallWords
import io.cortexkit.alfonso.words.R

/**
 * One package: who has made it, what it can do, how it stands on each computer, and who uses it.
 *
 * @param page null while the core has said nothing about this package.
 * @param fonsos all Fonsos, for "Turn on for a Fonso…". Without any it isn't there.
 */
@Composable
fun PackageScreen(page: CatalogPage?, pictures: Pictures, fonsos: List<KnownFonso>, does: (OnCatalog) -> Unit, goes: (ToCatalog) -> Unit) {
    val its = page?.`package`
    val known = its?.its
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    var areAllShown by rememberSaveable { mutableStateOf(false) }
    Page(known?.let { say(CatalogWords.title(it.row.title)) }, { goes(ToCatalog.Back) }, say(R.string.page_back), hasCome = its != null) {
        if (its == null) return@Page
        if (known == null) return@Page item("missing") {
            // The list is still coming, and it may have this package.
            if (page.list.public.isReading) Waiting(say(R.string.cat_public_reading))
            else Empty(say(R.string.cat_package_unavailable), Sign.Box)
        }
        item("head") { Head(known, pictures) }
        CatalogWords.publisherWarning(known)?.let { item("outside") { Wash(null) { Paragraph(say(it), tone = Tone.Ink) } } }
        for ((at, run) in its.underWay.withIndex()) item("run $at") { ARun(run, page, does) }
        val isInstalled = known.row.used != Used.NotInstalled
        if (!isInstalled) item("facts") { FactsOf(known) }
        its.review?.let { asked -> CatalogWords.button(known.button)?.let { words -> item("button") { MainButton(say(words), { does(OnCatalog.Review(asked)) }) } } }
        (known.button as? Button.None)?.let { none -> item("button") { NoButton(none.why) } }
        if (isInstalled) computers(known.computers, its, does) { open = it }
        users(known.users, page, areAllShown, { areAllShown = true }, goes)
        if (isInstalled && known.row.kind in turnedOn && fonsos.isNotEmpty()) {
            item("turn on") { MainButton(say(R.string.cat_turn_on_for), { open = TURNS_ON }, look = ButtonLook.Plain) }
        }
        if (isInstalled) {
            item("facts") { FactsOf(known) }
            note(say(R.string.cat_remove_on_computer))
        }
    }
    val closesSheet = { open = null }
    if (open == TURNS_ON) TurnsOn(fonsos, closesSheet, goes)
    else known?.computers?.find { it.computer.key.text == open }?.let { OneComputer(it, closesSheet) }
}

private const val TURNS_ON = "turns on"

/** What can be turned on for a single Fonso on its page "Made of". */
private val turnedOn = setOf(Kind.Plugin, Kind.Skill, Kind.Flow, Kind.Ability)

@Composable
private fun Head(known: Package, pictures: Pictures) {
    val row = known.row
    // The version that is there now, and otherwise the one that would come.
    val version = when (val button = known.button) {
        is Button.Update -> button.from
        is Button.Install -> button.version
        is Button.None -> known.published?.version
    }
    PackageHead(
        pictures.sign(row.kind, row.picture), say(CatalogWords.title(row.title)),
        CatalogWords.versionLine(row.publisher, version)?.let { publisher(it, row.publisher?.isCertified == true) }, exact(row.id.name), say(CatalogWords.kind(row.kind)),
        row.summary?.let(::revealed).orEmpty(),
    )
}

/** A request that the person has given and that isn't over. The sheet opens again where it was. */
@Composable
private fun ARun(run: UnderWay, page: CatalogPage, does: (OnCatalog) -> Unit) = RowsCard {
    val computer = InstallWords.computerText(page.computers.nameOf(run.asked.computer))
    val stands = InstallWords.state(run.state, computer, run.asked.kind, run.asked.what)
    val start = if (run.isInstalling) Start.AWheel else Start.ASign(if (run.state is RunState.Saved) Sign.Good else Sign.Warning, if (run.state is RunState.Saved) Tone.Moss else Tone.Amber)
    val title = InstallWords.underWay(run) ?: InstallWords.progressTitle()
    Row(say(title), stands.firstOrNull()?.let { say(it) }, start, End.Arrow, { does(OnCatalog.Review(run.asked)) })
}

@Composable
private fun NoButton(why: NoButton) {
    val words = CatalogWords.noButton(why) ?: return
    if (why == NoButton.Checking) MainButton(say(words), {}, Press.UnderWay, ButtonLook.Quiet)
    else Note(say(words))
}

@Composable
private fun FactsOf(known: Package) {
    val clock = clock()
    val published = known.published
    val facts = buildList {
        if (published != null) addAll(can(published, known.row.kind))
        CatalogWords.memoryRole(known.row.role ?: published?.memory?.role)?.let { add(NamedFact(say(CatalogWords.kind(Kind.MemoryPack)), say(it))) }
        published?.let { CatalogWords.platforms(it.platforms) }?.let { add(NamedFact(say(R.string.cat_works_on), say(it))) }
        published?.let { one -> timed { CatalogWords.publishedDay(one, it, clock) } }?.let { add(NamedFact(say(R.string.cat_published_label), it)) }
        CatalogWords.used(known.row.used)?.let { add(NamedFact(say(R.string.cat_here_label), say(it))) }
    }
    if (facts.isNotEmpty()) Facts(facts)
}

/** What it can do, as far as the registry has counted it. */
@Composable
private fun can(published: Published, kind: Kind): List<NamedFact> =
    CatalogWords.toolNote(published)?.let { listOf(NamedFact(say(R.string.cat_can_label), say(it))) }
        ?: CatalogWords.toolFacts(published, kind).map { (name, value) -> NamedFact(say(name), say(value)) }

private fun PageScope.computers(computers: List<OnComputer>, its: PackagePage, does: (OnCatalog) -> Unit, onOpen: (String) -> Unit) {
    if (computers.isEmpty()) return
    section(say(R.string.cat_on_computers))
    rowsCard(computers, { "computer ${it.computer.key.text}" }) { one ->
        val hasMore = one.saysMore()
        Row(
            say(one.computer.shown().named().name), say(CatalogWords.state(one.state)), startOf(one.state), if (hasMore) End.Arrow else null, if (hasMore) ({ onOpen(one.computer.key.text) }) else null,
            note = CatalogWords.seen(one.seen)?.let { say(it) }, noteTone = Tone.Soft,
        )
    }
    for ((key, asked) in its.approvals) {
        val name = computers.find { it.computer.key == key }?.computer ?: continue
        item("approve ${key.text}") { MainButton(say(CatalogWords.reviewOn(name)), { does(OnCatalog.Review(asked)) }, look = ButtonLook.Plain) }
    }
}

/** Whether there's something about this computer that its one row can't say. */
private fun OnComputer.saysMore() = trouble != null || versions.size > 1 || check?.let { !it.complete || it.failed.isNotEmpty() } == true || versions.any {
    it.update is Newer.Available || it.cameByItself != null || it.isWantedItself == false || it.github != null || it.title != null
}

private fun startOf(state: State): Start = when (state) {
    is State.Ready -> Start.ASign(Sign.Good, Tone.Moss)
    State.NeedsApproval -> Start.ASign(Sign.Shield, Tone.Amber)
    is State.NotReady -> Start.ASign(Sign.Clock, Tone.Amber)
    State.NotAvailable -> Start.ASign(Sign.Bad, Tone.Soft)
    State.NotInstalled -> Start.ASign(Sign.Ring, Tone.Soft)
    State.Unknown -> Start.ASign(Sign.Ring, Tone.Soft)
    State.Offline -> Start.ASign(Sign.Away, Tone.Soft)
}

private fun PageScope.users(users: Users, page: CatalogPage, areAllShown: Boolean, onAll: () -> Unit, goes: (ToCatalog) -> Unit) {
    if (users.fonsos.isEmpty() && users.projects.isEmpty() && users.computers.isEmpty()) return
    CatalogWords.usersLine(users)?.let { section(say(it)) }
    if (users.fonsos.isNotEmpty()) item("chips") {
        val shown = remember(users.fonsos, page.faces, areAllShown) {
            users.fonsos.take(if (areAllShown) Int.MAX_VALUE else CHIPS_AT_FIRST).map { chipOf(it.id.text, it.name, page.faces.faceOf(it.id.text)) }
        }
        val more = if (shown.size < users.fonsos.size) say(CatalogWords.showAll(users)) else null
        FonsoChips(shown, { goes(ToCatalog.Fonso(FonsoId(it))) }, more, onAll)
    }
    if (users.projects.isNotEmpty()) rowsCard(users.projects, { "project ${it.id}" }) { Row(say(CatalogWords.projectName(it)), start = Start.ASign(Sign.Folder)) }
    for (one in users.computers) note(say(CatalogWords.personalComputerLine(one)))
}

/** Everything about a package on one computer: its versions, why the newer one doesn't come, and what is in the way. */
@Composable
private fun OneComputer(one: OnComputer, onClose: () -> Unit) =
    ListSheet(onClose, say(one.computer.shown().named().name), { RoundButton(Sign.Close, say(R.string.page_close), onClose) }, isAboutOne = true) {
        item("state") { RowsCard { Row(say(CatalogWords.state(one.state)), CatalogWords.seen(one.seen)?.let { say(it) }, startOf(one.state)) } }
        CatalogWords.blocker(one.trouble)?.let { item("trouble") { Wash(null) { Paragraph(say(it), tone = Tone.Ink) } } }
        for ((at, version) in one.versions.withIndex()) item("version $at") { AVersion(version) }
        for ((at, words) in CatalogWords.checkNotes(one.check).withIndex()) item("check $at") { Note(say(words)) }
        for ((at, failed) in one.check?.failed.orEmpty().withIndex()) CatalogWords.checkWhom(failed)?.let { item("whom $at") { Note(say(it)) } }
        if (one.versions.isEmpty()) item("chosen") { RowsCard { Row(say(CatalogWords.chosen(one.chosen))) } }
    }

@Composable
private fun AVersion(version: OneVersion) = RowsCard {
    val clock = clock()
    val title = CatalogWords.versionTitle(version)?.let { say(it) }
    Row(
        exact(version.version), title ?: CatalogWords.publisher(version.publisher)?.let { say(it) }, end = CatalogWords.selection(version.isChosen)?.let { End.Value(say(it)) },
        note = say(CatalogWords.state(version.state)), noteTone = Tone.Soft,
    )
    val update = version.update
    CatalogWords.newerLine(update)?.let { newer ->
        val how = (update as? Newer.Available)?.how?.let { how -> timed { CatalogWords.updateHow(how, it, clock) } }
        Row(say(newer), how, note = CatalogWords.needsApprovalNote(update)?.let { say(it) })
    }
    CatalogWords.newerUnknown(update)?.let { Row(say(it)) }
    timed { CatalogWords.cameByItself(version.cameByItself, it, clock) }?.let { Row(it) }
    CatalogWords.wantedItself(version.isWantedItself)?.let { only ->
        Row(say(only), version.neededBy?.ifEmpty { null }?.let { exact(it.joinToString("\n")) })
    }
    version.github?.let { github ->
        Row(exact(github.repository), github.skill?.let(::exact))
        github.digest?.let { Line(say(R.string.pkg_checksum), exact(it)) }
    }
}

/** The sheet behind "Turn on for a Fonso…". Nothing is turned on here: each of them leads to what that Fonso is made of. */
@Composable
private fun TurnsOn(fonsos: List<KnownFonso>, onClose: () -> Unit, goes: (ToCatalog) -> Unit) =
    ListSheet(onClose, say(R.string.cat_turn_on_title), { RoundButton(Sign.Close, say(R.string.page_close), onClose) }, isAboutOne = true) {
        rowsCard(fonsos, { "fonso ${it.id.text}" }) { one ->
            Row(one.of, end = End.Arrow, onTap = {
                onClose()
                goes(ToCatalog.MadeOf(one.id))
            })
        }
    }
