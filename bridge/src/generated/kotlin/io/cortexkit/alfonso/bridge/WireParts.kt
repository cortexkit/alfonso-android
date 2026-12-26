// Made by rust/phone-mirror from rust/phone-wire/src/parts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** A way into the app that depends on a computer's offers. */
enum class AppPart {
    /** The person's rooms. */
    Rooms,

    /** Automations. */
    Flows,

    /** The catalog of things a computer can install. */
    Catalog,

    /** The list of sign-ins and keys. */
    SignIns,

    /** The Secrets tab in Sign-ins & keys. */
    Secrets,

    /** Subscription limits. */
    Quotas,

    /** The Spending Tracker's list and limits. */
    Budgets,

    /** Granted permissions. */
    Permissions,

    /** The history of answers and approvals. */
    History,

    /** Hiring a Fonso. */
    Hiring,

    /** What a Fonso is made of. */
    MadeOf,

    /** What fills a Fonso's chat context. */
    Context,

    /** A Fonso's shells. */
    Shells,

    /** Searching a chat. */
    Search,

    /** A computer's folders. */
    Folders,

    /** The person's personalization settings. */
    Personalization,

    /** The page of one project. */
    Project,

    /** Moving a Fonso to another computer. */
    Move,
}
