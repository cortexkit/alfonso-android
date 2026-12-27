// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/signing.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/**
 * A tap on the yes of a card whose yes is a signature.
 *
 * It names what the button said that was tapped. If the page has another length or other things by now, nothing is
 * signed.
 */
data class Allow(
    /** The version of the page that was on the screen. */
    val version: Version,
    /** The id of the length: [Yes.choice]. */
    val length: String,
    /** The requests: [Yes.things]. Their order means nothing. */
    val things: List<String>,
)
