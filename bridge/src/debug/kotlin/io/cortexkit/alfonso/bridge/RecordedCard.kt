package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.Reader
import org.json.JSONArray

/**
 * The page that the real rules make of a recorded card, for the tests of the screens. It needs a library with the test hooks.
 *
 * @param card the card as JSON.
 * @param vault the vault of the computer that it comes from.
 * @param real the time of day at which it's read, and [steady] the same moment on the clock that nobody can set.
 * @return null when it isn't a card.
 */
fun pageOfRecordedCard(card: String, vault: String, real: Long, steady: Long, picks: List<Triple<String, String, Boolean>> = emptyList()): ApprovalPage? {
    val replay = JSONArray()
    for ((section, thing, on) in picks) replay.put(JSONArray().put(section).put(thing).put(on))
    val bytes = TestHooks.card(card.toByteArray(), vault.toByteArray(), real, steady, replay.toString().toByteArray())
    if (bytes.isEmpty()) return null
    val batch = (Reader().next(bytes).next.given as Given.Batch).batch
    return approvalPageAfter(null, Made(0, batch, null), batch.content as Content.Approval)
}
