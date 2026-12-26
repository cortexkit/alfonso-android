@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.catalog

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.OnProject
import io.cortexkit.alfonso.bridge.features.ProjectPage
import io.cortexkit.alfonso.bridge.project.Choice
import io.cortexkit.alfonso.bridge.project.DefaultPack
import io.cortexkit.alfonso.bridge.project.Ending
import io.cortexkit.alfonso.bridge.project.FactOfDefaultPack
import io.cortexkit.alfonso.bridge.project.FactOfFolders
import io.cortexkit.alfonso.bridge.project.FactOfListOfMember
import io.cortexkit.alfonso.bridge.project.FactOfMaybeKind
import io.cortexkit.alfonso.bridge.project.FactOfPackNow
import io.cortexkit.alfonso.bridge.project.Folders
import io.cortexkit.alfonso.bridge.project.Kind
import io.cortexkit.alfonso.bridge.project.Mark
import io.cortexkit.alfonso.bridge.project.Meaning
import io.cortexkit.alfonso.bridge.project.Member
import io.cortexkit.alfonso.bridge.project.Origin
import io.cortexkit.alfonso.bridge.project.Outside
import io.cortexkit.alfonso.bridge.project.Pack
import io.cortexkit.alfonso.bridge.project.PackId
import io.cortexkit.alfonso.bridge.project.PackNow
import io.cortexkit.alfonso.bridge.project.PackStatus
import io.cortexkit.alfonso.bridge.project.Page
import io.cortexkit.alfonso.bridge.project.Question
import io.cortexkit.alfonso.bridge.project.QuestionId
import io.cortexkit.alfonso.bridge.project.Refusal
import io.cortexkit.alfonso.bridge.project.Step
import io.cortexkit.alfonso.bridge.project.Subject
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

/** The page of one project, and the change of its kind or its memory pack. */
class ProjectTest : ScreenTest() {
    private val software = Kind("software", "Software", null)
    private val writing = Kind("writing", "Writing", null)
    private val engineering = Pack(PackId("@cortexkit/memory-swe", "2.1.0"), "Software engineering", null, Mark.Certified)
    private val general = Pack(PackId("@cortexkit/memory-general", "1.4.0"), "General memory", null, Mark.Certified)

    private val harbour = Page(
        "studio", "Harbour walk", false, FactOfFolders.Is(Folders(listOf("/Users/mila/harbour-walk", "/Users/mila/maps"), false)),
        FactOfListOfMember.Is(listOf(Member(FonsoId("agent_juniper"), "Juniper", true), Member(FonsoId("agent_wren"), "Wren", false))), FactOfMaybeKind.Is(software),
        FactOfPackNow.Is(PackNow.Chosen(engineering, PackStatus.Ready)), listOf(Choice(Subject.Kind(software), true), Choice(Subject.Kind(writing), false), Choice(Subject.Kind(null), false)),
        listOf(Choice(Subject.DefaultPack, false), Choice(Subject.Pack(engineering), true), Choice(Subject.Pack(general), false)), true, false, null, null,
    )

    /** Only the bridge makes one. A screen gives it back as it is. */
    private val id = QuestionId::class.java.getDeclaredMethod("box-impl", Long::class.javaPrimitiveType).apply { isAccessible = true }.invoke(null, 5L) as QuestionId
    private val question = Question(id, Subject.Pack(general), Meaning.Uses(general, Origin.Chosen, Outside.Memories(214)))

    private fun screen(page: Page?, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit =
        { ProjectScreen(page?.let { ProjectPage(it, null, emptyList()) }, Means.Fingerprint, { heard += it }, { heard += it }) { heard += "back" } }

    @Test fun project() = looks("157-project", Display.all, content = screen(harbour))
    @Test fun question() = looks("158-pack", Display.all, content = screen(harbour.copy(step = Step.Ask(question))))

    @Test
    fun `how a project stands`() {
        looks("157-reading", content = screen(harbour.copy(name = null, folders = FactOfFolders.Reading, members = FactOfListOfMember.Reading, kind = FactOfMaybeKind.Reading, pack = FactOfPackNow.Reading, kinds = null, packs = null)))
        looks("157-gone", content = screen(harbour.copy(isGone = true)))
        looks(
            "157-cant-read",
            content = screen(harbour.copy(folders = FactOfFolders.CantRead(null), members = FactOfListOfMember.CantRead(null), kind = FactOfMaybeKind.CantRead(null), pack = FactOfPackNow.CantRead(null), kinds = null, packs = null)),
        )
        looks(
            "157-default",
            content = screen(harbour.copy(pack = FactOfPackNow.Is(PackNow.Default(FactOfDefaultPack.Is(DefaultPack.Pack(general, Origin.KindDefault)))), kinds = null, packs = null, onlyAtTheComputer = true)),
        )
        looks("157-back", content = screen(harbour.copy(back = Subject.Pack(general), step = Step.Ended(Subject.Pack(engineering), Ending.Saved))))
    }

    @Test
    fun `how a change stands`() {
        looks("158-checking", content = screen(harbour.copy(step = Step.Checking(Subject.Pack(general)))))
        looks("158-cant-check", content = screen(harbour.copy(step = Step.CantCheck(Subject.Pack(general)))))
        looks("158-sending", content = screen(harbour.copy(step = Step.Sending(question))))
        looks("158-not-known", content = screen(harbour.copy(step = Step.NotKnown(question, false))))
        looks("158-refused", content = screen(harbour.copy(step = Step.Ended(Subject.Pack(general), Ending.Refused(Refusal.PublisherNotTrusted, "x")))))
        looks("158-stops", content = screen(harbour.copy(step = Step.Ask(question.copy(subject = Subject.Kind(null), meaning = Meaning.StopsSaving(12))))))
    }

    @Test
    fun `the packs to choose from`() = looks("157-packs", before = {
        onNodeWithText("Memory pack", substring = true).performTouchInput { click() }
        waitForIdle()
    }, content = screen(harbour))

    @Test
    fun `what a tap does`() {
        val heard = ArrayList<Any>()
        screen(screen(harbour, heard)) {
            onNodeWithText("Wren", substring = true).performTouchInput { click() }
            onNodeWithText("Memory pack", substring = true).performTouchInput { click() }
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("General memory", substring = true).performTouchInput { click() }
            assertEquals(listOf<Any>(FonsoId("agent_wren"), OnProject.Choose(Subject.Pack(general))), heard)
        }
        heard.clear()
        screen(screen(harbour.copy(step = Step.Ask(question)), heard)) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Use it with your fingerprint").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf<Any>(OnProject.Confirm(id), OnProject.Dismiss), heard)
        }
    }
}
