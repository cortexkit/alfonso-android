package io.cortexkit.alfonso

import android.os.Bundle
import android.os.SystemClock
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.GoTo
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Lead
import io.cortexkit.alfonso.bridge.ScreenNote
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.Moments
import io.cortexkit.alfonso.ui.Typefaces
import io.cortexkit.alfonso.ui.WindowLayout
import io.cortexkit.alfonso.ui.things.facesOf
import io.cortexkit.alfonso.voice.RecordingEnd
import io.cortexkit.alfonso.writing.Writings
import io.cortexkit.alfonso.written.LastLaid
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

/** What the screens need for as long as the process lives. Android makes the activity anew whenever it likes, and this stays. */
internal class Screens(private val application: AlfonsoApplication, private val core: Core) {
    /** One thread for all small readings of the screens. It ends when nobody has needed it for ten seconds. */
    private val worker = ThreadPoolExecutor(1, 1, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { work -> Thread(work, "screens") }
        .apply { allowCoreThreadTimeOut(true) }
    private val main = application.mainExecutor

    val moments = Moments(core::timeOfDay, SystemClock::elapsedRealtime)
    val faces = facesOf(application.resources, core::picturesFolder, worker, core::pictureIsGone)
    val navigator: Navigator = Navigator { open.chooses(it) }
    val says = AndroidSays(application, worker, main)
    val putOff = PutOff(application, worker, main)
    val settings = AppSettings(application, worker, main)
    val lastTime = LastTime(application, worker, main)
    val documents = Documents(application, core, navigator)
    /** What the open room shows. The alerts look at it on their own thread. */
    @Volatile var seenPosts: SeenPosts? = null

    /** Whose chat stands at its newest message. Its page may be hidden all the same, see [isInFront]. */
    @Volatile private var readsNewest: FonsoId? = null

    /** The app's own window is on the screen, and not only the one for sharing or none. */
    @Volatile var isUp = false

    /** Main thread. */
    fun readsNewest(fonso: FonsoId, isThere: Boolean) {
        if (isThere) readsNewest = fonso else if (readsNewest == fonso) readsNewest = null
    }
    val chats: ChatPlaces = ChatPlaces(core, navigator, worker, main)
    val open: OpenPages = OpenPages({ kind -> core.command(kind) { if (it is End.Refused) refused(kind) } }, chats::opens, ::needsAtHome, ::needs, ::needsInBell)

    private fun refused(kind: Kind) = open.refused(kind)

    /** A finger moves the board aside, and the chat comes into sight. It's opened then, so that something stands there when the finger lets go. */
    val nearsChat = MutableStateFlow(false)
    private val layout = MutableStateFlow<WindowLayout?>(null)
    private var hasActivity = false

    fun laysOut(window: WindowLayout) { layout.value = window }

    /** The words in all fields for messages. */
    val writings = Writings.of(application, core, application.exchange, worker)

    val callPlace = CallPlace({ call, what, then -> core.command(Kind.Call(call, what), then = then) }, application.calls::hangUp, application.calls::startCamera) {
        // Android's page for a finger and the like waits as long as the phone is locked.
        application.androidPages.looksAgain()
    }

    init {
        // The first screen asks for it before it draws anything.
        worker.execute { application.nightMode.read() }
        // Before the first page wants them, so that it doesn't have to wait for the files.
        worker.execute { Typefaces.load(application) }
        // Finishes what was cut off when the icon last got another color.
        worker.execute { application.icon.putRight() }
        listens()
        CoroutineScope(main.asCoroutineDispatcher()).apply {
            launch {
                val before = core.before.filterNotNull().first()
                navigator.goesOn(before.screen?.page, core.timeOfDay(), before.endedItself)
                layout.filterNotNull().collect { navigator.laysOut(it is WindowLayout.Desk) }
            }
            launch { combine(navigator.where, core.pages.home, nearsChat) { where, home, nears -> (if (nears && where.pane == Pane.Board) where.copy(pane = Pane.Chat) else where) to home?.facts?.chosen }.distinctUntilChanged().collect { (where, fonso) -> open.follows(where, fonso) } }
            // Below the page of a call nobody can open a page, so this one comes from outside, such as a tapped alert, and has to be seen.
            launch { navigator.where.drop(1).collect { callPlace.closes() } }
            // Not from the screen, which hears of nothing while the app is in the back.
            launch { combine(core.pages.calls, core.pages.app) { calls, app -> calls?.facts?.call to (app?.facts?.leaving != null) }.collect { (call, isLeaving) -> callPlace.stands(call, isLeaving) } }
            launch { core.leads.collect { leads -> leads.forEach(::follow) } }
            launch {
                core.goTo.filterNotNull().collect {
                    navigator.goesTo(it)
                    core.went(it)
                }
            }
            launch {
                core.leftAccounts.drop(1).collect {
                    navigator.startsOver()
                    open.forget()
                    faces.forget()
                    chats.forget()
                    LastLaid.forget()
                    putOff.forget()
                    lastTime.forget()
                    // All of these functions were thrown away together with everything else of the account.
                    listens()
                }
            }
        }
    }

    /** For `onSaveInstanceState`. */
    fun keeps(all: Bundle) = forms.forEach { it.keeps(all, core, open) }

    /** For `onCreate`. Only the first activity of a process needs it: after that the core knows better what is filled in. */
    fun goesOn(kept: Bundle?) {
        if (hasActivity) return
        hasActivity = true
        if (kept != null) forms.forEach { it.goesOn(kept, open) }
    }

    /** A feature leads somewhere: after a tap on its page, or because something of it wants to be opened now. */
    private fun follow(lead: Lead) {
        val page = when (lead) {
            is Lead.To -> pageOf(lead.place)
            is Lead.Opens -> pageOf(lead.page)
        }
        when {
            // The card of an approval that has a page of its own. "Back" would only lead to it again.
            page is Destination.Recovery && navigator.where.value.above.lastOrNull() is Destination.Approval -> navigator.turnsInto(page)
            page != null -> navigator.open(page)
            // "Verify it's you" opens itself over everything, and what has no page yet waits for it.
            lead !is Lead.To -> return
            else -> when (val place = lead.place) {
                is GoTo.Fonso -> navigator.showFonso(place.fonso)
                is GoTo.Chat -> navigator.showChat(place.fonso)
                is GoTo.Web -> application.exchange.follow(application, place.address)
                is GoTo.Question, is GoTo.Approval, is GoTo.Connection, is GoTo.Removal, is GoTo.SignIn -> return
            }
        }
        core.followed(lead)
    }

    private fun listens() {
        application.alerts.open = { navigator.goesTo(it) { kind -> core.command(kind) } }
        // The page of a call lies over the chat, and the navigator knows nothing of it.
        application.alerts.isSeen = { isInFront(it, navigator.where.value, seenPosts, readsNewest.takeIf { isUp && !callPlace.isShown }) }
        // Until the fields have what the last process has left, null, and then the old note counts.
        core.onScreen = { if (writings.hasBegun) ScreenNote(navigator.note(core.timeOfDay()), place = "", words = writings.words()) else null }
    }
}

/** Tells the field for which something is recorded how loud it is, and how it has ended. */
internal class HeardByFields(private val writings: Writings) : RecorderForCore.Page {
    override fun onLevel(recording: RecordingId, level: Float) = writings.level(recording, level)
    override fun onEnd(recording: RecordingId, end: RecordingEnd) = writings.ended(recording, end)
}
