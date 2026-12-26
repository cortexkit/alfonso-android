@file:Suppress("unused", "UNUSED_PARAMETER")

package android.util

import java.util.concurrent.CopyOnWriteArrayList

/** Stands in the place of Android's own class in these tests, and shows whether anybody has written into the phone's log. */
object Log {
    val lines = CopyOnWriteArrayList<String>()

    private fun add(tag: String?, message: String?): Int {
        lines += "$tag: $message"
        return 0
    }

    @JvmStatic fun v(tag: String?, message: String?) = add(tag, message)
    @JvmStatic fun v(tag: String?, message: String?, error: Throwable?) = add(tag, message)
    @JvmStatic fun d(tag: String?, message: String?) = add(tag, message)
    @JvmStatic fun d(tag: String?, message: String?, error: Throwable?) = add(tag, message)
    @JvmStatic fun i(tag: String?, message: String?) = add(tag, message)
    @JvmStatic fun i(tag: String?, message: String?, error: Throwable?) = add(tag, message)
    @JvmStatic fun w(tag: String?, message: String?) = add(tag, message)
    @JvmStatic fun w(tag: String?, message: String?, error: Throwable?) = add(tag, message)
    @JvmStatic fun w(tag: String?, error: Throwable?) = add(tag, null)
    @JvmStatic fun e(tag: String?, message: String?) = add(tag, message)
    @JvmStatic fun e(tag: String?, message: String?, error: Throwable?) = add(tag, message)
    @JvmStatic fun wtf(tag: String?, message: String?) = add(tag, message)
    @JvmStatic fun wtf(tag: String?, message: String?, error: Throwable?) = add(tag, message)
    @JvmStatic fun wtf(tag: String?, error: Throwable?) = add(tag, null)
    @JvmStatic fun println(priority: Int, tag: String?, message: String?) = add(tag, message)
}
