package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallReport
import io.cortexkit.alfonso.bridge.call.CameraId
import io.cortexkit.alfonso.bridge.call.CameraTrouble
import io.cortexkit.alfonso.bridge.call.CloseId
import io.cortexkit.alfonso.bridge.call.Hindrance
import io.cortexkit.alfonso.bridge.call.Kind
import io.cortexkit.alfonso.bridge.call.Lens
import io.cortexkit.alfonso.bridge.call.Message
import io.cortexkit.alfonso.bridge.call.SayId
import io.cortexkit.alfonso.bridge.call.Sdp
import io.cortexkit.alfonso.bridge.call.Side
import io.cortexkit.alfonso.call.Report
import io.cortexkit.alfonso.calls.SoundWay
import io.cortexkit.alfonso.calls.SoundWays
import io.cortexkit.alfonso.call.CallNumber as CallNumberOfCalls
import io.cortexkit.alfonso.call.CameraTrouble as CameraTroubleOfCalls
import io.cortexkit.alfonso.call.Hindrance as HindranceOfCalls
import io.cortexkit.alfonso.call.Kind as KindOfCalls
import io.cortexkit.alfonso.call.Lens as LensOfCalls
import io.cortexkit.alfonso.call.Sdp as SdpOfCalls
import io.cortexkit.alfonso.call.Side as SideOfCalls
import io.cortexkit.alfonso.call.SoundWay as SoundWayOfCalls
import io.cortexkit.alfonso.call.SoundWays as SoundWaysOfCalls

// The core and the module `:call` don't know each other, so each has the same types once. `forCalls` goes to the module, `forCore` back.
// Nothing here writes a line anywhere: the messages of a provider hold what was said.

internal fun CallNumber.forCalls() = CallNumberOfCalls(high, low)
internal fun Sdp.forCalls() = SdpOfCalls(text)

internal fun Kind.forCalls() = when (this) {
    Kind.OpenAi -> KindOfCalls.OpenAi
    Kind.Google -> KindOfCalls.Google
}

internal fun Lens.forCalls() = when (this) {
    Lens.Back -> LensOfCalls.Back
    Lens.Front -> LensOfCalls.Front
}

internal fun Report.forCore(): CallReport = when (this) {
    is Report.Ready -> CallReport.Ready(call.forCore())
    is Report.NotReady -> CallReport.NotReady(call.forCore(), hindrance.forCore())
    is Report.Offer -> CallReport.Offer(call.forCore(), offer?.let { Sdp(it.text) })
    is Report.Active -> CallReport.Active(call.forCore())
    is Report.OnHold -> CallReport.OnHold(call.forCore())
    is Report.Lost -> CallReport.Lost(call.forCore())
    is Report.Closed -> CallReport.Closed(CloseId(close))
    is Report.Told -> CallReport.Told(SayId(say))
    is Report.SoundFailed -> CallReport.SoundFailed(call.forCore())
    is Report.Provider -> CallReport.Provider(call.forCore(), Message(Bytes(message)))
    is Report.Heard -> CallReport.Heard(call.forCore(), side.forCore())
    is Report.CameraOn -> CallReport.CameraOn(CameraId(camera))
    is Report.CameraOff -> CallReport.CameraOff(CameraId(camera), trouble.forCore())
    is Report.Mute -> CallReport.Mute(call.forCore(), isMuted)
    is Report.HangUp -> CallReport.HangUp(call.forCore())
}

private fun CallNumberOfCalls.forCore() = CallNumber(high, low)

private fun HindranceOfCalls.forCore() = when (this) {
    HindranceOfCalls.Microphone -> Hindrance.Microphone
    HindranceOfCalls.System -> Hindrance.System
}

private fun CameraTroubleOfCalls.forCore() = when (this) {
    CameraTroubleOfCalls.Denied -> CameraTrouble.Denied
    CameraTroubleOfCalls.Failed -> CameraTrouble.Failed
}

private fun SideOfCalls.forCore() = when (this) {
    SideOfCalls.Person -> Side.Person
    SideOfCalls.Fonso -> Side.Fonso
}

/** Where the sound comes out, for the page of the call. */
internal fun SoundWaysOfCalls.forPage() = SoundWays(ways.map { it.forPage() }, present?.forPage())

private fun SoundWayOfCalls.forPage() = SoundWay(
    id,
    when (kind) {
        SoundWayOfCalls.Kind.Earpiece -> SoundWay.Kind.Earpiece
        SoundWayOfCalls.Kind.Speaker -> SoundWay.Kind.Speaker
        SoundWayOfCalls.Kind.Headset -> SoundWay.Kind.Headset
        SoundWayOfCalls.Kind.Bluetooth -> SoundWay.Kind.Bluetooth
        SoundWayOfCalls.Kind.Other -> SoundWay.Kind.Other
    },
    name,
)
