// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InSignedSyncedVersion as FlatInSignedSyncedVersion
import io.cortexkit.alfonso.bridge.signed.SyncedVersion as SyncedVersionOfSigned

/** Each function puts one value into the buffer and returns its place there. */
internal class SignedWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inSignedSyncedVersion(from: SyncedVersionOfSigned): Int {
        val itemId = text(from.itemId)
        FlatInSignedSyncedVersion.startInSignedSyncedVersion(to)
        FlatInSignedSyncedVersion.addItemId(to, itemId)
        FlatInSignedSyncedVersion.addVersion(to, from.version)
        return FlatInSignedSyncedVersion.endInSignedSyncedVersion(to)
    }
}
