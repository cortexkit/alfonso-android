// Made by rust/phone-mirror from rust/phone-details/src/asking.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.details

/** One of the three lists that this crate asks for, page by page. The fourth one, the commands, has no older pages. */
enum class Tab {
    /** The work that the Fonso has given to others. */
    Work,

    /** The closed questions. */
    Asks,

    /** What has happened on the board. */
    Timeline,
}
