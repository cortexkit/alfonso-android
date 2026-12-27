package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.panel.Apart
import io.cortexkit.alfonso.bridge.panel.Below
import io.cortexkit.alfonso.bridge.panel.EffortChip
import io.cortexkit.alfonso.bridge.panel.ListIs
import io.cortexkit.alfonso.bridge.panel.NotChanged
import io.cortexkit.alfonso.bridge.panel.Shown
import io.cortexkit.alfonso.bridge.panel.Speed
import io.cortexkit.alfonso.bridge.panel.StandsIn

/** The words of the panel that opens beside the message field: the Fonso's model, and the list with the others. */
object PanelWords {
    fun name(name: String): Sentence = say(R.string.name_alone, nameOf(name) ?: Filling.Name("…"))

    /** Behind the name: "high · Fast". The effort is the computer's own word. Null when neither is known. */
    fun how(shown: Shown): Sentence? = effort(shown.effort)?.then(shown.speed?.let(::speed)) ?: shown.speed?.let(::speed)

    private fun effort(effort: String?) = nameOf(effort)?.let { say(R.string.name_alone, it) }

    fun speed(speed: Speed): Sentence = when (speed) {
        Speed.Standard -> say(R.string.panel_standard)
        Speed.Fast -> say(R.string.panel_fast)
        Speed.Ultrafast -> say(R.string.panel_ultrafast)
        is Speed.Other -> name(speed.name)
    }

    /** What TalkBack says of an effort. The small word on it is hard to understand by itself. */
    fun effort(chip: EffortChip): Sentence = nameOf(chip.effort)?.takeIf { chip.isDefault }?.let { say(R.string.panel_default_said, it) } ?: name(chip.effort)

    fun standsIn(instead: StandsIn): Sentence = say(R.string.panel_instead, nameOf(instead.answered) ?: Filling.Name("…"), nameOf(instead.requested) ?: Filling.Name("…"))

    /** "OpenRouter · Pay per token". */
    fun apart(apart: Apart): Sentence? {
        val provider = apart.provider?.let { name(it.name) }
        val costs = if (apart.perToken) say(R.string.panel_per_token) else null
        return provider?.then(costs) ?: costs
    }

    /** The quiet line below the model. Null for one that isn't there, and for one whose room is kept. */
    fun below(below: Below, fonso: String?, computer: ComputerName?): Sentence? = when (below) {
        Below.Nothing, Below.Room -> null
        Below.Changing -> say(R.string.panel_changing)
        Below.Checking -> say(R.string.panel_checking)
        is Below.NotChanged -> notChanged(below.why, fonso, computer)
        Below.FromTheNextMessage -> say(R.string.panel_from_next)
        is Below.Apart -> apart(below.apart)
    }

    private fun notChanged(why: NotChanged, fonso: String?, computer: ComputerName?): Sentence = when (why) {
        NotChanged.NotFromThePhone -> say(R.string.panel_not_from_phone)
        NotChanged.NotYet -> say(R.string.panel_not_yet, computer.calledComputer())
        NotChanged.HasANewChat -> say(R.string.panel_new_chat)
        NotChanged.NoSuchSpeed -> say(R.string.panel_no_speed, calledFonso(fonso))
        NotChanged.NoSuchModel -> say(R.string.panel_no_model, calledFonso(fonso))
        NotChanged.Moves -> say(R.string.setup_fonso_moves, calledFonso(fonso))
        NotChanged.HasMoved -> say(R.string.stop_moved, calledFonso(fonso))
        NotChanged.Refused -> say(R.string.panel_refused)
        NotChanged.NotSent -> say(R.string.panel_not_sent, computer.calledComputer())
        is NotChanged.Storage -> say(if (why.isFull) R.string.refused_storage_full else R.string.refused_storage)
        NotChanged.NotKnown -> say(R.string.panel_not_known)
    }

    /** What stands in the place of the list. Null when there are rows. */
    fun list(list: ListIs, computer: ComputerName?): Sentence? = when (list) {
        ListIs.Reading -> say(R.string.panel_reading)
        ListIs.Failed -> say(R.string.panel_failed)
        is ListIs.NothingToChoose -> list.empty?.let { SetupWords.noModels(it.why, it.program, computer) } ?: say(R.string.panel_none)
        is ListIs.NothingFound -> quoted(list.search)?.let { say(R.string.panel_not_found, it) } ?: say(R.string.panel_none)
        ListIs.Here -> null
    }
}
