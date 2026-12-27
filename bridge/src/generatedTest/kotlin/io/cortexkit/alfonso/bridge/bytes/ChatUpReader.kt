// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.chat.Aim as AimOfChat
import io.cortexkit.alfonso.bridge.chat.AllOf as AllOfOfChat
import io.cortexkit.alfonso.bridge.chat.FileKey as FileKeyOfChat
import io.cortexkit.alfonso.bridge.chat.FileOpens as FileOpensOfChat
import io.cortexkit.alfonso.bridge.chat.Goal as GoalOfChat
import io.cortexkit.alfonso.bridge.chat.Level as LevelOfChat
import io.cortexkit.alfonso.bridge.chat.Window as WindowOfChat
import io.cortexkit.alfonso.bridge.flat.InChatAim as FlatInChatAim
import io.cortexkit.alfonso.bridge.flat.InChatAimVariant as FlatInChatAimVariant
import io.cortexkit.alfonso.bridge.flat.InChatAllOf as FlatInChatAllOf
import io.cortexkit.alfonso.bridge.flat.InChatAllOfVariant as FlatInChatAllOfVariant
import io.cortexkit.alfonso.bridge.flat.InChatFileKey as FlatInChatFileKey
import io.cortexkit.alfonso.bridge.flat.InChatFileKeyVariant as FlatInChatFileKeyVariant
import io.cortexkit.alfonso.bridge.flat.InChatFileOpens as FlatInChatFileOpens
import io.cortexkit.alfonso.bridge.flat.InChatGoal as FlatInChatGoal
import io.cortexkit.alfonso.bridge.flat.InChatGoalVariant as FlatInChatGoalVariant
import io.cortexkit.alfonso.bridge.flat.InChatWindow as FlatInChatWindow

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ChatUpReader(private val all: UpReader) {
    private val inChatAimAtGoal = FlatInChatGoal()
    private val inChatFileOpensBy = FlatInChatFileKey()

    fun inChatFileOpens(from: FlatInChatFileOpens): FileOpensOfChat = FileOpensOfChat(
        by = inChatFileKey(from.by(inChatFileOpensBy)),
        name = from.name(),
        mime = from.mime(),
    )

    fun inChatFileKey(from: FlatInChatFileKey): FileKeyOfChat = when (val variant = from.variant()) {
        FlatInChatFileKeyVariant.Checksum -> FileKeyOfChat.Checksum(text = from.text())
        FlatInChatFileKeyVariant.Artifact -> FileKeyOfChat.Artifact(id = from.id(), message = from.message())
        else -> throw BadBytes("FileKeyOfChat $variant")
    }

    fun inChatLevel(number: Int): LevelOfChat = LevelOfChat.entries[number]

    fun inChatAllOf(from: FlatInChatAllOf): AllOfOfChat = when (val variant = from.variant()) {
        FlatInChatAllOfVariant.Block -> AllOfOfChat.Block(
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatInChatAllOfVariant.Reply -> AllOfOfChat.Reply
        else -> throw BadBytes("AllOfOfChat $variant")
    }

    fun inChatAim(from: FlatInChatAim): AimOfChat = when (val variant = from.variant()) {
        FlatInChatAimVariant.Usual -> AimOfChat.Usual
        FlatInChatAimVariant.At -> AimOfChat.At(
            goal = inChatGoal(from.goal(inChatAimAtGoal)),
            sent = if (from.hasSent()) from.sent() else null,
        )
        FlatInChatAimVariant.End -> AimOfChat.End
        else -> throw BadBytes("AimOfChat $variant")
    }

    fun inChatGoal(from: FlatInChatGoal): GoalOfChat = when (val variant = from.variant()) {
        FlatInChatGoalVariant.Message -> GoalOfChat.Message(message = from.message())
        FlatInChatGoalVariant.Call -> GoalOfChat.Call(key = from.key())
        else -> throw BadBytes("GoalOfChat $variant")
    }

    fun inChatWindow(from: FlatInChatWindow): WindowOfChat = WindowOfChat(
        first = from.first(),
        offset = from.offset(),
        last = from.last(),
        isAtEnd = from.isAtEnd(),
        byHand = from.byHand(),
    )
}
