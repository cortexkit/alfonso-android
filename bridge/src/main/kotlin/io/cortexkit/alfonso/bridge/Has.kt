package io.cortexkit.alfonso.bridge

/**
 * Whether the way to this part of the app is there for [computer]: for a row, a tab or a button about a Fonso, a chat, a project or a
 * computer. It's false only when the computer has said what it offers and that isn't enough. **Not known yet is never a no.**
 */
fun AppFacts.has(part: AppPart, computer: ComputerKey): Boolean = lacks.leave(part, computer)

/** The same for what is about all computers, such as an entry of the menu. One that has it is enough, and without a paired computer it's there. */
fun AppFacts.has(part: AppPart): Boolean = lacks.leave(part, computers.map { it.key })

// The rule by itself, for a screen that keeps only what the computers lack and which ones are paired. Those two change seldom, and the rest of
// AppFacts all the time.

fun List<Lacks>.leave(part: AppPart, computer: ComputerKey): Boolean = none { it.computer == computer && part in it.parts }
fun List<Lacks>.leave(part: AppPart, paired: List<ComputerKey>): Boolean = paired.isEmpty() || paired.any { leave(part, it) }
