package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.notices.Attachment
import io.cortexkit.alfonso.bridge.notices.LeadsTo
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AsksTest {
    @Test
    fun `a file of a notice is read as the Fonso that has sent it, and an address of the web is no document`() {
        val a = ComputerKey("a")
        fun leads(to: LeadsTo) = documentOf(Attachment("Offer", to, null)) as OpenDocument.Linked?
        val file = leads(LeadsTo.File(a, FonsoId("moss"), "offer.pdf"))!!
        assertEquals(LinkIn.Board(FonsoId("moss")), file.from)
        assertEquals(Opens.Document(Source.File(a, "offer.pdf"), null, null, "Offer"), file.link)
        assertEquals("a program has no folder", LinkIn.Elsewhere, leads(LeadsTo.File(a, null, "/tmp/offer.pdf"))!!.from)
        assertEquals(Opens.Document(Source.Artifact(a, "art_1"), null, null, "Offer"), leads(LeadsTo.Artifact(a, "art_1"))!!.link)
        assertNull(leads(LeadsTo.Web("https://harbour-print.example")))
        assertNull(leads(LeadsTo.Nowhere))
    }

    private fun paired(key: String, name: String, mark: String? = null) = PairedRow(ComputerKey(key), ComputerName(name, mark), Reach.Answering, 1, Proof.Accepted, alerts = true)

    @Test
    fun `the form of a proposed hire opens on the computer that the question names`() {
        val all = listOf(paired("a", "studio", "3FA"), paired("b", "studio", "91C"), paired("c", "home-pc"))
        assertEquals(ComputerKey("b"), all.keyOf(ComputerName("studio", "91C")))
        assertEquals(ComputerKey("c"), all.keyOf(ComputerName("home-pc", null)))
        assertNull("nobody guesses between two", all.keyOf(ComputerName("studio", null)))
        assertNull("nobody guesses between three", all.keyOf(null))
        assertEquals("a single computer isn't named", ComputerKey("a"), all.take(1).keyOf(null))
    }
}
