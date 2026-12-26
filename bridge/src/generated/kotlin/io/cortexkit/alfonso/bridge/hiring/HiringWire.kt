// Made by rust/phone-mirror from rust/phone-hiring/src/wire.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

import io.cortexkit.alfonso.bridge.PersonaInfo

/** A persona that a computer knows. */
data class PersonaChoice(
    /** Its id. */
    val id: String,
    /** Its title. */
    val title: String,
    /** What it's for. */
    val description: String?,
    /** Where it comes from, when that is worth a line. */
    val from: From?,
    /** The computer's title and source, without the hiring list's display rules. */
    val info: PersonaInfo,
    /** A Fonso can be hired with it. */
    val canBeChosen: Boolean,
    /** The computer proposes it. */
    val isDefault: Boolean,
)

/** Where a persona comes from. */
sealed interface From {
    /** "Built in." */
    data object BuiltIn : From

    /** "From @example." For everything that isn't from CortexKit. */
    data class Publisher(
        /** The publisher's name. */
        val name: String,
    ) : From
}
