// Made by rust/phone-mirror from alfonso-rules/crates/chat-outbox/src/request.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.outbox

/** The size of a refused request and the limit it exceeded, in JSON bytes. */
data class RequestTooLong(
    /** What the body took, including its envelope. */
    val bytes: Long,
    /** What the computer takes. */
    val maxBytes: Long,
)
