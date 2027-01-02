package io.cortexkit.alfonso.settings

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.computers.ComputerParts
import io.cortexkit.alfonso.bridge.computers.EndWord
import io.cortexkit.alfonso.bridge.computers.InList
import io.cortexkit.alfonso.bridge.computers.NewPart
import io.cortexkit.alfonso.bridge.computers.Opened
import io.cortexkit.alfonso.bridge.computers.Page
import io.cortexkit.alfonso.bridge.computers.PartLine
import io.cortexkit.alfonso.bridge.computers.PartsGroup
import io.cortexkit.alfonso.bridge.computers.Pulls
import io.cortexkit.alfonso.bridge.computers.Served
import io.cortexkit.alfonso.bridge.computers.TickRow
import io.cortexkit.alfonso.bridge.computers.UpdateSheet
import io.cortexkit.alfonso.bridge.computers.UpdatesAll
import io.cortexkit.alfonso.bridge.computers.UpdatesOf
import io.cortexkit.alfonso.bridge.computers.UpdatesPage
import io.cortexkit.alfonso.bridge.computers.UpdatesRow
import io.cortexkit.alfonso.bridge.computers.VersionNotes
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.sentences.TimeForm
import io.cortexkit.alfonso.bridge.words.Block
import io.cortexkit.alfonso.bridge.words.ListItem
import io.cortexkit.alfonso.bridge.words.Numbered
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Written

internal val birchKey = ComputerKey("birch-key")
internal val oakKey = ComputerKey("oak-key")
internal val willowKey = ComputerKey("willow-key")

/**
 * Three invented computers of one person, as the core tells of them, with the sentences that it has for them in this language.
 *
 * @param now the moment of the pictures.
 */
internal class InventedVersions(private val now: Long, private val language: Language = Language.English) {
    private val isTurkish = language == Language.Turkish
    val birch = PairedRow(birchKey, ComputerName("Birch", null), Reach.Answering, 6, Proof.Accepted, alerts = true)
    val oak = PairedRow(oakKey, ComputerName("Oak server", null), Reach.Answering, 2, Proof.Accepted, alerts = true)
    val willow = PairedRow(willowKey, ComputerName("Willow", null), Reach.Silent(now - 21 * HOUR, SilentReason.NoAnswer), 0, Proof.Accepted, alerts = true)
    val all = listOf(birch, oak, willow)

    private fun says(english: String, turkish: String) = Sentence(language, listOf(Piece.Words(if (isTurkish) turkish else english)))
    private fun version(text: String) = Sentence(language, listOf(Piece.Words(text)))
    private fun updates(count: Int) = says(if (count == 1) "1 update" else "$count updates", "$count güncelleme")
    private val attention = EndWord(says("1 needs attention", "İlgilenilecek bölüm: 1"), needsAttention = true)

    private fun part(id: String, name: String, version: String) =
        PartLine(id, name, version(version), isOlder = false, newestOn = null, wrong = emptyList(), served = null)

    private fun older(id: String, name: String, version: String, newest: String) =
        part(id, name, version).copy(isOlder = true, newestOn = says("Birch has $newest", "Birch bilgisayarında sürüm $newest"))

    private val others = listOf(
        part("striatum", "AI Model Routing", "0.1.11"), part("cingulate", "Approvals", "0.102.0"), part("basal", "Automations", "0.1.7"),
        part("engram", "Backup and Restore", "0.1.8"), part("occipital", "Chat Views", "0.1.7"), part("callosum", "Connected Devices", "0.1.20"),
        part("claustrum", "Credential Vault", "0.14.0"),
        part("gateway", "MCP Gateway", "").copy(version = says("With Service Connections", "Service Connections ile birlikte")),
        part("broca", "Model Runner", "0.4.305"),
    )
    private val otherParts = says("Other parts", "Diğer bölümler")

    fun parts(computer: PairedRow, groups: List<PartsGroup>, below: EndWord? = null, version: String? = "0.25.76", stands: Sentence? = null, isAwaited: Boolean = false) =
        ComputerParts(computer.key, "CortexKit", version, below, computer.name.name.let { says("on $it", "$it bilgisayarında") }, stands, groups, isAwaited)

    /** Two of its parts are older than on Birch. */
    val ofOak = parts(
        oak,
        listOf(
            PartsGroup(
                says("Older than on another computer", "Başka bir bilgisayarda daha yeni"),
                listOf(older("prefrontal", "Agent Coordination", "0.1.20", "0.1.21"), older("aft", "Agent Foundational Toolkit", "0.87.0", "0.88.0")),
            ),
            PartsGroup(otherParts, others),
        ),
        EndWord(says("2 older than on Birch", "2 bölümün sürümü Birch bilgisayarındakinden eski"), needsAttention = false),
    )

    /** Each way in which something can be wrong. */
    val ofBirch = parts(
        birch,
        listOf(
            PartsGroup(
                says("Needs attention", "İlgilenilecek bölümler"),
                listOf(
                    part("engram", "Backup and Restore", "0.1.8").copy(
                        wrong = listOf(says("It isn’t running.", "Çalışmıyor."), says("There isn’t enough room on Birch to make the backup.", "Yedek almak için Birch bilgisayarında yeterli yer yok.")),
                    ),
                    part("broca", "Model Runner", "0.4.305").copy(wrong = listOf(says("It isn’t running.", "Çalışmıyor.")), served = Served("No health report for 40 seconds.")),
                    older("occipital", "Chat Views", "0.1.6", "0.1.7").copy(newestOn = says("Oak server has 0.1.7", "Oak server bilgisayarında sürüm 0.1.7"), served = Served("Replies are slow right now.")),
                ),
            ),
            PartsGroup(otherParts, others.filter { it.part !in setOf("engram", "broca", "occipital") }),
        ),
        EndWord(says("3 parts need attention", "3 bölümle ilgilenmeniz gerekiyor"), needsAttention = true),
        version = "0.25.79",
    )
    val fine = parts(birch, listOf(PartsGroup(otherParts, listOf(part("prefrontal", "Agent Coordination", "0.1.21")) + others)), version = "0.25.80")

    /** One that is off shows what it said last. */
    val ofWillow = parts(
        willow, listOf(PartsGroup(otherParts, others)), version = "0.25.73",
        stands = Sentence(
            language,
            listOf(Piece.Time(now - 21 * HOUR, TimeForm.Moment)).let { at -> if (isTurkish) at + Piece.Words(" itibarıyla çevrimdışı") else listOf(Piece.Words("Off, as of ")) + at },
        ),
    )
    val tooOld = says("Its CortexKit is too old to show its parts here.", "CortexKit sürümü bölümleri burada göstermek için çok eski.")
    val refused = says("Doesn’t show its parts to this device.", "Bölümlerini bu cihazla paylaşmıyor.")
    val notKnown = says("It isn’t known whether it has updates.", "Güncelleme olup olmadığı bilinmiyor.")
    val upToDate = says("Up to date", "Güncel")

    private fun words(vararg lines: String): Written {
        val items = lines.map { ListItem(null, listOf(Block.Paragraph(StyledText(it, emptyList())))) }
        return Written(listOf(Numbered(0, Block.List(null, items))), null)
    }

    val notes = Opened(
        isAwaited = false,
        notes = listOf(
            VersionNotes("0.1.22", words("A question that you answered on the phone goes on at once.", "Rooms keep their place when a Fonso writes.")),
            VersionNotes("0.1.21", words("A plan can be edited before it begins.")),
        ),
        older = null, comesWith = null,
        others = says("Birch has 0.1.21, Oak server 0.1.20, Willow 0.1.18.", "Birch bilgisayarında sürüm 0.1.21, Oak server bilgisayarında 0.1.20, Willow bilgisayarında 0.1.18."),
    )

    private fun new(part: String, name: String, from: String, to: String, opens: Boolean = true) =
        NewPart(part, name, version("$from → $to"), comesWith = null, opens = opens, opened = null)

    val new = listOf(
        new("core", "CortexKit", "0.25.73", "0.25.80"), new("prefrontal", "Agent Coordination", "0.1.18", "0.1.22"),
        new("aft", "Agent Foundational Toolkit", "0.86.0", "0.88.0"), new("broca", "Model Runner", "0.4.304", "0.4.306"),
        new("stdio", "Local MCP Servers", "1.0.0", "2.0.0", opens = false).copy(comesWith = says("Released with CortexKit.", "CortexKit ile birlikte gelir.")),
        new("plexus", "Service Connections", "0.1.5", "0.1.6", opens = false),
    )

    /** The rows with this one open. */
    fun open(part: String?, opened: Opened = notes) = new.map { if (it.part == part) it.copy(opened = opened) else it }
    fun of(computer: PairedRow, end: Sentence?, below: Sentence? = null, served: Served? = null) =
        UpdatesOf(computer.key, end, below, refusal = null, served, isAway = computer.reach != Reach.Answering, needsAttention = false, isAsked = false)

    fun updates(new: List<NewPart> = open(null), computers: List<UpdatesOf> = listOf(of(birch, updates(2)), of(oak, updates(4)), of(willow, updates(9)))) =
        UpdatesPage(says("Updates", "Güncellemeler"), says("Your computers", "Bilgisayarlarınız"), computers, UpdatesAll.Nothing, null, null, says("What’s new", "Yenilikler"), new)

    // One press for all of them. Turkish only where the letters need the most room.

    private val offered = UpdatesAll.Offered(says("Update all computers…", "Tüm bilgisayarları güncelle…"))
    private fun tick(computer: PairedRow, words: Sentence, isTicked: Boolean = true, canBeTicked: Boolean = true, served: Served? = null, asksFirst: Sentence? = null) =
        TickRow(computer.key, canBeTicked, isTicked, words, asksFirst = asksFirst, served = served)

    fun sheet(
        computers: List<TickRow> = listOf(
            tick(birch, updates(2)), tick(oak, updates(4)),
            tick(willow, says("Off now. Update it when it’s on.", "Şu anda kapalı. Açıldığında güncelleyin."), isTicked = false, canBeTicked = false),
        ),
        button: Sentence? = says("Update 2 computers", "2 bilgisayarı güncelle"), stamp: Long = 1,
    ) = UpdateSheet(
        1, stamp, says("Update all computers?", "Tüm bilgisayarlar güncellensin mi?"),
        says(
            "Fonsos on each computer stop for about a minute, then go on by themselves. The computers go one after the other.",
            "Her bilgisayardaki Fonso’lar yaklaşık bir dakika durur, sonra kendiliğinden devam eder. Bilgisayarlar sırayla güncellenir.",
        ),
        computers, button, isChecking = false, couldntSign = false,
    )

    val nothingTicked = sheet(listOf(tick(birch, updates(2), isTicked = false), tick(oak, updates(4), isTicked = false)), button = null)
    val withReason = sheet(
        listOf(tick(birch, updates(2)), tick(oak, says("It can’t be updated from here at the moment.", ""), isTicked = false, canBeTicked = false, served = Served("An administrator has locked this."))),
        says("Update Birch", ""),
    )
    val asksFirst = sheet(listOf(
        tick(birch, updates(2)),
        tick(oak, updates(4), asksFirst = says("You have to allow this device on that computer, too.", "Bu cihaza o bilgisayarda da izin vermeniz gerekiyor.")),
    ))

    /** More than fit on a small screen. */
    val many = (1..14).map { birch.copy(key = ComputerKey("birch-$it"), name = ComputerName("Birch $it", null)) }
    val longSheet = sheet(many.map { tick(it, updates(2)) }, says("Update 14 computers", ""))

    fun with(sheet: UpdateSheet?) = updates().copy(forAll = offered, sheet = sheet)

    private fun run(all: UpdatesAll, vararg computers: UpdatesOf) = updates(computers = computers.toList()).copy(forAll = all)
    private val updated = says("Updated", "Güncellendi")
    val asked = run(UpdatesAll.Nothing, of(birch, null).copy(isAsked = true), of(oak, null).copy(isAsked = true), of(willow, null, says("Off now. Update it when it’s on.", "")))
    val goesOn = run(
        UpdatesAll.GoesOn(says("You can close Alfonso. Open it again for the next computer.", "Alfonso’yu kapatabilirsiniz. Sıradaki bilgisayar için yeniden açın.")),
        of(birch, updated), of(oak, says("Downloading… 42%", "İndiriliyor… %42")), of(willow, null, says("Waits for Oak server", "Oak server bilgisayarını bekliyor")),
    )
    val allowsThere = goesOn.copy(computers = listOf(
        of(birch, says("Downloading… 42%", "İndiriliyor… %42")),
        of(oak, null, says("Allow this device on Oak server first. The question is on its screen now.", "")),
        of(willow, null, says("Off now. Update it when it’s on.", "")),
    ))
    val asksToGoOn = run(
        UpdatesAll.AsksToGoOn(says("Birch is updated, but Model Runner doesn’t run there. Update Oak server all the same?", "Birch güncellendi ama Model Runner orada çalışmıyor. Oak server yine de güncellensin mi?"), says("Update Oak server", "Oak server bilgisayarını güncelle"), birchKey, oakKey, stamp = 1),
        of(birch, null, says("Updated, but Model Runner doesn’t run there.", "Güncellendi ama Model Runner orada çalışmıyor.")).copy(needsAttention = true),
        of(oak, null, says("Waits for Birch", "Birch bilgisayarını bekliyor")), of(willow, null, says("Waits for Oak server", "Oak server bilgisayarını bekliyor")),
    )
    val asksAgain = run(
        UpdatesAll.AsksAgain(says("The updates have changed. Confirm once more for Oak server.", ""), says("Update Oak server", "")),
        of(birch, updated), of(oak, null, says("Not started.", "")).copy(refusal = says("Oak server has different updates now. Look at them and confirm once more.", "")), of(willow, updated),
    )
    val failed = run(
        UpdatesAll.Nothing, of(birch, updated),
        of(oak, null, says("Didn’t finish. Look at it there.", ""), Served("The backup could not be written.")).copy(needsAttention = true), of(willow, null, says("Not started.", "")),
    )

    val page = Page(
        Pulls.Offered,
        UpdatesRow(says("Updates", "Güncellemeler"), says("For Birch, Oak server and Willow", "Birch, Oak server ve Willow için")),
        listOf(InList(birchKey, attention), InList(oakKey, EndWord(updates(4), needsAttention = false))),
        listOf(ofBirch, ofOak, ofWillow),
        updates(),
    )
}
