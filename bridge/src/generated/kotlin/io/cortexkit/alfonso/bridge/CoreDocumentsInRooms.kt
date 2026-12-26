// Made by rust/phone-mirror from rust/phone-core/src/documents/in_rooms.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.rooms.RowKey

/** What links in the posts of a room open now. Only posts of which that is new or different are in it. */
data class RoomLinks(
    /** The posts, each with all of its links that open something. */
    val posts: List<PostLinks>,
)

/** What the links of one post open. */
data class PostLinks(
    /** The row of the post. */
    val row: RowKey,
    /**
     * Where these links stand, for [OpenDocument.Linked] when one is tapped. Two posts of a room can have different
     * ones.
     */
    val from: LinkIn,
    /**
     * Each target with what a tap on it opens. **A link that isn't in it is only words.** It takes the place of what
     * was said of this post before. A link to the web isn't in it either, and always opens.
     */
    val links: List<Pair<io.cortexkit.alfonso.bridge.words.Target, Opens>>,
    /**
     * The files of this post that are on a computer with which this phone isn't paired. Nobody can be asked whether
     * they're there, and the link says that its computer isn't paired. Empty when that isn't certain.
     */
    val notPaired: List<io.cortexkit.alfonso.bridge.words.Target>,
)
