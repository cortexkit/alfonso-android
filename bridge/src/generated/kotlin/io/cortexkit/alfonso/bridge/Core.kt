// Made by rust/phone-mirror from rust/phone-core/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** From where to where, in letters. */
data class Span(
    /** The first one. */
    val from: Long,
    /** The first one that isn't in it any more. */
    val until: Long,
)

/** A part of something long, such as a file or its lines. */
data class Part(
    /** The first one. */
    val from: Long,
    /** The first one that isn't in it any more. */
    val until: Long,
)
