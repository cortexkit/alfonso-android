// Made by rust/phone-mirror from rust/phone-all/src/profile.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.profile.Change
import io.cortexkit.alfonso.bridge.profile.Known

/** Opens the page "Personalization". */
data class OpenProfile(
    /** With the list "What you know" over it. */
    val showsKnown: Boolean,
)

/** What the person does on the page. */
sealed interface OnProfile {
    /** They have opened the list "What you know", or left it. */
    data class ShowsKnown(val on: Boolean) : OnProfile

    /**
     * They have tapped "Save" on a sheet. The page names the save from then on, see
     * [Page.saving][io.cortexkit.alfonso.bridge.profile.Page.saving] and
     * [Page.saved][io.cortexkit.alfonso.bridge.profile.Page.saved].
     */
    data class Save(val change: Change) : OnProfile
}

/** The page "Personalization". */
data class ProfilePage(
    /** The page itself. */
    val its: io.cortexkit.alfonso.bridge.profile.Page,
    /** The list "What you know", while it's shown. */
    val known: Known?,
)
