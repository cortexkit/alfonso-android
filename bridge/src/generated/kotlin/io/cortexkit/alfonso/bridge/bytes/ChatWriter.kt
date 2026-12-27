// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.chat.Aim as AimOfChat
import io.cortexkit.alfonso.bridge.chat.AllOf as AllOfOfChat
import io.cortexkit.alfonso.bridge.chat.FileKey as FileKeyOfChat
import io.cortexkit.alfonso.bridge.chat.FileOpens as FileOpensOfChat
import io.cortexkit.alfonso.bridge.chat.Goal as GoalOfChat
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

/** Each function puts one value into the buffer and returns its place there. */
internal class ChatWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inChatFileOpens(from: FileOpensOfChat): Int {
        val by = inChatFileKey(from.by)
        val name = from.name?.let { text(it) } ?: 0
        val mime = from.mime?.let { text(it) } ?: 0
        FlatInChatFileOpens.startInChatFileOpens(to)
        FlatInChatFileOpens.addBy(to, by)
        FlatInChatFileOpens.addName(to, name)
        FlatInChatFileOpens.addMime(to, mime)
        return FlatInChatFileOpens.endInChatFileOpens(to)
    }

    fun inChatFileKey(from: FileKeyOfChat): Int = when (from) {
        is FileKeyOfChat.Checksum -> {
            val text = text(from.text)
            FlatInChatFileKey.startInChatFileKey(to)
            FlatInChatFileKey.addVariant(to, FlatInChatFileKeyVariant.Checksum)
            FlatInChatFileKey.addText(to, text)
            FlatInChatFileKey.endInChatFileKey(to)
        }
        is FileKeyOfChat.Artifact -> {
            val id = text(from.id)
            val message = from.message?.let { text(it) } ?: 0
            FlatInChatFileKey.startInChatFileKey(to)
            FlatInChatFileKey.addVariant(to, FlatInChatFileKeyVariant.Artifact)
            FlatInChatFileKey.addId(to, id)
            FlatInChatFileKey.addMessage(to, message)
            FlatInChatFileKey.endInChatFileKey(to)
        }
    }

    fun inChatAllOf(from: AllOfOfChat): Int = when (from) {
        is AllOfOfChat.Block -> {
            val within = smallNumbers(from.within)
            FlatInChatAllOf.startInChatAllOf(to)
            FlatInChatAllOf.addVariant(to, FlatInChatAllOfVariant.Block)
            FlatInChatAllOf.addBlock(to, from.block)
            FlatInChatAllOf.addWithin(to, within)
            FlatInChatAllOf.endInChatAllOf(to)
        }
        AllOfOfChat.Reply -> {
            FlatInChatAllOf.startInChatAllOf(to)
            FlatInChatAllOf.addVariant(to, FlatInChatAllOfVariant.Reply)
            FlatInChatAllOf.endInChatAllOf(to)
        }
    }

    fun inChatAim(from: AimOfChat): Int = when (from) {
        AimOfChat.Usual -> {
            FlatInChatAim.startInChatAim(to)
            FlatInChatAim.addVariant(to, FlatInChatAimVariant.Usual)
            FlatInChatAim.endInChatAim(to)
        }
        is AimOfChat.At -> {
            val goal = inChatGoal(from.goal)
            FlatInChatAim.startInChatAim(to)
            FlatInChatAim.addVariant(to, FlatInChatAimVariant.At)
            FlatInChatAim.addGoal(to, goal)
            from.sent?.let { present { FlatInChatAim.addSent(to, it) } }
            FlatInChatAim.endInChatAim(to)
        }
        AimOfChat.End -> {
            FlatInChatAim.startInChatAim(to)
            FlatInChatAim.addVariant(to, FlatInChatAimVariant.End)
            FlatInChatAim.endInChatAim(to)
        }
    }

    fun inChatGoal(from: GoalOfChat): Int = when (from) {
        is GoalOfChat.Message -> {
            val message = text(from.message)
            FlatInChatGoal.startInChatGoal(to)
            FlatInChatGoal.addVariant(to, FlatInChatGoalVariant.Message)
            FlatInChatGoal.addMessage(to, message)
            FlatInChatGoal.endInChatGoal(to)
        }
        is GoalOfChat.Call -> {
            val key = text(from.key)
            FlatInChatGoal.startInChatGoal(to)
            FlatInChatGoal.addVariant(to, FlatInChatGoalVariant.Call)
            FlatInChatGoal.addKey(to, key)
            FlatInChatGoal.endInChatGoal(to)
        }
    }

    fun inChatWindow(from: WindowOfChat): Int {
        val first = text(from.first)
        val last = text(from.last)
        FlatInChatWindow.startInChatWindow(to)
        FlatInChatWindow.addFirst(to, first)
        FlatInChatWindow.addOffset(to, from.offset)
        FlatInChatWindow.addLast(to, last)
        FlatInChatWindow.addIsAtEnd(to, from.isAtEnd)
        FlatInChatWindow.addByHand(to, from.byHand)
        return FlatInChatWindow.endInChatWindow(to)
    }
}
