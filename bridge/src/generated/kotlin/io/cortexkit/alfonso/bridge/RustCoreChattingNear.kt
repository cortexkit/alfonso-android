// Made by rust/phone-mirror from rust/phone-core/src/chatting/near.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.documents.Chat
import io.cortexkit.alfonso.bridge.documents.Opens

/** The pictures of a row, and how each looks now. */
data class RowPictures(
    /** The row. */
    val row: String,
    /**
     * Its pictures and videos in their order: the ones among
     * [Person.files][io.cortexkit.alfonso.bridge.chat.Person.files], the files of a message that hasn't arrived, or
     * [Says.Pictures][io.cortexkit.alfonso.bridge.chat.Says.Pictures]. Files of other kinds aren't among them.
     */
    val pictures: List<PictureShows>,
)

/**
 * What links in the rows of a chat open now, by what they lead to.
 *
 * Only what is new or different is in it. **A link that was never named is only words,** and so is one with
 * [Opens.Not][io.cortexkit.alfonso.bridge.documents.Opens.Not]. A link to the web isn't named, because it always opens.
 */
data class ChatLinks(
    /**
     * The chat, for [LinkIn.Chat] when one is tapped. When it's another one than before, nothing counts any more that
     * was said before.
     */
    val chat: Chat,
    /** Each target with what a tap on it opens. */
    val links: List<Pair<io.cortexkit.alfonso.bridge.words.Target, Opens>>,
)
