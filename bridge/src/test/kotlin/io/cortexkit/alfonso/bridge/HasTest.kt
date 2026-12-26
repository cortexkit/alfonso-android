package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.join.Proof
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class HasTest {
    private val studio = ComputerKey("studio")
    private val home = ComputerKey("home-pc")

    private fun facts(computers: List<ComputerKey>, lacks: Map<ComputerKey, List<AppPart>> = emptyMap()): AppFacts {
        val batch = (FakeLibrary(FakePhone()).app(1) as Given.Batch).batch
        val rows = computers.map { PairedRow(it, ComputerName(it.text, null), Reach.Answering, 1, Proof.NotKnownYet, alerts = true) }
        return (batch.content as Content.App).facts.copy(computers = rows, lacks = lacks.map { Lacks(it.key, it.value) })
    }

    @Test
    fun `only a computer that has said so lacks a part`() {
        val facts = facts(listOf(studio, home), lacks = mapOf(studio to listOf(AppPart.Shells, AppPart.Move)))
        assertEquals(listOf(false, false, true), listOf(AppPart.Shells, AppPart.Move, AppPart.Rooms).map { facts.has(it, studio) })
        assertTrue("nobody knows yet what this one offers", facts.has(AppPart.Shells, home))
        assertTrue("one of them may have it", facts.has(AppPart.Shells))
    }

    @Test
    fun `the menu goes without what no paired computer has`() {
        val both = mapOf(studio to listOf(AppPart.Rooms), home to listOf(AppPart.Rooms, AppPart.Quotas))
        assertFalse(facts(listOf(studio, home), lacks = both).has(AppPart.Rooms))
        assertTrue(facts(listOf(studio, home), lacks = both).has(AppPart.Quotas))
        assertTrue("a phone without a computer shows everything", facts(emptyList()).has(AppPart.Rooms))
    }
}
