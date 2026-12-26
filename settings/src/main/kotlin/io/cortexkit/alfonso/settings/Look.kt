package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PictureChoice
import io.cortexkit.alfonso.ui.PictureChoices
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.settings.R as Drawn

/** Light or dark. */
enum class Appearance(internal val words: Int) {
    /** As everything else on this phone. */
    System(R.string.look_system),
    Light(R.string.look_light),
    Dark(R.string.look_dark),
}

/**
 * The colors of the app's icon, in the order in which a person sees them. The drawings are made by scripts/make-icons.py.
 *
 * @property id under this name the app keeps the choice.
 */
enum class IconLook(val id: String, internal val words: Int, internal val picture: Int) {
    Cream("cream", R.string.icon_cream, Drawn.mipmap.ic_launcher_cream),
    Sand("sand", R.string.icon_sand, Drawn.mipmap.ic_launcher_sand),
    Butter("butter", R.string.icon_butter, Drawn.mipmap.ic_launcher_butter),
    Yellow("yellow", R.string.icon_yellow, Drawn.mipmap.ic_launcher_yellow),
    Peach("peach", R.string.icon_peach, Drawn.mipmap.ic_launcher_peach),
    Coral("coral", R.string.icon_coral, Drawn.mipmap.ic_launcher_coral),
    Pink("pink", R.string.icon_pink, Drawn.mipmap.ic_launcher_pink),
    Lilac("lilac", R.string.icon_lilac, Drawn.mipmap.ic_launcher_lilac),
    Sky("sky", R.string.icon_sky, Drawn.mipmap.ic_launcher_sky),
    Mint("mint", R.string.icon_mint, Drawn.mipmap.ic_launcher_mint),
    Lime("lime", R.string.icon_lime, Drawn.mipmap.ic_launcher_lime),
    Grey("grey", R.string.icon_grey, Drawn.mipmap.ic_launcher_grey),
    Sunrise("sunrise", R.string.icon_sunrise, Drawn.mipmap.ic_launcher_sunrise),
    Dawn("dawn", R.string.icon_dawn, Drawn.mipmap.ic_launcher_dawn),
    Lagoon("lagoon", R.string.icon_lagoon, Drawn.mipmap.ic_launcher_lagoon),
    Night("night", R.string.icon_night, Drawn.mipmap.ic_launcher_night),
    Black("black", R.string.icon_black, Drawn.mipmap.ic_launcher_black),
    Plum("plum", R.string.icon_plum, Drawn.mipmap.ic_launcher_plum),
}

/**
 * The color of the app's icon.
 *
 * @property offered what can be chosen.
 * @property isWaiting it's chosen, and the home screen still shows the one before.
 * @property hasFailed the last choice couldn't be kept.
 */
data class IconFacts(val chosen: IconLook, val offered: List<IconLook> = IconLook.entries, val isWaiting: Boolean = false, val hasFailed: Boolean = false)

/** @property vibrates whether the phone may vibrate under the finger. Null while nothing in the app does. */
data class LookFacts(val appearance: Appearance, val vibrates: Boolean?, val icon: IconFacts?)

/** What the person does with the look of the app. */
sealed interface OnLook {
    data class Appears(val appearance: Appearance) : OnLook
    data class Vibrates(val on: Boolean) : OnLook
    data class Icon(val look: IconLook) : OnLook
}

/** @param look null until the app has read what was chosen. */
@Composable
fun LookScreen(look: LookFacts?, does: (OnLook) -> Unit, back: () -> Unit) = Page(say(R.string.set_look), back, say(R.string.page_back), hasCome = look != null) {
    if (look == null) return@Page
    section(say(R.string.look_appearance))
    item("appearance") {
        RowsCard { for (one in Appearance.entries) Row(say(one.words), start = Start.AChoice(one == look.appearance), onTap = { does(OnLook.Appears(one)) }) }
    }
    if (look.vibrates != null) item("vibration") {
        RowsCard { ActionRow(say(R.string.look_haptics), Action.Switch(look.vibrates) { does(OnLook.Vibrates(it)) }, say(R.string.look_haptics_text)) }
    }
    val icon = look.icon ?: return@Page
    section(say(R.string.look_icon))
    item("icons") {
        Card {
            val choices = icon.offered.map { PictureChoice(say(it.words), it.picture) }
            PictureChoices(remember(choices) { choices }, icon.offered.indexOf(icon.chosen), { does(OnLook.Icon(icon.offered[it])) })
        }
    }
    if (icon.hasFailed) note(say(R.string.look_icon_failed))
    else if (icon.isWaiting) note(say(R.string.look_icon_later))
}
