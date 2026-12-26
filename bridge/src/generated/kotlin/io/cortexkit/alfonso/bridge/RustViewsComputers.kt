// Made by rust/phone-mirror from rust/phone-views/src/computers.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** What the person calls a computer. */
data class ComputerName(
    /** Its name. */
    val name: String,
    /**
     * A few characters that are always the same for this computer. Only there when another paired computer has the same
     * name.
     */
    val mark: String?,
)
