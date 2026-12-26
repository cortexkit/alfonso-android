package io.cortexkit.alfonso

import java.util.concurrent.Executor

internal const val SECOND = 1_000L
internal const val MINUTE = 60 * SECOND
internal const val HOUR = 60 * MINUTE

/**
 * Android's `JobScheduler` for one app, as its sources have it (`JobSchedulerService`, Android 10 to 16): a job that wants to run again waits 30
 * seconds, then twice as long each time, up to five hours. A new one begins anew. After a restart of the phone the job is still there with its
 * time, but Android has forgotten how often it has tried.
 *
 * It never does anything within a call of the app. What it has to do comes with [answers].
 */
internal class MadeUpJobs(private val now: () -> Long) : Jobs {
    class Job(val content: Content, val isExpedited: Boolean, var notBefore: Long, var failures: Int = 0) {
        var isRunning = false

        /** The app has said that it's done, or that it isn't needed. */
        var isLeaving = false
    }

    /** What Android has heard and not dealt with yet. */
    private val heard = ArrayDeque<() -> Unit>()

    var job: Job? = null
        private set
    var made = 0
        private set
    var expeditedLeft = Int.MAX_VALUE
    var takesNone = false

    /** Nothing is on its way between the app and Android. */
    val isQuiet get() = heard.isEmpty()

    /** Android stops the run of this job in the app. */
    var stop: (Job) -> Boolean = { error("nothing runs") }

    override fun present() = job?.content

    override fun make(content: Content, after: Long, isExpedited: Boolean): Boolean {
        if (isExpedited) check(after == 0L) { "an expedited job can't wait" }
        if (takesNone || isExpedited && expeditedLeft == 0) return false
        val old = job
        check(old == null || old.isLeaving || !old.content.isTheSameAs(content, now())) { "Android's pauses were set back for nothing new" }
        if (isExpedited) expeditedLeft--
        made++
        job = Job(content, isExpedited, now() + after)
        if (old?.isRunning == true) heard += { stop(old).let {} }
        return true
    }

    override fun cancel() {
        val old = job ?: return
        job = null
        if (old.isRunning) heard += { stop(old).let {} }
    }

    /** The app has called `jobFinished`. */
    fun finished(its: Job, again: Boolean) {
        its.isLeaving = !again
        heard += { ends(its, again) }
    }

    /** Android takes the time of the run back. */
    fun stops() {
        val its = job ?: return
        val again = stop(its)
        its.isLeaving = !again
        heard += { ends(its, again) }
    }

    /** The process has ended, and with it the run of a job. Android doesn't ask anybody then. */
    fun appIsGone() {
        while (heard.isNotEmpty()) answers()
        job?.takeIf { it.isRunning }?.let { ends(it, true) }
    }

    fun phoneRestarts() {
        appIsGone()
        job?.failures = 0
    }

    /** Deals with the next thing. */
    fun answers(): Boolean {
        val next = heard.removeFirstOrNull() ?: return false
        next()
        return true
    }

    private fun ends(its: Job, again: Boolean) {
        // Another one has its place already, or it was cancelled.
        if (job !== its || !its.isRunning) return
        its.isRunning = false
        if (!again) {
            job = null
            return
        }
        its.failures++
        its.notBefore = now() + (30 * SECOND shl minOf(its.failures - 1, 20)).coerceAtMost(5 * HOUR)
    }
}

/** The thread of the rules, which does nothing before it's told to. */
internal class Worker : Executor {
    private val tasks = ArrayDeque<Runnable>()
    val isQuiet get() = tasks.isEmpty()

    override fun execute(task: Runnable) {
        tasks += task
    }

    fun one(): Boolean {
        val next = tasks.removeFirstOrNull() ?: return false
        next.run()
        return true
    }

    fun all() {
        while (one()) continue
    }
}
