package io.cortexkit.alfonso.words

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory

class AppLanguageTest {
    @Test
    fun `each language table names the language it uses`() {
        val standard = File(System.getProperty("alfonso.sentences")!!).parentFile
        assertEquals(listOf("en"), markers(standard))
        for (folder in checkNotNull(standard.parentFile.listFiles())) {
            val qualifier = folder.name.removePrefix("values-").substringBefore('-')
            if (!folder.isDirectory || !folder.name.startsWith("values-")) continue
            val language = when {
                qualifier.startsWith("b+") -> qualifier.removePrefix("b+").replace('+', '-')
                qualifier.matches(Regex("[a-z]{2,3}")) && qualifier != "car" -> qualifier
                else -> continue
            }
            assertEquals(folder.name, listOf(language), markers(folder))
        }
    }

    private fun markers(folder: File): List<String> {
        val files = folder.listFiles { file -> file.extension == "xml" }
        assertNotNull(folder.name, files)
        val parser = DocumentBuilderFactory.newInstance().newDocumentBuilder()
        return files.orEmpty().flatMap { file ->
            val strings = parser.parse(file).getElementsByTagName("string")
            (0 until strings.length).mapNotNull { index ->
                val node = strings.item(index)
                node.textContent.takeIf { node.attributes.getNamedItem("name")?.nodeValue == "app_language" }
            }
        }
    }
}
