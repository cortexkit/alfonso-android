// Made by rust/phone-mirror from rust/phone-core/src/driver.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Why the phone can't get a connection to its account's service any more, although it still belongs to the account. */
sealed interface AccountTrouble {
    /** The service doesn't take the phone's token any more and gives no new one. The person has to sign in again. */
    data object SignInAgain : AccountTrouble

    /** The account isn't active. */
    data object NotActive : AccountTrouble

    /**
     * The service signs with another key than the one that belongs to this account, so nothing that it says can be
     * believed, also not that the account is over. A driver tells this as `AccountEnd::OtherKey`.
     */
    data object OtherKey : AccountTrouble

    /**
     * The service and this app have no version of their protocol in common, or the service takes no calls from an app
     * this old. With [Older.ThisApp]: "This version of Alfonso is too old. Please update it." With the other one
     * nothing is shown, because the person can do nothing about it. **Everything on the phone stays, the sign-in
     * included,** and it's over by itself.
     */
    data class NoCommonVersion(val older: Older) : AccountTrouble

    /**
     * The network lets nobody out but over its proxy, and that one gives no connection. The phone doesn't try to get
     * around it, so there's none to the account until this is over, and none to a computer that is somewhere else. One
     * in the same network still answers.
     *
     * The person can use another network, or have the proxy put right. It's over by itself as soon as an attempt gets
     * past the proxy.
     */
    data class Proxy(val why: ProxyTrouble) : AccountTrouble
}

/** What is wrong with the proxy of the network. */
enum class ProxyTrouble {
    /** It can't be reached or says nothing, or it can't be trusted itself. */
    NoAnswer,

    /** It answers, and doesn't let the phone through to the account's service. */
    Refuses,

    /** It wants a name and a password, and has none or not the right ones. */
    WantsSignIn,

    /**
     * What is set as the proxy is of no use: an address that can't be understood, a kind that isn't supported, or
     * something that doesn't answer as a proxy does.
     */
    CannotBeUsed,
}

/** What Android gives for a proof. */
internal sealed interface ProofAnswer {
    /** A signature, as Android's Keystore makes it. */
    data class Signature(val signature: Bytes) : ProofAnswer

    /** The certificates of a new key in Android's order, the key's own first. Not a byte of them may be changed. */
    data class Chain(val certificates: List<Bytes>) : ProofAnswer
}
