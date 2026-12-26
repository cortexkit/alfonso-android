package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.host.Answer
import io.cortexkit.alfonso.host.GivenNames
import io.cortexkit.alfonso.host.NetworkState
import io.cortexkit.alfonso.host.Question
import java.security.Signature
import java.util.Collections
import java.util.concurrent.CopyOnWriteArraySet
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicLong

/** A phone whose time only moves when a test says so. */
internal class FakePhone : Phone {
    // Far from each other, so that a clock that was mixed up shows at once.
    private val awake = AtomicLong(1_000_000)
    private val steady = AtomicLong(5_000_000)
    private val sleepers = CopyOnWriteArraySet<Any>()
    private val host = Executors.newSingleThreadExecutor { Thread(it, "fake-host") }

    @Volatile var inFront = true

    /** How often the process has ended itself. */
    @Volatile var ends = 0

    /** What was running then runs no more. */
    @Volatile var onEnd = {}

    /** What the next questions for the state of the phone get instead of an answer. */
    @Volatile var failures = 0
    @Volatile var network: NetworkState = NetworkState.None

    /** What the approval key begins a signature with. Null when the key is gone. */
    @Volatile var approvalKey: Signature? = null

    /** What a check gets instead of a signature. */
    @Volatile var whyNoCheck: Answer? = null

    /** What a check of the person was begun with. */
    val checks: MutableList<Signature> = Collections.synchronizedList(ArrayList())

    /** Those for which Android has really checked the person. */
    val released: MutableList<Signature> = Collections.synchronizedList(ArrayList())

    /** What had to go with an account: the names of the keys, each time. */
    val deleted: MutableList<List<String>> = Collections.synchronizedList(ArrayList())
    val asked = Collections.synchronizedList(ArrayList<Question>())

    /** What `host/` says about the key that signs after a tap. */
    @Volatile var tapKeyMade: Answer = Answer.ApprovalKey(byteArrayOf(4), listOf(byteArrayOf(5)))
    @Volatile var tapSigned: Answer = Answer.ApprovalSigned(byteArrayOf(6))

    override fun awake() = awake.get()
    override fun steady() = steady.get()
    override fun timeOfDay() = 1_800_000_000_000 + steady.get()
    override fun starts() = 7

    @Suppress("PLATFORM_CLASS_MAPPED_TO_KOTLIN")
    override fun wait(lock: Any, until: Long?) {
        sleepers += lock
        // Whoever moves the clock does it before it takes the lock, so nobody sleeps through it here.
        if (until == null || awake() < until) (lock as Object).wait()
    }

    fun advance(span: Long) = move(span, span)

    /** Android has frozen the app, or the phone has slept. */
    fun sleepsFor(span: Long) = move(0, span)

    @Suppress("PLATFORM_CLASS_MAPPED_TO_KOTLIN")
    private fun move(awakeFor: Long, span: Long) {
        awake.addAndGet(awakeFor)
        steady.addAndGet(span)
        for (lock in sleepers) synchronized(lock) { (lock as Object).notifyAll() }
    }

    override fun ask(question: Question, then: (Answer) -> Unit) {
        asked += question
        host.execute {
            then(
                when (question) {
                    is Question.OpeningState if failures > 0 -> Answer.Failed("java.lang.Whatever").also { failures-- }
                    is Question.OpeningState -> Answer.OpeningState(GivenNames("Phone", "", ""), inFront, network, isLocalNetworkAllowed = true)
                    is Question.WrapKey -> Answer.KeyWrapped(question.key.copyOf())
                    is Question.MakeReleaseKey -> Answer.ReleaseKeyMade(listOf(byteArrayOf(1), byteArrayOf(2)))
                    is Question.SignReleaseProof -> Answer.ReleaseProofSigned(byteArrayOf(3))
                    is Question.DeleteKey -> Answer.KeyDeleted
                    is Question.UnwrapKey -> Answer.KeyUnwrapped(question.wrapped.copyOf())
                    is Question.BeginApproval -> approvalKey?.let { Answer.SignatureBegun(it) } ?: Answer.KeyGone
                    is Question.FinishApproval -> Answer.ApprovalSigned(question.message + 9)
                    is Question.BeginCheck -> whyNoCheck ?: Answer.SignatureBegun(Signature.getInstance("SHA256withECDSA").also { checks += it })
                    is Question.FinishCheck -> if (released.remove(question.begun)) verified() else Answer.Failed("java.security.SignatureException")
                    is Question.MakeTapKey -> tapKeyMade
                    is Question.SignByTap -> tapSigned
                    else -> Answer.KeyGone
                },
            )
        }
    }

    /** Kotlin lets nobody outside of `host/` make one. Only a test goes around that. */
    private fun verified(): Answer = Answer.PersonVerified::class.java.getDeclaredConstructor().newInstance()

    override fun isShownElsewhere(isShown: Boolean) = error("only host/ has something to do for it")
    override fun isWorking(works: Boolean) = error("only host/ has something to do for it")

    override fun deleteTheOld(keys: List<String>) {
        deleted += keys
    }

    override fun end() {
        onEnd()
        ends++
    }

    fun close() {
        host.shutdown()
        check(host.awaitTermination(30, TimeUnit.SECONDS))
    }
}
