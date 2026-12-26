package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PairedRow
import java.util.Locale

// What stands in a sentence where a name isn't known: "the computer", "the Fonso". Most of them have two forms, because they can
// also be the first words of a sentence.

/** The name of a computer as it stands by itself. Two with the same name have a mark behind it. */
fun computerName(computer: ComputerName?): Sentence = computer.named()?.let { say(R.string.name_alone, it) } ?: say(R.string.computers_none_name)

/** The name of a Fonso as it stands by itself. */
fun fonsoName(name: String?): Sentence = nameOf(name)?.let { say(R.string.name_alone, it) } ?: say(R.string.fonso)

/** The name of a paired computer, for the codes that have only its key. Null when it isn't paired any more. */
fun List<PairedRow>.nameOf(computer: io.cortexkit.alfonso.bridge.ComputerKey): ComputerName? = find { it.key == computer }?.name

internal fun ComputerName?.named(): Filling? {
    val name = nameOf(this?.name) ?: return null
    val mark = nameOf(this?.mark) ?: return name
    return words(R.string.computer_marked, name, mark)
}

internal fun ComputerName?.inside(): Filling = named() ?: words(R.string.the_computer)
internal fun ComputerName?.first(): Filling = named() ?: words(R.string.the_computer_first)

/** The Fonso that a page is about. */
internal fun theFonso(name: String?): Filling = nameOf(name) ?: words(R.string.the_fonso)
internal fun theFonsoFirst(name: String?): Filling = nameOf(name) ?: words(R.string.the_fonso_first)
internal fun aFonso(name: String?): Filling = nameOf(name) ?: words(R.string.a_fonso)
internal fun aFonsoFirst(name: String?): Filling = nameOf(name) ?: words(R.string.a_fonso_first)

/** Display names for providers the app can name even when their model list isn't available. */
internal fun knownProviderName(id: String?): Filling.Name? = when (id?.lowercase(Locale.ROOT)) {
    "anthropic" -> Filling.Name("Anthropic")
    "openai" -> Filling.Name("OpenAI")
    else -> null
}
