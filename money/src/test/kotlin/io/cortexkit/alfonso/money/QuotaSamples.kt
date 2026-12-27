package io.cortexkit.alfonso.money

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.features.OpenAccount
import io.cortexkit.alfonso.bridge.features.QuotasComputer
import io.cortexkit.alfonso.bridge.features.QuotasPage
import io.cortexkit.alfonso.bridge.quotas.AccountKey
import io.cortexkit.alfonso.bridge.quotas.AccountPage
import io.cortexkit.alfonso.bridge.quotas.AccountRow
import io.cortexkit.alfonso.bridge.quotas.Age
import io.cortexkit.alfonso.bridge.quotas.Button
import io.cortexkit.alfonso.bridge.quotas.Card
import io.cortexkit.alfonso.bridge.quotas.Limit
import io.cortexkit.alfonso.bridge.quotas.LimitName
import io.cortexkit.alfonso.bridge.quotas.Page
import io.cortexkit.alfonso.bridge.quotas.PageState
import io.cortexkit.alfonso.bridge.quotas.ResetRow
import io.cortexkit.alfonso.bridge.quotas.ResetUse
import io.cortexkit.alfonso.bridge.quotas.SavedResets
import io.cortexkit.alfonso.bridge.quotas.Shows
import io.cortexkit.alfonso.bridge.quotas.Standing
import io.cortexkit.alfonso.bridge.quotas.Tile
import io.cortexkit.alfonso.bridge.quotas.Together
import io.cortexkit.alfonso.bridge.quotas.Tone
import java.time.Instant

internal val studio = ComputerKey("studio")
internal val homePc = ComputerKey("home-pc")
internal const val mila = "mila@harbour.example"

internal fun at(date: String) = Instant.parse(date).toEpochMilli()

internal class QuotaSamples(now: Long) {
    // The picture's clock stands still. Keep countdowns off a unit boundary so they don't ask to update again one millisecond later.
    private val later = now + 30_000
    private val fiveHours = LimitName.Hours(5)
    private val week = LimitName.Week
    val chat = AccountKey.Shared("codex", mila, "mila")
    val claude = AccountKey.Shared("claude", mila, null)
    val chatRow = AccountRow(null, chat, mila, null, "Pro", Tone.Plenty, 2, Age.Fresh,
        listOf(Limit("five", fiveHours, 37.5, Tone.Plenty, later + 7_980_000), Limit("week", week, 10.0, Tone.Plenty, later + 518_400_000)), emptyList(), emptyList())
    private val claudeRow = AccountRow(null, claude, mila, null, "Max", Tone.Plenty, 0, Age.Fresh,
        listOf(Limit("five", fiveHours, 41.0, Tone.Plenty, later + 7_980_000), Limit("week", week, 88.0, Tone.Tight, later + 108_000_000)), emptyList(), emptyList())
    private val studioRow = claudeRow.copy(
        key = AccountKey.Shared("claude", "studio@harbour.example", null), name = "studio@harbour.example", plan = "Pro",
        limits = listOf(Limit("five", fiveHours, 7.0, Tone.Plenty, later + 14_520_000), Limit("week", week, 22.0, Tone.Plenty, later + 432_000_000)),
    )
    private val gemini = AccountRow(null, AccountKey.Shared("gemini", "wren@harbour.example", null), "wren@harbour.example", null, "Pro", Tone.Plenty, 0, Age.Fresh,
        listOf(Limit("day", LimitName.Day, 12.0, Tone.Plenty, later + 40_000_000)), emptyList(), emptyList())
    private val tiles = listOf(Tile("claude", "Claude", Shows.Limit(week, 0.12, Tone.Tight)), Tile("codex", "ChatGPT", Shows.Limit(fiveHours, 0.625, Tone.Plenty)),
        Tile("gemini", "Gemini", Shows.Limit(LimitName.Day, 0.88, Tone.Plenty)))
    private val cards = listOf(Card("claude", "Claude", listOf(Together(week, 2, 0.90, listOf(0.88, 0.22), Tone.Plenty)), listOf(claudeRow, studioRow), 2, 0),
        Card("codex", "ChatGPT", emptyList(), listOf(chatRow), 1, 0), Card("gemini", "Gemini", emptyList(), listOf(gemini), 1, 0))
    val computers = listOf(QuotasComputer(studio, ComputerName("studio", null)), QuotasComputer(homePc, ComputerName("home-pc", null)))
    val ready = QuotasPage(Page(PageState.Ready, tiles, cards, false, 0), null, computers)
    val resetRow = ResetRow(null, null, 2, null, Button.Hold, null)
    val resets = SavedResets(2, listOf(at("2027-01-12T12:00:00Z"), at("2027-02-02T12:00:00Z")), listOf(resetRow), ResetUse.ByHand)
    val detail = AccountPage(Standing.Here, "codex", "ChatGPT", chatRow, null, studio, now - 240_000, listOf(studio, homePc), resets)

    /** Nobody knows whether both keys belong to one account, so nothing stands there for both together. */
    val withKeys = run {
        fun row(id: String, name: String?, used: Double, tone: Tone) = AccountRow(null, AccountKey.SameKey("deepseek", id), name, null, null, tone, 0, Age.Fresh,
            listOf(Limit("hour", LimitName.Hours(1), used, tone, later + 2_400_000)), emptyList(), emptyList())
        val rows = listOf(row("a", null, 10.0, Tone.Plenty), row("b", "DeepSeek · server", 82.0, Tone.Tight))
        ready.copy(list = Page(PageState.Ready, listOf(Tile("deepseek", "DeepSeek", Shows.Limit(LimitName.Hours(1), 0.18, Tone.Tight))),
            listOf(Card("deepseek", "DeepSeek", emptyList(), rows, 0, 2)), false, 0))
    }

    fun withAccount(page: AccountPage? = detail) = ready.copy(open = OpenAccount(chat, page))
    fun withState(state: PageState) = QuotasPage(Page(state, emptyList(), emptyList(), false, 0), null, computers)
}
