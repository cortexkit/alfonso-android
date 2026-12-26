// Made by rust/phone-mirror from rust/phone-views/src/faces.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** What a row shows of a Fonso's picture. */
data class Face(
    /**
     * The name of the finished picture's file, without a folder. It's there. Without one, the row has a quiet circle.
     */
    val file: String?,
    /** The Fonso's color, if it's known: red, green and blue. It always belongs to the file, if there is one. */
    val color: Rgb?,
)
