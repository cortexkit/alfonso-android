// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InThreadsGroup as FlatInThreadsGroup
import io.cortexkit.alfonso.bridge.flat.InThreadsMessage as FlatInThreadsMessage
import io.cortexkit.alfonso.bridge.flat.InThreadsThreadPage as FlatInThreadsThreadPage
import io.cortexkit.alfonso.bridge.threads.Group as GroupOfThreads
import io.cortexkit.alfonso.bridge.threads.Message as MessageOfThreads
import io.cortexkit.alfonso.bridge.threads.ThreadPage as ThreadPageOfThreads

/** Each function puts one value into the buffer and returns its place there. */
internal class ThreadsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inThreadsThreadPage(from: ThreadPageOfThreads): Int {
        val anchor = from.anchor?.let { text(it) } ?: 0
        val groups = places(from.groups) { inThreadsGroup(it) }
        FlatInThreadsThreadPage.startInThreadsThreadPage(to)
        FlatInThreadsThreadPage.addPhase(to, from.phase.ordinal)
        from.reading?.let { present { FlatInThreadsThreadPage.addReading(to, it.ordinal) } }
        FlatInThreadsThreadPage.addAnchor(to, anchor)
        FlatInThreadsThreadPage.addGroups(to, groups)
        FlatInThreadsThreadPage.addMoreOlder(to, from.moreOlder)
        FlatInThreadsThreadPage.addMoreNewer(to, from.moreNewer)
        FlatInThreadsThreadPage.addOlderFailed(to, from.olderFailed)
        return FlatInThreadsThreadPage.endInThreadsThreadPage(to)
    }

    fun inThreadsGroup(from: GroupOfThreads): Int {
        val messages = places(from.messages) { inThreadsMessage(it) }
        FlatInThreadsGroup.startInThreadsGroup(to)
        FlatInThreadsGroup.addSide(to, from.side.ordinal)
        FlatInThreadsGroup.addMessages(to, messages)
        FlatInThreadsGroup.addSentAt(to, from.sentAt)
        return FlatInThreadsGroup.endInThreadsGroup(to)
    }

    fun inThreadsMessage(from: MessageOfThreads): Int {
        val id = text(from.id)
        val words = all.words.inWordsWritten(from.words)
        FlatInThreadsMessage.startInThreadsMessage(to)
        FlatInThreadsMessage.addId(to, id)
        FlatInThreadsMessage.addSentAt(to, from.sentAt)
        FlatInThreadsMessage.addWords(to, words)
        from.urgency?.let { present { FlatInThreadsMessage.addUrgency(to, it.ordinal) } }
        return FlatInThreadsMessage.endInThreadsMessage(to)
    }
}
