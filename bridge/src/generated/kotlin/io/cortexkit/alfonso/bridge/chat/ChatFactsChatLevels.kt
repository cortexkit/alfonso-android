// Made by rust/phone-mirror from alfonso-rules/crates/chat-facts/src/chat_levels.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/** The levels, least to most. */
enum class Level {
    Conversation,

    /** What a following chat shows when the technical level is unknown. */
    Activity,
    Work,
    Everything,
}
