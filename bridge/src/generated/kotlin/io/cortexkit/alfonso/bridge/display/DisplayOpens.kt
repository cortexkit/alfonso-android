// Made by rust/phone-mirror from rust/phone-display/src/opens.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.display

/** A thing of the app that a card may lead to. There is nothing else: no address, and nothing outside the app. */
sealed interface Opens {
    /** A question to the person, by its id. */
    data class Question(
        /** The id. */
        val id: String,
    ) : Opens

    /** Something that a Fonso has made or sent, by its id. */
    data class Artifact(
        /** The id. */
        val id: String,
    ) : Opens

    /** A piece of work, by its id. */
    data class Work(
        /** The id. */
        val id: String,
    ) : Opens

    /** What this chat's Fonso and another one have written to each other, by the other one's id. */
    data class Fonso(
        /** The id. */
        val id: String,
    ) : Opens

    /** A command that runs or ran in the background, by its id. */
    data class Shell(
        /** The id. */
        val id: String,
    ) : Opens
}
