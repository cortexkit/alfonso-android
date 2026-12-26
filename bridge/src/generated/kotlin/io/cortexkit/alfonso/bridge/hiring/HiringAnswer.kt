// Made by rust/phone-mirror from rust/phone-hiring/src/answer.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

/**
 * The computer's word for a reason. The screens have a sentence for each known one, and a general one for the others.
 */
data class Reason(
    /** The code. */
    val code: String?,
    /**
     * With `identity_refused`: another Fonso of this workspace has the name. Nothing else of the computer's detail is
     * known by heart, and it isn't shown.
     */
    val nameTaken: Boolean,
)
