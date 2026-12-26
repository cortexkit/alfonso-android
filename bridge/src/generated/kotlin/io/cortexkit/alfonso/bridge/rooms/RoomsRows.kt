// Made by rust/phone-mirror from rust/phone-rooms/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.rooms

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.words.Written

/**
 * One row. Each event has a row of its own, also when several look like one group: a group in one row could be taller
 * than several screens. Only quiet lines of the same kind stand together in one.
 */
data class Row(
    /** What the row is known by. It never changes, and no other row of the room has the same. */
    val key: RowKey,
    /**
     * The moment of the event, for the line of a new day above it, which only the screen can draw: a day begins at
     * another moment in each time zone. The line "New" has the moment of the post below it. `null` for a gap, and if
     * the computer didn't say it readably.
     */
    val at: Long?,
    /**
     * The number of the newest event that this row shows, for `Room::read_to`. `null` for a gap and for the line "New".
     */
    val seq: Long?,
    /** What it shows. */
    val what: Shown,
)

/** What a [Row] is known by. */
sealed interface RowKey {
    /** An event, by its number. For several in one line it's the first one. */
    data class Event(val seq: Long) : RowKey

    /**
     * A post of the person, by the id of their command. The post had the same key while it was still on its way, so its
     * row stays when it arrives.
     */
    data class Sent(val command: String) : RowKey

    /** Posts that aren't here, by the number of the last one held before them. 0 is the room's beginning. */
    data class Gap(val after: Long) : RowKey

    /** The line "New". */
    data object New : RowKey
}

/** What a row shows. */
sealed interface Shown {
    /** A post. */
    data class Post(val post: PostRow) : Shown

    /** One quiet line. */
    data class Happened(val happened: io.cortexkit.alfonso.bridge.rooms.Happened) : Shown

    /** A post or something else that this version can't read. The person is told that something stands here. */
    data class Unreadable(
        /** Whose it is, as far as that can be read. */
        val author: Author,
    ) : Shown

    /** "Earlier posts": there may be more here, and the phone hasn't read them. `Room::older` does. */
    data class Gap(
        /** They are being read or will be next. */
        val isComing: Boolean,
    ) : Shown

    /** Everything below is what the person hadn't read when they opened the room. It never moves. */
    data object New : Shown
}

/** A post. */
data class PostRow(
    /** Its number, which names it in an answer or an agreement. */
    val seq: Long,
    /** Its id, the same on every computer. A post that is still on its way has it, too. */
    val eventId: String?,
    /** The id of the person's command, only for their own posts. The phone's own record of the post has the same. */
    val sendId: String?,
    /** Who wrote it. */
    val author: Author,
    /**
     * It's the first of its group. Then the face, the name and, except for the person's own, the time stand above it.
     * Once a post was the first one, it stays that.
     */
    val begins: Boolean,
    /** It's the last of its group. The person's own posts have the time below it. */
    val ends: Boolean,
    /** What it says, as its author wrote it. Empty if it says nothing. */
    val words: Words,
    /** The same as it's drawn. Making the page again doesn't make it again. */
    val written: Written,
    /** The words go on, and are too many to be shown. */
    val isCut: Boolean,
    /** It names the person. A post to everybody doesn't. */
    val namesYou: Boolean,
    /** It woke everybody whom it names. */
    val isUrgent: Boolean,
    /** The post that it answers, unless that one stands directly above. */
    val answers: Answers?,
    /**
     * The person's own words that it quotes. The computer has checked each of them against its own records, so they can
     * be shown as the person's.
     */
    val quotes: List<Quote>,
    /** How many more quotes it has that this version can't read. */
    val unreadableQuotes: Long,
    /** Who agreed, each of them once, in the order in which they did. */
    val agreed: List<Agreement>,
    /** The person has agreed. */
    val youAgreed: Boolean,
)

/** Somebody in the room. */
data class Author(
    /** Who it is. */
    val who: Who,
    /** The name to show. `null` if nobody knows one. It's never an id. */
    val name: String?,
)

/** Who somebody in a room is. */
sealed interface Who {
    /** The person, from whichever device. */
    data object You : Who

    /** Somebody else. */
    data class Member(
        /** The Fonso, for its face, if the room says which one it is. */
        val fonso: FonsoId?,
    ) : Who

    /** Nobody: the room itself did it. */
    data object Room : Who

    /** The computer didn't say it readably. */
    data object Unknown : Who
}

/** The post that another one answers. */
data class Answers(
    /** Its number. `Room::go_to` leads there. */
    val seq: Long,
    /** What is known of it. */
    val post: Answered,
)

/** What is known of a post that is answered. */
sealed interface Answered {
    /** It's here. */
    data class Here(
        /** Who wrote it. */
        val author: Author,
        /** Its beginning on one line, at most 90 characters. */
        val beginning: String,
    ) : Answered

    /** It's older than what is held, or in a gap. A tap fetches it. */
    data object NotHere : Answered

    /** There is no post under this number, or none that can be read. */
    data object Gone : Answered
}

/** The person's own words in a post, from the records of the computer. */
sealed interface Quote {
    /** They answered a question. */
    data class Answer(
        /** The question. A tap can open it. */
        val questionId: QuestionId?,
        /** Its words. */
        val question: String?,
        /** The answer. For a form it's a list that the computer made of all answers. */
        val answer: String,
        /** The answers to a form, one by one. Empty for other questions. */
        val form: List<FormAnswer>,
        /** When. */
        val at: Long?,
        /** Where, if the computer has recorded it in a word that this version knows. */
        val channel: Channel?,
    ) : Quote

    /** They asked back or explained something, and that is no answer. */
    data class Clarification(
        /** The question it's about. */
        val questionId: QuestionId?,
        /** Its words. */
        val question: String?,
        /** What they said. */
        val words: String,
        /** When. */
        val at: Long?,
        /** Where, as in [Quote.Answer]. */
        val channel: Channel?,
    ) : Quote

    /** They wrote it in a chat. */
    data class Message(
        /** What they wrote. */
        val words: String,
    ) : Quote
}

/** The answer to one question of a form. */
data class FormAnswer(
    /** The question's title. */
    val title: String,
    /** What stands below the title. */
    val subtitle: String?,
    /**
     * The choices that the person took. `null` if they wrote something themselves: that stands only in the common
     * [Quote.Answer.answer].
     */
    val chosen: List<String>?,
)

/** Where the person said something. */
enum class Channel {
    /** On the phone. */
    Phone,

    /** In the app on a computer. */
    Desktop,

    /** In one of the apps, and nobody has recorded in which. */
    Apps,
}

/** Somebody agreed to a post. */
data class Agreement(
    /** Who. */
    val author: Author,
    /** What they added. */
    val note: String?,
    /** When. */
    val at: Long?,
)

/** What a quiet line says. */
sealed interface Happened {
    /** They came in. */
    data class Came(val names: Names) : Happened

    /** Somebody invited others. */
    data class Invited(
        /** Who did. */
        val by: Author,
        /** Whom. */
        val whom: Names,
    ) : Happened

    /** They went. */
    data class Left(val names: Names) : Happened

    /** The person has taken them out of the room. */
    data class Removed(val names: Names) : Happened

    /** The meeting began. */
    data object Began : Happened

    /** The room was ended. */
    data class Ended(val author: Author) : Happened

    /** The meeting was called off. */
    data class Cancelled(val author: Author) : Happened

    /** Somebody agreed, and not to one post. */
    data class Agreed(val agreement: Agreement) : Happened
}

/** Several people in one line, each of them once. */
data class Names(
    /** The first ones. */
    val first: List<Author>,
    /** How many there are beside them. */
    val others: Long,
)
