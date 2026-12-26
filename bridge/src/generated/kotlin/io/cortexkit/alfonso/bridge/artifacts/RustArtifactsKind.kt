// Made by rust/phone-mirror from rust/phone-artifacts/src/kind.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.artifacts

/** What kind of thing it is. It decides the symbol. */
enum class Kind {
    /** Markdown. */
    Markdown,

    /** Other text. */
    Text,

    /** A picture. */
    Picture,

    /** A PDF. */
    Pdf,

    /** A video. */
    Video,

    /** A change of code. */
    CodeChange,

    /** An address on the web. */
    Link,

    /** Anything else. */
    Other,
}

/** The type of a file in one word, for the second line of its row. */
sealed interface ShortType {
    /** "Markdown". */
    data object Markdown : ShortType

    /** "Text". */
    data object Text : ShortType

    /** "Image". */
    data object Image : ShortType

    /** "Video". */
    data object Video : ShortType

    /** "Diff". */
    data object Diff : ShortType

    /** "File". */
    data object File : ShortType

    /** A name that is the same in every language, shown as it is: "PNG", "JPEG", "MOV". */
    data class Named(val word: String) : ShortType
}
