@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.activity.ComponentActivity
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.devices.Cancelled
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.bridge.devices.Hold
import io.cortexkit.alfonso.bridge.devices.Kind
import io.cortexkit.alfonso.bridge.devices.Line
import io.cortexkit.alfonso.bridge.devices.SignIn
import io.cortexkit.alfonso.bridge.devices.Start
import io.cortexkit.alfonso.bridge.join.Proof

/** The people, computers and folders of the pictures. All of them are invented. */
internal val studioKey = ComputerKey("studio-key")
internal val homeKey = ComputerKey("home-key")
internal val studio = PairedRow(studioKey, ComputerName("studio", null), Reach.Answering, 2, Proof.Accepted, alerts = true)
internal val studioName = ComputerName("studio", null)
internal const val MINUTE = 60_000L
internal const val HOUR = 60 * MINUTE

/** Nobody but the core makes a number that a screen only gives back, so the tests have to go around the locked door. */
internal inline fun <reified T : Any, reified V : Any> madeByCore(value: V): T =
    T::class.java.getDeclaredMethod("box-impl", V::class.javaPrimitiveType ?: V::class.java).invoke(null, value) as T

/** A page only makes what is seen of it, so what lies further below isn't there before it was scrolled to. */
internal fun AndroidComposeUiTest<ComponentActivity>.inSight(words: String): SemanticsNodeInteraction {
    onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words))
    return onNodeWithText(words)
}

/** Asked for on the day before the pictures are taken. */
private const val ASKED = 1_798_034_760_000L - 24 * HOUR
internal val deletion = Deletion(CardId(Kind.Deletion, "d1"), ASKED, SignIn.GitHub, Start(ASKED + 48 * HOUR, null, false), DeletionStands.Waits, null)

/** Each way in which a deletion can stand. */
internal val deletions = mapOf(
    "waits" to deletion,
    "time-not-known" to deletion.copy(starts = null),
    "held-back" to deletion.copy(starts = Start(ASKED + 48 * HOUR, Hold.MailNotAccepted, false)),
    "due" to deletion.copy(starts = Start(ASKED, null, true)),
    "being-cancelled" to deletion.copy(stands = DeletionStands.BeingCancelled),
    "unsure" to deletion.copy(stands = DeletionStands.Unsure),
    "not-cancelled" to deletion.copy(line = Line.NotArrived),
) + Cancelled.entries.associate { "cancelled-${it.name.lowercase()}" to deletion.copy(stands = DeletionStands.Cancelled(it)) }
