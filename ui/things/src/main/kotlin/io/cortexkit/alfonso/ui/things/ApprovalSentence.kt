package io.cortexkit.alfonso.ui.things

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.approvalwords.Moment
import io.cortexkit.alfonso.bridge.approvalwords.Part
import io.cortexkit.alfonso.bridge.approvalwords.Sentence
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timedAll
import io.cortexkit.alfonso.words.applicationSentence
import io.cortexkit.alfonso.words.words

/** Puts the shared sentence together while each kind of moment refreshes from its own clock. */
@Composable
fun say(sentence: Sentence): Words {
    val times = remember(sentence) { sentence.parts.mapNotNull { (it as? Part.Moment)?.moment }.distinct() }
    if (times.isEmpty()) return say(remember(sentence) { sentence.applicationSentence() })
    val clock = clock()
    val (left, at) = remember(times) { times.partition { it is Moment.Left } }
    val steady = if (left.isEmpty()) emptyList() else timedAll(isSteady = true) { now -> left.map { it.words(clock, now) } }
    val wall = if (at.isEmpty()) emptyList() else timedAll { now -> at.map { it.words(clock, now) } }
    return say(remember(sentence, steady, wall) {
        val moments = left.zip(steady).toMap() + at.zip(wall)
        sentence.applicationSentence { moments[it]?.words }
    })
}
