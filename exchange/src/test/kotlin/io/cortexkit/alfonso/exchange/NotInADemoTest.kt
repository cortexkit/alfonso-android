package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Shortcut
import io.cortexkit.alfonso.bridge.Stage
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test

class NotInADemoTest {
    private val all = listOf(Shortcut(FonsoId("Juniper"), "Juniper", Face(null, null)))

    private fun shown(isDemo: Boolean) = runBlocking { shortcutsOutside(flowOf(all), flowOf(isDemo)).first() }
    private fun stage(isDemo: Boolean) = runBlocking { stageOutside(flowOf(Stage.Ready), flowOf(isDemo)).first() }

    @Test
    fun `the Fonsos of a demo come onto no list of Android`() = assertEquals(listOf(all, emptyList<Shortcut>()), listOf(shown(false), shown(true)))

    @Test
    fun `nothing can be shared with them`() = assertEquals(listOf(Stage.Ready, Stage.SignedOut), listOf(stage(false), stage(true)))
}
