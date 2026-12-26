// Made by rust/phone-mirror from rust/phone-all/src/artifacts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.FonsoId

/** Opens the tab, together with the page of the Fonso. */
data class OpenArtifacts(
    /** Whose artifacts. */
    val fonso: FonsoId,
    /**
     * The tab is in front from the beginning. Until it is, nothing is read, and the page only says whether the tab is
     * there.
     */
    val isInFront: Boolean,
)

/** What the person does there. */
sealed interface OnArtifacts {
    /**
     * The tab is in front, or another one is. Also when something else lies over the page of the Fonso, and when that
     * is gone again.
     */
    data class InFront(val on: Boolean) : OnArtifacts

    /** "Show older artifacts". */
    data object Older : OnArtifacts

    /** "Try again". */
    data object TryAgain : OnArtifacts
}
