// Made by rust/phone-mirror from rust/phone-recovery/src/wire.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.recovery

/** Why a vault has refused to make a file. */
data class Refusal(
    /** The code. */
    val code: Code,
    /** The computer that can do something about it, as `fed-computer:` and 32 digits, if the vault names one. */
    val remedy: String?,
)

/** The word with which a vault refuses. */
sealed interface Code {
    /** The connection isn't one of a paired phone. */
    data object CarrierRequired : Code

    /** The vault takes nothing of this kind over this connection. */
    data object NotFound : Code

    /** The session isn't one of a genuine app. */
    data object PhoneNotAttested : Code

    /** The vault couldn't read the call. */
    data object InvalidParams : Code

    /** The computer can't say at the moment whether the phone is paired. It passes by itself. */
    data object PairingUnavailable : Code

    /**
     * The vault has no approval key of this phone for this pairing. The phone registers, and the same request goes once
     * more.
     */
    data object PhoneNotRegistered : Code

    /**
     * The computer hasn't confirmed the approval key that the vault has. The phone registers, and the same request goes
     * once more.
     */
    data object ApprovalKeyUnproven : Code

    /** The vault is kept on another computer, which [Refusal.remedy] names. */
    data object HomeElsewhere : Code

    /** The vault isn't set up to the end. */
    data object SetupIncomplete : Code

    /** The signature, its time or something else about the request isn't right. */
    data object ApprovalInvalid : Code

    /** The vault doesn't wait for such a request, or not any more. */
    data object RequestUnknown : Code

    /** The vault is making the file at this moment. The same bytes bring it. */
    data object InProgress : Code

    /** The vault couldn't open what the phone has locked for it. */
    data object TransportInvalid : Code

    /** The recovery key is being changed. */
    data object ChangeUnfinished : Code

    /** There's no recovery key any more. */
    data object NoRecoveryKey : Code

    /** The recovery key is another one by now. */
    data object KeyChanged : Code

    /** The vault can't read its recovery key. */
    data object KeyUnreadable : Code

    /** The vault couldn't read or write its own file. */
    data object StoreError : Code

    /** The computer has passed the call on, and the vault didn't answer in time. */
    data object NoAnswerInTime : Code

    /** The computer can't pass the call on at the moment. */
    data object ProviderUnavailable : Code

    /** The same. */
    data object Warming : Code

    /** The same. */
    data object Reloading : Code

    /** The same. */
    data object TargetUnavailable : Code

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : Code
}
