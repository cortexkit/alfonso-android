// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InThreadsOnThread as FlatInThreadsOnThread
import io.cortexkit.alfonso.bridge.flat.InThreadsOnThreadVariant as FlatInThreadsOnThreadVariant
import io.cortexkit.alfonso.bridge.threads.OnThread as OnThreadOfThreads

/** Each function puts one value into the buffer and returns its place there. */
internal class ThreadsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inThreadsOnThread(from: OnThreadOfThreads): Int = when (from) {
        OnThreadOfThreads.Older -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.Older)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
        OnThreadOfThreads.Newer -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.Newer)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
        is OnThreadOfThreads.AtEnd -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.AtEnd)
            FlatInThreadsOnThread.addOn(to, from.on)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
        OnThreadOfThreads.RetryOlder -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.RetryOlder)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
        OnThreadOfThreads.Retry -> {
            FlatInThreadsOnThread.startInThreadsOnThread(to)
            FlatInThreadsOnThread.addVariant(to, FlatInThreadsOnThreadVariant.Retry)
            FlatInThreadsOnThread.endInThreadsOnThread(to)
        }
    }
}
