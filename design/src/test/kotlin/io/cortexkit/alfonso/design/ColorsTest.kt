package io.cortexkit.alfonso.design

import java.io.File
import java.util.Locale
import javax.xml.parsers.DocumentBuilderFactory
import kotlin.math.pow
import org.junit.Assert.assertEquals
import org.junit.Test

class ColorsTest {
    /** Android quietly takes the light color when the dark one is missing, and lint doesn't notice either. */
    @Test
    fun everyColorHasALightAndADarkOne() {
        assertEquals(colorsIn("values"), colorsIn("values-night"))
    }

    /**
     * Whether everybody can read it. The dark look has at least 4.5 to 1 for each text and 3 to 1 for signs. In the light one the times
     * and hints ([faint]) and the amber words are fainter on purpose, so only the others are counted there.
     */
    @Test
    fun everyTextCanBeReadOnItsGround() {
        val grounds = listOf("paper", "card", "reply", "wash", "bubble", "chosen")
        val dark = listOf("ink", "soft", "amber", "link").flatMap { text -> grounds.map { Triple(text, it, 4.5) } } +
            listOf("faint", "brick", "moss").flatMap { text -> listOf("paper", "card").map { Triple(text, it, 4.5) } } +
            listOf(Triple("brick", "wash", 4.5), Triple("on_button", "button", 4.5), Triple("on_badge", "brick", 4.5), Triple("on_badge", "amber", 4.5)) +
            listOf("faint", "brick", "moss").flatMap { sign -> grounds.map { Triple(sign, it, 3.0) } }
        val light = listOf("ink", "soft").flatMap { text -> grounds.map { Triple(text, it, 4.5) } } +
            listOf("brick", "link").flatMap { text -> listOf("paper", "card").map { Triple(text, it, 4.5) } } +
            listOf(Triple("on_button", "button", 4.5), Triple("on_badge", "brick", 4.5), Triple("on_badge", "amber", 3.0)) +
            listOf("amber", "moss").flatMap { sign -> grounds.map { Triple(sign, it, 3.0) } }
        val code = valuesIn("values").keys.filter { it.startsWith("code_") }.map { Triple(it, "bubble", 4.5) }
        assertEquals("one color for each ink", 16, code.size)
        val weak = weak("values", light + code) + weak("values-night", dark + code)
        assertEquals("", weak.joinToString("\n"))
    }

    private fun weak(folder: String, pairs: List<Triple<String, String, Double>>): List<String> {
        val colors = valuesIn(folder)
        return pairs.mapNotNull { (front, ground, least) ->
            val contrast = contrast(colors.getValue(front), colors.getValue(ground))
            if (contrast >= least) null else "$folder: $front on $ground has %.2f to 1, and not $least".format(Locale.ROOT, contrast)
        }
    }

    /** As the web's rules for everybody (WCAG 2) count it. */
    private fun contrast(a: Int, b: Int): Double {
        val (dark, light) = listOf(brightness(a), brightness(b)).sorted()
        return (light + 0.05) / (dark + 0.05)
    }

    private fun brightness(color: Int): Double {
        fun part(shift: Int): Double = ((color shr shift and 255) / 255.0).let { if (it <= 0.04045) it / 12.92 else ((it + 0.055) / 1.055).pow(2.4) }
        return 0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
    }

    private fun colorsIn(folder: String): List<String> = valuesIn(folder).keys.sorted()

    private fun valuesIn(folder: String): Map<String, Int> {
        val colors = DocumentBuilderFactory.newInstance().newDocumentBuilder()
            .parse(File("src/main/res/$folder/colors.xml"))
            .getElementsByTagName("color")
        return List(colors.length) { colors.item(it) }
            .associate { it.attributes.getNamedItem("name").nodeValue to it.textContent.removePrefix("#").toLong(16).toInt() }
    }
}
