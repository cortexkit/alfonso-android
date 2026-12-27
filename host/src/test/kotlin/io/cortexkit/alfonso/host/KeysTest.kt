package io.cortexkit.alfonso.host

import android.security.keystore.KeyPermanentlyInvalidatedException
import java.io.ByteArrayInputStream
import java.security.Key
import java.security.KeyPair
import java.security.KeyPairGenerator
import java.security.PrivateKey
import java.security.ProviderException
import java.security.Signature
import java.security.SignatureException
import java.security.UnrecoverableKeyException
import java.security.cert.CertificateFactory
import java.security.spec.ECGenParameterSpec
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

private const val RELEASE = "release-1"
private const val APPROVAL = "approval-1"
private const val TAP = "tap-1"

class KeysTest {
    private val storage = PlayedStorage()
    private val pauses = mutableListOf<Long>()
    private val keys = Keys(storage) { pauses += it }

    private val secret = ByteArray(32) { it.toByte() }
    private val challenge = ByteArray(32) { (7 * it).toByte() }

    private fun wrapped() = (keys.wrap(secret) as Answer.KeyWrapped).wrapped.also {
        pauses.clear()
        storage.looks = 0
    }

    private fun assertOpens(wrapped: ByteArray) =
        assertArrayEquals(secret, (keys.unwrap(wrapped) as Answer.KeyUnwrapped).key)

    @Test
    fun aWrappedKeyOpensAgain() {
        val first = wrapped()
        val second = wrapped()

        assertFalse("the same key must not be wrapped the same way twice", first.contentEquals(second))
        assertOpens(first)
        assertOpens(second)
        assertEquals("a key that is there is found at the first look", emptyList<Long>(), pauses)
    }

    @Test
    fun aMissingKeyIsGoneAfterThreeLooks() {
        val wrapped = wrapped()
        storage.keys.clear()

        assertSame(Answer.KeyGone, keys.unwrap(wrapped))
        assertEquals(3, storage.looks)
        // Half a second and two seconds after the first look.
        assertEquals(listOf(500L, 1500L), pauses)

        assertSame(Answer.KeyGone, keys.signRelease(RELEASE, challenge))
        assertEquals(6, storage.looks)
    }

    @Test
    fun aStoreThatFindsTheKeyAtTheLastLookWasOnlyBusy() {
        val wrapped = wrapped()
        storage.beforeLook = { look -> if (look < 3) Look.SAYS_NONE else Look.WORKS }

        assertOpens(wrapped)
        assertEquals(3, storage.looks)
    }

    @Test
    fun aStoreThatThrowsNeverMakesAKeyGone() {
        val wrapped = wrapped()
        for (failingLook in 1..3) {
            storage.looks = 0
            storage.beforeLook = { look -> if (look == failingLook) Look.THROWS else Look.SAYS_NONE }
            assertThrows(UnrecoverableKeyException::class.java) { keys.unwrap(wrapped) }
            storage.looks = 0
            assertThrows(UnrecoverableKeyException::class.java) { keys.signRelease(RELEASE, challenge) }
        }
    }

    @Test
    fun aKeyThatAndroidCallsInvalidForEverIsGone() {
        val wrapped = wrapped()
        storage.beforeLook = { throw KeyPermanentlyInvalidatedException() }

        assertSame(Answer.KeyGone, keys.unwrap(wrapped))
        assertSame(Answer.KeyGone, keys.signRelease(RELEASE, challenge))
        assertEquals(emptyList<Long>(), pauses)
    }

    @Test
    fun aKeyOfAnotherPhoneIsGone() {
        val wrapped = wrapped()
        storage.makeWrappingKey("store")

        assertSame(Answer.KeyGone, keys.unwrap(wrapped))
    }

    @Test
    fun wrappingNeverReplacesAKeyThatIsOnlyHardToFind() {
        val first = wrapped()
        val original = storage.keys["store"]

        storage.beforeLook = { look -> if (look < 3) Look.SAYS_NONE else Look.WORKS }
        keys.wrap(secret)
        assertSame(original, storage.keys["store"])

        storage.looks = 0
        storage.beforeLook = { look -> if (look < 3) Look.SAYS_NONE else Look.THROWS }
        assertThrows(UnrecoverableKeyException::class.java) { keys.wrap(secret) }
        assertSame(original, storage.keys["store"])

        storage.beforeLook = { Look.WORKS }
        assertOpens(first)
    }

    @Test
    fun wrappingReplacesAKeyThatIsInvalidForEver() {
        wrapped()
        val original = storage.keys["store"]
        storage.beforeLook = { throw KeyPermanentlyInvalidatedException() }

        val wrapped = wrapped()

        assertNotSame(original, storage.keys["store"])
        storage.beforeLook = { Look.WORKS }
        assertOpens(wrapped)
    }

    @Test
    fun aProofIsSignedOverTheChallengeAsAMessage() {
        keys.makeRelease(RELEASE, challenge)

        val signature = (keys.signRelease(RELEASE, challenge) as Answer.ReleaseProofSigned).signature

        val public = storage.pairs.getValue(RELEASE).public
        assertTrue(Signature.getInstance("SHA256withECDSA").run { initVerify(public); update(challenge); verify(signature) })
        assertArrayEquals("the challenge belongs into the new key", challenge, storage.lastChallenge)
    }

    @Test
    fun onlyReleaseKeysAreListed() {
        wrapped()
        keys.makeRelease(RELEASE, challenge)
        keys.makeRelease("release-2", challenge)
        keys.makeRelease("release-2", challenge)

        assertEquals(setOf(RELEASE, "release-2"), (keys.listRelease() as Answer.ReleaseKeys).names.toSet())
        assertSame(Answer.KeyDeleted, keys.delete(RELEASE))
        assertSame(Answer.KeyDeleted, keys.delete(RELEASE))
        assertEquals(listOf("release-2"), (keys.listRelease() as Answer.ReleaseKeys).names)
    }

    @Test
    fun noQuestionReachesAnotherKeyByItsName() {
        val wrapped = wrapped()
        for (name in listOf("store", "check", "approval", "approval-", "release-", "tap", "tap-", "")) {
            assertThrows(IllegalArgumentException::class.java) { keys.makeRelease(name, challenge) }
            assertThrows(IllegalArgumentException::class.java) { keys.signRelease(name, challenge) }
            assertThrows(IllegalArgumentException::class.java) { keys.delete(name) }
            assertThrows(IllegalArgumentException::class.java) { keys.lookAtApproval(name) }
            assertThrows(IllegalArgumentException::class.java) { keys.makeApproval(name, challenge) }
            assertThrows(IllegalArgumentException::class.java) { keys.beginApproval(name) }
            assertThrows(IllegalArgumentException::class.java) { keys.makeTap(name, challenge) }
            assertThrows(IllegalArgumentException::class.java) { keys.signByTap(name, challenge) }
        }
        assertOpens(wrapped)
    }

    /** The key that asks the person must never be taken for the one that doesn't, nor the other way round. */
    @Test
    fun aTapKeyAndAnApprovalKeyAreNeverTakenForEachOther() {
        keys.makeApproval(APPROVAL, challenge)
        keys.makeTap(TAP, challenge)
        assertThrows(IllegalArgumentException::class.java) { keys.signByTap(APPROVAL, challenge) }
        assertThrows(IllegalArgumentException::class.java) { keys.makeTap(APPROVAL, challenge) }
        assertThrows(IllegalArgumentException::class.java) { keys.beginApproval(TAP) }
        assertEquals(setOf(TAP), storage.askNobody)
    }

    @Test
    fun aTapKeySignsWithoutAPromptAndIsAlwaysMadeAnew() {
        val made = keys.makeTap(TAP, challenge) as Answer.ApprovalKey
        assertArrayEquals("the challenge belongs into the new key", challenge, storage.lastChallenge)
        val own = CertificateFactory.getInstance("X.509").generateCertificate(ByteArrayInputStream(made.chain.first()))
        assertArrayEquals("the key's own is the first", made.publicKey, own.publicKey.encoded)

        val message = "what is signed".toByteArray()
        val signature = (keys.signByTap(TAP, message) as Answer.ApprovalSigned).signature
        val public = storage.pairs.getValue(TAP).public
        assertArrayEquals(public.encoded, made.publicKey)
        assertTrue(Signature.getInstance("SHA256withECDSA").run { initVerify(public); update(message); verify(signature) })
        assertEquals("a key that is there is found at the first look", emptyList<Long>(), pauses)

        val other = keys.makeTap(TAP, challenge) as Answer.ApprovalKey
        assertFalse("nobody can introduce an old one any more", made.publicKey.contentEquals(other.publicKey))
        assertSame(Answer.KeyDeleted, keys.delete(TAP))
        assertSame(Answer.KeyGone, keys.signByTap(TAP, message))
    }

    /** After "gone" everything about the key is forgotten, so a store that was only busy mustn't say it. */
    @Test
    fun aTapKeyIsGoneOnlyWhenThatIsCertain() {
        keys.makeTap(TAP, challenge)
        storage.looks = 0
        storage.beforeLook = { look -> if (look < 3) Look.SAYS_NONE else Look.WORKS }
        assertTrue(keys.signByTap(TAP, challenge) is Answer.ApprovalSigned)
        storage.beforeLook = { Look.THROWS }
        assertThrows(UnrecoverableKeyException::class.java) { keys.signByTap(TAP, challenge) }
        storage.beforeLook = { throw KeyPermanentlyInvalidatedException() }
        assertSame(Answer.KeyGone, keys.signByTap(TAP, challenge))
    }

    @Test
    fun anApprovalKeyIsMadeOnceAndSigns() {
        wrapped()
        assertSame(Answer.NoApprovalKey, keys.lookAtApproval(APPROVAL))
        assertEquals("a store that shows other keys isn't asked again", emptyList<Long>(), pauses)

        val made = (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey
        assertArrayEquals(made, (keys.lookAtApproval(APPROVAL) as Answer.ApprovalKey).publicKey)
        assertArrayEquals("one that is there stays", made, (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey)

        val begun = (keys.beginApproval(APPROVAL) as Answer.SignatureBegun).begun
        val message = "what is signed".toByteArray()
        val signature = (keys.finishApproval(begun, message) as Answer.ApprovalSigned).signature
        val public = storage.pairs.getValue(APPROVAL).public
        assertArrayEquals(public.encoded, made)
        assertTrue(Signature.getInstance("SHA256withECDSA").run { initVerify(public); update(message); verify(signature) })

        assertSame(Answer.KeyDeleted, keys.delete(APPROVAL))
        assertSame(Answer.KeyGone, keys.beginApproval(APPROVAL))
    }

    @Test
    fun anApprovalKeyComesWithItsCertificatesAlsoLongAfterItWasMade() {
        val made = keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey
        assertArrayEquals("the challenge belongs into the new key", challenge, storage.lastChallenge)
        val seen = keys.lookAtApproval(APPROVAL) as Answer.ApprovalKey
        for (answer in listOf(made, seen)) {
            val own = CertificateFactory.getInstance("X.509").generateCertificate(ByteArrayInputStream(answer.chain.first()))
            assertArrayEquals("the key's own is the first", answer.publicKey, own.publicKey.encoded)
            assertArrayEquals("the next one".toByteArray(), answer.chain[1])
        }
    }

    /** No computer takes a key that was made with another challenge or with none. */
    @Test
    fun anApprovalKeyWithAnotherChallengeIsMadeAnewOnce() {
        val other = keys.makeApproval(APPROVAL, secret) as Answer.ApprovalKey
        val right = keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey
        assertFalse(other.publicKey.contentEquals(right.publicKey))
        assertArrayEquals(right.publicKey, (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey)

        storage.descriptions[APPROVAL] = null
        val anew = keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey
        assertFalse("one without a challenge", right.publicKey.contentEquals(anew.publicKey))
        assertArrayEquals(anew.publicKey, (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey)
    }

    /** A later Android may describe its keys in another way. That must not cost a key that the computers know. */
    @Test
    fun anApprovalKeyWhoseDescriptionCantBeReadStays() {
        val made = (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey
        val right = description(challenge)
        val unreadable = listOf(ByteArray(0), der(0x31), der(0x30), right.copyOf(right.size - 9), byteArrayOf(0x30, 0x84.toByte(), 1, 1, 1, 1))
        for (description in unreadable) {
            storage.descriptions[APPROVAL] = description
            assertArrayEquals(made, (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey)
        }
    }

    /** The account knows the present key, so a store that was only busy must not lead to another one. */
    @Test
    fun aBusyStoreNeverReplacesAnApprovalKey() {
        val made = (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey
        storage.looks = 0
        storage.beforeLook = { look -> if (look < 3) Look.SAYS_NONE else Look.WORKS }
        assertArrayEquals(made, (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey)

        storage.looks = 0
        storage.showsNames = false
        assertArrayEquals("an empty store is asked again", made, (keys.lookAtApproval(APPROVAL) as Answer.ApprovalKey).publicKey)
        storage.beforeLook = { Look.THROWS }
        assertThrows(UnrecoverableKeyException::class.java) { keys.lookAtApproval(APPROVAL) }
        assertThrows(UnrecoverableKeyException::class.java) { keys.makeApproval(APPROVAL, challenge) }
    }

    @Test
    fun anApprovalKeyThatAndroidHasDestroyedIsMissingAndMadeAnew() {
        val made = (keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey
        storage.beforeLook = { throw KeyPermanentlyInvalidatedException() }
        assertSame(Answer.NoApprovalKey, keys.lookAtApproval(APPROVAL))
        assertSame(Answer.KeyGone, keys.beginApproval(APPROVAL))
        assertFalse(made.contentEquals((keys.makeApproval(APPROVAL, challenge) as Answer.ApprovalKey).publicKey))
    }

    @Test
    fun withoutAScreenLockThereIsNoApprovalKey() {
        storage.checksPerson = false
        assertSame(Answer.NoScreenLock, keys.lookAtApproval(APPROVAL))
        assertSame(Answer.NoScreenLock, keys.makeApproval(APPROVAL, challenge))
        assertTrue(storage.keys.isEmpty())
    }

    @Test
    fun anAndroid10ScreenLockWithoutBiometricsIsNotReportedAsMissing() {
        storage.checksPerson = false
        val reasons = listOf(WhyNoCheck.NoFinger to Answer.NoFinger, WhyNoCheck.NoSensor to Answer.NoSensor)
        for ((why, answer) in reasons) {
            storage.whyNoCheck = why
            assertSame(answer, keys.lookAtApproval(APPROVAL))
            assertSame(answer, keys.makeApproval(APPROVAL, challenge))
            assertSame(answer, keys.beginCheck())
            assertTrue(storage.keys.isEmpty())
        }
        assertTrue(keys.makeTap(TAP, challenge) is Answer.ApprovalKey)
        storage.checksPerson = true
        keys.makeApproval(APPROVAL, challenge)
        storage.checksPerson = false
        for ((why, answer) in reasons) {
            storage.whyNoCheck = why
            assertSame(answer, keys.beginApproval(APPROVAL))
        }
    }

    private fun beginsCheck() = (keys.beginCheck() as Answer.SignatureBegun).begun

    @Test
    fun aCheckHasAKeyOfItsOwnThatIsMadeOnce() {
        keys.makeApproval(APPROVAL, challenge)
        assertTrue(keys.finishCheck(beginsCheck()) is Answer.PersonVerified)
        val first = storage.keys["check"]
        assertTrue(keys.finishCheck(beginsCheck()) is Answer.PersonVerified)
        assertSame(first, storage.keys["check"])
        assertEquals("only the approval key was looked for three times", listOf(500L, 1500L), pauses)
    }

    /** What a page of Android's says is never enough: only this key's own signature counts. */
    @Test
    fun withoutASignatureOfTheCheckKeyNobodyIsVerified() {
        beginsCheck()
        assertThrows("nothing was begun", SignatureException::class.java) { keys.finishCheck(Signature.getInstance("SHA256withECDSA")) }

        keys.makeApproval(APPROVAL, challenge)
        val ofAnotherKey = (keys.beginApproval(APPROVAL) as Answer.SignatureBegun).begun
        assertThrows("the approval key's", SignatureException::class.java) { keys.finishCheck(ofAnotherKey) }

        val ofTheKeyBefore = beginsCheck()
        storage.makeCheckKey("check")
        assertThrows(SignatureException::class.java) { keys.finishCheck(ofTheKeyBefore) }
    }

    @Test
    fun aCheckKeyThatCantBeUsedIsMadeAnew() {
        for (trouble in listOf(KeyPermanentlyInvalidatedException(), UnrecoverableKeyException())) {
            beginsCheck()
            val before = storage.keys["check"]
            storage.looks = 0
            storage.beforeLook = { look -> if (look == 1) throw trouble else Look.WORKS }
            assertTrue(keys.finishCheck(beginsCheck()) is Answer.PersonVerified)
            assertNotSame(before, storage.keys["check"])
            storage.beforeLook = { Look.WORKS }
        }
    }

    @Test
    fun withoutAScreenLockOrWithBusyHardwareNoCheckBegins() {
        storage.whyNoCheck = WhyNoCheck.NoScreenLock
        assertSame(Answer.NoScreenLock, keys.beginCheck())
        storage.whyNoCheck = WhyNoCheck.NotNow
        assertSame(Answer.CantCheckNow, keys.beginCheck())
        assertTrue(storage.keys.isEmpty())

        keys.makeApproval(APPROVAL, challenge)
        assertSame(Answer.CantCheckNow, keys.beginApproval(APPROVAL))
        storage.whyNoCheck = null
        assertTrue(keys.beginApproval(APPROVAL) is Answer.SignatureBegun)
    }

    /** The numbers are those of Android's documentation. */
    @Test
    fun whatAndroidSaysBeforeACheck() {
        assertNull("success", whyNoCheck(0, 29))
        assertEquals("the hardware is busy", WhyNoCheck.NotNow, whyNoCheck(1, 29))
        assertEquals("nothing is enrolled on Android 10", WhyNoCheck.NoFinger, whyNoCheck(11, 29))
        assertEquals("no hardware on Android 10", WhyNoCheck.NoSensor, whyNoCheck(12, 29))
        for (sdk in listOf(30, 36)) {
            assertEquals(WhyNoCheck.NoScreenLock, whyNoCheck(11, sdk))
            assertEquals(WhyNoCheck.NoScreenLock, whyNoCheck(12, sdk))
        }
        assertNull("an update is due. The prompt says it", whyNoCheck(15, 29))
        assertNull("nobody knows it", whyNoCheck(99, 29))
    }

    @Test
    fun bytesOfTheWrongSizeAreRefusedAndNotCalledGone() {
        val wrapped = wrapped()
        assertThrows(IllegalArgumentException::class.java) { keys.unwrap(wrapped.copyOf(wrapped.size - 1)) }
        assertThrows(IllegalArgumentException::class.java) { keys.wrap(ByteArray(31)) }
        assertThrows(IllegalArgumentException::class.java) { keys.makeRelease(RELEASE, ByteArray(31)) }
        assertThrows(IllegalArgumentException::class.java) { keys.makeApproval(APPROVAL, ByteArray(31)) }
        assertThrows(IllegalArgumentException::class.java) { keys.makeTap(TAP, ByteArray(31)) }
    }

    @Test
    fun aMakerThatFailsIsNotHidden() {
        storage.makes = false
        assertThrows(ProviderException::class.java) { keys.makeRelease(RELEASE, challenge) }
        assertThrows(ProviderException::class.java) { keys.wrap(secret) }
    }
}

private enum class Look { WORKS, SAYS_NONE, THROWS }

/** Keeps ordinary keys in memory and can behave like a key store in trouble. */
private class PlayedStorage : KeyStorage {
    val keys = mutableMapOf<String, Key>()
    val pairs = mutableMapOf<String, KeyPair>()
    /** What the certificate of a key says about how it was made. */
    val descriptions = mutableMapOf<String, ByteArray?>()

    /** The keys that sign approvals without a check of the person. */
    val askNobody = mutableSetOf<String>()
    var lastChallenge: ByteArray? = null
    var looks = 0
    var makes = true
    var showsNames = true
    var checksPerson = true
    var whyNoCheck: WhyNoCheck? = null

    /** Gets the number of the look, counted from one. */
    var beforeLook: (Int) -> Look = { Look.WORKS }

    override fun find(name: String): Key? = when (beforeLook(++looks)) {
        Look.WORKS -> keys[name]
        Look.SAYS_NONE -> null
        Look.THROWS -> throw UnrecoverableKeyException("the name $name must never get into a record")
    }

    override fun makeWrappingKey(name: String): SecretKey {
        if (!makes) throw ProviderException()
        return KeyGenerator.getInstance("AES").apply { init(256) }.generateKey().also { keys[name] = it }
    }

    override fun makeSigningKey(name: String, challenge: ByteArray): List<ByteArray> {
        if (!makes) throw ProviderException()
        val pair = KeyPairGenerator.getInstance("EC").apply { initialize(ECGenParameterSpec("secp256r1")) }.generateKeyPair()
        lastChallenge = challenge
        pairs[name] = pair
        keys[name] = pair.private as PrivateKey
        return listOf(pair.public.encoded)
    }

    override fun makeApprovalKey(name: String, challenge: ByteArray) {
        makeSigningKey(name, challenge)
        descriptions[name] = description(challenge)
    }

    override fun makeTapKey(name: String, challenge: ByteArray) {
        makeApprovalKey(name, challenge)
        askNobody += name
    }

    override fun chain(name: String) = listOf(certificate(pairs.getValue(name), descriptions[name]), "the next one".toByteArray())

    override fun publicKey(name: String): ByteArray = pairs.getValue(name).public.encoded

    override fun canCheckPerson() = checksPerson

    override fun whyNoCheck() = whyNoCheck

    override fun makeCheckKey(name: String) {
        makeSigningKey(name, ByteArray(0))
    }

    override fun names() = if (showsNames) keys.keys.toList() else emptyList()

    override fun delete(name: String) {
        keys.remove(name)
    }
}
