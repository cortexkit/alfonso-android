// Made by rust/phone-mirror from rust/phone-all/src/programs.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.programs.Button
import io.cortexkit.alfonso.bridge.programs.Card
import io.cortexkit.alfonso.bridge.programs.CardId
import io.cortexkit.alfonso.bridge.programs.Needs
import io.cortexkit.alfonso.bridge.programs.PageId
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Sheet
import io.cortexkit.alfonso.bridge.programs.Shown

/**
 * What is on the screen when the page opens. A new core knows nothing of the last one, so all of it is here and not
 * only in [OnPrograms].
 */
data class OpenPrograms(
    /** Every message of the chat that has stopped because of a program. */
    val refused: List<RefusedMessage>,
    /** The cards and the rows of sign-ins that are in sight. */
    val inSight: List<Shown>,
    /** The sheet, if it's to be open at once. */
    val sheet: Pair<ComputerKey, Program>?,
)

/** A message that a computer has refused because a program is missing there or doesn't work. */
data class RefusedMessage(
    /** The message. */
    val card: CardId,
    /** The computer that has refused it. */
    val computer: ComputerKey,
    /** The program that the refusal names, if it names one. */
    val program: Program?,
    /** What the computer calls the program that the chat runs on. It's the missing one when the refusal names none. */
    val harness: String,
    /** There is a copy, and it doesn't work. */
    val isBroken: Boolean,
)

/** What the person does, and what the screen knows before the core. */
sealed interface OnPrograms {
    /** A message was refused just now. */
    data class Refused(val refusedMessage: RefusedMessage) : OnPrograms

    /** This message has gone out again, or it isn't there any more. */
    data class CardGone(val card: CardId) : OnPrograms

    /** These cards and rows are in sight now, always all of them. None when another page covers the place. */
    data class InSight(val list: List<Shown>) : OnPrograms

    /** They have pressed "Try again" on a card or a row that couldn't be read. That installs nothing. */
    data object LookAgain : OnPrograms

    /** They want to see the sheet about this program. That installs nothing. */
    data class OpenSheet(val computer: ComputerKey, val program: Program) : OnPrograms

    /**
     * They have pressed a button of the sheet, or have put it away, which is a
     * [Button.Close][io.cortexkit.alfonso.bridge.programs.Button.Close].
     */
    data class Press(val page: PageId, val button: Button) : OnPrograms
}

/** The page. */
data class ProgramsPage(
    /**
     * The card of each message that was refused, in sight or not. One whose computer isn't paired any more has none.
     */
    val cards: List<CardOfMessage>,
    /** What each sign-in that is in sight needs. */
    val signIns: List<NeedsOfSignIn>,
    /** The sheet, if it's open. */
    val sheet: Sheet?,
    /** What the computers are called, in the order of pairing. The cards and the sheet only have their keys. */
    val computers: List<Pair<ComputerKey, ComputerName>>,
)

/** The card of a message. */
data class CardOfMessage(
    /** The message. */
    val id: CardId,
    /** Its card. */
    val card: Card,
)

/** What a sign-in needs on one computer. */
data class NeedsOfSignIn(
    /** The computer. */
    val computer: ComputerKey,
    /** The sign-in, by the computer's name for it. */
    val signIn: String,
    /** What it needs there. */
    val needs: Needs,
)
