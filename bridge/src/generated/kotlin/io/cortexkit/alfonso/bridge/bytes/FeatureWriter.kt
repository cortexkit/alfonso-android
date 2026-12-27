// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.AndroidEnd
import io.cortexkit.alfonso.bridge.PasskeyGave
import io.cortexkit.alfonso.bridge.flat.AndroidEnd as FlatAndroidEnd
import io.cortexkit.alfonso.bridge.flat.AndroidEndVariant as FlatAndroidEndVariant
import io.cortexkit.alfonso.bridge.flat.PasskeyGave as FlatPasskeyGave
import io.cortexkit.alfonso.bridge.flat.PasskeyGaveVariant as FlatPasskeyGaveVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class FeatureWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun androidEnd(from: AndroidEnd): Int = when (from) {
        is AndroidEnd.Passkey -> {
            val credential = bytes(from.credential)
            val gave = passkeyGave(from.gave)
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Passkey)
            FlatAndroidEnd.addCredential(to, credential)
            FlatAndroidEnd.addGave(to, gave)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.NoneThere -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.NoneThere)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.NotOnThisPhone -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.NotOnThisPhone)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.Saved -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Saved)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        is AndroidEnd.Opened -> {
            val bytes = bytes(from.bytes.bytes)
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Opened)
            FlatAndroidEnd.addBytes(to, bytes)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.Cancelled -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Cancelled)
            FlatAndroidEnd.endAndroidEnd(to)
        }
        AndroidEnd.Failed -> {
            FlatAndroidEnd.startAndroidEnd(to)
            FlatAndroidEnd.addVariant(to, FlatAndroidEndVariant.Failed)
            FlatAndroidEnd.endAndroidEnd(to)
        }
    }

    fun passkeyGave(from: PasskeyGave): Int = when (from) {
        is PasskeyGave.Value -> {
            val bytes = bytes(from.bytes.bytes)
            FlatPasskeyGave.startPasskeyGave(to)
            FlatPasskeyGave.addVariant(to, FlatPasskeyGaveVariant.Value)
            FlatPasskeyGave.addBytes(to, bytes)
            FlatPasskeyGave.endPasskeyGave(to)
        }
        PasskeyGave.Nothing -> {
            FlatPasskeyGave.startPasskeyGave(to)
            FlatPasskeyGave.addVariant(to, FlatPasskeyGaveVariant.Nothing)
            FlatPasskeyGave.endPasskeyGave(to)
        }
        PasskeyGave.CannotLock -> {
            FlatPasskeyGave.startPasskeyGave(to)
            FlatPasskeyGave.addVariant(to, FlatPasskeyGaveVariant.CannotLock)
            FlatPasskeyGave.endPasskeyGave(to)
        }
    }
}
