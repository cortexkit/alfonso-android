// Made by rust/phone-mirror from rust/phone-documents/src/paths.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.documents

/** A file that a page may have. */
data class PageFile(
    /**
     * Its number. No other file ever has it as long as the app runs, also not one of the same page in a newer bundle.
     */
    val number: Long,
    /** Its path in the manifest, as it is and not encoded. */
    val path: String,
    /** Its type. It can stand in a header as it is. */
    val mime: String,
    /** Its bytes. */
    val size: Long,
    /** It's on the phone. If not, `Event::NeedsFile` waits for it. */
    val isThere: Boolean,
)
