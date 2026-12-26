// Made by rust/phone-mirror from rust/phone-feature/src/told.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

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
)
