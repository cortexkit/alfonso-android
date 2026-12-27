// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InRoomsRowKey as FlatInRoomsRowKey
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKeyVariant as FlatInRoomsRowKeyVariant
import io.cortexkit.alfonso.bridge.rooms.RowKey as RowKeyOfRooms

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class RoomsUpReader(private val all: UpReader) {

    fun inRoomsRowKey(from: FlatInRoomsRowKey): RowKeyOfRooms = when (val variant = from.variant()) {
        FlatInRoomsRowKeyVariant.Event -> RowKeyOfRooms.Event(seq = from.seq())
        FlatInRoomsRowKeyVariant.Sent -> RowKeyOfRooms.Sent(command = from.command())
        FlatInRoomsRowKeyVariant.Gap -> RowKeyOfRooms.Gap(after = from.after())
        FlatInRoomsRowKeyVariant.New -> RowKeyOfRooms.New
        else -> throw BadBytes("RowKeyOfRooms $variant")
    }
}
