// Made by rust/phone-mirror from rust/phone-all/src/notices.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.notices.NoticeKey

/** Opens the page of the notices. */
sealed interface OpenNotices {
    /** With the list. */
    data object List : OpenNotices

    /** With this notice in the place of the list, after a tap on its alert. It's looked for if it's an older one. */
    data class One(val notice: NoticeKey) : OpenNotices
}

/** The page. */
data class NoticesPage(
    /** The list, the open notice and the mutes. */
    val its: io.cortexkit.alfonso.bridge.notices.Page,
    /** The creatures of all Fonsos on it, in the size of a row, each once. */
    val faces: List<FaceOf>,
)
