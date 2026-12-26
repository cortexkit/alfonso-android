package io.cortexkit.alfonso.ui.things

import io.cortexkit.alfonso.bridge.Bead as OnBoard
import io.cortexkit.alfonso.ui.Bead

/** A step of a thread, on the board and in what has happened there. */
fun OnBoard.shown(): Bead = when (this) {
    OnBoard.Done -> Bead.Done
    OnBoard.WaitsForYou -> Bead.Yours
    OnBoard.Overdue -> Bead.Late
    OnBoard.Active -> Bead.Active
    OnBoard.WaitsForOther -> Bead.Waits
    OnBoard.Pending -> Bead.Open
    OnBoard.Unknown -> Bead.Unknown
}
