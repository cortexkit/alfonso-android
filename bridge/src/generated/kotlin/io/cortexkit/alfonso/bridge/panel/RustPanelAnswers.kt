// Made by rust/phone-mirror from rust/phone-panel/src/answers.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.panel

/** Why the model wasn't changed, or why nobody knows it. */
sealed interface NotChanged {
    /** The Fonso's program chooses its model itself. */
    data object NotFromThePhone : NotChanged

    /** What runs the Fonso can't change its model yet. A newer version may. */
    data object NotYet : NotChanged

    /** The Fonso has a new chat since its computer looked last. */
    data object HasANewChat : NotChanged

    /** The model doesn't have this speed. The Fonso keeps the one that it has. */
    data object NoSuchSpeed : NotChanged

    /** The Fonso can't run this model, and keeps the one that it has. */
    data object NoSuchModel : NotChanged

    /** The Fonso is just moving to another computer. */
    data object Moves : NotChanged

    /** It has moved to another computer. */
    data object HasMoved : NotChanged

    /** The computer didn't do it, for another reason. */
    data object Refused : NotChanged

    /** The phone couldn't reach the computer. */
    data object NotSent : NotChanged

    /** The phone couldn't write it down, and without that nothing leaves. */
    data class Storage(
        /** Its storage is full. Otherwise it has refused for another reason. */
        val isFull: Boolean,
    ) : NotChanged

    /**
     * The answer was lost, and the Fonso doesn't run with that model. It can still come. **It never goes out again by
     * itself.**
     */
    data object NotKnown : NotChanged
}
