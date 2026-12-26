package io.cortexkit.alfonso.writing

import androidx.compose.foundation.text.input.placeCursorAtEnd
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.InField
import io.cortexkit.alfonso.bridge.Kind

/** A core that answers when the test wants it to. */
internal class PlayedCore : ToCore {
    class Given(val kind: Kind, val computer: ComputerKey?, val number: Long, val then: (End) -> Unit)

    val all = ArrayList<Given>()
    private val open = ArrayList<Given>()

    override fun give(kind: Kind, computer: ComputerKey?, then: (End) -> Unit): Long =
        Given(kind, computer, all.size + 1L, then).also { all += it; open += it }.number

    /** Answers the oldest command of this kind that waits. */
    inline fun <reified K : Kind> answers(end: End) {
        val one = waiting().first { it.kind is K }
        takes(one)
        one.then(end)
    }

    /** Another process, which hears nothing of what this one has asked. */
    fun startsAnew() = open.clear()

    fun waiting(): List<Given> = open
    fun takes(one: Given) {
        open -= one
    }

    inline fun <reified K : Kind> count() = all.count { it.kind is K }
    inline fun <reified K : Kind> last() = all.last { it.kind is K }.kind as K
}

internal fun draft(text: String = "", edition: Long = 0, at: Long? = if (text.isEmpty()) null else 100, cursor: Long? = null) =
    End.Draft(InField(text, at, edition, cursor, null, false, emptyList(), null, null))

/** Time that goes on when the test says so. */
internal class PlayedTime : Later {
    private class One(val at: Long, val does: () -> Unit)

    private var now = 1_000L
    private val all = ArrayList<One>()

    override fun now() = now
    override fun after(milliseconds: Long, does: () -> Unit): () -> Unit {
        val one = One(now + milliseconds, does)
        all += one
        return { all -= one }
    }

    fun goes(milliseconds: Long) {
        val until = now + milliseconds
        while (true) {
            val next = all.filter { it.at <= until }.minByOrNull { it.at } ?: break
            all -= next
            now = next.at
            next.does()
        }
        now = until
    }
}

/** As the keyboard does it, at the place of the cursor. */
internal fun Writing.types(letters: String) {
    text.edit {
        val at = selection.end
        replace(at, at, letters)
    }
    typed()
}

internal fun Writing.cursorToEnd() = text.edit { placeCursorAtEnd() }
