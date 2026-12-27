// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/permission.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/**
 * A permission that a guard, for example the vault, has prepared and that this phone would sign.
 *
 * Everything here is taken from the bytes that are signed, except names. Those come from the served card and are never
 * more than a help: [Named.needsId] says when a name isn't enough.
 */
data class Permission(
    /** The module that has made it and will enforce it, for example `claustrum`, the vault. */
    val issuer: String,
    /** What a yes does. */
    val decision: Decision,
    /** Who may do what with which thing. Never shortened. */
    val rows: List<Row>,
    /**
     * Every computer that it counts on. Never shortened. On a card with a choice of how long this holds only for the
     * choices that say so in [Reach].
     */
    val computers: List<Computer>,
    /** The ids of earlier permissions that end with this one. */
    val replaces: List<String>,
    /** The signed frame around it: one, or one for each lasting choice of a card with a choice. */
    val records: List<Record>,
    /** What "once", "an hour from the signature" and "for a day" are about, on a card that offers them. */
    val request: VaultRequest?,
)

/** The frame of a permission. */
data class Record(
    /** The permission's id. */
    val grantId: String,
    /** The account's group of computers that it belongs to. */
    val fleet: String,
    /** When the guard has made it, in Unix milliseconds of its computer. */
    val issuedAtMs: Long,
    /** The last moment at which a computer still takes it in for the first time. */
    val deliverUntilMs: Long,
    /** When it ends by itself. `null`: when somebody revokes it. */
    val endsAtMs: Long?,
)

/** One line of a permission. */
data class Row(
    /** Who may. */
    val holder: Holder,
    /** With what. */
    val subject: Subject,
    /** The part of it that's meant, for example one repository. `null`: all of it. */
    val resource: Resource?,
    /** What may be done, sets of actions first. */
    val abilities: List<Ability>,
    /**
     * The row is about signing in with this login, not only filling the login in: the computer types the password into
     * the sign-in form and presses the sign-in button, so the Fonso never sees the password.
     *
     * What a yes does comes from the permission's [Permission.decision]. Where a yes allows this action it also presses
     * the sign-in button: show "Sign in with this login" instead of "Use this secret". On a card that forbids
     * something, a yes forbids it and presses no button.
     */
    val signsIn: Boolean,
    /** The HTTP methods an automation may use with a key. Empty where it isn't about that. */
    val methods: List<String>,
)

/** Who may do something. */
sealed interface Holder {
    /** A Fonso. */
    data class Fonso(
        /** Which one. */
        val name: Named,
        /**
         * For a saved secret: whether its workers may, too. `null` for other things, and on a card with a choice of how
         * long, because there each choice says it for itself.
         */
        val workers: Boolean?,
    ) : Holder

    /** Everybody in this folder. */
    data class Project(val named: Named) : Holder

    /** A package. */
    data class Package(val named: Named) : Holder

    /** Each computer of [Permission.computers], not only the one that asks. */
    data object Computer : Holder

    /** One version of one automation on one computer. */
    data class Automation(val automation: io.cortexkit.alfonso.bridge.signed.Automation) : Holder
}

/** One version of an automation. Another version, another code or another computer isn't covered. */
data class Automation(
    /** Its id, which is also the name that is signed. */
    val flowId: String,
    /** The id of this installation. */
    val installId: String,
    /** The number of the version. */
    val version: Long,
    /** The digest of its code, 64 hex digits. */
    val codeHash: String,
    /**
     * Where it runs. A permission always says it. `null` if only the vault's statements name the automation, because
     * they have another sort of id for a computer: [RunsOn.Member] has that one.
     */
    val computer: Computer?,
)

/** What is used. */
data class Subject(
    /** A bot, a connection, a secret and so on. */
    val kind: SubjectKind,
    /** Which one. A secret's id is its name. */
    val name: Named,
    /** Where a secret or a saved key may go. `null` where the permission doesn't limit it. */
    val destination: Destination?,
)

/** Where a secret may go. */
sealed interface Destination {
    /** A key for a service. */
    data class Key(
        /** Every place it may be sent to. */
        val rules: List<Rule>,
        /** Where in a request it stands, for example `authorization_bearer` or `header:X-Api-Key`. */
        val location: String,
    ) : Destination

    /** A login for web pages. */
    data class Login(
        /** Every page it may be sent to. */
        val origins: List<String>,
    ) : Destination

    /** The password for `sudo`. */
    data class Sudo(
        /** The accounts that a command may run as. */
        val users: List<String>,
        /** The computer it's for. It doesn't have to be one of [Permission.computers]. */
        val computer: Computer,
    ) : Destination
}

/** One place that a key may be sent to. */
data class Rule(
    /** The host, or an IP address. `*.x.test` means every host below `x.test` and has to stay as it is. */
    val host: String,
    /** The port. `null` means 443. */
    val port: Long?,
    /** Only paths that start so. Empty: every path. */
    val pathPrefix: String,
    /**
     * All of it as the person has to see it: `<host>[:<port>]<path_prefix>`, with an IPv6 address in brackets, for
     * example `[2001:db8::1]:8443/v1`. **The page shows this one, for every rule,** because the port is part of what is
     * allowed.
     */
    val text: String,
)

/** The part of a thing that's meant. */
data class Resource(
    /** What sort of part. */
    val kind: ResourceKind,
    /** Its exact id. */
    val key: String,
    /** The guard's words for it. */
    val label: String,
)

/** Something that may be done. */
data class Ability(
    /** Whether it reads, changes or speaks for the person. */
    val effect: Effect,
    /** The guard's words for it. */
    val label: String,
    /** Its id. */
    val id: String,
    /** The digest of what exactly it means. */
    val digest: String,
    /** It stands for several actions at once. */
    val isSet: Boolean,
)

/** Something with an id and perhaps a name. */
data class Named(
    /** The signed id. */
    val id: String,
    /**
     * For a Fonso this phone's own name, or else what the served card calls it. It isn't signed. `null` if nobody knows
     * a name, if the id is its name, or if the name holds characters that can't be seen.
     */
    val name: String?,
    /**
     * Who says so: `this phone`, or a word that the computer chooses, for example `directory` or `guard`. Empty without
     * a name.
     */
    val namedBy: String,
    /**
     * **The page has to show the id.** Names come from the computer that has sent the card, and somebody can have taken
     * it over. So this is `false` only for a Fonso that this phone knows by itself under a name that no other has, and
     * for the things that it can't know, such as a connection, as long as nothing else on this card looks the same.
     */
    val needsId: Boolean,
)

/** A computer. */
data class Computer(
    /** Its signed id, 32 hex digits. */
    val machineId: String,
    /** The first digits of it, as many as it takes to tell it from the others on this card. */
    val shortId: String,
    /**
     * This phone's own name for it, or else the one of the served card. Neither is signed. `null` if nobody knows one.
     */
    val name: String?,
    /** Who says so: `this phone`, or a word that the computer chooses, for example `paired`. Empty without a name. */
    val namedBy: String,
    /**
     * The page has to show the short id: this phone isn't paired with it, or there is no name, or another computer
     * looks the same.
     */
    val needsId: Boolean,
)

/** The vault's request behind "once", "an hour from the signature" and "for a day". All of it is signed. */
data class VaultRequest(
    /** Its id. */
    val requestId: String,
    /**
     * The vault that asks: `fed-computer:` and 32 digits. **This isn't a machine id,** and can't be compared with one.
     */
    val vault: String,
    /** Which saved version of the secret is meant. */
    val secretVersion: String,
    /** The module that runs the Fonso's chat. */
    val chatOwner: String,
    /** The Fonso's chat. */
    val chat: String,
    /** Which life of that chat. */
    val chatEpoch: Long,
    /** What the vault would accept: `once`, `session`. */
    val durations: List<String>,
    /** When the request ends. */
    val endsAtMs: Long,
)
