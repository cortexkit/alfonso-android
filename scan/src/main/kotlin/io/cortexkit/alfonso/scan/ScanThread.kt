package io.cortexkit.alfonso.scan

import java.util.concurrent.Executor
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/** One thread for the pictures and for the module's one small file. It ends when nobody has scanned for ten seconds. */
internal val scanThread: Executor =
    ThreadPoolExecutor(1, 1, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { work -> Thread(work, "scan") }
        .apply { allowCoreThreadTimeOut(true) }
