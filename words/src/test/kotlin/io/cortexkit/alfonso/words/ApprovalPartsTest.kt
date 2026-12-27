package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approvalwords.Moment
import io.cortexkit.alfonso.bridge.approvalwords.Part
import io.cortexkit.alfonso.bridge.approvalwords.Sentence as SharedSentence
import io.cortexkit.alfonso.bridge.approvalwords.Whose
import org.junit.Assert.assertEquals
import org.junit.Test
import java.time.Instant
import java.util.Locale

class ApprovalPartsTest {
    @Test fun `preserves the table's spaces money and quotes and localizes the whole number`() {
        val french = object : Texts() {
            override val languageLocale = Locale.FRANCE
            override fun string(resource: Int) = "%1\$s"
            override fun plural(resource: Int, count: Int) = error("not a plural")
            override fun decimal(number: Double) = error("not a decimal")
            override fun amount(amount: java.math.BigDecimal) = error("money is already written")
        }
        val parts = SharedSentence(listOf(Part.Name("\u2068مريم\u2069", Whose.Fonso("fonso-private")), Part.Words(":  “"),
            Part.Quoted("clip"), Part.Words("” #"), Part.Number(1234), Part.Words(" · "), Part.Money("$1.123456789")))
        assertEquals("\u2068مريم\u2069:  “clip” #1\u202f234 · $1.123456789", french.write(parts.applicationSentence()))
        assertEquals("fonso-private", parts.namedFonso())
    }

    @Test fun `Android isolates a right-to-left name not isolated by the table`() {
        val name = SharedSentence(listOf(Part.Words("By "), Part.Name("مريم", Whose.Thing), Part.Words(".")))
        assertEquals("By \u2068مريم\u2069.", Finished.write(name.applicationSentence()))
    }

    @Test fun `standalone refusal knows whether the vault was identified`() {
        val why = NotHere.VaultIsAway
        assertEquals("The computer can’t be reached.", Finished.text(OutsideApprovalWords.notHere(why, null, null)))
        assertEquals("Unnamed computer can’t be reached.", Finished.text(OutsideApprovalWords.notHere(why, ComputerName("", null), null)))
    }

    @Test fun `the two clock parts keep their own next change`() {
        val at = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
        val now = Instant.parse("2026-12-23T13:00:00Z").toEpochMilli()
        val real = Moment.At(at).words(utc, now)
        assertEquals("14:06", Finished.write(real.words))
        assertEquals(Instant.parse("2026-12-24T00:00:00Z").toEpochMilli(), real.changesAt)
        val left = Moment.Left(5_000).words(utc, 0)
        assertEquals("5 s", Finished.write(left.words))
        assertEquals(1_000L, left.changesAt)
    }
}
