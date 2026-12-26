// Made by rust/phone-mirror from rust/phone-makeup/src/facts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.makeup

/** A pending persona change that has a name for the persona in effect. */
sealed interface PersonaChange {
    /** A different persona with a title. */
    data class Named(
        /** The title of the persona in effect. */
        val current: String,
        /** The title of the chosen persona. */
        val next: String,
    ) : PersonaChange

    /** A different persona whose title is not known. */
    data class Unnamed(
        /** The title of the persona in effect. */
        val current: String,
    ) : PersonaChange

    /** A different version of the same persona. */
    data class Version(
        /** The title of the persona in effect. */
        val current: String,
    ) : PersonaChange
}

/** How important a persona finds something. */
sealed interface Need {
    /** It can't be without it. */
    data object Mandatory : Need

    /** It works better with it. */
    data object Recommended : Need

    /** It can use it. */
    data object Optional : Need

    /** A word that this app doesn't know. Nothing can be changed then, because the word may forbid it. */
    data class Other(val word: String) : Need
}

/** How a tool or a flow stands on the computer. */
sealed interface State {
    /** It's there: on, off, served or started. */
    data object Fine : State

    /** Nothing on the computer has it. */
    data object ProviderMissing : State

    /** What has it isn't running. */
    data object ProviderDown : State

    /** The computer has refused it. */
    data object Refused : State

    /** The tools of a group couldn't be listed just now. */
    data object CatalogUnavailable : State

    /** A flow that isn't set up yet. */
    data object NeedsSetup : State

    /** A word that this app doesn't know. */
    data class Other(val word: String) : State
}

/** How a Fonso gets a tool. */
enum class Way {
    /** It stands in the list of its tools. */
    Direct,

    /** A short note in the prompt says how it's called from code. */
    Pinned,

    /** The Fonso finds it when it looks for it. */
    Search,
}

/** How a flow starts. */
enum class Starts {
    /** By itself, for example at a time. */
    Automatic,

    /** When the Fonso starts it. */
    OnDemand,

    /** In a way that this app doesn't know. */
    Other,
}

/** What a Fonso does with a skill. */
enum class Use {
    /** It doesn't see it. */
    Off,

    /** It finds it when it looks for it. */
    Search,

    /** Its prompt has a shortcut to it, too. */
    Pinned,
}

/** What the person wants for a skill. */
sealed interface SkillWish {
    /** What the skill has without a choice. */
    data object Default : SkillWish

    /** This. */
    data class To(val use: Use) : SkillWish
}

/** Whether the shortcut of a skill stands in the prompt that the Fonso runs with. */
enum class Shortcut {
    /** It's as it should be. */
    Settled,

    /** It will be added. */
    WillBeAdded,

    /** It will be removed. */
    WillBeRemoved,

    /** The computer can't say it. */
    Unknown,
}

/** Where a skill is from. */
data class Source(
    /** The computer's word for the kind. */
    val kind: String,
    /** The words for the person. */
    val label: String,
    /** The exact place, if it has one. */
    val reference: String?,
)

/** A place from which skills couldn't be read. */
data class SilentSource(
    /** The computer's word for its kind. */
    val kind: String,
    /** The code of the reason. */
    val reasonCode: String?,
    /** The computer's sentence about it. */
    val reason: String?,
)

/** Why a plugin can't be switched, whatever it says. */
enum class PluginProblem {
    /** Its row can't be read as a whole. */
    Unreadable,

    /** The list has it twice. */
    Twice,

    /** Another plugin has the same permission, so the permission names neither alone. */
    SharedPermission,
}

/** Whose job a worker does. */
enum class Job {
    /** They change files, in copies of their own. */
    Masons,

    /** They look things up. */
    Sidekicks,

    /** Several models that judge by themselves. */
    Panel,
}

/** Where the role of a worker comes from. */
enum class RoleFrom {
    /** It's built in. */
    BuiltIn,

    /** Somebody has chosen it for the whole computer. */
    Computer,

    /** The Fonso's persona brings it. */
    Persona,

    /** The computer doesn't say it, or in a word that this app doesn't know. */
    Unknown,
}

/** The role of one kind of worker. */
data class Role(
    /** The job. */
    val job: Job,
    /** Where the role comes from. */
    val from: RoleFrom,
    /** The package and the version, if it's one of the catalog. */
    val `package`: Pair<String, String>?,
    /** The role has failed its check, so no such worker starts. */
    val isInvalid: Boolean,
)

/** The memory pack of the Fonso's project. */
sealed interface Memory {
    /** The Fonso has no project. */
    data object NoProject : Memory

    /** This pack. */
    data class Pack(
        /** Its package. */
        val name: String,
        /** Its version. */
        val version: String?,
    ) : Memory

    /** The built-in one for software projects. */
    data object BuiltIn : Memory

    /** None for this kind of project is installed. */
    data object Unresolved : Memory

    /** None is used. */
    data object NotInUse : Memory

    /** The project has none of its own, and the chat doesn't say yet which one it uses. */
    data object NotSaid : Memory
}

/** One flow that reaches the Fonso. */
data class RunningFlow(
    /** Its id, with which its own page is opened. */
    val id: String,
    /** Its name. */
    val name: String,
    /** It's on, and nothing holds it. */
    val isActive: Boolean,
    /** The Fonso that owns it. */
    val owner: String?,
    /** The template that it was made from. */
    val template: String?,
)
