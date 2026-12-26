package io.cortexkit.alfonso.diagram

import java.util.concurrent.ExecutionException
import java.util.concurrent.Future
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException

/**
 * Makes diagrams out of their sources in Mermaid's language, one at a time, and keeps the last ones. The app has one of it.
 *
 * The library for it is loaded at the first diagram, so nobody pays for it at the start. A diagram that can't be drawn exactly,
 * or not within two seconds, is `null`, and then the source is shown as code.
 *
 * The functions that draw wait for the result, so they don't belong on the main thread. An interruption ends the waiting.
 */
class Diagrams internal constructor(
    private val engine: () -> Engine,
    private val words: () -> Words,
    private val longest: Long,
) {
    constructor() : this({ NativeDiagrams }, { PhoneWords() }, LONGEST)

    private data class Key(val source: String, val width: Float, val isDark: Boolean)

    /** @property diagram `null` if it can't be drawn. That's worth remembering, too. */
    private class Answer(val diagram: Diagram?)

    private class Last<V> : LinkedHashMap<Key, V>(KEPT * 2, 0.75f, true) {
        override fun removeEldestEntry(eldest: Map.Entry<Key, V>) = size > KEPT
    }

    /** Only [answers] itself is its lock, and nobody holds it for longer than a look. So the main thread may look, too. */
    private val answers = Last<Answer>()

    /** Whoever holds this lets a diagram be drawn. */
    private val turn = Any()

    /** Those that took too long. They'd do it again each time their reply comes to the screen. Guarded by [turn]. */
    private val slow = Last<Unit>()

    /** The one that nobody waits for any more. It ends itself soon, but it may not have done so yet. Guarded by [turn]. */
    private var late: Future<*>? = null

    // The thread ends when nobody has needed it for ten seconds. Its low priority leaves the processor to the screen. Its stack
    // is four times as large as Java's default: a source with deep nesting that needs more would end the whole app.
    private val thread =
        ThreadPoolExecutor(1, 1, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { work ->
            Thread(null, work, "diagrams", 4L * 1024 * 1024).apply { priority = Thread.NORM_PRIORITY - 1 }
        }.apply { allowCoreThreadTimeOut(true) }

    /** The diagram, if it's kept already. This doesn't wait. */
    fun kept(source: String, width: Float, isDark: Boolean): Diagram? = answerOf(Key(source, width, isDark))?.diagram

    /**
     * Lays a diagram out.
     *
     * @param width the room in dp. A diagram that is wider is made smaller, but only as far as its words can be read. So the
     *   result can be wider, and whoever shows it makes it smaller still or lets it be moved.
     */
    fun draw(source: String, width: Float, isDark: Boolean): Diagram? {
        // Rust refuses it, too. Here it's only that so large a text isn't kept for nothing: it has at least so many bytes.
        if (source.length > LARGEST_SOURCE) return null
        val key = Key(source, width, isDark)
        answerOf(key)?.let { return it.diagram }
        synchronized(turn) {
            // Somebody else may have asked for the same one while this one waited.
            answerOf(key)?.let { return it.diagram }
            if (key in slow || !isFree()) return null
            val begun = thread.submit<Diagram?> { layOut(key) }
            val diagram = try {
                begun.get(longest, TimeUnit.MILLISECONDS)
            } catch (_: TimeoutException) {
                slow[key] = Unit
                late = begun
                return null
            } catch (_: ExecutionException) {
                // For example a phone whose storage has lost the library.
                null
            } catch (stopped: InterruptedException) {
                late = begun
                throw stopped
            }
            synchronized(answers) { answers[key] = Answer(diagram) }
            return diagram
        }
    }

    /**
     * Lays out the diagrams of one reply, in their order. Only the first eight different ones are tried: more of them would keep
     * a cheap phone at work for a long time, and nobody has asked for that. The others are `null`.
     */
    fun drawReply(sources: List<String>, width: Float, isDark: Boolean): List<Diagram?> {
        val tried = sources.distinct().take(IN_A_REPLY).associateWith { draw(it, width, isDark) }
        return sources.map { tried[it] }
    }

    private fun answerOf(key: Key) = synchronized(answers) { answers[key] }

    /** Waits for the one that took too long, but not for ever. `false` says that now isn't the time for another one. */
    private fun isFree(): Boolean {
        try {
            late?.get(longest, TimeUnit.MILLISECONDS)
        } catch (_: TimeoutException) {
            return false
        } catch (_: ExecutionException) {
            // It's over, and that's all that counts.
        }
        late = null
        return true
    }

    private fun layOut(key: Key): Diagram? =
        engine().draw(key.source.toByteArray(), key.width, key.isDark, longest, words())?.let(::diagramOf)

    private companion object {
        /** In milliseconds. */
        const val LONGEST = 2_000L
        const val LARGEST_SOURCE = 16 * 1024
        const val KEPT = 16
        const val IN_A_REPLY = 8
    }
}
