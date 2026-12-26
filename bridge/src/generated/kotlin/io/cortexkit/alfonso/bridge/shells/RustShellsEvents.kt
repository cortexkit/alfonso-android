// Made by rust/phone-mirror from rust/phone-shells/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.shells

/** Whose commands the list has. */
enum class Choice {
    /** "This Fonso": those that it has started itself. */
    Own,

    /** "With workers": those of its workers, too. */
    WithWorkers,
}
