// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InThreadsGroup as FlatInThreadsGroup
import io.cortexkit.alfonso.bridge.flat.InThreadsMessage as FlatInThreadsMessage
import io.cortexkit.alfonso.bridge.flat.InThreadsThreadPage as FlatInThreadsThreadPage
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten
import io.cortexkit.alfonso.bridge.threads.Group as GroupOfThreads
import io.cortexkit.alfonso.bridge.threads.Message as MessageOfThreads
import io.cortexkit.alfonso.bridge.threads.Phase as PhaseOfThreads
import io.cortexkit.alfonso.bridge.threads.Reading as ReadingOfThreads
import io.cortexkit.alfonso.bridge.threads.Side as SideOfThreads
import io.cortexkit.alfonso.bridge.threads.ThreadPage as ThreadPageOfThreads
import io.cortexkit.alfonso.bridge.threads.Urgency as UrgencyOfThreads

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ThreadsReader(private val all: DownReader) {
    private val inThreadsGroupMessages = FlatInThreadsMessage()
    private val inThreadsMessageWords = FlatInWordsWritten()
    private val inThreadsThreadPageGroups = FlatInThreadsGroup()

    fun inThreadsThreadPage(from: FlatInThreadsThreadPage, last: ThreadPageOfThreads? = null): ThreadPageOfThreads = ThreadPageOfThreads(
        phase = inThreadsPhase(from.phase()),
        reading = if (from.hasReading()) inThreadsReading(from.reading()) else null,
        anchor = from.anchor(),
        groups = if (from.groupsSame()) before(last).groups else list(from.groupsLength()) { inThreadsGroup(from.groups(inThreadsThreadPageGroups, it)) },
        moreOlder = from.moreOlder(),
        moreNewer = from.moreNewer(),
        olderFailed = from.olderFailed(),
    )

    fun inThreadsPhase(number: Int): PhaseOfThreads = PhaseOfThreads.entries[number]

    fun inThreadsReading(number: Int): ReadingOfThreads = ReadingOfThreads.entries[number]

    fun inThreadsGroup(from: FlatInThreadsGroup): GroupOfThreads = GroupOfThreads(
        side = inThreadsSide(from.side()),
        messages = list(from.messagesLength()) { inThreadsMessage(from.messages(inThreadsGroupMessages, it)) },
        sentAt = from.sentAt(),
    )

    fun inThreadsSide(number: Int): SideOfThreads = SideOfThreads.entries[number]

    fun inThreadsMessage(from: FlatInThreadsMessage): MessageOfThreads = MessageOfThreads(
        id = from.id(),
        sentAt = from.sentAt(),
        words = all.words.inWordsWritten(from.words(inThreadsMessageWords)),
        urgency = if (from.hasUrgency()) inThreadsUrgency(from.urgency()) else null,
    )

    fun inThreadsUrgency(number: Int): UrgencyOfThreads = UrgencyOfThreads.entries[number]
}
