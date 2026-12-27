// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.flat.Field as FlatField
import io.cortexkit.alfonso.bridge.flat.FieldVariant as FlatFieldVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class StoreUpReader(private val all: UpReader) {

    fun field(from: FlatField): Field = when (val variant = from.variant()) {
        FlatFieldVariant.Fonso -> Field.Fonso(fonso = FonsoId(from.fonso()))
        FlatFieldVariant.Room -> Field.Room(room = RoomId(from.room()))
        else -> throw BadBytes("Field $variant")
    }
}
