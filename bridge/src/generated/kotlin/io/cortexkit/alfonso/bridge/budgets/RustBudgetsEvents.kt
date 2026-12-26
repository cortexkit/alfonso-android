// Made by rust/phone-mirror from rust/phone-budgets/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.budgets

/** A project, as far as this page needs it. */
data class Project(
    /** Its id. */
    val id: String,
    /** Its name. */
    val name: String,
    /** The name of its workspace. */
    val workspace: String?,
)
