// Made by rust/phone-mirror from rust/phone-all/src/makeup_preview.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.hiring.PersonaPreview
import io.cortexkit.alfonso.bridge.makeup.PreviewTab

/** Opens the read-only Make-up of a persona selected on the hiring form. */
data class OpenMakeupPreview(
    /** The computer on which the form would hire. */
    val computer: ComputerKey,
    /** The persona selected on the form. */
    val persona: PersonaPreview,
    /** The tab in front, normally Tools on the first opening. */
    val tab: PreviewTab,
)

/** The only things a person may do in the preview. */
sealed interface OnMakeupPreview {
    /** Another tab comes to the front. */
    data class Shows(val tab: PreviewTab) : OnMakeupPreview

    /** Ask for the same persona again. */
    data object TryAgain : OnMakeupPreview
}

/** How far the reading has come. */
enum class PreviewState {
    /** The phone is waiting for the computer or its answer. */
    Reading,

    /** The computer has answered about the chosen persona. */
    Ready,

    /** This persona is no longer installed on the computer. */
    PersonaGone,

    /** The computer doesn't know this question about a persona. */
    NotOffered,

    /** Nothing readable came back. A person can ask again. */
    NotRead,
}

/**
 * The preview, without a draft, save bar or approval sheet.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class MakeupPreviewPage(
    /** The computer asked about this persona, while paired. */
    val computer: ComputerName?,
    /** The persona's display title and source, never the selector sent to the computer. */
    val persona: PersonaInfo?,
    /** Which of Tools, Flows and Skills is selected. */
    val tab: PreviewTab,
    /** Whether there are rows to show. */
    val state: PreviewState,
    /** Rows of the selected tab, after a matching answer. */
    val rows: io.cortexkit.alfonso.bridge.makeup.Page?,
) {
    override fun toString() = "MakeupPreviewPage(..)"
}
