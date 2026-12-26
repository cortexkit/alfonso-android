package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.Shortcut
import java.util.concurrent.Executor

/** The part of Android that shows the Fonsos in its own share sheet and at the app's icon. Every call can take a moment. */
internal interface PhoneShortcuts {
    /** These and no others. False when Android doesn't take them just now, as it does with an app in the back that asks often. */
    fun show(shortcuts: List<Shortcut>): Boolean

    /** Takes every trace of all of them away. */
    fun clear()
}

/**
 * The Fonsos in Android's own share sheet. The core says which ones, and each list takes the place of the one before.
 *
 * @param isOffered false in an app that can't be shared into yet. Then none is ever shown.
 * @param worker does one thing after the other, and not on the main thread.
 */
class FonsoShortcuts internal constructor(private val phone: PhoneShortcuts, private val isOffered: Boolean, private val worker: Executor) {
    // Only with the lock.
    private var wanted: List<Shortcut>? = null
    private var isShown = false

    /** Only the newest list counts. So one that is still on its way never comes after the call that takes all away. */
    @Synchronized
    internal fun show(shortcuts: List<Shortcut>) {
        wanted = shortcuts
        isShown = false
        work()
    }

    /**
     * Takes all of them away. To be said before a demo begins: its Fonsos aren't those of the person. After the phone has left its
     * account, it happens by itself.
     */
    fun clear() = show(emptyList())

    /** The app is in front again. Android takes now what it hasn't taken before. */
    @Synchronized
    fun again() {
        if (wanted != null && !isShown) work()
    }

    /** The app's icon has another color. For Android that is another entry of the start screen, and shortcuts belong to one of them. */
    @Synchronized
    fun iconHasChanged() {
        isShown = false
        again()
    }

    private fun work() = worker.execute {
        val shortcuts = synchronized(this) { wanted.takeUnless { isShown } } ?: return@execute
        val isDone = if (shortcuts.isEmpty() || !isOffered) true.also { phone.clear() } else phone.show(shortcuts)
        synchronized(this) { if (isDone && wanted === shortcuts) isShown = true }
    }
}
