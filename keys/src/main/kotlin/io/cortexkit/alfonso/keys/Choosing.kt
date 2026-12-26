package io.cortexkit.alfonso.keys

import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.features.OnSignIns
import io.cortexkit.alfonso.bridge.signins.Cost
import io.cortexkit.alfonso.bridge.signins.Sheet
import io.cortexkit.alfonso.bridge.signins.SheetShows
import io.cortexkit.alfonso.bridge.signins.SignInPage
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Option
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed

/** Another plan, how it's paid, or one of several versions of a key. What was chosen counts only with the button. */
@Composable
internal fun ChoosingSheet(sheet: Sheet, one: SignInPage?, does: (OnSignIns) -> Unit) {
    val words = signInWords()
    val shows = sheet.shows
    val closes = { does(OnSignIns.CloseSheet) }
    // Each opening has another number, and begins with what counts now.
    var chosen by rememberSaveable(sheet.id.number) { mutableStateOf(shows.current) }
    val press = if (sheet.canChoose || one == null) Press.Yes else pressOf(one, canChange = false)
    val cancel = @Composable { MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain) }
    if (shows is SheetShows.Over) return Sheet(closes, say(words.over(shows.sheetOver)), foot = { MainButton(say(R.string.done), closes) })
    val title = words.title(sheet)?.let { say(it) } ?: return
    when (shows) {
        is SheetShows.Plans -> Sheet(
            closes, title, words.found(shows)?.let { say(it) },
            foot = {
                chosen?.let { plan -> MainButton(say(R.string.sign_in_set_plan), { does(OnSignIns.ChoosePlan(sheet.id, plan)) }, press) }
                if (shows.canFind) MainButton(say(R.string.sign_in_let_find), { does(OnSignIns.ChoosePlan(sheet.id, null)) }, press, ButtonLook.Plain)
                cancel()
            },
        ) {
            for (plan in shows.plans) Option(say(words.plan(plan)), chosen == plan.tier, { chosen = plan.tier }, words.price(plan)?.let { say(it) }, badge = words.badge(plan)?.let { say(it) })
        }
        is SheetShows.Cost -> Sheet(
            closes, title,
            foot = {
                shows.choices.find { it.cost.name == chosen }?.let { choice -> MainButton(say(R.string.sign_in_save), { does(OnSignIns.ChooseCost(sheet.id, choice.cost)) }, press) }
                cancel()
            },
        ) { Costs(shows, chosen) { chosen = it.name } }
        is SheetShows.Versions -> Sheet(
            closes, title, say(R.string.sign_in_versions_intro),
            foot = {
                chosen?.let { version -> MainButton(say(R.string.sign_in_versions_keep), { does(OnSignIns.ChooseVersion(sheet.id, version)) }, press) }
                cancel()
            },
        ) {
            for (version in shows.versions) {
                val title2 = timed { now -> words.version(version, now).let { Timed(it.title, it.changesAt) } } ?: continue
                Option(
                    title2, chosen == version.item, { chosen = version.item }, timed { now -> words.version(version, now).let { heading -> heading.text?.let { Timed(it, heading.changesAt) } } },
                    badge = words.inUse(version)?.let { say(it) },
                )
            }
            Note(say(R.string.sign_in_versions_outcome) + say(R.string.sign_in_versions_offline))
        }
        is SheetShows.Over -> Unit
    }
}

@Composable
private fun ColumnScope.Costs(shows: SheetShows.Cost, chosen: String?, chooses: (Cost) -> Unit) {
    val words = signInWords()
    for (choice in shows.choices) {
        val isOn = choice.cost.name == chosen
        // What is lost with a choice is said once it's chosen, right where the person looks.
        val costs = if (isOn) words.costs(choice).map { say(it) }.reduceOrNull(Words::plus) else null
        Option(say(words.title(choice)), isOn, { chooses(choice.cost) }, say(words.text(choice)), if (choice.available) Press.Yes else Press.Not(say(R.string.sign_in_cost_withdrawn)), costs)
    }
    Note(say(R.string.sign_in_cost_note))
}

/** What counts now, so that the sheet opens with it. Null when nothing does, and for the versions, where nobody may choose for the person. */
private val SheetShows.current: String? get() = when (this) {
    is SheetShows.Plans -> plans.find { it.current }?.tier
    is SheetShows.Cost -> choices.find { it.current }?.cost?.name
    is SheetShows.Versions, is SheetShows.Over -> null
}
