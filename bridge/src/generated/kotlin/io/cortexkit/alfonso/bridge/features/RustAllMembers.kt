// Made by rust/phone-mirror from rust/phone-all/src/members.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Reach

/** The page: the sheet "New room", or everything about changing the open room. */
data class MembersPage(
    /**
     * Everything that the rules say. **[Page.Made][io.cortexkit.alfonso.bridge.members.Page.Made] is the last word of
     * its page,** which is over with it.
     */
    val its: io.cortexkit.alfonso.bridge.members.Page,
    /** The paired computers, for their names. */
    val computers: List<MembersComputer>,
    /** The pictures of all Fonsos that the open sheet shows, in the size of a row. */
    val faces: List<FaceOf>,
)

/** A computer that can make a room or has one. */
data class MembersComputer(
    /** Which one. */
    val key: ComputerKey,
    /** What the person calls it. */
    val name: ComputerName,
    /** Whether it answers. */
    val reach: Reach,
)
