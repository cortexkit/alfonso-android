// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/programs.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/**
 * The programs of a command that can be allowed for good, as the page shows them.
 *
 * It's there while this yes is offered, when it isn't because of a path, and on a card that was answered with it.
 */
data class Programs(
    /** "Project": the folder that it counts for. */
    val project: CardText,
    /** The project path, with lookalikes marked for display only. */
    val markedProject: Paragraph,
    /** "Programs": each path whole. */
    val programs: List<CardText>,
    /** The same program paths, with lookalikes marked for display only. */
    val markedPrograms: List<Paragraph>,
    /**
     * "Also in this project's other worktrees", with each folder. `null` if the card has none, and then there's no box.
     */
    val worktrees: Worktrees?,
    /** What there is to say about them. */
    val are: ProgramsAre,
)

/** The project's other folders, and the box above them. */
data class Worktrees(
    /** Each path whole. */
    val folders: List<CardText>,
    /** The same folders, with lookalikes marked for display only. */
    val markedFolders: List<Paragraph>,
    /** The box is ticked. On a settled card: it was, when somebody gave the yes. */
    val isTicked: Boolean,
)

/** How it stands with the programs on the page. */
enum class ProgramsAre {
    /**
     * They can be allowed. Below the option, always and in the color of a warning: "The Fonso can make these programs
     * run any code, through their options or the project's build files, with your full access."
     */
    Offered,

    /** "These programs or folders have characters the device can't show, so they can't be allowed from here." */
    NotVisible,

    /** "These programs or folders aren't written as plain paths, so they can't be allowed from here." */
    NotPlain,

    /** The card was answered with this yes. */
    Allowed,
}
