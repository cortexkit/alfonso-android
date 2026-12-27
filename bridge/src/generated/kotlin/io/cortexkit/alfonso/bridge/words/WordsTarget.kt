// Made by rust/phone-mirror from rust/phone-words/src/target.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.words

/**
 * Where a link leads. Its words decide nothing about where it leads: the address alone decides that. When the words
 * name another site than a web address leads to, [Target.Web] carries what to say so that an app can ask before
 * opening.
 */
sealed interface Target {
    /**
     * A page on the web. The address begins with `https://` or `http://`. It's what a long press shows, because the
     * words of the link can name another one.
     */
    data class Web(
        /** The address of the link. What opens, never [Misled.address]. */
        val address: String,
        /**
         * What to say before opening, when the words name another site than this address leads to. `null` when they
         * don't.
         */
        val misled: Misled?,
    ) : Target

    /** A file on the computer of the chat. */
    data class File(
        /** Its path as somebody has written it on the computer: `/…`, `C:\…` or `C:/…`. Never one on a server. */
        val path: String,
        /** The line that the link points at, counted from one. */
        val line: Long?,
    ) : Target

    /** Something that a Fonso has made and saved. */
    data class Artifact(
        /** The id the computer gave it. */
        val id: String,
        /** The visible label, so it can be checked once the artifact's address is known. */
        val words: String?,
    ) : Target

    /** A question to the person. */
    data class Question(val id: String) : Target

    /**
     * Nothing that a phone can open: a relative path, another kind of address, or no address at all. It's plain text.
     */
    data object Nothing : Target
}

/**
 * A link whose words name one site while its web address leads to another. Only for showing; opening uses the target's
 * own address.
 */
data class Misled(
    /**
     * The site the words name, with its ASCII form beside it if written in other letters, and signs that can't be seen
     * written out.
     */
    val says: String,
    /** The site the address leads to, shown the same way. */
    val leads: String,
    /** The whole address as it may be shown, with control characters written out. */
    val address: String,
)
