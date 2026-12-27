package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.features.ReachPage
import io.cortexkit.alfonso.bridge.reach.Because
import io.cortexkit.alfonso.bridge.reach.Is
import io.cortexkit.alfonso.bridge.reach.Reading
import io.cortexkit.alfonso.bridge.reach.ServiceRow
import io.cortexkit.alfonso.bridge.reach.Stands
import io.cortexkit.alfonso.bridge.reach.Thing
import io.cortexkit.alfonso.bridge.reach.Title
import io.cortexkit.alfonso.bridge.reach.Trouble

/** The words for what a phone may use on a computer. What a service calls its groups and things, and says about them, stands there as it is. */
class ReachWords(private val page: ReachPage) {
    private val computer = page.on

    /** At the foot of the list of the services. */
    fun footer(): Sentence = say(R.string.reach_footer, computer.calledComputer())

    /** The name of a service: ours for each that belongs to CortexKit, so that it's the same in the whole app. */
    fun service(row: ServiceRow): Line = knownPart(row.id)?.let { Line.Ours(say(R.string.name_alone, it)) } ?: name(row.title)

    /** Any other name. One that is [Title.Code] is drawn as code. */
    fun name(title: Title): Line = own(text(title)) ?: Line.Ours(say(R.string.name_alone, calledService(null)))

    private fun text(title: Title) = when (title) {
        is Title.Words -> title.text
        is Title.Code -> title.text
    }

    /** At the end of the row of a service or a group. Null for a word that this version doesn't know. */
    fun stands(stands: Stands?): Sentence? = when (stands) {
        null -> null
        Stands.AllOn -> say(R.string.reach_all)
        Stands.SomeOn -> say(R.string.reach_some)
        Stands.ViewOnly -> say(R.string.reach_view)
        Stands.Off -> say(R.string.reach_off)
    }

    /** At the end of the row of a single thing. Null when it isn't there, and for a word that this version doesn't know. */
    fun stands(thing: Thing): Sentence? = when (thing.`is`) {
        Is.On -> say(R.string.reach_on)
        Is.Off -> say(R.string.reach_off)
        is Is.NotThere, Is.NotKnown -> null
    }

    /** Why a thing isn't there, in place of what it's about. Null when it is. */
    fun because(thing: Thing): Sentence? = when (val state = thing.`is`) {
        Is.On, Is.Off, Is.NotKnown -> null
        is Is.NotThere -> when (val why = state.because) {
            is Because.Needs -> {
                val first = quotedName(why.first)
                if (why.more > 0) say(R.string.reach_needs_more, first, number(why.more)) else say(R.string.reach_needs, first)
            }
            is Because.NotRunning -> say(R.string.reach_not_running, quotedName(why.title))
            Because.OnlyInRelease -> say(R.string.reach_release)
            Because.NotSaid -> say(R.string.reach_not_available)
        }
    }

    private fun quotedName(title: Title): Filling = when (title) {
        is Title.Words -> marked(title.text)
        // The name of a service among the programs is one that we know better words for.
        is Title.Code -> knownPart(title.text) ?: marked(title.text)
    }

    /** How sure it is what stands there. Null when it's the newest answer. */
    fun reading(now: Long, clock: Clock): Timed? {
        val reading = page.its.reading
        val since = reading.checkedAt?.let { clock.near(it, now) }?.let { Timed(say(R.string.perm_not_since, Filling.Time(it.text)), it.changesAt) }
        val trouble = when (reading.trouble) {
            null -> return if (page.its.services == null) say(R.string.makeup_reading).always() else null
            Trouble.Away, Trouble.NoAnswer -> return since ?: say(R.string.version_no_answer, computer.calledComputer()).always()
            Trouble.NotOffered -> if (page.isStarting) return null else say(R.string.reach_too_old, computer.calledComputer())
            Trouble.Refused -> say(R.string.reach_refused, computer.calledComputer())
            Trouble.Unreadable -> say(R.string.reach_unreadable, computer.calledComputer())
        }
        return Timed(trouble.then(since?.words), since?.changesAt)
    }

    /** That the computer has nothing for this phone. Null when it has something, or hasn't answered. */
    fun nothing(): Sentence? = if (page.its.services?.isEmpty() == true) say(R.string.reach_nothing, computer.calledComputer()) else null

    /** How many things of the answer aren't shown. */
    fun unreadable(reading: Reading): Sentence? = if (reading.unreadable > 0) count(R.plurals.details_unreadable, reading.unreadable) else null

    /** On the page of a service or a group that isn't there now. */
    fun gone(isGone: Boolean): Sentence? = if (isGone) say(R.string.reach_gone) else null
}
