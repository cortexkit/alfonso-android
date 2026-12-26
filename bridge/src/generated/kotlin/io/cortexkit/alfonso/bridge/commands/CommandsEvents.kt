// Made by rust/phone-mirror from rust/phone-commands/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.commands

/** A command. Its id is only unique within its service. */
data class CommandKey(
    /** The service that has it, by the name that the computers use. */
    val service: String,
    /** The command. */
    val id: String,
)

/** One preview on the screen. A press names it, so a press on another one does nothing. */
@JvmInline
value class PreviewId internal constructor(val number: Long)

/**
 * What the person has put in the place of a value.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Given {
    /** The text of a field, also of one for a number. */
    data class Text(val text: String) : Given {
        override fun toString() = "Text(..)"
    }

    /** The value of the option that they have chosen. */
    data class Choice(val value: String) : Given {
        override fun toString() = "Choice(..)"
    }

    /** A switch. */
    data class Switch(val isOn: Boolean) : Given {
        override fun toString() = "Switch(..)"
    }
}
