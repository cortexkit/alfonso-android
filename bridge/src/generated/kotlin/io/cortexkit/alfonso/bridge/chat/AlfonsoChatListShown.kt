// Made by rust/phone-mirror from alfonso-rules/crates/alfonso-chat/src/list/shown.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/** Whether the chat goes on beyond what is shown. */
enum class Edge {
    /** Nothing is held of the chat yet. */
    Unknown,

    /** The chat begins, or ends, here. */
    Whole,
    More,
}
