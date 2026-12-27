// Made by rust/phone-mirror from rust/phone-quotas/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.quotas

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.causes.Trouble

/** The whole page. */
data class Page(
    /** Whether there is something to show. */
    val state: PageState,
    /** The strip on top, one tile for each provider, in the order of the cards. */
    val tiles: List<Tile>,
    /** One card for each provider. The one whose limit is closest to its end comes first. */
    val cards: List<Card>,
    /** The last reading of some computer has failed, so its numbers are older ones. */
    val refreshFailed: Boolean,
    /** How many accounts were left out because they can't be read. It's for the app's record. */
    val unreadable: Long,
)

/** Whether there is something to show. */
sealed interface PageState {
    /** Nothing has come yet. */
    data object Loading : PageState

    /** None of these computers knows how to tell its limits. */
    data class NotOffered(
        /** Which ones. */
        val computers: List<ComputerKey>,
    ) : PageState

    /** There is a computer that couldn't be read, or that doesn't know yet who is signed in there. */
    data object NotRead : PageState

    /** All computers have answered, and there is no account with a limit on any of them. */
    data object Nothing : PageState

    /** There are cards. */
    data object Ready : PageState
}

/** One provider in the strip. */
data class Tile(
    /** The provider's id. A tap goes to its card. */
    val provider: String,
    /** Its name. */
    val name: String,
    /** What the ring shows. */
    val shows: Shows,
)

/** What stands in the ring of a provider. */
sealed interface Shows {
    /** The limit that is closest to its end. */
    data class Limit(
        /** Which one. */
        val name: LimitName,
        /** How much of it is left, from 0 to 1. */
        val left: Double,
        /** How urgent that is. */
        val tone: Tone,
    ) : Shows

    /** There is an allowance, and nobody measures it. */
    data object QuotaUnknown : Shows

    /** Every request costs money. */
    data object PayAsYouGo : Shows

    /** There is only credit. */
    data object Credit : Shows

    /** Nobody has reported anything, for example because the only sign-in was refused. */
    data object NoReading : Shows
}

/** One provider with its accounts. */
data class Card(
    /** The provider's id. */
    val provider: String,
    /** Its name. */
    val name: String,
    /** What several accounts have together. */
    val together: List<Together>,
    /** The accounts and keys, as the computers list them. */
    val accounts: List<AccountRow>,
    /** How many of them are accounts that are known. */
    val known: Long,
    /** How many are stored keys. Two of them can belong to one account, so nobody counts them as accounts. */
    val keys: Long,
)

/** The same limit of several accounts, added up. */
data class Together(
    /** Which one. */
    val name: LimitName,
    /** How many accounts have it. */
    val accounts: Long,
    /** How many whole ones of them are left. */
    val left: Double,
    /** How much of each is used, from 0 to 1, the fullest first. */
    val used: List<Double>,
    /** How urgent that is. */
    val tone: Tone,
)

/** One account on its provider's card. */
data class AccountRow(
    /** What the service said about numbers it couldn't read afresh. */
    val trouble: Trouble?,
    /** For `Event::Open`. */
    val key: AccountKey,
    /**
     * Its name. Without one, the provider's stands for it. A key that the person has given a name has both: "DeepSeek ·
     * server".
     */
    val name: String?,
    /** Who it is, when several accounts of this card have the same name. */
    val person: Person?,
    /** The plan. */
    val plan: String?,
    /** The point before the name. `null` is an empty ring: the sign-in doesn't work. */
    val point: Tone?,
    /** How many resets it has saved. */
    val savedResets: Long,
    /** How good its numbers are. */
    val age: Age,
    /** Its limits. */
    val limits: List<Limit>,
    /** Pools that nobody measures. */
    val unmetered: List<UnmeteredPool>,
    /** Its credit. */
    val credit: List<CreditPool>,
)

/** Names one account over all readings. It says nothing about its place in the list. */
sealed interface AccountKey {
    /** One that is the same on every computer. */
    data class Shared(
        /** The provider's id. */
        val provider: String,
        /** The account's id. */
        val account: String,
        /** The person, if the account has several. */
        val person: String?,
    ) : AccountKey

    /** A stored key. Nobody can say whose account it is, but it's the same key on every computer that has it. */
    data class SameKey(
        /** The provider's id. */
        val provider: String,
        /** The key's id, which says nothing about the key. */
        val key: String,
    ) : AccountKey

    /** One that nobody can compare with those of another computer. */
    data class Own(
        /** The computer. */
        val computer: ComputerKey,
        /** The provider's id. */
        val provider: String,
        /** The account's id. */
        val account: String?,
        /** The person. */
        val person: String?,
        /** The sign-in there. */
        val signIn: String?,
        /** Which one it is of those that are the same in all of this. */
        val number: Long,
    ) : AccountKey
}

/** Who an account belongs to. */
sealed interface Person {
    /** The person with this id. */
    data class Known(val text: String) : Person

    /** The computer doesn't know it yet. */
    data object NotKnown : Person
}

/** How good the numbers of an account are. */
sealed interface Age {
    /** They were read just now, as often as the computer does it. */
    data object Fresh : Age

    /** The computer can't read them anew. */
    data class Stale(
        /** When they were read last. */
        val readAt: Long?,
        /** Since when it fails. */
        val since: Long?,
        /** Why. */
        val why: WhyStale?,
    ) : Age

    /**
     * Nobody knows what has changed since: the computer that has read them is away, or doesn't know its accounts just
     * now.
     */
    data class Old(
        /** When they were read last. */
        val readAt: Long?,
    ) : Age

    /** There are none. */
    data class NoReading(val whyNoReading: WhyNoReading) : Age
}

/** Why numbers can't be read anew. */
sealed interface WhyStale {
    /** The provider doesn't answer. */
    data object ProviderSilent : WhyStale

    /** The sign-in was refused. */
    data object SignInRefused : WhyStale

    /** The provider limits how often it's asked. */
    data object ProviderLimits : WhyStale

    /** Another reason, in the computer's word. */
    data class Other(val word: String) : WhyStale
}

/** Why an account has no numbers at all. */
sealed interface WhyNoReading {
    /** Nobody has signed in there. Such an account isn't on the page. */
    data object NoSignIn : WhyNoReading

    /** The sign-in works, and the plan has no limits. Such an account isn't on the page. */
    data object NoQuota : WhyNoReading

    /** The sign-in was refused. */
    data object SignInRefused : WhyNoReading

    /** The sign-in is broken. */
    data object SignInBroken : WhyNoReading

    /**
     * The computer's own sentences for the person. They come when nobody can say which sign-in it's about: "Two keys
     * are stored for this provider. Keep one: …". They are shown as they stand.
     */
    data class Says(val text: String) : WhyNoReading

    /** Another reason, in the computer's word. */
    data class Other(val word: String) : WhyNoReading
}

/** How urgent something is. */
enum class Tone {
    /** Less than four fifths are used. */
    Plenty,

    /** Four fifths or more are used. For the limits of several accounts together, a quarter or less is left. */
    Tight,

    /** All of it is used. */
    UsedUp,

    /** Nobody has measured it. */
    Unknown,
}

/** One limit of an account. */
data class Limit(
    /** It's the same in each reading. */
    val id: String,
    /** What it's called. */
    val name: LimitName,
    /** How much of it is used, as the computer has reported it. It can have decimals and be more than 100. */
    val usedPercent: Double,
    /** How urgent that is. */
    val tone: Tone,
    /** When it starts over. Once that has passed, the number is an old one, and no time stands beside it. */
    val resetsAt: Long?,
)

/** What a limit is called. */
sealed interface LimitName {
    /** The provider's own name. */
    data class Named(val text: String) : LimitName

    /** So many minutes. */
    data class Minutes(val number: Long) : LimitName

    /** So many hours. */
    data class Hours(val number: Long) : LimitName

    /** One day. */
    data object Day : LimitName

    /** So many days. */
    data class Days(val number: Long) : LimitName

    /** One week. */
    data object Week : LimitName

    /** One month. */
    data object Month : LimitName

    /** Nobody says how long it is. */
    data object Unnamed : LimitName
}

/** A pool of models for which the provider doesn't say how much is used. It's neither empty nor full. */
data class UnmeteredPool(
    /** It's the same in each reading. */
    val id: String,
    /** The provider's name for it. */
    val title: String?,
    /** How it's paid. */
    val charge: Charge,
)

/** How a pool is paid that nobody measures. */
enum class Charge {
    /** The plan has an allowance for it. */
    Included,

    /** Every request costs money. */
    PayAsYouGo,
}

/** Credit of an account. */
data class CreditPool(
    /** It's the same in each reading. */
    val id: String,
    /** The provider's name for it. */
    val label: String,
    /** Where it comes from. */
    val funding: Funding?,
    /** What is left. `null` is a dash. */
    val remaining: Amount?,
    /** What there was at first. */
    val total: Amount?,
    /** How much is used, from 0 to 1, if both are known. */
    val used: Double?,
    /** Nothing is left, or less than nothing. */
    val isEmpty: Boolean,
    /** When it ends. */
    val expiresAt: Long?,
    /** When it's filled up again. */
    val resetsAt: Long?,
)

/** Where credit comes from. */
enum class Funding {
    /** It's a part of the plan. */
    Plan,

    /** The person has bought it. */
    Bought,

    /** The provider has given it. */
    Granted,
}

/** An amount as the computer has reported it: 19219 with the exponent 2 is 192.19. */
data class Amount(
    /** The number in the smallest part of the unit. */
    val minor: Long,
    /** How many of its digits stand behind the point. */
    val exponent: Long,
    /** The unit: a currency such as `USD`, or a word such as `credit`. */
    val unit: String,
)

/** The page of one account. */
data class AccountPage(
    /** Whether the account is still there. If it isn't, everything else is what was known last. */
    val standing: Standing,
    /** The provider's id. */
    val provider: String,
    /** The provider's name. */
    val providerName: String,
    /** The same as on its card. */
    val row: AccountRow,
    /** The organisation, if it isn't the name already. */
    val organisation: String?,
    /** The computer whose reading this is. */
    val readBy: ComputerKey,
    /** When that one has read it at the provider. */
    val readAt: Long?,
    /** All computers that have this account. */
    val computers: List<ComputerKey>,
    /** Its saved resets, if there are any or if there's something to say about one. */
    val resets: SavedResets?,
)

/** Whether the account of an open page is still there. */
enum class Standing {
    /** It is. */
    Here,

    /**
     * The computer names the people of this account otherwise now. The person has to choose again, because nobody can
     * say which of the new rows this one has become.
     */
    ChooseAgain,

    /** No computer has it any more. */
    Gone,
}

/** The saved resets of an account. */
data class SavedResets(
    /** How many there are. The line below the button names this number, and one is the last one. */
    val available: Long,
    /** When each of them ends, the soonest first. */
    val expiries: List<Long>,
    /** One row for each kind. A provider without kinds has a single one. */
    val rows: List<ResetRow>,
    /** When the computer uses them by itself. */
    val byItself: ResetUse,
)

/** One kind of saved reset. */
data class ResetRow(
    /** The service's reason beside what the phone knows of the outcome. */
    val trouble: Trouble?,
    /** What it restores. `null` for a provider without kinds. */
    val kind: ResetKind?,
    /** How many there are of this kind. */
    val available: Long,
    /** When the next one of them ends. */
    val expiresAt: Long?,
    /** The button to hold. `null` if none can be used from here. */
    val button: Button?,
    /** What became of the last hold. */
    val outcome: ResetOutcome?,
)

/** What a saved reset restores. They stand in this order. */
sealed interface ResetKind {
    /** The limit of five hours. */
    data object Session : ResetKind

    /** The limit of a week. */
    data object Weekly : ResetKind

    /** Both. */
    data object Full : ResetKind

    /** The weekly limit of one model. */
    data object ModelWeekly : ResetKind

    /** Something that isn't known here. It can't be used from here. */
    data class Other(val word: String) : ResetKind
}

/** When a computer uses the saved resets of a provider. */
enum class ResetUse {
    /** Only when the person says so. */
    ByHand,

    /** By itself, before one ends unused. */
    BeforeExpiry,

    /** By itself, when work would stop. */
    WhenWorkStops,
}

/** The button of a saved reset. */
sealed interface Button {
    /** Holding it uses one. */
    data object Hold : Button

    /** One is on its way. It's only there while that is true. */
    data object Working : Button

    /**
     * Nobody knows what became of the last one. Holding it again asks this computer once more and can't use a second
     * one.
     */
    data class HoldAgain(
        /** Which computer. Two can have the same name, and the person has to know which one it is. */
        val computer: ComputerKey,
    ) : Button

    /** It can't be held now. */
    data class Blocked(val blocked: io.cortexkit.alfonso.bridge.quotas.Blocked) : Button
}

/** Why a button can't be held. */
sealed interface Blocked {
    /** Another one for this account is on its way, or nobody knows what became of it. */
    data object ByAnother : Blocked

    /**
     * One may have been used, and nobody can ask about it any more. The next one waits until this moment, and then for
     * newer numbers.
     */
    data class Until(
        /** The moment. */
        val at: Long,
    ) : Blocked
}

/** What became of a hold. */
sealed interface ResetOutcome {
    /** The account starts over now. */
    data object Reset : ResetOutcome

    /** An earlier hold has done it at this moment, by the word of the answer. This one has used nothing. */
    data class AnEarlierOne(
        /** The moment. */
        val redeemedAt: Long,
    ) : ResetOutcome

    /**
     * The answer to a hold was lost, and by now it's too long ago to ask again. So nobody knows whether it was used,
     * and the limits are all that the person can look at. It's said until the page of the account is closed or the
     * button is held again.
     */
    data object NobodyKnows : ResetOutcome

    /** There was none left. */
    data object NoneLeft : ResetOutcome

    /** No limit was reached, so none was used. */
    data object NothingToReset : ResetOutcome

    /** The computer has answered with a word that isn't known here. The person looks at the saved resets. */
    data object NotUnderstood : ResetOutcome

    /** The account was reset a short while ago. */
    data class RecentlyReset(
        /** When. */
        val lastResetAt: Long?,
        /** Until when the provider allows no other one. */
        val cooldownUntil: Long?,
        /** When it can work again, from one of the two. */
        val againAt: Long?,
    ) : ResetOutcome

    /** The provider has refused. */
    data class ProviderRefused(
        /** What the provider's codes mean. */
        val why: ProviderRefusal,
        /** The provider's own words. */
        val said: String?,
        /** The provider's code for the result. */
        val result: String?,
        /** The provider's code for the reason. */
        val reason: String?,
    ) : ResetOutcome

    /** The provider doesn't answer. A repeat can't use a second one. */
    data object ProviderSilent : ResetOutcome

    /** This phone may not do it. */
    data object Forbidden : ResetOutcome

    /** The computer has no sign-in for this account any more. */
    data object AccountGone : ResetOutcome

    /** The account has several people now, and one of them has to be chosen. */
    data object PersonNeeded : ResetOutcome

    /** The computer can't use the saved resets of this provider. */
    data object ProviderNotSupported : ResetOutcome

    /** The computer has refused the request as it was made. */
    data object RequestRefused : ResetOutcome

    /** Another refusal, with its code. */
    data class Refused(
        /** The computer's code. */
        val code: String,
    ) : ResetOutcome

    /** The computer couldn't be reached, and nothing was used. */
    data object NotReached : ResetOutcome

    /** The phone's storage couldn't write it down, so nothing was sent. */
    data class NotStored(
        /** It's full. */
        val isFull: Boolean,
    ) : ResetOutcome

    /** The answer was lost. One may have been used, and a repeat finds out without using a second one. */
    data object NotConfirmed : ResetOutcome
}

/** Why a provider has refused. */
enum class ProviderRefusal {
    /** The plan doesn't allow it. */
    NotWithThisPlan,

    /** The account isn't allowed to. */
    NotAllowed,

    /** It says nothing more. */
    Plain,
}
