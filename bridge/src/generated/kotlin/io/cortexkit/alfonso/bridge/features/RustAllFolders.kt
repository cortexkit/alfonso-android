// Made by rust/phone-mirror from rust/phone-all/src/folders.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.folders.RowKey
import io.cortexkit.alfonso.bridge.folders.SheetId

/** What the person does on the page. */
sealed interface OnFolders {
    /** They want the list once more: "Try again". */
    data object Look : OnFolders

    /** They have tapped "Approve…" on this row, and a sheet opens. */
    data class Press(val row: RowKey) : OnFolders

    /** They say yes on this sheet. */
    data class Approve(val sheet: SheetId) : OnFolders

    /** They have closed the sheet. */
    data object Dismiss : OnFolders
}

/** The page "Projects and workspaces" of one computer. */
data class FoldersPage(
    /** The computer, as the person calls it. The sheet names it, too: a yes is for a folder on this computer. */
    val on: ComputerName,
    /**
     * The services of the computer are still starting. "Not offered" anywhere on the page only means "not yet" then.
     * **So the screen shows the skeleton of the page for what isn't offered, and never says that the computer is too
     * old.**
     */
    val isStarting: Boolean,
    /** Everything else. */
    val its: io.cortexkit.alfonso.bridge.folders.Page,
)
