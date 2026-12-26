// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/access.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** What a program would get. All of it is signed. */
data class VaultAccess(
    /** The vault's id for the request. */
    val requestId: String,
    /**
     * The vault: `fed-computer:` and 32 digits, which isn't a machine id. `null` if the vault doesn't know its own id.
     * Then it's the one of the computer that has sent the card, and the page names no computer.
     */
    val vault: String?,
    /** Who gets in. */
    val who: Who,
    /** What a yes does. */
    val change: VaultChange,
    /** The digest of the change that the vault would make, 64 hex digits. It isn't meant for people. */
    val changeDigest: String,
    /** When the request was made, by the clock of the vault's computer. */
    val madeAtMs: Long,
    /** When it ends, by the same clock. */
    val endsAtMs: Long,
)

/** Who gets into the vault. */
sealed interface Who {
    /** A plugin with this name. Anybody can write one. */
    data class Plugin(val name: String) : Who

    /** A part of the computer's own software. */
    data class Module(val name: String) : Who
}

/** What a yes does at the vault. */
sealed interface VaultChange {
    /** The vault takes the plugin in. Its name is in [VaultAccess.who]. */
    data class TakesIn(
        /** The name that it has asked for. It can differ from the one that it gets. */
        val askedName: String,
        /** A label for people that the plugin has chosen itself. */
        val label: String?,
        /** What it may use at once. It can be nothing. Never shortened. */
        val gets: List<VaultGrant>,
    ) : VaultChange

    /** It may use one thing more. */
    data class Gives(val grant: VaultGrant) : VaultChange
}

/** One thing that a program may do with the vault. */
data class VaultGrant(
    /** With what. */
    val entries: VaultEntries,
    /** What. */
    val right: VaultRight,
)

/** A part of the vault. */
sealed interface VaultEntries {
    /** The one entry with this id. */
    data class One(val id: String) : VaultEntries

    /** Every entry of this category, those of tomorrow included. */
    data class Category(val category: String) : VaultEntries
}
