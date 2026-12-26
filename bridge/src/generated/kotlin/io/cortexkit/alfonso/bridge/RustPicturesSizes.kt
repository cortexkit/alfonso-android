// Made by rust/phone-mirror from rust/phone-pictures/src/sizes.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/**
 * The length of an edge in pixels for each `Use`, on the screen as it is now. The look of the app decides them, and
 * they come from there.
 */
data class Sizes(
    /** For `Use::Dock`: the size of the chosen Fonso. */
    val dock: Long,
    /** For `Use::Sheet`. */
    val sheet: Long,
    /** For `Use::List`. */
    val list: Long,
    /**
     * For `Use::Call`. In pixels, and larger than all the other sizes here: 250 dp (`250 × density` pixels) against at
     * most 66 dp today.
     */
    val call: Long,
)
