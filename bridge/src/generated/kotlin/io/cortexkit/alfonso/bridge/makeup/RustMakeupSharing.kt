// Made by rust/phone-mirror from rust/phone-makeup/src/sharing.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.makeup

import io.cortexkit.alfonso.bridge.permissions.Sheet

/** The question before plugins are turned on for all computers. It lies over the page. */
data class SignSheet(
    /** The same sheet as for "Confirm…" on the page of the permissions. It has one part for each plugin. */
    val sheet: Sheet,
    /**
     * The person has signed something for these plugins already, and it didn't count any more: "This has changed
     * meanwhile."
     */
    val hasChanged: Boolean,
)
