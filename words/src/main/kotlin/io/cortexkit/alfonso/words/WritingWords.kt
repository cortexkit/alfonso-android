package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.rooms.Addresses

/**
 * The words of the field in which a message is written, and of what stands beside it. Why the core didn't take a message or a file is said by
 * [TapWords.end], and everything about speaking by [VoiceWords].
 */
object WritingWords {
    /** What stands in the empty field of a Fonso. */
    fun toFonso(name: String?): Sentence = nameOf(name)?.let { say(R.string.writing_message, it) } ?: say(R.string.writing_message_fonso)

    /** What stands in the empty field of a room. The iPhone leaves out a long name, too, because it would fill the field. */
    fun toRoom(title: String?): Sentence =
        nameOf(title)?.takeIf { it.text.length <= LONGEST_ROOM }?.let { say(R.string.writing_message, it) } ?: say(R.string.writing_message_room)

    /** What TalkBack says of a photo beside the words. */
    fun photo(name: String?): Sentence = nameOf(name)?.let { say(R.string.writing_photo_named, it) } ?: say(R.string.writing_photo)

    /** The same for a photo or a file that isn't ready yet. Its name isn't known then. */
    fun preparing(): Sentence = say(R.string.writing_preparing, words(R.string.attachment_other))

    /** What the cross on a photo or a file does. */
    fun remove(name: String?): Sentence = say(R.string.writing_remove, nameOf(name) ?: words(R.string.attachment_other))

    /** That nothing more can be added. [most] is all that one message takes. */
    fun full(most: Long): Sentence = say(R.string.writing_full, number(most))

    fun mention(name: String): Sentence = nameOf(name)?.let { say(R.string.writing_mention, it) } ?: say(R.string.fonso)

    /** What TalkBack says of a quote in the field: its first words. */
    fun quote(passage: String): Sentence = say(R.string.writing_quote, quoted(passage.split(ANY_BLANKS).filter { it.isNotEmpty() }.take(WORDS_OF_QUOTE).joinToString(" ")) ?: Filling.Quoted("…"))

    /** What the switch "Urgent" above the field does now. With nobody addressed it isn't there. */
    fun urgent(isOn: Boolean, addresses: Addresses): Sentence = when {
        isOn -> say(R.string.writing_urgent_now)
        addresses == Addresses.Everybody -> say(R.string.writing_urgent_everybody)
        else -> say(R.string.writing_urgent_members)
    }

    /** That the words are too many for one message. A room takes no files, so there's no other way for them there. */
    fun tooLong(isRoom: Boolean): Sentence = say(if (isRoom) R.string.writing_room_too_long else R.string.writing_too_long)

    /** The same for a message to a Fonso, whose computer says how much it takes. [bytes] is what's too much. */
    fun tooLongBy(bytes: Long): Sentence = say(R.string.writing_too_long_by, sized(bytes))

    /** For the line above the field while a post answers another one. */
    fun replyTo(name: String?): Sentence =
        nameOf(name)?.let { say(R.string.writing_reply_to, it) } ?: say(R.string.writing_reply_to_unknown)

    private const val LONGEST_ROOM = 24
    private const val WORDS_OF_QUOTE = 6
    private val ANY_BLANKS = Regex("\\s+")
}
