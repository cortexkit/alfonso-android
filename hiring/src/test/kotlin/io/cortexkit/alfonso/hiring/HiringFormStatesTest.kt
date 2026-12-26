@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextReplacement
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.ReportsTo
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

class HiringFormStatesTest : ScreenTest() {
    @Test
    fun furtherDownTheForm() = looks("135-form-bottom", before = { onNode(hasScrollToIndexAction()).performScrollToIndex(9) }) {
        HiringForm(form, 19, emptyList(), {}, {}, {})
    }

    @Test
    fun picturesOfUnavailableFields() {
        for (why in NotYet.entries) {
            val blocked = form.form.copy(can = Allowed.No(why)).let {
                when (why) {
                    NotYet.NameMissing -> it.copy(name = it.name.copy(text = Words("")))
                    NotYet.NameTooLong -> it.copy(name = it.name.copy(text = Words("Letters from every harbour")))
                    NotYet.PurposeMissing -> it.copy(purpose = it.purpose.copy(text = Words("")))
                    NotYet.ModelMissing -> it.copy(model = null, models = emptyList())
                    NotYet.PictureMissing -> it.copy(hasPicture = false)
                    else -> it
                }
            }
            val page = form.copy(form = blocked, creature = if (blocked.hasPicture) form.creature else Face(null, null))
            looks("134-form-${why.name}") { HiringForm(page, 19, emptyList(), {}, {}, {}) }
        }
        for (read in ReadNow.entries.filter { it != ReadNow.Yes }) {
            val blocked = form.form.copy(can = Allowed.No(NotYet.ModelMissing), model = null, models = emptyList())
            looks("135-models-${read.name}", before = { onNode(hasScrollToIndexAction()).performScrollToIndex(9) }) {
                HiringForm(form.copy(form = blocked, models = read), 19, emptyList(), {}, {}, {})
            }
        }
    }

    @Test
    fun `a program that isn't there is why there's no model`() {
        val needs = ModelsWhy.Program(Line(studio, Program.ClaudeCode, Says.Missing, InstallKind.Install, null, null))
        val blocked = form.form.copy(can = Allowed.No(NotYet.ModelMissing), model = null, models = emptyList(), modelsEmpty = needs)
        looks("135-models-program", before = { onNode(hasScrollToIndexAction()).performScrollToIndex(9) }) { HiringForm(form.copy(form = blocked), 19, emptyList(), {}, {}, {}) }
    }

    @Test
    fun workspace() = looks("134-workspace") {
        val workspaceForm = form.form.copy(place = workspace, needsPurpose = false, reportsTo = ReportsTo(juniper.fonso, listOf(juniper)))
        HiringForm(form.copy(form = workspaceForm), 19, emptyList(), {}, {}, {})
    }

    @Test
    fun `typing returns the revision of the field the person edited`() {
        val heard = ArrayList<OnHiring>()
        screen({ HiringForm(form, 19, emptyList(), { heard += it }, {}, {}) }) {
            onNode(hasSetTextAction() and hasText("Harbour-letters")).performTextReplacement("Wren")
            waitForIdle()
            assertEquals(listOf(OnHiring.Typed(Field.Name, 5, Words("Wren"))), heard)
        }
    }
}
