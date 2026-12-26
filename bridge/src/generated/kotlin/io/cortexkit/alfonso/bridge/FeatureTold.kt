// Made by rust/phone-mirror from rust/phone-feature/src/told.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Persona titles from a details reply that Setup already read. */
data class PersonaDetails(
    /** Whose details were read. */
    val fonso: FonsoId,
    /** The computer that answered. */
    val computer: ComputerKey,
    /** What was running at the time of the reply. */
    val active: PersonaIdentity?,
    /** What was waiting at the time of the reply. */
    val pending: PersonaIdentity?,
)

/** How technical the person is, by their own word. */
enum class Technical {
    /** "Everyday" */
    Everyday,

    /** "Computer-savvy" */
    ComputerSavvy,

    /** "Hacker" */
    Hacker,
}

/** The newest of each kind. Before a feature has said anything, it's what is right when nobody knows better. */
data class AllTold(
    /** See `Told::Technical`. */
    val technical: Technical?,
    /** See `Told::Asks`. */
    val asks: List<ComputerKey>,
    /** See `Told::Personas`. */
    val personas: List<PersonaDetails>,
)
