// Made by rust/phone-mirror from rust/phone-all/src/run.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.run.Shown
import io.cortexkit.alfonso.bridge.run.Stands

/** Which run the page is about. */
data class OpenRun(
    /** The computer that has it. */
    val computer: ComputerKey,
    /** Its id there: that of a row in the list of work whose kind is a consult or a campaign. */
    val run: String,
    /** The Fonso that has started it, one of the person's AI partners, if the place that opens the page knows it. */
    val fonso: FonsoId?,
    /** The size of the person's text in percent. It's here, too, so that the first picture is arranged only once. */
    val text: Long,
)

/** What the person does on the page. */
sealed interface OnRun {
    /** Whether a finger is on the picture. */
    data class Finger(val on: Boolean) : OnRun

    /** Their text has another size now, in percent. */
    data class TextSize(val percent: Long) : OnRun
}

/**
 * The page.
 *
 * What a screen has to know in the frame in which it draws, it finds in the picture itself: whether "What's running" is
 * offered in [Picture.whatsRunning][io.cortexkit.alfonso.bridge.run.Picture.whatsRunning], and what is in sight by the
 * places of its parts.
 */
data class RunPage(
    /** The computer that has the run. `null` when it isn't paired any more. */
    val computer: RunsOn?,
    /** The Fonso that has started it. `null` when nobody knows it. */
    val by: StartedBy?,
    /** How well what is shown is known. */
    val stands: Stands,
    /** The run. It's the same piece as before as long as nothing in it has changed. */
    val shown: Shown?,
)

/** The computer of a run. */
data class RunsOn(
    /** Its name. */
    val name: ComputerName,
    /** Whether it answers. */
    val reach: Reach,
)

/** The Fonso that has started a run. */
data class StartedBy(
    /** Its id. */
    val id: FonsoId,
    /** Its name, if some computer has said it. */
    val name: String?,
    /** Its face, in the size of the rows. */
    val face: Face,
)
