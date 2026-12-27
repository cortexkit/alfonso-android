// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKey as FlatInRoomsRowKey
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKeyVariant as FlatInRoomsRowKeyVariant
import io.cortexkit.alfonso.bridge.rooms.RowKey as RowKeyOfRooms

/** Each function puts one value into the buffer and returns its place there. */
internal class RoomsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inRoomsRowKey(from: RowKeyOfRooms): Int = when (from) {
        is RowKeyOfRooms.Event -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Event)
            FlatInRoomsRowKey.addSeq(to, from.seq)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        is RowKeyOfRooms.Sent -> {
            val command = text(from.command)
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Sent)
            FlatInRoomsRowKey.addCommand(to, command)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        is RowKeyOfRooms.Gap -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Gap)
            FlatInRoomsRowKey.addAfter(to, from.after)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        RowKeyOfRooms.New -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.New)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
    }
}
