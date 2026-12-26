// Made by rust/phone-mirror from rust/phone-recovery/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.recovery

/** What the person does with the page. */
enum class Touch {
    /** "Make it with your fingerprint". */
    Make,

    /** "Decline". */
    Decline,

    /** "Try another password manager". */
    AnotherManager,

    /** "Try again". */
    TryAgain,

    /** "Save the file". */
    Save,

    /** The cross, "Done", or going back. */
    Close,

    /** "Leave", when the page asks whether to leave without saving. */
    Leave,

    /** "Stay", on the same question. */
    Stay,
}
