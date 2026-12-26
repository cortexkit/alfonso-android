package io.cortexkit.alfonso

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.random.Random

/**
 * A person who opens the app now and then, writes and leaves, and a phone that does everything it may do in between: it ends the app at any
 * step, stops jobs, restarts, and has no network for a while. [MadeUpJobs] fails when Android's pauses are set back for nothing new.
 */
class WhatWaitsWorldTest {
    @Test
    fun `whatever happens, what waits has a job and nothing else has one`() {
        val all = Tally()
        for (seed in 0 until 5_000) {
            val world = World(Random(seed), all)
            try {
                repeat(250) { world.step() }
                world.comesToRest()
            } catch (e: Throwable) {
                throw AssertionError("seed $seed: ${e.message}\n${world.story.takeLast(40).joinToString("\n")}", e)
            }
        }
        // Worlds in which nothing happens would keep every promise.
        val enough = all.sentInJobs > 4_000 && all.stopped > 500 && all.coresGone > 100 && all.killedInAJob > 500 && all.unopened > 100
        assertTrue("$all", enough)
    }

    private data class Tally(
        var sentInJobs: Int = 0, var stopped: Int = 0, var coresGone: Int = 0, var killedInAJob: Int = 0, var unopened: Int = 0,
    )

    private class World(private val random: Random, private val tally: Tally) {
        val story = ArrayDeque<String>()
        private var now = 1_000 * HOUR
        private val jobs = MadeUpJobs { now }
        private var hasNetwork = true
        private val isOn = COMPUTERS.associateWith { true }.toMutableMap()
        private var isFront = false
        private var app: App? = null

        /** What is on the storage of the phone: for which computers something waits, and from when on. */
        private val outbox = mutableMapOf<String, Long>()

        /** The app couldn't say that something waits: it was ended at once, or Android has taken no job. Only the person can help then. */
        private var isUntold = false
        private var opensAlways = false

        private fun chance(percent: Int) = random.nextInt(100) < percent

        /** One process. Its core is a toy that keeps the promises of `AppFacts.waits` and of `Kind.SendWhatWaits`. */
        private inner class App {
            val worker = Worker()
            var seen = Look(null, Says.NotYet)
            var core = 1
            val opens = opensAlways || chance(95)

            /** The core still sends by itself. */
            var itself = 0L
            var command: (() -> Unit)? = null
            var works = 0

            /** The reply of the next core to a command of the last one. */
            var late: (() -> Unit)? = null
            val waits = WhatWaits(
                object : WaitingCore {
                    override fun look() = seen
                    override fun sendWhatWaits(then: () -> Unit) {
                        command = then
                    }

                    override fun workEnds() = replies()

                    override fun isWorking(works: Boolean) {
                        this@App.works += if (works) 1 else -1
                        assertTrue("${this@App.works} at once", this@App.works in 0..1)
                    }
                },
                jobs,
                object : Clock {
                    override fun timeOfDay() = now
                    override fun later(after: Long, what: () -> Unit) = {}
                },
                worker,
            ) { isUntold = true }

            fun tells() {
                if (command != null) return
                val says = when {
                    !opens -> return
                    isFront || outbox.isEmpty() -> Says.Nothing
                    else -> Says.Something(Content(outbox.mapValues { (_, from) -> maxOf(from, itself, now) }))
                }
                if (seen.core == core && isNoNews(seen.says, says)) return
                seen = Look(core, says)
                waits.looks()
            }

            fun replies() {
                val then = command ?: return
                command = null
                tells()
                then()
            }

            fun coreIsGone() {
                late = command ?: late
                command = null
                core++
                tells()
            }

            private fun isNoNews(old: Says, new: Says): Boolean {
                if (old !is Says.Something || new !is Says.Something) return old == new
                val (before, after) = old.content.computers to new.content.computers
                return before.keys == after.keys && before.all { (its, at) -> at == after[its] || at <= now && after.getValue(its) <= now }
            }
        }

        private fun notes(what: String) {
            val job = jobs.job?.let { "${it.content.computers.keys}, running ${it.isRunning}" }
            story += "${now / SECOND % 1_000_000} $what   job $job, outbox ${outbox.keys}"
            if (story.size > 100) story.removeFirst()
        }

        fun step() {
            val app = app
            when (random.nextInt(20)) {
                0 -> opens()
                1, 2 -> if (isFront && app?.opens == true) {
                    val computer = COMPUTERS.random(random)
                    outbox.putIfAbsent(computer, 0)
                    notes("the person writes")
                }
                3, 4 -> if (isFront) leaves()
                5 -> isEnded()
                6 -> hasNetwork = chance(60)
                7 -> isOn[COMPUTERS.random(random)] = chance(60)
                8 -> passes(random.nextLong(1, if (chance(30)) 6 * HOUR else MINUTE))
                9, 10, 11 -> begins()
                12 -> if (jobs.job?.isRunning == true && jobs.isQuiet) {
                    notes("Android stops the job")
                    tally.stopped++
                    jobs.stops()
                }
                13 -> if (chance(20)) {
                    notes("the phone restarts")
                    isEnded()
                    jobs.phoneRestarts()
                }
                14 -> if (app?.opens == true && app.seen.core != null && chance(if (app.command != null) 60 else 20)) {
                    notes("the core is gone")
                    if (app.command != null) tally.coresGone++
                    app.coreIsGone()
                }
                15 -> if (chance(10)) {
                    jobs.takesNone = !jobs.takesNone
                    jobs.expeditedLeft = random.nextInt(3)
                }
                16 -> if (isFront && app?.opens == true && chance(10)) {
                    notes("the person signs out")
                    outbox.clear()
                }
                else -> works()
            }
            if (chance(50)) app?.worker?.one()
            if (chance(50)) jobs.answers()
            this.app?.tells()
            looksRight()
        }

        private fun passes(span: Long) {
            now += span
        }

        private fun opens() {
            if (app == null) app = App()
            isFront = true
            isUntold = false
            app!!.tells()
            notes("the person opens the app")
        }

        private fun leaves() {
            isFront = false
            app!!.itself = now + 30 * SECOND
            app!!.tells()
            notes("the person leaves")
        }

        private fun isEnded() {
            val app = app ?: return
            if (outbox.isNotEmpty() && (isFront || !app.worker.isQuiet || app.seen.core != app.core)) isUntold = true
            if (jobs.job?.isRunning == true) tally.killedInAJob++
            isFront = false
            this.app = null
            jobs.appIsGone()
            notes("the app is ended")
            if (outbox.isNotEmpty() && !isUntold) assertTrue("what waits has no job", jobs.job != null)
        }

        /** Android begins the job, if it's time. */
        private fun begins() {
            val job = jobs.job ?: return
            if (job.isRunning || !hasNetwork || now < job.notBefore || !jobs.isQuiet) return
            val app = app ?: App().also { app = it }
            if (!app.opens) tally.unopened++
            notes("Android begins the job")
            job.isRunning = true
            var isOver = false
            val run = app.waits.begins { again ->
                assertTrue("the job has a second end", !isOver)
                isOver = true
                notes("it's finished, again: $again")
                jobs.finished(job, again)
            }
            jobs.stop = {
                val wasOver = isOver
                isOver = true
                run.stops().also { again -> assertTrue("one that is over wants nothing", !wasOver || !again) }
            }
        }

        /** The core goes on. */
        private fun works() {
            val app = app ?: return
            app.late?.let {
                app.late = null
                return it()
            }
            app.tells()
            val isInAJob = app.command != null
            if (app.opens && hasNetwork && (isFront || isInAJob || now < app.itself)) {
                val computer = COMPUTERS.random(random)
                if (isOn[computer] == true && (outbox[computer] ?: Long.MAX_VALUE) <= now) {
                    if (chance(80)) {
                        outbox.remove(computer)
                        if (isInAJob) tally.sentInJobs++
                    } else {
                        outbox[computer] = now + random.nextLong(MINUTE, HOUR)
                    }
                }
            }
            val couldGo = outbox.any { (computer, from) -> isOn[computer] == true && from <= now }
            if (isInAJob && (!app.opens || !couldGo || !hasNetwork)) app.replies()
        }

        /** As soon as everybody has heard everything, there's a job exactly when something waits. */
        private fun looksRight() {
            val app = app ?: return
            val job = jobs.job
            if (app.worker.isQuiet && jobs.isQuiet && job?.isRunning != true) assertTrue("it works without a job", app.works == 0)
            if (!app.worker.isQuiet || !jobs.isQuiet || job?.isRunning == true || app.seen.core != app.core || isUntold) return
            when (val says = app.seen.says) {
                Says.NotYet -> {}
                Says.Nothing -> assertNull("a job for nothing", job)
                is Says.Something -> assertTrue("$says has the job for ${job?.content}", job?.content?.isTheSameAs(says.content, now) == true)
            }
        }

        private fun everybodyIsDone() {
            do {
                app?.worker?.all()
            } while (jobs.answers() || app?.worker?.isQuiet == false)
        }

        /** From here on all is well, and the person doesn't look any more. */
        fun comesToRest() {
            notes("from here on all is well")
            hasNetwork = true
            opensAlways = true
            jobs.takesNone = false
            COMPUTERS.forEach { isOn[it] = true }
            everybodyIsDone()
            if (app?.opens == false) isEnded()
            if (isUntold) {
                isEnded()
                opens()
            }
            if (isFront) leaves()
            everybodyIsDone()
            var begun = 0
            while (outbox.isNotEmpty() || jobs.job != null) {
                val job = checkNotNull(jobs.job) { "something waits and nobody will ever send it" }
                if (!job.isRunning) {
                    now = maxOf(now, job.notBefore)
                    begun++
                    assertTrue("$begun jobs and no end", begun < 60)
                }
                begins()
                everybodyIsDone()
                works()
                everybodyIsDone()
                app?.tells()
                everybodyIsDone()
                looksRight()
            }
            assertEquals(emptyMap<String, Long>(), outbox)
        }
    }

    private companion object {
        val COMPUTERS = listOf("studio", "attic", "shed")
    }
}
