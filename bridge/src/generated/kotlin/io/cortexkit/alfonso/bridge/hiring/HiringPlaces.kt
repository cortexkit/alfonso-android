// Made by rust/phone-mirror from rust/phone-hiring/src/places.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

import io.cortexkit.alfonso.bridge.Asker

/** Where a new Fonso belongs. */
data class Place(
    /** The project or the workspace. */
    val kind: PlaceKind,
    /** Its name. */
    val name: String,
    /** The workspace that a project belongs to, or the workspace itself. */
    val workspace: InWorkspace,
    /** The folders that the new Fonso works in, only to look at. */
    val folders: List<String>,
    /** The project surely has no folder, so the computer gives the new Fonso one of its own. */
    val hasOwnFolder: Boolean,
)

/** What a place is. */
sealed interface PlaceKind {
    /** A project. */
    data class Project(
        /** The project's id. */
        val id: String,
        /**
         * Its head, to whom the new Fonso reports. `null`: nobody leads it yet. The new Fonso becomes its head and
         * reports to the person.
         */
        val head: Asker?,
    ) : PlaceKind

    /** At the head of a workspace. */
    data class Workspace(
        /** The workspace's id. */
        val id: String,
        /** The heads that it has already, by their names. */
        val heads: List<Asker>,
    ) : PlaceKind
}

/** The workspace of a project. */
sealed interface InWorkspace {
    /** Nobody has said it. */
    data object Unknown : InWorkspace

    /** It belongs to none. */
    data object Nowhere : InWorkspace

    /** This one. */
    data class In(
        /** Its id. */
        val id: String,
        /** Its name. */
        val name: String,
    ) : InWorkspace
}
