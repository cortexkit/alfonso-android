// Made by rust/phone-mirror from rust/phone-chat/src/step/drawn.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

import io.cortexkit.alfonso.bridge.display.PageCard

/** What stands in the place of the plain page of a step. */
sealed interface StepPage {
    /** Nothing. The plain page is shown. */
    data object Plain : StepPage

    /** The app's own page of a thing is the page of the call. */
    data class Goes(val opens: io.cortexkit.alfonso.bridge.display.Opens) : StepPage

    /**
     * The tool has a page of its own, but what it's made from is still on its way. The screen shows a wheel below the
     * head. It's only for the first showing: the page that comes stays.
     */
    data object Comes : StepPage

    /**
     * The page of the tool, drawn by its maker or as all our apps draw it. "Details" at its foot opens the plain one,
     * which is everything else here.
     *
     * The place of what its command prints (`Shows::Printing`) shows [Step.output] while that isn't [Origin.Stored],
     * and the parts in it otherwise.
     */
    data class Card(val pageCard: PageCard) : StepPage

    /** What was said on a voice call. */
    data class VoiceCall(val conversation: Conversation) : StepPage
}

/** The whole conversation of a voice call that is over. */
data class Conversation(
    /** The title of the page: "Call with Juniper". */
    val title: String,
    /** When it was, how long, and whether the camera was on: "Today, 14:06 · 6 min · Camera on". */
    val heading: String,
    /** Stands above the first line if the beginning of the call isn't here. */
    val missing: String?,
    /** What was said, in its order. */
    val lines: List<SpokenLine>,
    /** The title of what the call has passed on, if it has passed on anything: "Passed on to Juniper". */
    val passedOnTitle: String?,
    /** The messages that it has passed on to the Fonso, in their order, of those that the chat holds. */
    val passedOn: List<PassedOn>,
)

/** Something that was said on a call. */
data class SpokenLine(
    /** The person has said it, and not the Fonso. */
    val isPerson: Boolean,
    /** The words. */
    val text: String,
)

/** A message that a voice call has passed on to the Fonso. */
data class PassedOn(
    /** The message. A tap leads to it in the chat, as from a hit of the search (`Event::LookFor`). */
    val message: String,
    /** The person's words in it. */
    val text: String,
)
