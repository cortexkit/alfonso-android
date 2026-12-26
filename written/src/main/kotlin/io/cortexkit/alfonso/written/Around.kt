package io.cortexkit.alfonso.written

import android.graphics.Bitmap
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.words.Sentence

/**
 * Which links lead somewhere just now. One that doesn't is drawn as words, and a tap on it does nothing.
 *
 * A page that hears of more links gives another object, and then only the links are drawn anew: nothing is measured. So this has to be the same
 * object, or an equal one, as long as nothing has changed.
 */
fun interface OpensWhat {
    fun opens(target: Target): Boolean

    companion object {
        /** Links to the web always open. Whether anything else can be opened is known to the page, which hears it from the app's Rust side. */
        val WebOnly = OpensWhat { it is Target.Web }
    }
}

/**
 * A passage with a color behind it that stays, such as one with a note on it.
 *
 * @property key what it belongs to. A passage of several parts has one for each of them, all with the same key.
 * @property says what a tap on it does, as an action for TalkBack.
 * @property under the color of a line below its words, for a ground so pale that not everybody sees it. 0 for none.
 */
data class Tint(val key: Any, val from: Spot, val to: Spot, val color: Int, val says: Sentence? = null, val under: Int = 0)

/**
 * What only the page knows while words are drawn or touched. Measuring asks for nothing of it, so nothing here can move a word. Everything is asked on
 * the main thread.
 */
interface Around {
    val opens: OpensWhat

    /** The picture of a Fonso that is named among the words. Null until it's there. */
    fun face(id: String): Bitmap? = null

    /** Its color as 0xffrrggbb. Null when nobody knows it. */
    fun color(id: String): Int? = null

    /** How far a wide table or piece of code has been moved sideways, in pixels: the one with this place among those of the block. */
    fun sideways(block: Long, box: Int): Int? = null

    /** The code with this way inside of the block was copied just now. */
    fun isCopied(block: Long, within: List<Long>): Boolean = false

    /** What is marked, if it's something in this text. */
    val marking: Marking? get() = null

    /** Passages that keep a color behind them. */
    val tints: List<Tint> get() = emptyList()

    /** For words that stand alone. */
    object Nothing : Around {
        override val opens = OpensWhat.WebOnly
    }
}
