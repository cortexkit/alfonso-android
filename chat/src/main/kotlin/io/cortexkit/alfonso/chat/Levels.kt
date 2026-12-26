package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.chat.Level
import io.cortexkit.alfonso.ui.Option
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.ChatWords
import io.cortexkit.alfonso.words.R

/**
 * How much of the Fonso's work the chat shows. It stays open after a choice, so that somebody can try the next one: the chat changes behind it.
 *
 * @param now what the core shows. It keeps the person's choice for each Fonso, and until there's one it follows the Fonso's own setting. So a tap on the
 *   level that is shown already says something, too: it's to stay.
 * @param name of the Fonso.
 */
@Composable
internal fun Levels(now: Level?, name: String?, does: (OnChatPage) -> Unit, onClose: () -> Unit) = Sheet(onClose, say(R.string.chat_detail), say(ChatWords.levels(name))) {
    for (level in Level.entries) Option(say(ChatWords.level(level)), level == now, { does(OnChatPage.Chat(OnChat.Shows(level))) }, say(ChatWords.about(level, name)))
}
