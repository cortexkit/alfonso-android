package io.cortexkit.alfonso.sheets

/**
 * One sheet of the core, as [Desk] sees it: something for which a page of Android's has to open over one of our screens. [S] is that
 * screen, an `Activity` in the app.
 *
 * Everything here happens on the main thread.
 */
internal interface Errand<in S> {
    /** The lower one opens first. Two sheets of two cores can have the same, so it doesn't say which sheet this is. */
    val number: Long

    /** What it's called in the record. Never anything of what it's about. */
    val kind: String

    /**
     * Prepares the page and opens it, now or later. Just before it opens, [Opening.mayShow] has to be asked. [opening] hears of the end,
     * and only the first one counts.
     */
    fun open(screen: S, opening: Opening)

    /** The page hasn't come, or hasn't said a word for too long. */
    fun gaveUp(name: String): End.Decided

    /** Android has taken a page of the kind [Shown.WithScreen] away without a word. */
    fun lost(): End = gaveUp("lost")

    /** The person has left a page of the kind [Shown.Tab]. */
    fun left(): End = gaveUp("left")

    /** Our screen has been in front for half a minute, and a page of the kind [Shown.LivesOn] hasn't said a word. */
    fun silent(): End = gaveUp("no answer")

    /**
     * The core has taken the sheet back. Its page is gone or was never there, and hasn't said a word.
     *
     * Null for most sheets: the core hears nothing more of them. For a sheet that the core still wants answered, because somebody can have
     * made or saved something a moment before, it's what the core hears now, or [End.Late]. **What Android itself says of such a
     * page then counts, too,** also after the core has taken the sheet back.
     */
    fun takenBack(): End? = null
}

/** What an [Errand] says while its page opens and closes. */
internal interface Opening {
    /** Whether the screen is still in front, and the core still wants it. If not, nothing may open, and the end is [End.NotShown]. */
    fun mayShow(): Boolean

    /** Whether the core still wants it, and nothing was said yet. If not, nothing new may begin, also when the person has just chosen. */
    fun isWaitedFor(): Boolean

    /** The page lies over the app now, or will in a moment. [close] asks Android to close it, as far as that's possible. */
    fun shown(how: Shown, close: () -> Unit)

    fun ended(end: End)
}

/** What becomes of a page of Android's when our screen isn't in front any more, and what it means when it is again. */
internal enum class Shown {
    /** Android's page for a finger. Android closes it with our screen, and it says how it has ended. */
    WithScreen,

    /** Google's page, or Android's dialog for a file. It goes on without our screen, and says how it has ended. */
    LivesOn,

    /** A browser that lies in our own task and says nothing. When our screen is in front again, the person has closed it. */
    Tab,

    /** A browser of its own. When our screen is in front again, that means nothing: the person may be looking for a code in another app. */
    Elsewhere,
}

/** How a page of Android's has ended. */
internal sealed interface End {
    /**
     * The core hears it, and the page doesn't open again.
     *
     * @property name what the record says.
     * @property said Android's own number for it.
     * @property unheard is called instead of [tell] when nobody hears it any more. It overwrites the secret bytes that came with it.
     */
    class Decided(val name: String, val said: Int? = null, val unheard: () -> Unit = {}, val tell: () -> Unit) : End

    /**
     * Nobody has decided anything, for example because of a phone call. The page opens again.
     *
     * @property most how often it may do so on the same screen, one time after the other. After that, it's [otherwise].
     * @property waitsForReturn whether it can open as soon as our screen comes back. If not, it waits its second in any case.
     */
    class Undecided(val name: String, val said: Int?, val most: Int, val waitsForReturn: Boolean, val otherwise: Decided) : End

    /**
     * Nobody can say yet how it has ended. The sheet stays open, and the next page may open. When its word comes after all, the core hears it,
     * however late that is and whether the core has taken the sheet back or not.
     */
    data object Late : End

    /** The page wasn't opened, because [Opening.mayShow] has said no. */
    data object NotShown : End
}

/** Runs something later on the main thread. */
internal interface Later {
    fun after(milliseconds: Long, action: Runnable)
    fun cancel(action: Runnable)
}
