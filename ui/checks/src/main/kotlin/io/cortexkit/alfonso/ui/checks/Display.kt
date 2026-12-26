package io.cortexkit.alfonso.ui.checks

/**
 * How a screen is looked at: the size of the display in dp, light or dark, how large the person reads, and what Android has at the bottom.
 *
 * @property suffix stands behind the name of the picture. The light one has none.
 * @property fontScale the person's setting for larger text. Android's largest is 2.
 * @property top the height of the status bar in dp.
 * @property bottom the height of the line for gestures, or of the three buttons.
 * @property keyboard how much of the display the keyboard covers, from below. The picture has nothing in its place.
 */
enum class Display(val suffix: String, val width: Int, val height: Int, val isDark: Boolean, val fontScale: Float, val top: Int, val bottom: Int, val keyboard: Int = 0) {
    Light("", 360, 820, isDark = false, fontScale = 1f, top = 32, bottom = 24),
    Dark("-dark", 360, 820, isDark = true, fontScale = 1f, top = 32, bottom = 24),

    /** Text at 200 %. */
    Large("-large", 360, 820, isDark = false, fontScale = 2f, top = 32, bottom = 24),
    LargeDark("-large-dark", 360, 820, isDark = true, fontScale = 2f, top = 32, bottom = 24),

    /** The smallest phone, with Android's three buttons. */
    Small("-small", 320, 640, isDark = false, fontScale = 1f, top = 24, bottom = 48),

    /** The same with the keyboard, which leaves the least room of all. */
    Keyboard("-keyboard", 320, 640, isDark = false, fontScale = 1f, top = 24, bottom = 48, keyboard = 290),

    /** The smallest phone, keyboard open, and the largest letters. */
    KeyboardLarge("-keyboard-large", 320, 640, isDark = false, fontScale = 2f, top = 24, bottom = 48, keyboard = 290),

    /** Lying on its side. A page is at most half as wide as this, whether it stands alone or beside another one. */
    Tablet("-tablet", 1200, 800, isDark = false, fontScale = 1f, top = 24, bottom = 24),

    /** No phone is so long. On it a list makes all its pieces, so everything on a page can be looked at in one go. */
    Long("-long", 360, 6000, isDark = false, fontScale = 1f, top = 32, bottom = 24),
    ;

    internal val hasButtons get() = bottom >= 48

    /** For Robolectric: 3 pixels for each dp, as on most phones. */
    internal val qualifiers get() = "w${width}dp-h${height}dp-${if (width > height) "land" else "port"}-${if (isDark) "night" else "notnight"}-xxhdpi"

    companion object {
        const val PIXELS = 3

        /** What every page is looked at in once. Its other states only need [Light]. */
        val all = listOf(Light, Dark, Large, Small)
    }
}
