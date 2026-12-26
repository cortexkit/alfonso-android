// Made by rust/phone-mirror from rust/phone-connections/src/draft.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.connections

/** A change of the draft. */
sealed interface Edit {
    /** Whether it allows. */
    data class Effect(val ruleEffect: RuleEffect) : Edit

    /** It's for every Fonso. */
    data object AnyFonso : Edit

    /** It's for this one. */
    data class Fonso(
        /** Its id. */
        val id: String,
    ) : Edit

    /** What it's about, by the id of an [ActionChoice]. */
    data class Action(
        /** Its id. */
        val id: String,
    ) : Edit

    /** Whether it's about an address or a site. */
    data class Kind(val targetKind: TargetKind) : Edit

    /** What stands in the field. */
    data class Text(val text: String) : Edit

    /** Whether it's for the whole domain. */
    data class WholeDomain(val on: Boolean) : Edit
}
