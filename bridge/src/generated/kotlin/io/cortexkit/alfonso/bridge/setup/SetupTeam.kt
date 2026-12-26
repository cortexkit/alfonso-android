// Made by rust/phone-mirror from rust/phone-setup/src/team.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.setup

import io.cortexkit.alfonso.bridge.FonsoId

/** The cards of the tab "Team". A card without anything in it isn't there. */
data class Team(
    /** The project's name. */
    val project: String?,
    /**
     * The project's id. A tap on its row leads to its page. `null` as long as the computer hasn't said it. It can be
     * there without the name.
     */
    val projectId: String?,
    /** What the Fonso is for, in the words of whoever has hired it. */
    val purpose: String?,
    /** Whom it reports to. */
    val reportsTo: ReportsTo?,
    /** Who reports to it. Only for the head of a workspace. */
    val reports: List<Member>,
    /** The name of the workspace whose memory Magic Context keeps. Only for its head. */
    val workspaceMemory: String?,
    /** The Fonsos of its project, the head first. */
    val inProject: List<Member>,
)

/** Whom a Fonso reports to. */
sealed interface ReportsTo {
    /** The person. */
    data object You : ReportsTo

    /** Another Fonso. */
    data class Fonso(val member: Member) : ReportsTo
}

/** One Fonso in a card. */
data class Member(
    /** Its id. A tap leads to its page, except for the Fonso whose page this is. */
    val fonso: FonsoId,
    /** Its name. */
    val name: String,
    /** Its place, if there is a word for it. */
    val role: Role?,
    /** What it's for. Only in the card of the project, and once it was read. */
    val purpose: String?,
    /** The small sign at its face. */
    val sign: Sign?,
)

/** The place that a Fonso has. */
sealed interface Role {
    /** "Head", in the card of its own project. */
    data object Head : Role

    /** "Head of Harbour walk". */
    data class HeadOfProject(
        /** The project's name. */
        val name: String,
    ) : Role

    /** "Workspace head". */
    data object WorkspaceHead : Role

    /** "Workspace head of the Harbour workspace". */
    data class HeadOfWorkspace(
        /** The workspace's name. */
        val name: String,
    ) : Role
}

/** The small sign at a face. */
enum class Sign {
    /** "Do not disturb". */
    DoNotDisturb,

    /** "Asleep". */
    Asleep,
}
