// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.flat.Field as FlatField
import io.cortexkit.alfonso.bridge.flat.FieldVariant as FlatFieldVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class StoreDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun field(from: Field): Int = when (from) {
        is Field.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatField.startField(to)
            FlatField.addVariant(to, FlatFieldVariant.Fonso)
            FlatField.addFonso(to, fonso)
            FlatField.endField(to)
        }
        is Field.Room -> {
            val room = text(from.room.text)
            FlatField.startField(to)
            FlatField.addVariant(to, FlatFieldVariant.Room)
            FlatField.addRoom(to, room)
            FlatField.endField(to)
        }
    }
}
