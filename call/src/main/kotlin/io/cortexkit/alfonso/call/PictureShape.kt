package io.cortexkit.alfonso.call

import org.webrtc.JavaI420Buffer
import org.webrtc.VideoFrame
import org.webrtc.YuvHelper

/**
 * The picture in the shape in which it leaves the phone. **Nothing else decides about that shape,** so another one, as the
 * iPhone's 640 × 360 with black borders, is a change of this function alone.
 *
 * It's the whole picture, turned so that up is up. WebRTC could send the turn along instead, but a provider that only looks at
 * single pictures may not heed it, and the voice would see everything lying on its side.
 */
internal fun shaped(frame: VideoFrame): VideoFrame? {
    val from = frame.buffer.toI420() ?: return null
    val isOnItsSide = frame.rotation % 180 != 0
    val into = JavaI420Buffer.allocate(if (isOnItsSide) from.height else from.width, if (isOnItsSide) from.width else from.height)
    YuvHelper.I420Rotate(
        from.dataY, from.strideY, from.dataU, from.strideU, from.dataV, from.strideV,
        into.dataY, into.strideY, into.dataU, into.strideU, into.dataV, into.strideV,
        from.width, from.height, frame.rotation,
    )
    from.release()
    return VideoFrame(into, 0, frame.timestampNs)
}
