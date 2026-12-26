package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.leave

/**
 * What the paired computers offer. **A way to a part of the app is drawn only when this has the part,** so that nobody taps on something and reads
 * there that it isn't offered. A page that somebody reaches all the same opens as always and says itself what it can't read.
 *
 * @property paired all paired computers.
 * @property lacks what some of them have said that they don't offer. One that isn't in it has everything, or hasn't said yet.
 */
@Immutable
data class Offers(private val paired: List<ComputerKey>, private val lacks: List<Lacks>) {
    /** For what is about all computers, such as an entry of the menu: one that has it is enough. */
    fun has(part: AppPart): Boolean = lacks.leave(part, paired)

    /** For what is about one computer. @param computer null when nobody knows which one it is, and that's never a no. */
    fun has(part: AppPart, computer: ComputerKey?): Boolean = computer == null || lacks.leave(part, computer)

    companion object {
        /** As long as nobody has said anything. */
        val Everything = Offers(emptyList(), emptyList())
    }
}

/**
 * What is offered now. `app/` fills it once, around everything, with another object only when something in it has changed. Without anybody who fills
 * it, as in a test, everything is offered.
 */
val LocalOffers = staticCompositionLocalOf { Offers.Everything }

/**
 * What was offered when this page or menu came. **A page asks this one,** because no row and no tab may go away under a finger that is on its way there:
 * what isn't offered any more is gone the next time that the page is opened.
 *
 * @param about for something that stays while it shows one after the other, such as the details of each Fonso: another one is looked up anew.
 */
@Composable
fun rememberOffers(about: Any? = null): Offers {
    val now = LocalOffers.current
    return remember(about) { now }
}

/**
 * The same for a page that is made before somebody sees it and stays when they leave, such as those beside the board. As long as nobody sees it, it
 * follows, and then it keeps what it had.
 */
@Composable
fun rememberOffersWhile(isSeen: Boolean): Offers {
    val now = LocalOffers.current
    // Not a state: whoever asks is drawn anew for both reasons already.
    val held = remember { arrayOf(now) }
    if (!isSeen) held[0] = now
    return held[0]
}
