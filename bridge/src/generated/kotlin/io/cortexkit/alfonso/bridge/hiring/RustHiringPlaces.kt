// Made by rust/phone-mirror from rust/phone-hiring/src/places.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName

/** A row of the list. */
data class PlaceRow(
    /** The place. */
    val place: Place,
    /** The computer that would hire. */
    val computer: ComputerKey,
    /** Its name. */
    val computerName: ComputerName,
    /**
     * Whether it can be chosen. If not, it's a workspace without an allowed folder: "Set this workspace's folder on its
     * computer first."
     */
    val canBeChosen: Boolean,
    /** "Also on attic (away)". None of these can be chosen here. */
    val alsoOn: List<AlsoOn>,
)

/** Another computer that has the place. */
data class AlsoOn(
    /** Its name. `null` if it has none: "Unnamed computer". */
    val name: String?,
    /** It's paired and doesn't answer. */
    val isAway: Boolean,
)

/** Where a new Fonso belongs. */
data class Place(
    /** The project or the workspace. */
    val kind: PlaceKind,
    /** Its name. */
    val name: String,
    /** The folders that the new Fonso works in, only to look at. */
    val folders: List<String>,
)

/** What a place is. */
sealed interface PlaceKind {
    /** "Into Harbour walk · reports to Juniper" */
    data class Project(
        /** The project's id. */
        val id: String,
        /** Its head. */
        val head: Asker,
    ) : PlaceKind

    /** "A workspace head for the Harbour workspace" */
    data class Workspace(
        /** The workspace's id. */
        val id: String,
        /** The heads that it has already, by their names. */
        val heads: List<Asker>,
    ) : PlaceKind
}
