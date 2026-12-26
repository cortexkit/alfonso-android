package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.AlertSays
import io.cortexkit.alfonso.bridge.Arrived
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.Down
import io.cortexkit.alfonso.bridge.Opening
import io.cortexkit.alfonso.bridge.Signal
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.documents.Stored
import java.nio.ByteBuffer
import io.cortexkit.alfonso.bridge.flat.Arrived as FlatArrived
import io.cortexkit.alfonso.bridge.flat.Command as FlatCommand
import io.cortexkit.alfonso.bridge.flat.Opening as FlatOpening
import io.cortexkit.alfonso.bridge.flat.Signal as FlatSignal
import io.cortexkit.alfonso.bridge.flat.View as FlatView

// Rust's side of the bytes, in Kotlin: for a core that is made for tests.

internal fun Down.write(): ByteArray {
    val to = FlatBufferBuilder(256)
    to.finish(DownWriter(to).down(this))
    return to.sizedByteArray()
}

internal fun Stored.write(): ByteArray {
    val to = FlatBufferBuilder(256)
    to.finish(DownWriter(to).inDocumentsStored(this))
    return to.sizedByteArray()
}

internal fun AlertSays.write(): ByteArray {
    val to = FlatBufferBuilder(256)
    to.finish(DownWriter(to).alertSays(this))
    return to.sizedByteArray()
}

internal fun Target.write(): ByteArray {
    val to = FlatBufferBuilder(256)
    to.finish(DownWriter(to).inAlertsTarget(this))
    return to.sizedByteArray()
}

internal fun readArrived(bytes: ByteArray): Arrived = UpReader().arrived(FlatArrived.getRootAsArrived(ByteBuffer.wrap(bytes)))
internal fun readCommand(bytes: ByteArray): Command = UpReader().command(FlatCommand.getRootAsCommand(ByteBuffer.wrap(bytes)))
internal fun readSignal(bytes: ByteArray): Signal = UpReader().signal(FlatSignal.getRootAsSignal(ByteBuffer.wrap(bytes)))
internal fun readOpening(bytes: ByteArray): Opening = UpReader().opening(FlatOpening.getRootAsOpening(ByteBuffer.wrap(bytes)))
internal fun readView(bytes: ByteArray): View = UpReader().view(FlatView.getRootAsView(ByteBuffer.wrap(bytes)))
