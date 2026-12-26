package io.cortexkit.alfonso.ui

import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.R
import org.junit.Test

/** The cards of what waits for the person, and of what they have answered. */
class WaitsTest : ScreenTest() {
    @Test
    fun waits() = looks("waits", listOf(Display.Light, Display.Dark, Display.Large)) {
        Page(own("Needs you"), {}, say(R.string.page_back)) {
            item("approval") { ApprovalCard(own("Tally · home-pc"), own("Allow using the key for the printer’s website?"), {}, own("Expires in 9 min")) }
            item("blocking") { AskCard(own("What should the first page of the handout show?"), {}, own("12m"), listOf(CardMark(own("Blocking"), Tone.Brick))) }
            item("plain") { AskCard(own("May the ramp get its own picture?"), {}, own("1h")) }
            item("all") {
                AskCard(
                    own("Which paper should the sign be printed on?"), {}, own("3h"), listOf(CardMark(own("Parked for later")), CardMark(own("Hard to undo"), Tone.Amber)),
                    own("One of Moss’s workers"), own("Goes ahead in 3h"),
                )
            }
            item("unreadable") { AskCard(own("An ask this app can’t read"), null, own("5d"), why = own("This version of Alfonso can’t show the details.")) }
            item("closed") { ClosedAskCard(own("Which path should we recommend?"), own("The upper path"), own("You answered · Yesterday 17:20"), true, {}) }
            item("dismissed") { ClosedAskCard(own("Print the handout in color?"), null, own("Dismissed · Monday 09:12"), false, {}) }
        }
    }
}
