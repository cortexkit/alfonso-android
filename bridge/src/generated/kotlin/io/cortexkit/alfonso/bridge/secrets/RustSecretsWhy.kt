// Made by rust/phone-mirror from rust/phone-secrets/src/why.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.secrets

/** Why nothing can be changed from this phone at a vault. The list can still be read. */
enum class NoChanges {
    /** The vault has other keys of this phone, until it's paired anew. */
    OtherKeys,

    /** The computer hasn't accepted that this is the genuine app. */
    NotAccepted,

    /** The computer hasn't confirmed the key that this phone signs with. */
    KeyNotProven,
}

/** Why something came to nothing. */
sealed interface Why {
    /** Nobody knows whether it arrived. */
    data object NoAnswer : Why

    /** It surely never arrived. */
    data object NotReached : Why

    /** The vault can't at the moment. Nothing has changed. */
    data object NotNow : Why

    /** The vault isn't ready to keep secrets. */
    data object NotReady : Why

    /** Nothing can be changed from this phone. */
    data class NoChanges(val noChanges: io.cortexkit.alfonso.bridge.secrets.NoChanges) : Why

    /** The vault doesn't know this phone's keys, although it was told them once more. */
    data object NotRegistered : Why

    /** The secrets are kept on another computer. */
    data object KeptElsewhere : Why

    /** The vault already has a secret with this name. */
    data object NameTaken : Why

    /** No Fonso could use the key. */
    data class Unusable(val valueTrouble: ValueTrouble?) : Why

    /** The vault doesn't take a key or a login for several addresses. */
    data object NoSeveral : Why

    /** The vault doesn't take "Sign in with this token". */
    data object NoSignIn : Why

    /** The vault doesn't take passwords for `sudo`. */
    data object NoSudo : Why

    /** The vault doesn't take one of the fields. */
    data object Refused : Why

    /** Too many addresses, or something is too long. */
    data object TooLong : Why

    /** The vault can't open the seal any more, because its key or the pairing is another one. */
    data object SealNotOpened : Why

    /** It was saved, and somebody has deleted it since. */
    data object DeletedSince : Why

    /** The vault has given no key to seal for, or that of another vault. */
    data object NoKeyToSeal : Why

    /** The phone couldn't write it down, so it wasn't sent. */
    data object NotWritten : Why

    /** The computers hold different versions, and somebody has to choose one there first. */
    data object DifferentVersions : Why

    /** An automation uses another key for this connection. */
    data object AlreadyConnected : Why

    /** The person has declined when the computer asked who is there. */
    data object Declined : Why

    /** Nobody has answered when the computer asked who is there. */
    data object NotAnswered : Why

    /** The computer doesn't share its secrets with the others at the moment. */
    data object SyncOff : Why

    /** Sharing is switched off. Say the vault's plain text, if it gave one, and don't offer to try again. */
    data class SyncDisabled(
        /** The vault's sentence, without control characters or markup interpretation. */
        val message: String?,
    ) : Why

    /**
     * A newer CortexKit on another computer has changed the secret in a way that this one can't read. It needs an
     * update.
     */
    data object ComputerTooOld : Why

    /** The computers never share something of this kind, so it can't be kept on one of them or shared again. */
    data object NeverShared : Why

    /** The computer doesn't have this phone among its paired ones. Only pairing anew helps. */
    data object PhoneNotListed : Why

    /** The vault already has a key for this service. */
    data object KeyExists : Why

    /** The vault doesn't know the service, or signs in to it in another way. */
    data object NoSuchService : Why

    /** Another reason. The code is for the record and not for the person. `null` if it's nothing that can go there. */
    data class Other(val text: String?) : Why
}
