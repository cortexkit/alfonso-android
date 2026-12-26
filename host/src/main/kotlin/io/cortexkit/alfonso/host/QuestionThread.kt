package io.cortexkit.alfonso.host

import java.util.concurrent.Executors

/**
 * Answers all questions one after the other on a thread of its own. The key store
 * of a cheap phone needs up to 300 ms for a key and does one thing at a time anyway.
 */
internal class QuestionThread(private val answer: (Question) -> Answer) {
    // Not newSingleThreadExecutor: that one stops when nobody refers to it any more, even with questions left.
    private val thread = Executors.newFixedThreadPool(1) { work -> Thread(work, "host-questions") }

    /** Calls [then] exactly once, on this thread. */
    fun ask(question: Question, then: (Answer) -> Unit) = thread.execute { then(answerOrFailure(question)) }

    /** Work that nobody waits for, in line with the questions. */
    fun run(work: Runnable) = thread.execute(work)

    // Everything is caught, errors included: Android's key store also throws
    // AssertionError, and a question without an answer would wait for ever.
    private fun answerOrFailure(question: Question): Answer = try {
        answer(question)
    } catch (e: Throwable) {
        Answer.Failed(e.javaClass.name)
    }
}
