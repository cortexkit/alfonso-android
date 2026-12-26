// Made by rust/phone-mirror from rust/phone-run/src/places.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.run

/** A place in the picture. Its left upper corner is 0, 0. */
data class Point(
    /** From the left. */
    val x: Float,
    /** From the top. */
    val y: Float,
)

/** A rectangle in the picture. */
data class Rect(
    /** Its left edge. */
    val left: Float,
    /** Its upper edge. */
    val top: Float,
    /** Its width. */
    val width: Float,
    /** Its height. */
    val height: Float,
)
