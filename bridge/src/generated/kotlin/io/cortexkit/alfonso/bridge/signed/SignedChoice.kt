// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/choice.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** One row of a permission as a sentence. */
data class PermissionLine(
    /**
     * "Cedar may send email with Gmail to anna@example.com." The words are those of `cingulate-grant`, the same in
     * every app.
     */
    val text: String,
    /**
     * What belongs to the row and the sentence leaves out because it would be too long: first the ids that it couldn't
     * show whole, then what else is allowed. **It has to stand below it.** Nearly always empty.
     */
    val leavesOut: List<String>,
)
