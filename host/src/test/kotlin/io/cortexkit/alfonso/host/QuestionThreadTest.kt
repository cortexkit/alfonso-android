package io.cortexkit.alfonso.host

import java.security.UnrecoverableKeyException
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class QuestionThreadTest {
    @Test
    fun manyQuestionsAtOnceGetOneAnswerEach() {
        val running = AtomicInteger()
        val most = AtomicInteger()
        val threads = ConcurrentLinkedQueue<Thread>()
        val questions = QuestionThread { question ->
            most.accumulateAndGet(running.incrementAndGet(), ::maxOf)
            threads += Thread.currentThread()
            Thread.yield()
            running.decrementAndGet()
            Answer.ReleaseKeys(listOf((question as Question.DeleteKey).name))
        }
        val answers = ConcurrentLinkedQueue<Pair<String, Answer>>()
        val open = CountDownLatch(200)

        val askers = List(8) { asker ->
            Thread {
                repeat(25) { number ->
                    val name = "$asker/$number"
                    questions.ask(Question.DeleteKey(name)) { answers += name to it; open.countDown() }
                }
            }
        }
        askers.forEach(Thread::start)

        assertTrue(open.await(30, TimeUnit.SECONDS))
        // Whatever came twice would stand before the end of this last one.
        questions.answerTo(Question.DeleteKey("last"))
        assertEquals(200, answers.size)
        assertEquals(200, answers.map { it.first }.toSet().size)
        answers.forEach { (name, answer) -> assertEquals(Answer.ReleaseKeys(listOf(name)), answer) }
        assertEquals("questions at the same time", 1, most.get())
        assertEquals(1, threads.toSet().size)
        assertTrue(threads.none { it in askers })
    }

    @Test
    fun whateverIsThrownBecomesItsClassNameAndTheNextQuestionIsAnswered() {
        val thrown = listOf(UnrecoverableKeyException("release-secret-name"), AssertionError("release-secret-name"), StackOverflowError())
        val next = thrown.iterator()
        val questions = QuestionThread { if (next.hasNext()) throw next.next() else Answer.KeyGone }

        for (error in thrown) {
            assertEquals(Answer.Failed(error.javaClass.name), questions.answerTo(Question.ListReleaseKeys))
        }
        assertEquals(Answer.KeyGone, questions.answerTo(Question.ListReleaseKeys))
    }

    private fun QuestionThread.answerTo(question: Question): Answer {
        val answers = ConcurrentLinkedQueue<Answer>()
        val done = CountDownLatch(1)
        ask(question) { answers += it; done.countDown() }
        assertTrue(done.await(30, TimeUnit.SECONDS))
        return answers.single()
    }
}
