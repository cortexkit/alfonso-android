// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Part
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.flat.Part as FlatPart
import io.cortexkit.alfonso.bridge.flat.Span as FlatSpan

/** Each function puts one value into the buffer and returns its place there. */
internal class StdDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun span(from: Span): Int {
        FlatSpan.startSpan(to)
        FlatSpan.addFrom(to, from.from)
        FlatSpan.addUntil(to, from.until)
        return FlatSpan.endSpan(to)
    }

    fun part(from: Part): Int {
        FlatPart.startPart(to)
        FlatPart.addFrom(to, from.from)
        FlatPart.addUntil(to, from.until)
        return FlatPart.endPart(to)
    }
}
