//! What the page shows: numbers, moments, names and codes. The screens have the words, and round a number where they write it.

use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};

/// The whole page.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// Whether there is something to show.
    pub state: PageState,
    /// The strip on top, one tile for each provider, in the order of the cards.
    pub tiles: Vec<Tile>,
    /// One card for each provider. The one whose limit is closest to its end comes first.
    pub cards: Vec<Card>,
    /// The last reading of some computer has failed, so its numbers are older ones.
    pub refresh_failed: bool,
    /// How many accounts were left out because they can't be read. It's for the app's record.
    pub unreadable: u32,
}

/// Whether there is something to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageState {
    /// Nothing has come yet.
    Loading,
    /// None of these computers knows how to tell its limits.
    NotOffered {
        /// Which ones.
        computers: Vec<ComputerKey>,
    },
    /// There is a computer that couldn't be read, or that doesn't know yet who is signed in there.
    NotRead,
    /// All computers have answered, and there is no account with a limit on any of them.
    Nothing,
    /// There are cards.
    Ready,
}

/// One provider in the strip.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    /// The provider's id. A tap goes to its card.
    pub provider: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
    /// What the ring shows.
    pub shows: Shows,
}

/// What stands in the ring of a provider.
#[derive(Clone, Debug, PartialEq)]
pub enum Shows {
    /// The limit that is closest to its end.
    Limit {
        /// Which one.
        name: LimitName,
        /// How much of it is left, from 0 to 1.
        left: f64,
        /// How urgent that is.
        tone: Tone,
    },
    /// There is an allowance, and nobody measures it.
    QuotaUnknown,
    /// Every request costs money.
    PayAsYouGo,
    /// There is only credit.
    Credit,
    /// Nobody has reported anything, for example because the only sign-in was refused.
    NoReading,
}

/// One provider with its accounts.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// The provider's id.
    pub provider: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
    /// What several accounts have together.
    pub together: Vec<Together>,
    /// The accounts and keys, as the computers list them.
    pub accounts: Vec<AccountRow>,
    /// How many of them are accounts that are known.
    pub known: u32,
    /// How many are stored keys. Two of them can belong to one account, so nobody counts them as accounts.
    pub keys: u32,
}

/// The same limit of several accounts, added up.
#[derive(Clone, Debug, PartialEq)]
pub struct Together {
    /// Which one.
    pub name: LimitName,
    /// How many accounts have it.
    pub accounts: u32,
    /// How many whole ones of them are left.
    pub left: f64,
    /// How much of each is used, from 0 to 1, the fullest first.
    pub used: Vec<f64>,
    /// How urgent that is.
    pub tone: Tone,
}

/// One account on its provider's card.
#[derive(Clone, Debug, PartialEq)]
pub struct AccountRow {
    /// What the service said about numbers it couldn't read afresh.
    pub trouble: Option<phone_causes::Trouble>,
    /// For [`Event::Open`](crate::Event::Open).
    pub key: AccountKey,
    /// Its name. Without one, the provider's stands for it. A key that the person has given a name has both: "DeepSeek · server".
    pub name: Option<Arc<str>>,
    /// Who it is, when several accounts of this card have the same name.
    pub person: Option<Person>,
    /// The plan.
    pub plan: Option<Arc<str>>,
    /// The point before the name. `None` is an empty ring: the sign-in doesn't work.
    pub point: Option<Tone>,
    /// How many resets it has saved.
    pub saved_resets: u32,
    /// How good its numbers are.
    pub age: Age,
    /// Its limits.
    pub limits: Vec<Limit>,
    /// Pools that nobody measures.
    pub unmetered: Vec<UnmeteredPool>,
    /// Its credit.
    pub credit: Vec<CreditPool>,
}

/// Names one account over all readings. It says nothing about its place in the list.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AccountKey {
    /// One that is the same on every computer.
    Shared {
        /// The provider's id.
        provider: Arc<str>,
        /// The account's id.
        account: Arc<str>,
        /// The person, if the account has several.
        person: Option<Arc<str>>,
    },
    /// A stored key. Nobody can say whose account it is, but it's the same key on every computer that has it.
    SameKey {
        /// The provider's id.
        provider: Arc<str>,
        /// The key's id, which says nothing about the key.
        key: Arc<str>,
    },
    /// One that nobody can compare with those of another computer.
    Own {
        /// The computer.
        computer: ComputerKey,
        /// The provider's id.
        provider: Arc<str>,
        /// The account's id.
        account: Option<Arc<str>>,
        /// The person.
        person: Option<Arc<str>>,
        /// The sign-in there.
        sign_in: Option<Arc<str>>,
        /// Which one it is of those that are the same in all of this.
        number: u32,
    },
}

/// Who an account belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Person {
    /// The person with this id.
    Known(Arc<str>),
    /// The computer doesn't know it yet.
    NotKnown,
}

/// How good the numbers of an account are.
#[derive(Clone, Debug, PartialEq)]
pub enum Age {
    /// They were read just now, as often as the computer does it.
    Fresh,
    /// The computer can't read them anew.
    Stale {
        /// When they were read last.
        read_at: Option<Millis>,
        /// Since when it fails.
        since: Option<Millis>,
        /// Why.
        why: Option<WhyStale>,
    },
    /// Nobody knows what has changed since: the computer that has read them is away, or doesn't know its accounts just now.
    Old {
        /// When they were read last.
        read_at: Option<Millis>,
    },
    /// There are none.
    NoReading(WhyNoReading),
}

/// Why numbers can't be read anew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyStale {
    /// The provider doesn't answer.
    ProviderSilent,
    /// The sign-in was refused.
    SignInRefused,
    /// The provider limits how often it's asked.
    ProviderLimits,
    /// Another reason, in the computer's word.
    Other(Arc<str>),
}

/// Why an account has no numbers at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhyNoReading {
    /// Nobody has signed in there. Such an account isn't on the page.
    NoSignIn,
    /// The sign-in works, and the plan has no limits. Such an account isn't on the page.
    NoQuota,
    /// The sign-in was refused.
    SignInRefused,
    /// The sign-in is broken.
    SignInBroken,
    /// The computer's own sentences for the person. They come when nobody can say which sign-in it's about: "Two keys are stored for
    /// this provider. Keep one: …". They are shown as they stand.
    Says(Arc<str>),
    /// Another reason, in the computer's word.
    Other(Arc<str>),
}

impl WhyStale {
    pub(crate) fn of(word: String) -> Self {
        match word.as_str() {
            "upstream_failed" => Self::ProviderSilent,
            "auth_failed" | "credential_rejected" => Self::SignInRefused,
            "rate_limited" => Self::ProviderLimits,
            _ => Self::Other(word.into()),
        }
    }
}

impl WhyNoReading {
    pub(crate) fn of(word: String) -> Self {
        match word.as_str() {
            "credential_absent" => Self::NoSignIn,
            "no_quota_reported" => Self::NoQuota,
            "credential_rejected" => Self::SignInRefused,
            "credential_unusable" => Self::SignInBroken,
            _ => Self::Other(word.into()),
        }
    }
}

/// How urgent something is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Less than four fifths are used.
    Plenty,
    /// Four fifths or more are used. For the limits of several accounts together, a quarter or less is left.
    Tight,
    /// All of it is used.
    UsedUp,
    /// Nobody has measured it.
    Unknown,
}

impl Tone {
    pub(crate) fn of(used_percent: f64) -> Self {
        if used_percent >= 100.0 {
            Self::UsedUp
        } else if used_percent >= 80.0 {
            Self::Tight
        } else {
            Self::Plenty
        }
    }

    pub(crate) fn urgency(self) -> u8 {
        match self {
            Self::Plenty => 0,
            Self::Unknown => 1,
            Self::Tight => 2,
            Self::UsedUp => 3,
        }
    }
}

/// One limit of an account.
#[derive(Clone, Debug, PartialEq)]
pub struct Limit {
    /// It's the same in each reading.
    pub id: Arc<str>,
    /// What it's called.
    pub name: LimitName,
    /// How much of it is used, as the computer has reported it. It can have decimals and be more than 100.
    pub used_percent: f64,
    /// How urgent that is.
    pub tone: Tone,
    /// When it starts over. Once that has passed, the number is an old one, and no time stands beside it.
    pub resets_at: Option<Millis>,
}

/// What a limit is called.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LimitName {
    /// The provider's own name.
    Named(Arc<str>),
    /// So many minutes.
    Minutes(i64),
    /// So many hours.
    Hours(i64),
    /// One day.
    Day,
    /// So many days.
    Days(i64),
    /// One week.
    Week,
    /// One month.
    Month,
    /// Nobody says how long it is.
    Unnamed,
}

impl LimitName {
    pub(crate) fn of(title: Option<&str>, kind: Option<&str>, minutes: Option<i64>) -> Self {
        if let Some(title) = title {
            return Self::Named(title.into());
        }
        match (kind, minutes) {
            (Some("five_hour"), _) => Self::Hours(5),
            (Some("daily"), _) | (_, Some(1_440)) => Self::Day,
            (Some("weekly"), _) | (_, Some(10_080)) => Self::Week,
            (Some("monthly"), _) => Self::Month,
            (_, Some(minutes)) if minutes > 0 => match minutes {
                _ if minutes % 1_440 == 0 => Self::Days(minutes / 1_440),
                _ if minutes % 60 == 0 => Self::Hours(minutes / 60),
                _ => Self::Minutes(minutes),
            },
            _ => Self::Unnamed,
        }
    }
}

/// A pool of models for which the provider doesn't say how much is used. It's neither empty nor full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnmeteredPool {
    /// It's the same in each reading.
    pub id: Arc<str>,
    /// The provider's name for it.
    pub title: Option<Arc<str>>,
    /// How it's paid.
    pub charge: Charge,
}

/// How a pool is paid that nobody measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charge {
    /// The plan has an allowance for it.
    Included,
    /// Every request costs money.
    PayAsYouGo,
}

/// Credit of an account.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditPool {
    /// It's the same in each reading.
    pub id: Arc<str>,
    /// The provider's name for it.
    pub label: Arc<str>,
    /// Where it comes from.
    pub funding: Option<Funding>,
    /// What is left. `None` is a dash.
    pub remaining: Option<Amount>,
    /// What there was at first.
    pub total: Option<Amount>,
    /// How much is used, from 0 to 1, if both are known.
    pub used: Option<f64>,
    /// Nothing is left, or less than nothing.
    pub is_empty: bool,
    /// When it ends.
    pub expires_at: Option<Millis>,
    /// When it's filled up again.
    pub resets_at: Option<Millis>,
}

/// Where credit comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Funding {
    /// It's a part of the plan.
    Plan,
    /// The person has bought it.
    Bought,
    /// The provider has given it.
    Granted,
}

/// An amount as the computer has reported it: 19219 with the exponent 2 is 192.19.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Amount {
    /// The number in the smallest part of the unit.
    pub minor: i64,
    /// How many of its digits stand behind the point.
    pub exponent: i32,
    /// The unit: a currency such as `USD`, or a word such as `credit`.
    pub unit: Arc<str>,
}

impl Amount {
    pub(crate) fn value(&self) -> f64 {
        self.minor as f64 / 10_f64.powi(self.exponent)
    }
}

/// The page of one account.
#[derive(Clone, Debug, PartialEq)]
pub struct AccountPage {
    /// Whether the account is still there. If it isn't, everything else is what was known last.
    pub standing: Standing,
    /// The provider's id.
    pub provider: Arc<str>,
    /// The provider's name.
    pub provider_name: Arc<str>,
    /// The same as on its card.
    pub row: AccountRow,
    /// The organisation, if it isn't the name already.
    pub organisation: Option<Arc<str>>,
    /// The computer whose reading this is.
    pub read_by: ComputerKey,
    /// When that one has read it at the provider.
    pub read_at: Option<Millis>,
    /// All computers that have this account.
    pub computers: Vec<ComputerKey>,
    /// Its saved resets, if there are any or if there's something to say about one.
    pub resets: Option<SavedResets>,
}

/// Whether the account of an open page is still there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It is.
    Here,
    /// The computer names the people of this account otherwise now. The person has to choose again, because nobody can say which of the new
    /// rows this one has become.
    ChooseAgain,
    /// No computer has it any more.
    Gone,
}

/// The saved resets of an account.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedResets {
    /// How many there are. The line below the button names this number, and one is the last one.
    pub available: u32,
    /// When each of them ends, the soonest first.
    pub expiries: Vec<Millis>,
    /// One row for each kind. A provider without kinds has a single one.
    pub rows: Vec<ResetRow>,
    /// When the computer uses them by itself.
    pub by_itself: ResetUse,
}

/// One kind of saved reset.
#[derive(Clone, Debug, PartialEq)]
pub struct ResetRow {
    /// The service's reason beside what the phone knows of the outcome.
    pub trouble: Option<phone_causes::Trouble>,
    /// What it restores. `None` for a provider without kinds.
    pub kind: Option<ResetKind>,
    /// How many there are of this kind.
    pub available: u32,
    /// When the next one of them ends.
    pub expires_at: Option<Millis>,
    /// The button to hold. `None` if none can be used from here.
    pub button: Option<Button>,
    /// What became of the last hold.
    pub outcome: Option<ResetOutcome>,
}

/// What a saved reset restores. They stand in this order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ResetKind {
    /// The limit of five hours.
    Session,
    /// The limit of a week.
    Weekly,
    /// Both.
    Full,
    /// The weekly limit of one model.
    ModelWeekly,
    /// Something that isn't known here. It can't be used from here.
    Other(Arc<str>),
}

impl ResetKind {
    pub(crate) fn of(word: &str) -> Self {
        match word {
            "session" => Self::Session,
            "weekly" => Self::Weekly,
            "full" => Self::Full,
            "model_weekly" => Self::ModelWeekly,
            _ => Self::Other(word.into()),
        }
    }

    pub(crate) fn word(&self) -> &str {
        match self {
            Self::Session => "session",
            Self::Weekly => "weekly",
            Self::Full => "full",
            Self::ModelWeekly => "model_weekly",
            Self::Other(word) => word,
        }
    }
}

/// When a computer uses the saved resets of a provider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResetUse {
    /// Only when the person says so.
    #[default]
    ByHand,
    /// By itself, before one ends unused.
    BeforeExpiry,
    /// By itself, when work would stop.
    WhenWorkStops,
}

/// The button of a saved reset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Button {
    /// Holding it uses one.
    Hold,
    /// One is on its way. It's only there while that is true.
    Working,
    /// Nobody knows what became of the last one. Holding it again asks this computer once more and can't use a second one.
    HoldAgain {
        /// Which computer. Two can have the same name, and the person has to know which one it is.
        computer: ComputerKey,
    },
    /// It can't be held now.
    Blocked(Blocked),
}

/// Why a button can't be held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// Another one for this account is on its way, or nobody knows what became of it.
    ByAnother,
    /// One may have been used, and nobody can ask about it any more. The next one waits until this moment, and then for newer numbers.
    Until {
        /// The moment.
        at: Millis,
    },
}

/// What became of a hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResetOutcome {
    /// The account starts over now.
    Reset,
    /// An earlier hold has done it at this moment, by the word of the answer. This one has used nothing.
    AnEarlierOne {
        /// The moment.
        redeemed_at: Millis,
    },
    /// The answer to a hold was lost, and by now it's too long ago to ask again. So nobody knows whether it was used, and the limits
    /// are all that the person can look at. It's said until the page of the account is closed or the button is held again.
    NobodyKnows,
    /// There was none left.
    NoneLeft,
    /// No limit was reached, so none was used.
    NothingToReset,
    /// The computer has answered with a word that isn't known here. The person looks at the saved resets.
    NotUnderstood,
    /// The account was reset a short while ago.
    RecentlyReset {
        /// When.
        last_reset_at: Option<Millis>,
        /// Until when the provider allows no other one.
        cooldown_until: Option<Millis>,
        /// When it can work again, from one of the two.
        again_at: Option<Millis>,
    },
    /// The provider has refused.
    ProviderRefused {
        /// What the provider's codes mean.
        why: ProviderRefusal,
        /// The provider's own words.
        said: Option<Arc<str>>,
        /// The provider's code for the result.
        result: Option<Arc<str>>,
        /// The provider's code for the reason.
        reason: Option<Arc<str>>,
    },
    /// The provider doesn't answer. A repeat can't use a second one.
    ProviderSilent,
    /// This phone may not do it.
    Forbidden,
    /// The computer has no sign-in for this account any more.
    AccountGone,
    /// The account has several people now, and one of them has to be chosen.
    PersonNeeded,
    /// The computer can't use the saved resets of this provider.
    ProviderNotSupported,
    /// The computer has refused the request as it was made.
    RequestRefused,
    /// Another refusal, with its code.
    Refused {
        /// The computer's code.
        code: Arc<str>,
    },
    /// The computer couldn't be reached, and nothing was used.
    NotReached,
    /// The phone's storage couldn't write it down, so nothing was sent.
    NotStored {
        /// It's full.
        is_full: bool,
    },
    /// The answer was lost. One may have been used, and a repeat finds out without using a second one.
    NotConfirmed,
}

/// Why a provider has refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderRefusal {
    /// The plan doesn't allow it.
    NotWithThisPlan,
    /// The account isn't allowed to.
    NotAllowed,
    /// It says nothing more.
    Plain,
}
