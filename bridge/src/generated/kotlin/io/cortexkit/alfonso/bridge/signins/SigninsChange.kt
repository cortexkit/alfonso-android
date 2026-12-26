// Made by rust/phone-mirror from rust/phone-signins/src/change.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signins

/** Which of the ten changes it is. */
enum class ChangeKind {
    /** Sign out. */
    SignOut,

    /** Delete the sign-in or key. */
    Delete,

    /** Turn a signed-out one back on. */
    TurnBackOn,

    /** Set a plan, or let the vault find it. */
    SetPlan,

    /** Set how it's paid. */
    SetCost,

    /** Say that a problem of the provider is over. */
    ClearCondition,

    /** Take a permission back. */
    RemoveAccess,

    /** Keep one of several versions. */
    KeepVersion,

    /** Keep a key on this computer only. The others delete their copies. */
    KeepOnlyHere,

    /** Share a key with all computers again that was kept on this one only. */
    ShareAgain,
}
