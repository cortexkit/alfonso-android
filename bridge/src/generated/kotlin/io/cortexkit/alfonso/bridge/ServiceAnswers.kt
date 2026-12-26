// Made by rust/phone-mirror from alfonso-rules/crates/service-answers/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/**
 * JSON exactly as the computer sent it, byte for byte.
 *
 * It derefs to `RawValue`, whose `get` gives the text. Two are equal if their bytes are, so the same content with its
 * fields in another order is not equal.
 */
@JvmInline
value class Json(val text: String)

/** The code with which a vault refuses a call or one of its items. */
sealed interface VaultCode {
    /** Something about the envelope, its signature, its time or one of its requests isn't right. It never says what. */
    data object ApprovalInvalid : VaultCode

    /** The phone isn't paired, or the vault has no keys of it for this pairing. */
    data object PhoneNotRegistered : VaultCode

    /** The session isn't one of a genuine app. */
    data object PhoneNotAttested : VaultCode

    /** The vault has other keys of this phone. */
    data object PhoneKeyConflict : VaultCode

    /** The computer hasn't confirmed the phone's key for approvals. */
    data object ApprovalKeyUnproven : VaultCode

    /** The computer can't say at the moment whether the phone is paired. */
    data object PairingUnavailable : VaultCode

    /** The vault can't read or write its own file at the moment. Nothing has changed. */
    data object StoreError : VaultCode

    /** The vault takes no phones, or there is no such thing. */
    data object NotFound : VaultCode

    /** The person has switched off that phones may use the vault. */
    data object PhoneAccessOff : VaultCode

    /** The vault isn't ready to share keys or sign-ins. */
    data object SyncNotReady : VaultCode

    /** Using saved passwords for programs is switched off. */
    data object LocalProgramsDisabled : VaultCode

    /** The secrets are kept on another computer. */
    data object HomeElsewhere : VaultCode

    /** The vault doesn't know its own name yet, or its key for deposits can't be used. */
    data object SetupIncomplete : VaultCode

    /** The same for a vault whose secrets are kept on another computer. */
    data object RemoteSetupIncomplete : VaultCode

    /** Another envelope has decided this request, or somebody has declined it. */
    data object AlreadyDecided : VaultCode

    /** The request is over. */
    data object Expired : VaultCode

    /** What was signed isn't what the vault would do now. */
    data object StatementChanged : VaultCode

    /** The plugin that the request is about isn't there any more. */
    data object PrincipalNotEnrolled : VaultCode

    /** Another plugin has the name. */
    data object EnrollmentNameInUse : VaultCode

    /** The name still has permissions of an earlier plugin. */
    data object EnrollmentNameHasGrants : VaultCode

    /** There is another permission in the way. */
    data object GrantConflict : VaultCode

    /** The saved key isn't the one that was signed for. */
    data object CredentialReplaced : VaultCode

    /** The vault still takes back other permissions. */
    data object GrantRevocationsPending : VaultCode

    /** Something in the call is too large. */
    data object LimitExceeded : VaultCode

    /** The call can't be read. */
    data object InvalidParams : VaultCode

    /** The computer's vault is too old to know the operation. */
    data object UnknownMethod : VaultCode

    /** A word that this app doesn't know, as it came. */
    data class Other(val word: String) : VaultCode
}
