// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/picks.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

import io.cortexkit.alfonso.bridge.ticklist.Mark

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
    /** The things, in the order in which they're drawn. What lies in another thing follows it. */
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
    /**
     * What it's called where it stands alone, for example "iCloud · Inbox". This is what the history of answers keeps.
     */
    val label: CardText,
    /**
     * What its row in the list says: the short name where the place in the list says the rest ("Inbox"), otherwise the
     * [Thing.label].
     */
    val title: CardText,
    /** A second line in its row, for example the address of a mail account. */
    val detail: CardText?,
    /**
     * The id of the thing that it lies in, for example the mail account of a mailbox. **A tick on that one means this
     * one, too,** unless it [stays out][Thing.staysOut]. There is one such layer, never more.
     */
    val within: String?,
    /**
     * A tick on the thing that it lies in doesn't mean this one. The row has to say so, because nobody would expect it.
     */
    val staysOut: Boolean,
    /**
     * How many things lie in this one that aren't in the list. They're only allowed together with all of it, so the row
     * has to say how many there are.
     */
    val more: Long?,
)

/** How a thing in the list stands, for drawing its row. */
data class Ticked(
    /** Its tick. */
    val mark: Mark,
    /** Whether a tap would change anything. If not, more would be chosen than the list allows. */
    val canChange: Boolean,
    /**
     * It stood for everything in it, and the person has taken one thing out. So what's new in it doesn't come along any
     * more, and neither does what [isn't in the list][Thing.more]. The row has to say so.
     */
    val noLongerFollows: Boolean,
)
