// Made by rust/phone-mirror from rust/phone-wire/src/models.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Why a computer has no model to choose from, as far as it says it. */
enum class WhyEmpty {
    /** The program hasn't said yet which models it has. That can change in a minute or two. */
    Pending,

    /** No sign-in and no key on the computer works with the program. Waiting changes nothing. */
    NoLoginFits,

    /** The person's own settings leave no model for it. Waiting changes nothing either. */
    SwitchedOff,
}
