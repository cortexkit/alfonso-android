package io.cortexkit.alfonso.exchange

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class GivenByAppTest {
    private val fox = from("fox")
    private val owl = from("owl")

    private fun things(given: GivenByApp): Pair<List<String>, List<Address>> = (given.toSend() as ToSend.Things).let { it.words.all to it.files }

    @Test
    fun `everything counts once, whether it stands in one place or in both`() {
        val both = GivenByApp("image/*", null, listOf("Look"), listOf(fox, owl, fox), textsOfClip = listOf("Look"), filesOfClip = listOf(fox, owl))
        assertEquals(listOf("Look") to listOf(fox, owl), things(both))
        val onlyInClip = GivenByApp("image/*", null, emptyList(), emptyList(), textsOfClip = listOf("Look"), filesOfClip = listOf(owl))
        assertEquals(listOf("Look") to listOf(owl), things(onlyInClip))
    }

    @Test
    fun `at most four files, and one that is named twice is one`() {
        val five = (1..5).map { from("$it") }
        assertEquals(ToSend.TooMany(arePhotos = true), GivenByApp("IMAGE/png", null, emptyList(), five).toSend())
        assertEquals(ToSend.TooMany(arePhotos = false), GivenByApp(null, null, emptyList(), five).toSend())
        assertEquals(five.take(4), things(GivenByApp(null, null, emptyList(), five.take(4) + five[0])).second)
    }

    @Test
    fun `a title alone is nothing`() {
        assertEquals(ToSend.Nothing, GivenByApp("text/plain", "A title", listOf("\n "), emptyList()).toSend())
    }

    @Test
    fun `only addresses of other apps are from outside`() {
        fun of(scheme: String?, authority: String?) = Address("any", scheme, authority).isFromOutside(OUR_PACKAGE)
        assertTrue(of("content", "media"))
        assertTrue(of("content", "10@com.example.files"))
        // Nobody else can have it, but it isn't ours either.
        assertTrue(of("content", "io.cortexkit.alfonsoother.files"))
        for (authority in listOf(OUR_PACKAGE, "$OUR_PACKAGE.camera", "$OUR_PACKAGE.out", "0@$OUR_PACKAGE.page", "a@b@$OUR_PACKAGE.androidx-startup", "", "@", null)) {
            assertFalse("$authority", of("content", authority))
        }
        for (scheme in listOf("file", "http", "CONTENT", "android.resource", "", null)) assertFalse("$scheme", of(scheme, "media"))
    }
}
