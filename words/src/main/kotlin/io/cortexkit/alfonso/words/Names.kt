package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PairedRow
import java.util.Locale

/** The name of a computer as it stands by itself. Two with the same name have a mark behind it. */
fun computerName(computer: ComputerName?): Sentence =
    if (computer == null) say(R.string.computers_none_name) else say(R.string.name_alone, computer.calledComputer())

/** The name of a Fonso as it stands by itself. */
fun fonsoName(name: String?): Sentence =
    if (name == null) say(R.string.fonso) else say(R.string.name_alone, calledFonso(name))

/** The name of a paired computer, for the codes that have only its key. Null when it isn't paired any more. */
fun List<PairedRow>.nameOf(computer: io.cortexkit.alfonso.bridge.ComputerKey): ComputerName? = find { it.key == computer }?.name

internal fun ComputerName?.named(): Filling.Name? {
    val name = nameOf(this?.name) ?: return null
    val mark = nameOf(this?.mark) ?: return name
    return Filling.Name(name.text, mark.text)
}

/** Use for a computer whose identity is known, even when it has no visible name. */
internal fun ComputerName?.calledComputer(): Filling.Name = named() ?: Filling.Name(Filling.Name.Unnamed.Computer)

internal fun calledComputerName(name: String?, mark: String?): Filling.Name {
    val visible = nameOf(name)
    val suffix = nameOf(mark)?.text
    return if (visible == null) Filling.Name(Filling.Name.Unnamed.Computer, suffix) else Filling.Name(visible.text, suffix)
}

/** Use for a Fonso whose identity is known, even when it has no visible name. */
internal fun calledFonso(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Fonso)

internal fun calledRoom(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Room)
internal fun calledProgram(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Program)
internal fun calledProject(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Project)
internal fun calledWorkspace(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Workspace)
internal fun calledProvider(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Provider)
internal fun calledPersona(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Persona)
internal fun calledService(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Service)

/** Among those who have permissions: a Fonso that this phone knows nothing about, not one whose name is empty. */
internal fun calledUnknownFonso(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.UnknownFonso)

/** A person or a Fonso in a room of whom nobody has said a name. "Someone" stands at the place of the name everywhere. */
internal fun calledSomeone(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Person)
internal fun calledModel(name: String?): Filling.Name = nameOf(name) ?: Filling.Name(Filling.Name.Unnamed.Model)

/** A remote computer with no reported name can still be distinguished by the end of its id. */
internal fun reportedComputerMark(member: io.cortexkit.alfonso.bridge.MemberComputer?): Filling.Name? =
    member?.id?.removePrefix("fed-computer:")?.takeLast(8)?.let(::nameOf)

/** Display names for providers the app can name even when their model list isn't available. */
internal fun knownProviderName(id: String?): Filling.Name? = when (id?.lowercase(Locale.ROOT)) {
    "anthropic" -> Filling.Name("Anthropic")
    "openai" -> Filling.Name("OpenAI")
    else -> null
}
