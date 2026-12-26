package io.cortexkit.alfonso.sheets

import java.util.PriorityQueue

/** The main thread and its clock. Time goes by only when a test says so. */
internal class PlayedTime : Later {
    private class Event(val at: Long, val order: Long, val action: Runnable)

    private val events = PriorityQueue<Event>(compareBy({ it.at }, { it.order }))
    private var given = 0L
    var now = 0L
        private set

    override fun after(milliseconds: Long, action: Runnable) {
        events += Event(now + milliseconds, given++, action)
    }

    override fun cancel(action: Runnable) {
        events.removeAll { it.action === action }
    }

    fun live(span: Long) {
        val end = now + span
        while (true) {
            val next = events.peek() ?: break
            if (next.at > end) break
            events.remove()
            now = next.at
            next.action.run()
        }
        now = end
    }
}
