package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OpenChat
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.OpenTranscript
import io.cortexkit.alfonso.bridge.chat.Aim
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.navigation.Where
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** How the frame in app/ opens a work's transcript and a program's sheet over the page that asked for it. */
class WorkAndProgramPagesTest {
    private val juniper = FonsoId("agent_juniper")

    /** Records each command that OpenPages sends, with the number its `Sends` gave back for it. */
    private inner class Recorder {
        val calls = ArrayList<Pair<Kind, Long>>()
        private var next = 0L
        val pages = OpenPages(
            { kind -> val id = ++next; calls += kind to id; id },
            { its -> Kind.Open(OpenPage.Chat(OpenChat(its.fonso, Aim.Usual))) },
            { p, f, s -> needsAtHome(p, f, s) }, { d -> needs(d) }, { a -> needsInBell(a) },
        )

        fun go(
            above: List<Destination> = emptyList(), pane: Pane = Pane.Chat, sheet: Sheet? = null, program: ProgramPlace? = null, fonso: FonsoId? = juniper,
        ): List<Pair<Kind, Long>> {
            calls.clear()
            pages.follows(Where(pane = pane, above = above, sheet = sheet, program = program), fonso)
            return calls.toList()
        }
    }

    @Test
    fun `a transcript opens on the core's chat page, comes back after a step that covered it, and back reopens the Fonso's chat`() {
        val r = Recorder()
        r.go()
        val work = OpenTranscript(ComputerKey("studio"), "opencode2", "ses_work", "Harbour map", juniper)
        val opened = r.go(listOf(Destination.WorkTranscript(work))).map { it.first }
        assertTrue(Kind.Open(OpenPage.Transcript(work)) in opened)
        assertEquals(OpenPage.Transcript(work), opened.mapNotNull { (it as? Kind.Open)?.page }.lastOrNull())

        // A step covers the transcript, as it covers a chat.
        r.go(listOf(Destination.WorkTranscript(work), Destination.Step(juniper, 4, "call_1")))
        val afterStep = r.go(listOf(Destination.WorkTranscript(work))).map { it.first }
        assertTrue("the transcript is opened again when the step closes", Kind.Open(OpenPage.Transcript(work)) in afterStep)

        // Back to the chat: only Show(View.Chat) would leave the transcript on it, so the chat itself is opened again.
        val backToChat = r.go(emptyList()).map { it.first }
        assertTrue(Kind.Open(OpenPage.Chat(OpenChat(juniper, Aim.Usual))) in backToChat)
    }

    @Test
    fun `a program sheet opens the programs feature on top of a form without closing the form, and closing it leaves the form as it was`() {
        val r = Recorder()
        val hiring = Destination.Hiring()
        val start = r.go(listOf(hiring), pane = Pane.Board, fonso = null)
        val hiringOpening = start.first { (kind, _) -> kind is Kind.Feature && (kind.what as? OnFeature.Open)?.page is Open.Hiring }.second

        val program = ProgramPlace(ComputerKey("studio"), Program.OpenCode)
        val withSheet = r.go(listOf(hiring), pane = Pane.Board, program = program, fonso = null)
        val kinds = withSheet.map { it.first }
        val programsOpenPair = withSheet.first { (kind, _) -> kind is Kind.Feature && (kind.what as? OnFeature.Open)?.page is Open.Programs }
        val programsOpening = programsOpenPair.second
        val programsOpen = (programsOpenPair.first as Kind.Feature).what as OnFeature.Open
        assertEquals(program.computer to program.program, (programsOpen.page as Open.Programs).openPrograms.sheet)

        // The form's feature was neither closed nor opened anew, and the sheet's feature is the one on top.
        assertTrue(kinds.none { it is Kind.Feature && it.what is OnFeature.Close })
        assertTrue(Kind.Feature(OnFeature.OnTop(programsOpening)) in kinds)

        val closed = r.go(listOf(hiring), pane = Pane.Board, program = null, fonso = null).map { it.first }
        assertTrue(Kind.Feature(OnFeature.Close(programsOpening)) in closed)
        assertTrue(Kind.Feature(OnFeature.OnTop(hiringOpening)) in closed)
        assertTrue(Kind.Feature(OnFeature.Close(hiringOpening)) !in closed)
        assertTrue(closed.none { it is Kind.Feature && (it.what as? OnFeature.Open)?.page is Open.Hiring })
    }

    @Test
    fun `a program sheet over the creature's panel doesn't touch the chat page in the core`() {
        val r = Recorder()
        r.go(sheet = Sheet.Creature)
        val program = ProgramPlace(ComputerKey("studio"), Program.ClaudeCode)
        val opened = r.go(pane = Pane.Chat, sheet = Sheet.Creature, program = program).map { it.first }
        assertTrue(opened.none { it is Kind.Open || it is Kind.Show })
        val closed = r.go(pane = Pane.Chat, sheet = Sheet.Creature, program = null).map { it.first }
        assertTrue(closed.none { it is Kind.Open || it is Kind.Show })
    }
}
