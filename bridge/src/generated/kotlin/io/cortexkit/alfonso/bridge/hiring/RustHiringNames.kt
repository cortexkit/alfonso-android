// Made by rust/phone-mirror from rust/phone-hiring/src/names.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

/** What a Fonso does and where. */
data class AtWork(
    /** What it's in charge of. */
    val purpose: Words?,
    /** The project or the workspace. */
    val place: String?,
    /** Whether that's a workspace. */
    val isWorkspace: Boolean,
    /** Whom it reports to. */
    val reportsTo: String?,
    /** Whether it's at work right now. `null` when nobody can tell. */
    val isBusy: Boolean?,
)

/** Something with an id, and its name if the app knows it. */
data class Named(
    /** The id. */
    val id: String,
    /** The name. */
    val name: String?,
)
