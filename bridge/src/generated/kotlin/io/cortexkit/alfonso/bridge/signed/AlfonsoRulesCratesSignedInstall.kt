// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/install.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** An automation and what it may use. */
data class Install(
    /** The version that everything here is for. */
    val automation: Automation,
    /** Whether it runs on the computer that has sent the card. */
    val runsOn: RunsOn,
    /** Each one takes a signature. Never shortened. */
    val permissions: List<InstallPermission>,
    /** All of them together take one signature, which goes to the vault first. Never shortened. */
    val requests: List<InstallRequest>,
    /**
     * The vault that the requests are from: `fed-computer:` and 32 digits, which isn't a machine id. `null` without
     * requests.
     */
    val vault: String?,
)

/** Where an automation runs. */
sealed interface RunsOn {
    /** On the computer that has sent its card. */
    data object ThisComputer : RunsOn

    /** On another one. Such a card can't be allowed. */
    data object OtherComputer : RunsOn

    /** The caller didn't know the computer's machine id, so the page has to name [Automation.computer]. */
    data object NotKnown : RunsOn

    /**
     * On the computer with this id, `fed-computer:` and 32 digits. The vault's requests name it so, and only the caller
     * can tell which one of its paired computers that is.
     */
    data class Member(val computer: String) : RunsOn
}

/** One permission of an automation. */
data class InstallPermission(
    /** The vault's id for the request. It isn't signed. */
    val requestId: String,
    /** The permission. It has one row and one record. */
    val permission: Permission,
)

/** Something that an automation wants from the vault. All of it is signed. */
data class InstallRequest(
    /** The vault's id for it. */
    val id: String,
    /** What it wants. */
    val wants: InstallWants,
    /** Everywhere it may be sent to. */
    val goesTo: Destination,
    /** The HTTP methods that it may be used with. Empty for a login. */
    val methods: List<String>,
    /** How long. There's only one length for an automation. */
    val lasts: Lasts,
    /** When the request ends, by the clock of the vault's computer. */
    val endsAtMs: Long,
)

/** What an automation wants to use. */
sealed interface InstallWants {
    /** A saved secret. */
    data class Secret(
        /** The name that the person gave it. */
        val name: String,
        /** Which saved version of it. */
        val secretVersion: String,
    ) : InstallWants

    /** A key of an account that the vault keeps, for example for a model. */
    data class SavedKey(
        /** Its name. */
        val name: String,
        /** The vault's id of it. */
        val id: String,
        /** Which saved version of it. */
        val keyVersion: String,
    ) : InstallWants

    /** A connection to a service. */
    data class Connection(
        /** Its name. */
        val name: String,
        /** The service. */
        val provider: String,
        /** The vault's id of it. */
        val reference: String,
    ) : InstallWants
}
