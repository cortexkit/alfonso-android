// Made by rust/phone-mirror from alfonso-rules/crates/tick-list/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.ticklist

/** How a row is ticked. */
enum class Mark {
    /** Nothing of it is allowed. */
    Off,

    /** Only some of what lies in it. */
    Partly,

    /** It's ticked itself. */
    On,

    /** It's allowed because the row that it lies in is ticked. */
    Through,
}
