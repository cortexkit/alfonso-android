package io.cortexkit.alfonso.settings

import android.util.JsonReader
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import java.io.InputStream

/** The licenses of everything that is in the app. */
sealed interface LicensesFacts {
    data class There(val libraries: List<Library>) : LicensesFacts
    data object Failed : LicensesFacts
}

/** @property license its short name, and [texts] what it says, with the notices of the library's makers. */
data class Library(val name: String, val version: String, val license: String, val texts: List<LicenseText>)

/** @property paragraphs a license can be as long as a small book, and a page only makes the part of it that is seen. */
data class LicenseText(val paragraphs: List<String>)

/** @param licenses null while they are read. */
@Composable
fun LicensesScreen(licenses: LicensesFacts?, back: () -> Unit) {
    var opened by rememberSaveable { mutableStateOf<Int?>(null) }
    val libraries = (licenses as? LicensesFacts.There)?.libraries.orEmpty()
    val one = opened?.let(libraries::getOrNull)
    if (one != null) {
        val closes = { opened = null }
        BackHandler(onBack = closes)
        return LicensePage(one, closes)
    }
    Page(say(R.string.set_licenses), back, say(R.string.page_back), hasCome = licenses != null) {
        if (licenses == LicensesFacts.Failed) item("failed") { Card { Paragraph(say(R.string.lic_failed)) } }
        if (libraries.isEmpty()) return@Page
        note(say(R.string.lic_text))
        rowsCard(libraries.indices.toList(), { it }) { at ->
            val library = libraries[at]
            Row(exact(library.name), own("${library.version} · ${library.license}"), end = End.Arrow, onTap = { opened = at })
        }
    }
}

@Composable
private fun LicensePage(library: Library, back: () -> Unit) = Page(exact(library.name), back, say(R.string.page_back)) {
    item("version") { Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(own("${library.version} · ${library.license}"), Letters.Meta, Tone.Soft) } }
    library.texts.forEachIndexed { text, one ->
        one.paragraphs.forEachIndexed { at, paragraph ->
            item("$text $at") {
                Box(Modifier.padding(start = 22.dp, end = 22.dp, top = if (at == 0 && text > 0) 24.dp else 0.dp, bottom = 10.dp)) { Paragraph(own(paragraph), Letters.Small, Tone.Ink) }
            }
        }
    }
}

/** Reads what scripts/licenses.py has written. It's nearly two megabytes, so not on the main thread. */
fun readLicenses(file: InputStream): LicensesFacts = try {
    val named = ArrayList<Pair<Library, List<Int>>>()
    var texts = emptyList<LicenseText>()
    JsonReader(file.bufferedReader()).use { json ->
        json.members { member ->
            when (member) {
                "libraries" -> json.items { named += json.library() }
                "texts" -> texts = buildList { json.items { add(LicenseText(json.nextString().split(EMPTY_LINE).map(String::trim).filter(String::isNotEmpty))) } }
                else -> json.skipValue()
            }
        }
    }
    LicensesFacts.There(named.map { (library, its) -> library.copy(texts = its.map(texts::get)) })
} catch (_: Exception) {
    // Whatever is wrong with the file, the page can only say that there are none to see.
    LicensesFacts.Failed
}

private fun JsonReader.library(): Pair<Library, List<Int>> {
    var library = Library("", "", "", emptyList())
    val texts = ArrayList<Int>()
    members { member ->
        when (member) {
            "name" -> library = library.copy(name = nextString())
            "version" -> library = library.copy(version = nextString())
            "license" -> library = library.copy(license = nextString())
            "texts" -> items { texts += nextInt() }
            else -> skipValue()
        }
    }
    return library to texts
}

private inline fun JsonReader.members(each: (String) -> Unit) {
    beginObject()
    while (hasNext()) each(nextName())
    endObject()
}

private inline fun JsonReader.items(each: () -> Unit) {
    beginArray()
    while (hasNext()) each()
    endArray()
}

private val EMPTY_LINE = Regex("\\n\\s*\\n")
