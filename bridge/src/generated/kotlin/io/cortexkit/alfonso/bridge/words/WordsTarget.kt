// Made by rust/phone-mirror from rust/phone-words/src/target.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.words

/** Where a link leads, by its address alone. What its words say decides nothing. */
sealed interface Target {
    /**
     * A page on the web. The address begins with `https://` or `http://`. It's what a long press shows, because the
     * words of the link can name another one.
     */
    data class Web(val address: String) : Target

    /** A file on the computer of the chat. */
    data class File(
        /** Its path as somebody has written it on the computer: `/…`, `C:\…` or `C:/…`. Never one on a server. */
        val path: String,
        /** The line that the link points at, counted from one. */
        val line: Long?,
    ) : Target

    /** Something that a Fonso has made and saved. */
    data class Artifact(val id: String) : Target

    /** A question to the person. */
    data class Question(val id: String) : Target

    /**
     * Nothing that a phone can open: a relative path, another kind of address, or no address at all. It's plain text.
     */
    data object Nothing : Target
}
