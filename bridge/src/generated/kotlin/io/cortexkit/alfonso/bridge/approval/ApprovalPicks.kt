// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/picks.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/** One list of things to choose from. */
data class Section(
    /** Names the section in taps and in the answer. */
    val key: String,
    /** Its heading. */
    val label: CardText,
    /** What one thing in it is called, for "Choose at least one calendar first". Always a few small Latin letters. */
    val itemNoun: String?,
    /** At least so many have to be chosen. */
    val min: Long,
    /** At most so many can be chosen. */
    val max: Long,
    /** The things. */
    val options: List<Thing>,
    /**
     * What is chosen here can be allowed for good and on several computers. Then the page says it in [Page.ticksAllow].
     */
    val signsGrants: Boolean,
)

/** One thing that can be chosen. */
data class Thing(
    /** Names it in taps and in the answer. */
    val id: String,
    /** What the person sees. */
    val label: CardText,
)
