// Made by rust/phone-mirror from rust/phone-documents/src/kind.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.documents

/** What a document is, and so how it's shown. */
sealed interface Kind {
    /** A picture that the app shows. */
    data class Picture(
        /** How it's stored. */
        val format: Format,
        /** Its width in pixels as it's stored. A photo can say that it has to be turned; that isn't in here. */
        val width: Long,
        /** Its height in pixels as it's stored. */
        val height: Long,
    ) : Kind

    /** Markdown, to be drawn like a Fonso's words. It's small enough to be held whole. */
    data object Markdown : Kind

    /** Code or other text, for `Lines`. */
    data object Text : Kind

    /** A change: lines with + and −, for `Lines`. */
    data object Change : Kind

    /** A PDF, for the app's own page for it. */
    data object Pdf : Kind

    /** A video, for the app's own player. */
    data object Video : Kind

    /** It installs an app. **It's never offered to be opened,** only to be shared. */
    data object AppPackage : Kind

    /** Something that the app doesn't show itself. Another app may. */
    data class Other(val sign: Sign) : Kind
}

/** How a picture is stored. */
enum class Format {
    /** PNG. */
    Png,

    /** JPEG. */
    Jpeg,

    /** GIF, which can move. */
    Gif,

    /** WebP, which can move, too. */
    WebP,
}

/** Which sign stands for a document that the app doesn't show. */
enum class Sign {
    /** A picture of another kind, one that is too large to be drawn, or one whose size its first bytes don't say. */
    Picture,

    /** A video that the player doesn't know, or that calls itself something else. */
    Video,

    /** Music or a voice. */
    Sound,

    /** A PDF that calls itself something else. */
    Pdf,

    /** Something of the web that the app doesn't show as a page, for example one in an archive of its own. */
    Page,

    /** Something of an office program. */
    Office,

    /** An archive. */
    Archive,

    /** Text that is too large to be shown. */
    Text,

    /** Nobody knows. */
    Unknown,
}
