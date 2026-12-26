// Made by rust/phone-mirror from rust/phone-chat/src/search.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/** How a search stands. */
enum class Finding {
    /** The field is empty. */
    Nothing,

    /** It's being looked for. */
    Looking,

    /** These are the hits. None means that there are none. */
    Found,

    /** It didn't work this time. What was found before stays. */
    Failed,

    /** Chats of this Fonso can't be searched. */
    NotAvailable,
}

/** A message that was found. */
data class Hit(
    /** Its id, with which `Event::LookFor` goes there. */
    val message: String,
    /** Who has said it. */
    val from: Speaker,
    /** When, in milliseconds since 1970. */
    val at: Long?,
    /** The words around the hit, without their Markdown marks. */
    val words: String,
    /** Which parts of them were looked for, in UTF-16 units: from the first one up to the one behind the last. */
    val marks: List<Pair<Long, Long>>,
    /** The words go on. */
    val isCut: Boolean,
)

/** Who has said something in a chat. */
enum class Speaker {
    /** The person. */
    You,

    /** The Fonso. */
    Fonso,

    /** Somebody else, or nobody knows. */
    Other,
}
