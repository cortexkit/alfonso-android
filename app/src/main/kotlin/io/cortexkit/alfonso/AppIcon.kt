package io.cortexkit.alfonso

import android.content.ComponentName
import android.content.Context

/**
 * The colors of the app's icon, in the order in which a person sees them. The list comes from scripts/icons/colors.json.
 *
 * A color that isn't offered any more keeps its line here and its alias in the manifest. It only goes out of
 * [AppIcon.choices]. The app then turns it into butter at its next start. Without the alias, the phones that have this
 * color would have no icon at all after the update.
 *
 * @property id under this name the choice is saved, so it never changes.
 */
enum class IconColor(val id: String) {
    Cream("cream"),
    Sand("sand"),
    Butter("butter"),
    Yellow("yellow"),
    Peach("peach"),
    Coral("coral"),
    Pink("pink"),
    Lilac("lilac"),
    Sky("sky"),
    Mint("mint"),
    Lime("lime"),
    Grey("grey"),
    Sunrise("sunrise"),
    Dawn("dawn"),
    Lagoon("lagoon"),
    Night("night"),
    Black("black"),
    Plum("plum");

    /** The name of the alias in the manifest that shows this icon. Android remembers by it what is on, so it never changes. */
    internal val alias get() = "io.cortexkit.alfonso.icon.$id"
}

/** The part of Android's `PackageManager` that [AppIcon] needs. */
internal interface IconAliases {
    /** Null as long as nobody has switched this alias on or off. Then the manifest counts. */
    fun isOn(alias: String): Boolean?

    fun switch(alias: String, on: Boolean)
}

/** Where the choice is kept, also when the app ends. */
internal interface IconMemory {
    fun read(): String?

    /** Returns when the choice is really on the storage. False when it couldn't be written; then the one before still counts. */
    fun write(id: String): Boolean
}

/**
 * The color of the app's icon. Android can end the app at every single step of a change, and an app without an icon can't be
 * opened any more. So the new icon is always switched on before the old one goes off, and the choice is saved before both:
 * what is missing in the end is made up for at the next start.
 *
 * The app has one object of this. Every function asks Android or the storage and can take a moment, so none of them
 * belongs on the main thread.
 */
class AppIcon internal constructor(
    private val aliases: IconAliases,
    private val memory: IconMemory,
    /** What a person can choose from, in this order. */
    val choices: List<IconColor> = IconColor.entries,
) {
    constructor(context: Context) : this(AndroidIconAliases(context.applicationContext), FileIconMemory(context.applicationContext))

    /** Whether the aliases are known to be as the choice wants them. Saves the many questions each time the person leaves. */
    private var isRight = false

    /** The color that the person has chosen. The home screen shows it only after [applyWhenLeaving]. */
    val present: IconColor
        @Synchronized get() {
            val saved = memory.read()
            // Butter for everybody who has never chosen, and for a color that this version doesn't know or offer.
            return choices.find { it.id == saved } ?: IconColor.Butter
        }

    /** Only saves the choice. False when that didn't work, and then the color stays as it was. */
    @Synchronized
    fun choose(color: IconColor): Boolean {
        if (color == present) return true
        isRight = false
        return memory.write(color.id)
    }

    /**
     * Changes the icon, if another one was chosen. For the moment when the person leaves the app: home screens make the icon anew
     * then, and some versions of Android close the app. So this isn't for the way to the camera or to a page for picking
     * files, because their answer would get lost.
     */
    @Synchronized
    fun applyWhenLeaving() {
        if (!isRight) followTheChoice()
    }

    /** For each start of the app: finishes a change that was cut off. When all is well, it only looks. */
    @Synchronized
    fun putRight() = followTheChoice()

    /**
     * The part of the app that the home screen knows it by at this moment. Shortcuts have to be published for this one, and
     * again after a change, because Android shows only those of the alias that is on.
     */
    fun component(context: Context) = ComponentName(context, aliasThatIsOn())

    @Synchronized
    internal fun aliasThatIsOn(): String {
        val chosen = present
        // Until the person leaves, the old one is still on. In a change that was cut off both are, and the chosen one stays.
        return (listOf(chosen) + IconColor.entries).firstOrNull(::isOn)?.alias ?: chosen.alias
    }

    private fun followTheChoice() {
        val chosen = present
        if (!isOn(chosen)) {
            aliases.switch(chosen.alias, on = true)
            // Asked again and not believed: if Android hasn't done it, the old icon is the only one.
            if (!isOn(chosen)) return
        }
        for (other in IconColor.entries) {
            if (other != chosen && isOn(other)) aliases.switch(other.alias, on = false)
        }
        isRight = true
    }

    // In the manifest only butter is on. scripts/check-app.py makes sure of it.
    private fun isOn(color: IconColor) = aliases.isOn(color.alias) ?: (color == IconColor.Butter)
}
