package io.cortexkit.alfonso

import android.app.Activity
import android.app.ActivityManager
import android.content.Context
import android.view.Display
import kotlin.math.abs

/**
 * Whether the display should stay at 60 pictures a second for this app.
 *
 * Cheap phones have displays for 90 or 120 by now, with a processor that can't make so many. There, 60 even ones move more smoothly than 120 of
 * which half come late, and the battery lasts longer. Android has no word for such a phone, but its memory says it well enough: this finds the
 * ones that are sold with up to 4 GB. All others show as many pictures as their display can.
 */
internal fun Context.isWeakPhone(): Boolean =
    isWeak(ActivityManager.MemoryInfo().also(getSystemService(ActivityManager::class.java)::getMemoryInfo).totalMem)

/** What phones say of their memory is less than what stands on their box. */
internal fun isWeak(memory: Long): Boolean = memory < 4_500_000_000

/** Asks Android for 60 pictures a second in this window. It's only a wish: somebody who has chosen a rate for all apps keeps that one. */
internal fun Activity.asksForSixtyPictures() {
    @Suppress("DEPRECATION") // The newer way doesn't exist on Android 10.
    val display = windowManager.defaultDisplay
    val mode = sixtyOf(display.mode.asShown(), display.supportedModes.map { it.asShown() }) ?: return
    if (window.attributes.preferredDisplayModeId != mode) window.attributes = window.attributes.apply { preferredDisplayModeId = mode }
}

/** A way in which a display can show: its number, its size and how many pictures a second. */
internal data class DisplayShows(val id: Int, val wide: Int, val high: Int, val rate: Float)

private fun Display.Mode.asShown() = DisplayShows(modeId, physicalWidth, physicalHeight, refreshRate)

/** The number of the way that comes closest to 60, as large as the display is now. Another size would make everything on it jump. */
internal fun sixtyOf(now: DisplayShows, all: List<DisplayShows>): Int? =
    all.filter { it.wide == now.wide && it.high == now.high }.minByOrNull { abs(it.rate - 60f) }?.id
