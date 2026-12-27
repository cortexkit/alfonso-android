// Made by rust/phone-mirror from rust/phone-programs/src/names.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.programs

/** A program that runs chats on a computer, and that some models only work through. */
sealed interface Program {
    /** Claude Code, of Anthropic. */
    data object ClaudeCode : Program

    /** Antigravity, of Google. */
    data object Antigravity : Program

    /** OpenCode 2. */
    data object OpenCode : Program

    /** Pi. CortexKit can set up the person's own copy, not install another one. */
    data object Pi : Program

    /** Our own one, that needs nothing installed. The computers call it `broca`, and it's called Model Runner. */
    data object ModelRunner : Program

    /**
     * One that this version doesn't know, by the computer's name for it. There are no sentences about it, so it's never
     * installed from here.
     */
    data class Other(val word: String) : Program
}
