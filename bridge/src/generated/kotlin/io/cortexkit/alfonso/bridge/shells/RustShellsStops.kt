// Made by rust/phone-mirror from rust/phone-shells/src/stops.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.shells

/** The place of the button "Stop" on the page of a command. */
enum class StopButton {
    /** The button is there. */
    Offered,

    /** "Stopping…": the stop is on its way to the computer, or from there to a build server. */
    Stopping,

    /** The computer doesn't answer, so nothing can be stopped from here. */
    Silent,

    /** This phone may only look at the commands of this computer. */
    OnlyLooks,

    /** There is nothing to stop. */
    Nothing,
}

/** What came of a stop, where the row of the command doesn't say it. */
enum class StopSaid {
    /** "It had already ended." The row says how. */
    AlreadyEnded,

    /** The computer couldn't confirm that it stopped. */
    NotConfirmed,

    /** The computer didn't answer. */
    NoAnswer,

    /**
     * "This shell isn't listed any more." Also when nobody has pressed anything, and the command has left the list
     * without an end.
     */
    NotListed,
}
