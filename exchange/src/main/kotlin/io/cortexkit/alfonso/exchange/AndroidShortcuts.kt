package io.cortexkit.alfonso.exchange

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import androidx.core.content.pm.ShortcutInfoCompat
import androidx.core.content.pm.ShortcutManagerCompat
import androidx.core.graphics.createBitmap
import androidx.core.graphics.drawable.IconCompat
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FacePixels
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Shortcut
import io.cortexkit.alfonso.bridge.readFacePixels
import java.io.File

/** The same word stands in the list of the app's share targets (`res/xml/shortcuts.xml` in `app/`). */
private const val CATEGORY = "io.cortexkit.alfonso.category.FONSO"

/** Android's sizes for an icon that it cuts into the form of the phone. It surely shows what is within the inner circle. */
private const val SIDE = 108
private const val INNER = 66

/**
 * @param entry the name under which the start screen knows the app now, because its icon has several.
 * @param opens what a tap on the start screen opens.
 */
internal class AndroidShortcuts(
    private val context: Context,
    private val pictures: File,
    private val entry: () -> ComponentName,
    private val opens: (FonsoId) -> Intent,
) : PhoneShortcuts {
    override fun show(shortcuts: List<Shortcut>): Boolean = try {
        val entry = entry()
        // Android throws for one without a name.
        val named = shortcuts.filter { it.name.isNotBlank() }
        val all = named.mapIndexed { place, one ->
            ShortcutInfoCompat.Builder(context, one.fonso.text)
                .setActivity(entry)
                .setShortLabel(one.name)
                .setIcon(IconCompat.createWithAdaptiveBitmap(icon(one.face)))
                .setIntent(opens(one.fonso))
                .setCategories(setOf(CATEGORY))
                .setLongLived(true)
                .setRank(place)
                .build()
        }
        val ids = named.map { it.fonso.text }
        // Android keeps a long-lived one that it has used elsewhere, for example beside an alert, also when it's in the list no more.
        val others = shown(ShortcutManagerCompat.FLAG_MATCH_CACHED or ShortcutManagerCompat.FLAG_MATCH_DYNAMIC) - ids.toSet()
        // One that somebody has put onto the start screen, and that was switched off when the phone left its account.
        ShortcutManagerCompat.enableShortcuts(context, all)
        val isDone = ShortcutManagerCompat.setDynamicShortcuts(context, all)
        if (others.isNotEmpty()) ShortcutManagerCompat.removeLongLivedShortcuts(context, others)
        isDone
    } catch (_: IllegalStateException) {
        // The person hasn't unlocked the phone since its start.
        false
    } catch (_: IllegalArgumentException) {
        // This phone takes fewer, or the entry has changed just now.
        false
    }

    override fun clear() {
        try {
            val all = shown(ShortcutManagerCompat.FLAG_MATCH_CACHED or ShortcutManagerCompat.FLAG_MATCH_DYNAMIC or ShortcutManagerCompat.FLAG_MATCH_PINNED)
            ShortcutManagerCompat.removeAllDynamicShortcuts(context)
            if (all.isEmpty()) return
            ShortcutManagerCompat.removeLongLivedShortcuts(context, all)
            // What the person has put onto the start screen, only they can take away. It turns grey and opens nothing.
            ShortcutManagerCompat.disableShortcuts(context, all, null)
        } catch (_: IllegalStateException) {
            // As above. Then none can be seen either.
        }
    }

    private fun shown(flags: Int) = ShortcutManagerCompat.getShortcuts(context, flags).map { it.id }

    /** The Fonso in the middle of its color. */
    private fun icon(face: Face): Bitmap {
        val look = lookOf(face, pictures)
        val density = context.resources.displayMetrics.density
        val icon = createBitmap((SIDE * density).toInt(), (SIDE * density).toInt())
        val canvas = Canvas(icon)
        canvas.drawColor(look.color)
        val picture = look.fonso?.bitmap() ?: return icon
        val from = (SIDE - INNER) / 2 * density
        canvas.drawBitmap(picture, null, RectF(from, from, from + INNER * density, from + INNER * density), Paint(Paint.FILTER_BITMAP_FLAG))
        return icon
    }
}

/**
 * What a shortcut shows, before it's drawn.
 *
 * @property color what fills it.
 * @property fonso what stands in the middle, if there is a picture.
 */
internal class ShortcutLook(val color: Int, val fonso: FacePixels?)

/** Without a picture there's only the Fonso's color, or grey. */
internal fun lookOf(face: Face, pictures: File) =
    ShortcutLook(face.color?.let { it.number or Color.BLACK } ?: Color.LTGRAY, face.file?.let { readFacePixels(pictures, it) })
