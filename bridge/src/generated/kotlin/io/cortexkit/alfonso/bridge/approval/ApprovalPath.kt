// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/path.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/** A piece of a path. A line may end after it, and nowhere else as long as the piece fits into one. */
data class PathStep(
    /** Its words and codes, in their order. */
    val parts: List<Part>,
)
