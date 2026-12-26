package io.cortexkit.alfonso.settings

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnReach
import io.cortexkit.alfonso.bridge.features.ReachAt
import io.cortexkit.alfonso.bridge.features.ReachPage
import io.cortexkit.alfonso.bridge.reach.GroupRow
import io.cortexkit.alfonso.bridge.reach.Reading
import io.cortexkit.alfonso.bridge.reach.Thing
import io.cortexkit.alfonso.bridge.reach.Title
import io.cortexkit.alfonso.bridge.reach.Trouble
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.PhoneWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.ReachWords
import io.cortexkit.alfonso.words.Sentence

/**
 * What this phone may use on a computer: its services, the groups of one, and the single things of one group. Only to read, because it's
 * changed on the computer.
 *
 * @param page null while the core has said nothing.
 */
@Composable
fun ReachScreen(page: ReachPage?, does: (OnReach) -> Unit, back: () -> Unit) {
    val at = page?.at ?: ReachAt.Services
    fun goes(to: ReachAt) = does(OnReach.GoTo(to))
    val above: ReachAt? = when (at) {
        ReachAt.Services -> null
        is ReachAt.Service -> ReachAt.Services
        is ReachAt.Group -> ReachAt.Service(at.service)
    }
    if (above != null) BackHandler { goes(above) }
    val leaves = if (above == null) back else ({ goes(above) })
    val words = page?.let(::ReachWords)
    when (at) {
        ReachAt.Services -> Shown(say(R.string.reach_title), page, words, page?.its?.reading, page?.its?.services != null, leaves, does) {
            val services = page?.its?.services.orEmpty()
            words?.nothing()?.let { item("nothing") { Empty(say(it), Sign.Phone) } }
            rowsCard(services, { it.id }) { row -> Row(words!!.service(row).of(row.title), end = ends(words.stands(row.stands)), onTap = { goes(ReachAt.Service(row.id)) }) }
            if (services.isNotEmpty()) words?.footer()?.let { note(say(it)) }
        }
        is ReachAt.Service -> {
            val service = page?.service
            Shown(titled(words, service?.title), page, words, service?.reading, service != null, leaves, does) {
                if (service == null || words == null) return@Shown
                words.gone(service.isGone)?.let { note(say(it)) }
                rowsCard(service.groups, { "group ${it.id}" }) { group -> GroupLine(group, words) { goes(ReachAt.Group(at.service, group.id)) } }
                rowsCard(service.things, { it.id }) { ThingLine(it, words) }
            }
        }
        is ReachAt.Group -> {
            val group = page?.group
            Shown(titled(words, group?.title), page, words, group?.reading, group != null, leaves, does) {
                if (group == null || words == null) return@Shown
                words.gone(group.isGone)?.let { note(say(it)) }
                rowsCard(group.things, { it.id }) { ThingLine(it, words) }
            }
        }
    }
}

/** What all three pages have in common: which computer it is, and how sure it is what they show. */
@Composable
private fun Shown(
    title: Words, page: ReachPage?, words: ReachWords?, reading: Reading?, isThere: Boolean, back: () -> Unit, does: (OnReach) -> Unit, content: PageScope.() -> Unit,
) {
    // Until the services of the computer have started, "not offered" only means "not yet".
    val isComing = page == null || !isThere && (reading?.trouble == null || reading.trouble == Trouble.NotOffered && page.isStarting)
    val clock = clock()
    val sure = if (isComing) null else timed { now -> words?.reading(now, clock) }
    Page(title, back, say(R.string.page_back), hasCome = !isComing) {
        if (page == null || isComing) return@Page
        item("on") { OnComputer(say(PhoneWords.on(page.on))) }
        if (sure != null) item("sure") {
            Card {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Paragraph(sure, tone = Tone.Ink)
                    if (reading?.trouble.canBeAskedAgain) SmallButton(say(R.string.try_again), { does(OnReach.Look) }, if (reading?.isUnderWay == true) Press.UnderWay else Press.Yes)
                }
            }
        }
        content()
        reading?.let { words?.unreadable(it) }?.let { note(say(it)) }
    }
}

/** A computer that is away is asked by itself as soon as it's back, and one that is too old can't say it. */
private val Trouble?.canBeAskedAgain get() = when (this) {
    null, Trouble.Away, Trouble.NotOffered -> false
    Trouble.NoAnswer, Trouble.Refused, Trouble.Unreadable -> true
}

@Composable
private fun titled(words: ReachWords?, title: Title?): Words = if (words == null || title == null) say(R.string.reach_title) else words.name(title).of(title)

/** A name that only programs use breaks where such names can be broken. */
@Composable
private fun Line.of(title: Title): Words = if (this is Line.Own && title is Title.Code) exact(text) else say(this)

@Composable
private fun ends(stands: Sentence?): End = if (stands == null) End.Arrow else End.Value(say(stands)) + End.Arrow

@Composable
private fun GroupLine(group: GroupRow, words: ReachWords, onTap: () -> Unit) =
    Row(words.name(group.title).of(group.title), group.detail?.let(::own), end = ends(words.stands(group.stands)), onTap = onTap)

@Composable
private fun ThingLine(thing: Thing, words: ReachWords) {
    // Why it isn't there stands in place of what it's about.
    val second = words.because(thing)?.let { say(it) } ?: thing.detail?.let(::own)
    Row(words.name(thing.title).of(thing.title), second, end = words.stands(thing)?.let { End.Value(say(it)) })
}
