// Made by rust/phone-mirror from rust/phone-commands/src/summary.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.commands

/** How far it is. The card, the line in the chat and the page behind it all show this. */
data class Summary(
    /** What it does now. */
    val step: SummaryStep,
    /**
     * The messages that this summary takes in all. `null` when Magic Context summarizes by itself, or doesn't say it.
     */
    val total: Long?,
    /** How many of them are done. */
    val done: Long?,
    /** How many times a model has written a part of it. The one that runs now isn't counted. */
    val runs: Long?,
    /** When it has begun, by the computer's clock. */
    val started: Long?,
    /** How many messages of the chat aren't summarized yet, whoever asks for it. */
    val waiting: Long?,
)

/** What a summary does. */
sealed interface SummaryStep {
    /** It's being written. */
    data object Runs : SummaryStep

    /** The account has reached its limit. */
    data class WaitsForAccount(
        /** When it goes on by itself, if that's known. */
        val until: Long?,
    ) : SummaryStep

    /** Somebody has to sign in to an account again. */
    data object WaitsForPerson : SummaryStep

    /** No model is free. That has no time, even when Magic Context names one for its next try. */
    data object WaitsForCapacity : SummaryStep

    /** It waits for something that this version doesn't know. */
    data object Waits : SummaryStep

    /** A part of it has failed, and it's tried again by itself. */
    data class FailedRun(
        /** When. */
        val again: Long,
    ) : SummaryStep

    /** It's paused, and nothing has failed. It goes on with the chat's next message. */
    data object Paused : SummaryStep

    /** It's done. */
    data class Finished(
        /** When, by the computer's clock. */
        val ended: Long?,
    ) : SummaryStep

    /** It has ended before its end. */
    data class Stopped(
        /** When, by the computer's clock. */
        val ended: Long?,
        /** Because the chat's history has changed meanwhile. Other reasons aren't for the person. */
        val historyChanged: Boolean,
    ) : SummaryStep
}
