// Made by rust/phone-mirror from rust/phone-verify/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.verify

/** What the person does with a sheet. */
enum class Touch {
    /** "Approve". */
    Approve,

    /** "Decline". */
    Decline,

    /** "Close without answering", or "Close". */
    Close,

    /**
     * A finished gesture to go back. Not the way to the back of the whole app, and not one that belongs to Android's
     * check.
     */
    Back,

    /** A tap beside the sheet. */
    Beside,
}

/** What the person is told. The sentences are the screen's, and "studio" in them stands for the computer's name. */
enum class Said {
    /** "The request expired." */
    Expired,

    /** "The request expired, and studio didn't say whether your answer arrived." */
    ExpiredWithoutAWord,

    /** "The request was withdrawn." */
    Withdrawn,

    /** "This request is no longer open." */
    NoLongerOpen,

    /** "This request was already answered or is no longer open." */
    AnsweredOrNoLongerOpen,

    /** "This request is no longer waiting." After a tap on an alert. */
    AlertIsOver,

    /** "Couldn't check this confirmation." After a tap on an alert. */
    AlertNotChecked,
}
