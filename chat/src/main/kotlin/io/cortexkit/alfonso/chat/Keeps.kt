package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.staticCompositionLocalOf
import io.cortexkit.alfonso.bridge.chat.Opens
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.written.Laid
import io.cortexkit.alfonso.written.diagrams
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

/** Where the words of a chat are measured. A test can take the main thread, so that it doesn't have to wait. */
internal val LocalMeasuring = staticCompositionLocalOf<CoroutineContext> { Dispatchers.Default }

/** The pieces of the chat that is open, with the thread that makes them. */
internal class KeptChat(val setting: Setting, private val pieces: Pieces) {
    /** What the list shows. */
    var list by mutableStateOf<ChatList?>(null)
        private set

    /** The last place that the core has named and to which the list hasn't gone yet. */
    var goal: Opens? = null

    // A page that was closed can still be at work when the next one begins.
    private val turn = Mutex()

    /** Follows the pages of the core for as long as the chat is on the screen. Of those that come while one is at work only the newest counts. */
    suspend fun follows(on: CoroutineContext, newest: () -> ChatShown?) {
        while (true) {
            val page = newest()
            val next = turn.withLock { withContext(on) { if (page != null && page !== list?.page) pieces.take(page) else pieces.goesOn() } }
            if (next != null) {
                next.opens?.let { goal = it }
                list = next
            } else snapshotFlow { newest() }.first { it != null && it !== list?.page }
        }
    }

    // ---- What stays in memory ----

    /** The texts of which something is near, with the blocks that are. */
    private var near = emptyMap<Laid, IntRange>()

    /**
     * Gives back the drawn words that are far from what is in sight, and makes those that come near. The heights of all of them stay.
     *
     * @param seen the places of the pieces in sight.
     */
    suspend fun sees(list: ChatList, seen: IntRange, on: CoroutineContext) {
        val away = SCREENS * (seen.last - seen.first + 1)
        val now = LinkedHashMap<Laid, IntRange>()
        for (at in maxOf(0, seen.first - away)..minOf(list.pieces.lastIndex, seen.last + away)) {
            val part = (list.pieces[at].what as? What.Text)?.part ?: continue
            val laid = list.texts[part.key]?.laid ?: continue
            val block = laid.placeOf(part.number).takeIf { it >= 0 } ?: continue
            now[laid] = now[laid]?.let { minOf(it.first, block)..maxOf(it.last, block) } ?: block..block
        }
        if (now == near) return
        for ((laid, _) in near) if (laid !in now) laid.keeps(1, 0)
        for ((laid, blocks) in now) laid.keeps(blocks.first, blocks.last)
        near = now
        withContext(on) {
            for ((laid, blocks) in now) for (at in blocks) {
                ensureActive()
                if (laid.blocks[at].drawn == null) laid.make(at)
            }
        }
    }

    private companion object {
        /** So many screens above and below stay drawn. */
        const val SCREENS = 2
    }
}

/**
 * The chat that was open last. Compose forgets everything of a page over which another one lies, and whoever comes back from a picture should find the
 * chat there at once.
 */
object LastChat {
    private var kept: KeptChat? = null
    private var work: KeptChat? = null
    private val desk = LinkedHashMap<FonsoId, KeptChat>(2, 0.75f, true)

    internal fun of(setting: Setting, isWork: Boolean, atDesk: FonsoId? = null, new: () -> KeptChat): KeptChat {
        if (atDesk != null) return desk[atDesk]?.takeIf { it.setting == setting } ?: new().also {
            desk[atDesk] = it
            if (desk.size > 2) desk.remove(desk.keys.first())
        }
        // The Fonso's chat may still be drawn below a transcript during navigation.
        val before = if (isWork) work else kept
        return before?.takeIf { it.setting == setting } ?: new().also { if (isWork) work = it else kept = it }
    }

    /** For the tests. */
    internal fun shown(): ChatList? = kept?.list

    /** The phone has left its account, and nobody's words may stay. */
    fun forget() {
        kept = null
        work = null
        desk.clear()
    }
}

/** The chat as the list shows it. Its list is null until the first screen of words is measured. */
@Composable
internal fun rememberChat(page: ChatShown?, setting: Setting, isWork: Boolean, atDesk: FonsoId? = null): KeptChat {
    val diagrams = diagrams
    val on = LocalMeasuring.current
    val kept = remember(setting, isWork, atDesk) { LastChat.of(setting, isWork, atDesk) { KeptChat(setting, Pieces(setting, diagrams)) } }
    val newest by rememberUpdatedState(page)
    LaunchedEffect(kept, on) { kept.follows(on) { newest } }
    return kept
}
