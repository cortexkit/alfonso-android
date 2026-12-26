package io.cortexkit.alfonso.ui

import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Test

class StepsCardTest : ScreenTest() {
    @Test
    fun marks() = looks("steps-card", Display.all) {
        StepsCard(listOf(
            StepLine(own("Read the catalogue"), StepMark.Done, own("Done")),
            StepLine(own("Check the workspace"), StepMark.Running, own("Running")),
            StepLine(own("Start the chat"), StepMark.Failed, own("Failed"), own("The computer could not start a chat in this workspace.")),
            StepLine(own("Wait for studio"), StepMark.Held, own("Waiting"), own("It isn’t connected, and Juniper can’t answer until it is.")),
            StepLine(own("Tell Juniper"), StepMark.Waiting, own("Not started yet")),
        ))
    }
}
