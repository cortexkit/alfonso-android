// Made by rust/phone-mirror from rust/phone-secrets/src/home.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.secrets

/** Where the secrets are. */
sealed interface Kept {
    /** The page lives from this vault. */
    data class At(
        /** Its computer. */
        val computer: io.cortexkit.alfonso.bridge.secrets.At,
        /** All computers have the secrets, and this is one of them. */
        val everywhere: Boolean,
    ) : Kept

    /** The computers contradict each other. Each one with what it says. */
    data class NoAgreement(val list: List<Line>) : Kept

    /** Nobody knows it yet. Who is still being asked and who couldn't be asked stands on the page. */
    data object NotFound : Kept

    /** No paired computer keeps secrets. */
    data object Nowhere : Kept
}

/** What one computer says about where the secrets are. */
data class Line(
    /** The computer. */
    val computer: At,
    /** What it says. */
    val says: Says,
)

/** What a computer says about where the secrets are. */
sealed interface Says {
    /** It keeps them. */
    data object Itself : Says

    /** All computers keep them. */
    data object Everywhere : Says

    /** This paired one keeps them. */
    data class Other(val at: At) : Says

    /** One keeps them that isn't paired with this phone. */
    data object Unpaired : Says

    /** Another one keeps them, and it doesn't say which. */
    data object Somebody : Says

    /** It can't tell. */
    data object CantTell : Says

    /** It couldn't be asked. */
    data object NoAnswer : Says
}
