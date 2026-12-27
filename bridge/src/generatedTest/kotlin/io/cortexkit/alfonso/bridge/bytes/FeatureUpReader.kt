// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.AndroidEnd
import io.cortexkit.alfonso.bridge.PasskeyGave
import io.cortexkit.alfonso.bridge.WipedBytes
import io.cortexkit.alfonso.bridge.flat.AndroidEnd as FlatAndroidEnd
import io.cortexkit.alfonso.bridge.flat.AndroidEndVariant as FlatAndroidEndVariant
import io.cortexkit.alfonso.bridge.flat.PasskeyGave as FlatPasskeyGave
import io.cortexkit.alfonso.bridge.flat.PasskeyGaveVariant as FlatPasskeyGaveVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class FeatureUpReader(private val all: UpReader) {
    private val androidEndPasskeyGave = FlatPasskeyGave()

    fun androidEnd(from: FlatAndroidEnd): AndroidEnd = when (val variant = from.variant()) {
        FlatAndroidEndVariant.Passkey -> AndroidEnd.Passkey(
            credential = bytes(from.credentialAsByteBuffer()),
            gave = passkeyGave(from.gave(androidEndPasskeyGave)),
        )
        FlatAndroidEndVariant.NoneThere -> AndroidEnd.NoneThere
        FlatAndroidEndVariant.NotOnThisPhone -> AndroidEnd.NotOnThisPhone
        FlatAndroidEndVariant.Saved -> AndroidEnd.Saved
        FlatAndroidEndVariant.Opened -> AndroidEnd.Opened(bytes = WipedBytes(bytes(from.bytesAsByteBuffer())))
        FlatAndroidEndVariant.Cancelled -> AndroidEnd.Cancelled
        FlatAndroidEndVariant.Failed -> AndroidEnd.Failed
        else -> throw BadBytes("AndroidEnd $variant")
    }

    fun passkeyGave(from: FlatPasskeyGave): PasskeyGave = when (val variant = from.variant()) {
        FlatPasskeyGaveVariant.Value -> PasskeyGave.Value(bytes = WipedBytes(bytes(from.bytesAsByteBuffer())))
        FlatPasskeyGaveVariant.Nothing -> PasskeyGave.Nothing
        FlatPasskeyGaveVariant.CannotLock -> PasskeyGave.CannotLock
        else -> throw BadBytes("PasskeyGave $variant")
    }
}
