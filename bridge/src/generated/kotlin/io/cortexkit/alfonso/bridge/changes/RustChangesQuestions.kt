// Made by rust/phone-mirror from rust/phone-changes/src/questions.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

/** An answer to a question. */
data class AnswerQuestion(
    /** The question's id. */
    val question: String,
    /** The version of the question that the person saw. */
    val revision: Long,
    /** The answer. */
    val answer: Answers,
    /** The photos that go along. It never goes without them. */
    val photos: List<Photo>,
    /** The notes on the question's document that go along, as `phone-notes` has written them. */
    val notes: Notes?,
)

/**
 * Notes on a document that go with an answer, as JSON (`reviewRound`). The computer takes both or nothing.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Notes(val text: String) {
    override fun toString() = "Notes(..)"
}

/** What the person has answered. */
sealed interface Answers {
    /** One answer: the label of an option, or words. */
    data class One(val words: Words) : Answers

    /** The person's word on a Fonso that proposes to hire or to retire one. */
    data class Proposal(
        /** Yes or no. */
        val yes: Boolean,
        /** What the person says about a no. */
        val reply: Words?,
    ) : Answers

    /** The answers of a form. */
    data class Form(
        /** The round that the person has answered. A form can get another one after its first was answered. */
        val round: Long,
        /** The answers by the ids of the questions. For one that is left out, the Fonso's own proposal counts. */
        val answers: List<Pair<String, FormAnswer>>,
    ) : Answers
}

/**
 * The answer to one question of a form.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface FormAnswer {
    /** One of the options. */
    data class One(val choice: Choice) : FormAnswer {
        override fun toString() = "One(..)"
    }

    /** Any number of the options. */
    data class Several(val choices: List<Choice>) : FormAnswer {
        override fun toString() = "Several(..)"
    }

    /** Words. */
    data class Text(val words: Words) : FormAnswer {
        override fun toString() = "Text(..)"
    }

    /** A number. */
    data class Number(val number: Double) : FormAnswer {
        override fun toString() = "Number(..)"
    }
}

/** One option of a question, or something else. */
sealed interface Choice {
    /** The option with this id. */
    data class Option(val text: String) : Choice

    /** The person's own words in place of the options. */
    data class Own(val words: Words) : Choice
}

/** A photo that goes along with an answer or a question back. */
data class Photo(
    /**
     * The id under which the phone's storage has it. The computers never see it: each gives the photo an id of its own
     * when it's brought there.
     */
    val file: String,
    /** The name of the file, as the Fonso sees it. */
    val name: String,
)

/** A line to the Fonso about its question, which stays open. */
data class Clarify(
    /** The question's id. */
    val question: String,
    /** What the person asks. */
    val text: Words,
    /** The photos that go along. It never goes without them. */
    val photos: List<Photo>,
)

/** Puts a question aside for later, or takes that back. It stays open. */
data class KeepForLater(
    /** The question's id. */
    val question: String,
    /** What the person wants. */
    val keep: Keep,
)

/** Whether a question is put aside. */
sealed interface Keep {
    /** It is, with a note or without one. */
    data class Yes(val words: Words?) : Keep

    /** It isn't any more. */
    data object No : Keep
}

/** Closes a question without an answer. */
data class Dismiss(
    /** The question's id. */
    val question: String,
    /** The version of the question that the person saw. */
    val revision: Long,
    /** Why, if the person says so. */
    val words: Words?,
)
