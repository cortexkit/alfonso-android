package io.cortexkit.alfonso.step

import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.StepNews
import io.cortexkit.alfonso.bridge.chat.Call
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.DetailState
import io.cortexkit.alfonso.bridge.chat.FileChange
import io.cortexkit.alfonso.bridge.chat.First
import io.cortexkit.alfonso.bridge.chat.Origin
import io.cortexkit.alfonso.bridge.chat.Printing
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.Step
import io.cortexkit.alfonso.bridge.chat.StepPage
import io.cortexkit.alfonso.bridge.chat.Whole
import io.cortexkit.alfonso.bridge.display.Below
import io.cortexkit.alfonso.bridge.display.Form
import io.cortexkit.alfonso.bridge.shells.Changed
import io.cortexkit.alfonso.bridge.shells.Head
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.Text
import io.cortexkit.alfonso.bridge.shells.TextId
import io.cortexkit.alfonso.bridge.shells.What

/** The steps of the approved pictures, and everything that the other tests change in them. The moment is that of every picture. */
internal object Samples {
    const val NOW = 1_798_034_760_000L

    fun row(title: String, detail: String = "", state: CallState = CallState.Over, took: String = "", began: Long = NOW - 60_000, failed: Boolean = false, sign: Sign = Sign.Terminal) =
        Call(sign, title, detail, false, false, state, failed, unanswered = false, false, null, took, began, Form(Below.Nothing), null, "call")

    /** A text with these lines, by its number on the page. */
    class Its(val text: Text, val lines: List<StepLine>)

    fun text(number: Long, id: TextId, vararg lines: String, first: Long = 1) = text(number, id, lines.mapIndexed { at, line -> StepLine(first + at, line, 0, What.Plain) })

    fun text(number: Long, id: TextId, lines: List<StepLine>, first: Long = lines.firstOrNull()?.number ?: 1, count: Long = lines.size.toLong()): Its {
        val whole = lines.singleOrNull()?.takeIf { it.what == What.Plain && it.missing == 0L && count == 1L }?.text
        return Its(Text(id, number, first, count, lines.sumOf { it.text.length + 1L }, whole), if (whole == null) lines else emptyList())
    }

    fun step(
        row: Call, first: First, output: Printing? = null, whole: Whole = Whole.Here, place: Pair<Long, Long>? = 12L to 14L, isShortened: Boolean = false, size: Long? = null,
        page: StepPage = StepPage.Plain, call: String = "call", end: io.cortexkit.alfonso.bridge.shells.End? = null, detail: DetailState = DetailState.None,
    ) = Step(
        call, place, place != null && place.first > 1, place != null && place.first < place.second, "bash", row, whole, first, isShortened, output, size, end, emptyList(), emptyList(), page, detail, emptyList(),
    )

    fun shown(step: Step, vararg texts: Its, file: CopyIs = CopyIs.None) =
        ShownStep("1 1", StepNews(1, true, step, emptyList(), emptyList(), emptyList(), null, file)) { text -> texts.find { it.text.number == text.number }?.lines.orEmpty() }

    val command = text(1, TextId.Command, "pdfinfo -box handout.pdf")
    val printed = text(
        2, TextId.Output, "Title:          Harbour walk", "Producer:       Typst 0.14", "CreationDate:   Wed Dec 23 2026", "Pages:          2", "Encrypted:      no", "Page size:      420 x 595 pts (A5)",
        "MediaBox:       0.00 0.00 420 595", "CropBox:        0.00 0.00 420 595", "BleedBox:       0.00 0.00 420 595",
    )

    val running = shown(
        step(
            row("Check the page size", "pdfinfo", CallState.Runs, began = NOW - 12_000), First.Command(command.text, "harbour-walk", text(3, TextId.About, "Check the page size").text),
            Printing(printed.text, Origin.Running, 0, false, 0), Whole.NotStored, 12L to 12L,
        ),
        command, printed,
    )

    private fun head(nth: Long, line: Long, added: Long, removed: Long) = What.Head(Head(nth to 2, "harbour-walk/print/handout.md", null, Changed.Changed, line, null, true, added, removed))

    private val changed = text(
        1, TextId.Change,
        listOf(
            "" to head(1, 8, 1, 1), "# Harbour walk" to What.Same(7, 7), "The walk takes an hour." to What.Gone(8), "The upper path takes 35 minutes." to What.New(8), "" to What.Same(9, 9),
            "" to head(2, 21, 2, 0), "## The ramp" to What.Same(20, 20), "8 m long, with a rail on" to What.New(21), "the side of the water." to What.New(22),
        ).mapIndexed { at, (line, what) -> StepLine(at + 1L, line, 0, what) },
    )

    val change = shown(
        step(
            row("handout.md", "harbour-walk/print", CallState.Changed(3, 1), "0.2 s", sign = Sign.Pencil), First.Change(FileChange("harbour-walk/print/handout.md", 1, 2, 3, 1, changed.text)), place = 11L to 12L,
        ),
        changed,
    )
}
