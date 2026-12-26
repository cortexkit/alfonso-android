// Made by rust/phone-mirror from rust/phone-documents/src/manifest.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.documents

/** Which rule a manifest breaks. The person reads the same words for all of them. A log may say which one it was. */
enum class ManifestFault {
    /** It isn't written as a manifest is, or something in it is. */
    Unreadable,

    /** The manifest itself is too large. */
    TooLarge,

    /** It names too many files. */
    TooManyFiles,

    /** One of its files is too large. */
    FileTooLarge,

    /** All its files together are too large. */
    TooLargeInAll,

    /** One of its paths leads out of the page, or could to some reader. */
    BadPath,

    /** The page itself isn't among its files. */
    EntryNotListed,

    /** It's the manifest of another page than the one that the computer has announced. */
    AnotherPage,
}
