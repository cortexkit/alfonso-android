// Made by rust/phone-mirror from rust/phone-setup/src/quiet.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.setup

/** One of the two. */
enum class QuietKind {
    /** "Do not disturb". */
    DoNotDisturb,

    /** "Sleep". */
    Sleep,
}

/** Why it's quiet, and until when. */
sealed interface Quiet {
    /** The person has set it for this Fonso, until this moment or until they end it. */
    data class ByPerson(
        /** The moment, if there is one. */
        val until: Long?,
    ) : Quiet

    /** "Juniper quieted itself until 15:00." */
    data class ByItself(
        /** The moment. */
        val until: Long,
    ) : Quiet

    /** "All Fonsos are quiet until 08:00.", or until that is turned off. */
    data class ForAll(
        /** The moment, if there is one. */
        val until: Long?,
    ) : Quiet

    /** "Asleep until the computer restarts". */
    data object UntilRestart : Quiet
}

/** Until when the person wants it. */
enum class Until {
    /** "For 1 hour". */
    OneHour,

    /** "Until 08:00", by the phone's clock. */
    Morning,

    /** "Until I turn it off", "Until I wake it". */
    IEndIt,
}
