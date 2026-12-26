// Made by rust/phone-mirror from rust/phone-core/src/commanding/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.commands.CommandKey
import io.cortexkit.alfonso.bridge.commands.Page
import io.cortexkit.alfonso.bridge.commands.PreviewId

/**
 * What the person does with commands in the open chat. **Each names the number of the chat's page,** as an input on the
 * chat itself does.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnCommands {
    /**
     * What stands in the message field now. To be said while it begins with `/`, after each letter, and once when it
     * doesn't any more. A text without it is nobody's business here.
     */
    data class Field(
        /** The text. */
        val text: String,
        /** There's also a quote, a file or a photo, and no command takes those. */
        val hasMore: Boolean,
    ) : OnCommands {
        override fun toString() = "Field(..)"
    }

    /**
     * They choose a command from the list. When it's taken, [CommandsFacts.emptied] rises, and it stands in
     * [Page.card][io.cortexkit.alfonso.bridge.commands.Page.card].
     */
    data class Pick(val command: CommandKey) : OnCommands {
        override fun toString() = "Pick(..)"
    }

    /** They take the command out of the field. */
    data object Drop : OnCommands

    /** They change a value. */
    data class Set(
        /** The [key][Row.key] of its row. */
        val key: String,
        /** What stands there now. */
        val given: io.cortexkit.alfonso.bridge.commands.Given,
    ) : OnCommands {
        override fun toString() = "Set(..)"
    }

    /**
     * They press "Run". **The [Command.id] of its command is the number of this press for ever:** the service
     * recognizes a repeated run by it. So each press gets a new one, as every command does.
     */
    data class Press(
        /** The [preview][Shown.id] that was on the screen. */
        val seen: PreviewId,
        /** They have held the button for its whole time, `HOLD`. */
        val held: Boolean,
    ) : OnCommands {
        override fun toString() = "Press(..)"
    }

    /** They have read how the last run has ended, and it goes from the page. */
    data object Dismiss : OnCommands
}

/**
 * Everything about commands in the open chat. Each one takes the place of the last one, and an empty one shows nothing.
 */
data class CommandsFacts(
    /** What there is to see. */
    val page: Page,
    /**
     * So often a command has taken the place of the text in the message field since the chat was opened. When it's more
     * than in the last page, the field is emptied, and so is its draft. A page that comes once more empties nothing a
     * second time.
     */
    val emptied: Long,
)
