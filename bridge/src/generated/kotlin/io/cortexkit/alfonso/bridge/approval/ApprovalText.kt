// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/text.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/** One opening of the text, and what came of it. It names what is on the screen, too. */
@JvmInline
value class TextId(val number: Long)

/** The text that has to be read, as the page shows it. */
data class ToRead(
    /** What the text is, such as "Draft". The screen adds "Shown only here". */
    val label: CardText,
    /** How it stands with it. */
    val `is`: TextIs,
)

/** How it stands with a text that has to be read. */
sealed interface TextIs {
    /** "Opening…". The yes stands there and can't be tapped. */
    data object Opening : TextIs

    /** It's there, in the [OpenedText] with this number. */
    data class Here(
        /** Its number. */
        val text: TextId,
        /**
         * Its end has been on the screen. **As long as it hasn't, no yes can be tapped,** and the button says "Scroll
         * down to allow". Whoever draws the text says it with `Event::TextWasRead`.
         */
        val wasRead: Boolean,
    ) : TextIs

    /** "Couldn't open the text.", with "Try again", which is `Event::LookAgain`. Only the no is offered. */
    data object Failed : TextIs

    /**
     * The computer doesn't open it for this device. "Couldn't open the text." without another try. Only the no is
     * offered.
     */
    data object NotOnThisPhone : TextIs
}

/**
 * A text that was opened. It comes once for each opening, and it's to be shown whole.
 *
 * It stays on the screen as long as the page names its number, and is to be forgotten then.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class OpenedText(
    /** The number by which the page names it. */
    val number: TextId,
    /**
     * The text, one paragraph for each of its lines, however long. The screen breaks a long one where its own lines
     * end.
     */
    val paragraphs: List<Paragraph>,
) {
    override fun toString() = "OpenedText(..)"
}
