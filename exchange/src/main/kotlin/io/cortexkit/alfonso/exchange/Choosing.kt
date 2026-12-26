package io.cortexkit.alfonso.exchange

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.ShareFonso
import io.cortexkit.alfonso.bridge.ShareRoom
import io.cortexkit.alfonso.bridge.ShareTo

/**
 * A row of the sheet: somebody to whom it can go.
 *
 * The page lists only those that fit the search and take a message now, and what became of a share names each target only by its id. So the sheet
 * keeps the whole row of everybody who was chosen, or it couldn't say any more who that was.
 *
 * @property face null for a room.
 */
@Immutable
internal data class Target(val to: ShareTo, val name: String?, val face: Face?, val computer: ComputerName?) {
    /** The computer of a room can become another one while the room stays the same. */
    val key: String get() = when (to) {
        is ShareTo.Fonso -> "fonso ${to.fonso.text}"
        is ShareTo.Room -> "room ${to.room.text}"
    }
}

internal fun ShareFonso.target() = Target(ShareTo.Fonso(fonso), name, face, computer)
internal fun ShareRoom.target() = Target(ShareTo.Room(room, on), title, null, computer)

/** What the person has done in the sheet so far. Android keeps it with the window, also when it ends the app. */
@Stable
internal class Choosing(note: String = "", query: String = "", chosen: List<Target> = emptyList(), hasBegun: Boolean = false) {
    var note by mutableStateOf(note)
    var query by mutableStateOf(query)

    /** In the order in which they were tapped. */
    var chosen by mutableStateOf(chosen)
        private set

    /** The person has chosen somebody, here or in Android's own sheet. From then on nobody else does it for them. */
    var hasBegun by mutableStateOf(hasBegun)
        private set

    /** One was tapped in Android's own sheet. */
    fun begins(with: Target) {
        if (hasBegun) return
        hasBegun = true
        chosen = listOf(with)
    }

    fun turns(target: Target) {
        hasBegun = true
        val others = chosen.filter { it.key != target.key }
        chosen = if (others.size < chosen.size) others else chosen + target
    }

    companion object {
        val Saver = listSaver<Choosing, Any?>(
            { all -> listOf(all.note, all.query, all.hasBegun) + all.chosen.flatMap(::written) },
            { all -> Choosing(all[0] as String, all[1] as String, all.drop(3).chunked(PIECES).map(::read), all[2] as Boolean) },
        )

        private const val PIECES = 7

        private fun written(target: Target): List<Any?> {
            val to = target.to
            val (id, on) = when (to) {
                is ShareTo.Fonso -> to.fonso.text to null
                is ShareTo.Room -> to.room.text to to.on.text
            }
            return listOf(id, on, target.name, target.face?.file, target.face?.color?.number, target.computer?.name, target.computer?.mark)
        }

        private fun read(pieces: List<Any?>): Target {
            val id = pieces[0] as String
            val on = pieces[1] as String?
            return Target(
                if (on == null) ShareTo.Fonso(FonsoId(id)) else ShareTo.Room(RoomId(id), ComputerKey(on)),
                pieces[2] as String?,
                if (on == null) Face(pieces[3] as String?, (pieces[4] as Int?)?.let(::Rgb)) else null,
                (pieces[5] as String?)?.let { ComputerName(it, pieces[6] as String?) },
            )
        }
    }
}
