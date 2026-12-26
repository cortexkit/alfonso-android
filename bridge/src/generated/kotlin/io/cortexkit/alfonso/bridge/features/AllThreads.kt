// Made by rust/phone-mirror from rust/phone-all/src/threads.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.threads.ThreadPage

/** A card of the conversation, in a particular chat. */
data class OpenThread(
    /** The Fonso whose chat is open. */
    val fonso: FonsoId,
    /** The other Fonso named by the card. */
    val other: FonsoId,
    /** The computer of the open chat, even if a Fonso later moves. */
    val computer: ComputerKey,
    /** The peer message named by the card, if it has one. */
    val message: String?,
)

/** The conversation and the facts that identify its two Fonsos on the screen. */
data class ThreadsPage(
    /** The card and chat from which it was opened. */
    val open: OpenThread,
    /** The chat Fonso's name, if known. */
    val name: String?,
    /** The other Fonso's name, if known. */
    val otherName: String?,
    /** The other Fonso's creature at the top of the page. */
    val otherFace: Face,
    /** The chat computer had no messages and reads have moved to the other Fonso's computer. */
    val fromAlternate: Boolean,
    /** The messages and the state of their reads. */
    val thread: ThreadPage,
)
