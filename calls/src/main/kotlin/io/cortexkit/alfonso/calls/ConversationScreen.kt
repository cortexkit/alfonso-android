package io.cortexkit.alfonso.calls

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.chat.Conversation
import io.cortexkit.alfonso.ui.Aside
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Heading
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Named
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Spoken
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.CallWords
import io.cortexkit.alfonso.words.R

/** Where the page of a finished call leads. */
sealed interface ToConversation {
    data object Back : ToConversation

    /** To this message in the chat, as from a hit of the search. */
    data class Message(val message: String) : ToConversation
}

/**
 * What was said on a call that is over, like a chat, and what of it the Fonso was told. It lies behind the card of the call in the chat.
 *
 * @param talk null while it's still being read.
 * @param with whom the call was with.
 */
@Composable
fun ConversationScreen(talk: Conversation?, with: Named.Fonso, goes: (ToConversation) -> Unit) = Page(
    title = null, onBack = { goes(ToConversation.Back) }, back = say(R.string.page_back), hasCome = talk != null,
    heads = talk?.let { Heading(own(it.title), own(it.heading), with.face) },
) {
    if (talk == null) return@Page
    talk.missing?.let { item("missing") { Aside(own(it)) } }
    // Nothing comes to a call that is over, so its place is the best name for a line.
    talk.lines.forEachIndexed { at, line ->
        item("line $at", "line") { Spoken(line.isPerson, say(if (line.isPerson) CallWords.speaker(isPerson = true, null) else with.name), own(line.text)) }
    }
    talk.passedOnTitle?.let { section(own(it)) }
    rowsCard(talk.passedOn, { "passed on ${it.message}" }) { one ->
        Row(say(CallWords.passedOn(one.text) ?: return@rowsCard), end = End.Arrow, onTap = { goes(ToConversation.Message(one.message)) }, titleLetters = Letters.Quote)
    }
}
