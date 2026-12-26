// Made by rust/phone-mirror from rust/phone-wire/src/persona.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** A persona's display facts, separate from the id used to ask for it. */
data class PersonaInfo(
    /** What the computer calls the persona. The wire id never stands in for a title. */
    val title: String?,
    /** Where it comes from, when the computer says so. */
    val source: PersonaSource?,
)

/** A persona named by a configuration or details reply, with the revision and title it can establish. */
data class PersonaIdentity(
    /** What identifies it across the two replies. Never shown in place of a title. */
    val id: String,
    /** A catalog version or private persona digest, when reported. */
    val version: String?,
    /** What the computer calls it, when reported. */
    val title: String?,
)

/** Where a persona comes from. */
sealed interface PersonaSource {
    /** The computer includes the persona. */
    data object BuiltIn : PersonaSource

    /** The computer got it from a package. */
    data class Package(
        /** The name of the package. */
        val name: String,
        /** Its version, if the computer reports one. */
        val version: String?,
    ) : PersonaSource

    /** The computer says it comes from the workspace. */
    data object Workspace : PersonaSource
}
