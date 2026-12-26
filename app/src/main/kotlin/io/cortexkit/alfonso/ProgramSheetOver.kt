package io.cortexkit.alfonso

import android.content.ActivityNotFoundException
import android.content.Intent
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.core.net.toUri
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnPrograms
import io.cortexkit.alfonso.bridge.programs.Button
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.settings.ProgramSheet
import io.cortexkit.alfonso.words.ProgramWords

/**
 * The sheet about one program, over whichever form or panel asked for it. What lies underneath stays open and as it was:
 * nothing closes the form of a hire, the sheet of a move or the panel of a creature, so typed words and chosen rows stay.
 */
@Composable
internal fun ProgramSheetOver(program: ProgramPlace?, core: Core, open: OpenPages, navigator: Navigator) {
    if (program == null) return
    val its = remember(program) { programSheetNeed(program) }
    AtFeature(core, open, its, core.pages.programs) { page, does ->
        val content = page?.page
        val sheet = content?.sheet
        if (page != null && content != null && sheet == null) {
            // The core closed the sheet itself. Closing our own state too keeps "back" from landing on nothing.
            LaunchedEffect(content) { navigator.closeProgram() }
        }
        if (sheet == null) return@AtFeature
        val computer = remember(content.computers, sheet.computer) { content.computers.firstOrNull { it.first == sheet.computer }?.second }
        val activity = LocalActivity.current
        ProgramSheet(
            sheet, ProgramWords(computer),
            { button ->
                does(Input.Programs(OnPrograms.Press(sheet.id, button)))
                // Closing the feature closes its sheet in the core as well, and frees the form below at once.
                if (button == Button.Close || button == Button.NotNow || button == Button.Done) navigator.closeProgram()
            },
            { address ->
                if (activity != null) try {
                    activity.startActivity(Intent(Intent.ACTION_VIEW, address.toUri()))
                } catch (_: ActivityNotFoundException) {
                    // A phone without a browser has no page for the terms; the sheet stays as it is.
                }
            },
        )
    }
}
