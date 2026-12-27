// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.devices.CardId as CardIdOfDevices
import io.cortexkit.alfonso.bridge.devices.Tap as TapOfDevices
import io.cortexkit.alfonso.bridge.flat.InDevicesCardId as FlatInDevicesCardId
import io.cortexkit.alfonso.bridge.flat.InDevicesTap as FlatInDevicesTap

/** Each function puts one value into the buffer and returns its place there. */
internal class DevicesWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inDevicesCardId(from: CardIdOfDevices): Int {
        val id = text(from.id)
        FlatInDevicesCardId.startInDevicesCardId(to)
        FlatInDevicesCardId.addKind(to, from.kind.ordinal)
        FlatInDevicesCardId.addId(to, id)
        return FlatInDevicesCardId.endInDevicesCardId(to)
    }

    fun inDevicesTap(from: TapOfDevices): Int {
        FlatInDevicesTap.startInDevicesTap(to)
        FlatInDevicesTap.addVersion(to, from.version.number)
        FlatInDevicesTap.addButton(to, from.button.ordinal)
        return FlatInDevicesTap.endInDevicesTap(to)
    }
}
