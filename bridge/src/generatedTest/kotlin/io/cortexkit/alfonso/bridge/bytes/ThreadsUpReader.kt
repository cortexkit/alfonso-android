// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InThreadsOnThread as FlatInThreadsOnThread
import io.cortexkit.alfonso.bridge.flat.InThreadsOnThreadVariant as FlatInThreadsOnThreadVariant
import io.cortexkit.alfonso.bridge.threads.OnThread as OnThreadOfThreads

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ThreadsUpReader(private val all: UpReader) {

    fun inThreadsOnThread(from: FlatInThreadsOnThread): OnThreadOfThreads = when (val variant = from.variant()) {
        FlatInThreadsOnThreadVariant.Older -> OnThreadOfThreads.Older
        FlatInThreadsOnThreadVariant.Newer -> OnThreadOfThreads.Newer
        FlatInThreadsOnThreadVariant.AtEnd -> OnThreadOfThreads.AtEnd(on = from.on())
        FlatInThreadsOnThreadVariant.RetryOlder -> OnThreadOfThreads.RetryOlder
        FlatInThreadsOnThreadVariant.Retry -> OnThreadOfThreads.Retry
        else -> throw BadBytes("OnThreadOfThreads $variant")
    }
}
