package io.cortexkit.alfonso.step

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.StepNews
import io.cortexkit.alfonso.bridge.StepPage
import io.cortexkit.alfonso.bridge.display.Opens
import io.cortexkit.alfonso.bridge.shells.StepLine
import io.cortexkit.alfonso.bridge.shells.Text
import io.cortexkit.alfonso.bridge.words.Target

// What goes into the page of a step and comes out of it.

/**
 * One step of the work, as the core says it.
 *
 * @property opening names this one time that the sheet was opened. Another tap on a step gives another name, and so does a new core. Scrolling and
 *   whatever else the person has done on the sheet counts only for one of them.
 * @param lines the lines of a text that have come, see [StepPage.linesOf].
 */
@Immutable
class ShownStep(val opening: String, val news: StepNews, private val lines: (Text) -> List<StepLine>) {
    val step get() = news.step

    fun linesOf(text: Text): List<StepLine> = lines(text)
}

fun StepPage.shown() = ShownStep("$core $number", news, ::linesOf)

/**
 * What the page is told besides.
 *
 * @property tooLarge the text that was to be copied and is too large for it, by its number, and how many bytes it has. It can be shared as a file.
 * @property pictures where the small pictures of a call come from. Null when there are none.
 * @property opens whether this app has a page for such a thing. What has none isn't offered.
 */
@Immutable
data class AroundStep(val tooLarge: Pair<Long, Long>? = null, val pictures: StepPictures? = null, val opens: (Opens) -> Boolean = { true })

/** Where something on this page leads. It's what the app around it has to do. */
sealed interface ToStep {
    data object Close : ToStep

    /** A picture or a file that the call has given back. */
    data class Document(val document: OpenDocument) : ToStep

    /** A thing of the app that the page of a tool's maker names. */
    data class Thing(val opens: Opens) : ToStep

    /** A Fonso that is named in the words of a tool's page. */
    data class Fonso(val fonso: FonsoId) : ToStep

    /** An address in the words of a tool's page, for the browser through the question door. */
    data class Web(val target: Target.Web) : ToStep

    /** Not a place, but the clipboard: a text from the page of a tool. For the texts of the app's own page there's [io.cortexkit.alfonso.bridge.OnStep.Copy]. */
    data class Copies(val text: String) : ToStep
}
