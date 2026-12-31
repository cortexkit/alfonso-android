//! What comes out: finished cards and the few facts beside them. No sentences: they're the screen's.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Keyed, Millis};
use phone_views::ListChange;

/// Something that a program on a computer or a Fonso wrote: what an automation does, or what somebody is to be reminded of.
///
/// It's shown as it stands and never becomes a part of the app's own sentences unmarked. Characters that turn the direction
/// of the text around are spaces. The text is shared, so a copy costs nothing worth counting.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TheirWords(pub Arc<str>);

impl TheirWords {
    /// The words.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What the person calls a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerName {
    /// The computer.
    pub key: ComputerKey,
    /// Its name.
    pub name: Arc<str>,
    /// The first characters of its key. Only there when another paired computer has the same name.
    pub mark: Option<Arc<str>>,
}

/// What an automation is known by. The same id on two computers is two automations: each belongs to its computer.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AutomationKey {
    /// The computer that runs it.
    pub computer: ComputerKey,
    /// Its id there.
    pub id: Arc<str>,
}

/// Which automations stand together on one card.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupKey {
    /// Those that come with a persona, one for each Fonso that has it.
    Persona {
        /// The persona's id.
        id: Arc<str>,
        /// The package that they run.
        package: Arc<str>,
    },
    /// The copies of this template.
    Template(Arc<str>),
    /// One that was installed on its own.
    Single(AutomationKey),
}

/// Which page is looked at. The sheet of one automation lies over it; see [`Automations::open`](crate::Automations::open).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    /// All automations, in groups.
    Groups {
        /// The whole text of the search.
        search: String,
        /// The filter.
        filter: Filter,
    },
    /// The copies of one group.
    Group(GroupKey),
    /// The templates.
    Templates {
        /// The whole text of the search.
        search: String,
    },
    /// One template, by its name. The lines are its newest copies.
    Template(Arc<str>),
    /// What was uninstalled, for each computer by itself, because no computer says when.
    Removed,
}

/// What the page is narrowed to. It goes by what stands on the card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// How it stands.
    pub which: Which,
    /// Only what reaches this Fonso.
    pub fonso: Option<FonsoId>,
}

/// How an automation has to stand to be shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Which {
    /// Any way.
    #[default]
    All,
    /// [`Standing::Running`].
    Running,
    /// [`Standing::Paused`], [`Standing::TurnedOff`] or [`Standing::AfterMove`].
    Paused,
    /// [`Standing::LastRunFailed`] or [`Standing::NeedsReconciling`].
    Failed,
}

/// What an automation is called.
///
/// A moment in it is written by the screen, in the zone of the phone. The parts are put one behind the other as they are: a space
/// between them is in the texts. There's always at least one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Name {
    /// They are put one behind the other as they are.
    pub parts: Arc<[NamePart]>,
}

/// A piece of a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NamePart {
    /// A text.
    Text(TheirWords),
    /// A moment.
    At {
        /// When.
        at: Millis,
    },
}

/// How an automation stands: the first that fits, in the order in which they are here.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Standing {
    /// It was uninstalled.
    Removed,
    /// The switch of its persona is off.
    TurnedOff {
        /// For whom.
        fonso: Option<FonsoId>,
    },
    /// It's paused.
    Paused {
        /// Its owner, if the owner did it.
        by: Option<FonsoId>,
    },
    /// It came here from another computer with its Fonso, and waits until the person approves it on this one.
    WaitsAfterMove,
    /// It has moved here with its Fonso, and is off for another reason.
    AfterMove {
        /// Why, and what helps: a finished sentence of the computer for the person.
        says: TheirWords,
    },
    /// The first install was declined.
    NotInstalled(Decline),
    /// The first install waits for access to a key.
    WaitsForKey,
    /// The first install waits for an approval.
    WaitsForApproval,
    /// The last run failed.
    LastRunFailed,
    /// It runs once at a fixed moment, and hasn't yet.
    Waiting,
    /// It runs as written.
    Running,
    /// Nobody knows how a call of one of its runs has ended, and somebody has to look at it.
    NeedsReconciling,
    /// A state that this version doesn't know.
    Other {
        /// The computer's word for it. `None` if it's no word.
        word: Option<Arc<str>>,
    },
}

/// Why an install came to nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Decline {
    /// Access to a key that it needs has ended or was refused.
    KeysRefused,
    /// The time to get access to a key was over.
    KeysTooLate,
    /// Any other reason.
    Other,
}

/// Whom an automation serves.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Reaches {
    /// Every Fonso on its computer.
    EveryFonso,
    /// One.
    Fonso(FonsoId),
    /// All in one workspace.
    Workspace {
        /// Its id.
        id: Option<Arc<str>>,
        /// Its name. `None` if the computer couldn't read it.
        name: Option<TheirWords>,
    },
    /// It names nobody.
    Nobody,
    /// This version can't read it.
    Unknown,
}

/// The last run that has ended.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LastRun {
    /// When it ended.
    pub at: Millis,
    /// How.
    pub outcome: Outcome,
}

/// How a run has ended or stands.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    /// Well.
    Succeeded,
    /// Not well.
    Failed,
    /// It was stopped.
    Cancelled,
    /// Nobody knows how one of its calls has ended.
    NeedsReconciling,
    /// It waits to run.
    Pending,
    /// A word that this version doesn't know.
    Other {
        /// The computer's word. `None` if it's no word.
        word: Option<Arc<str>>,
    },
}

/// A newer version that isn't installed.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Update {
    /// It waits for access to a key.
    WaitsForKey {
        /// Its number.
        version: i64,
    },
    /// It waits for an approval.
    WaitsForApproval {
        /// Its number.
        version: i64,
    },
    /// Nobody was asked yet, because it needs a key from the vault first.
    NeedsKey {
        /// Its number.
        version: i64,
    },
    /// The approval couldn't be asked for.
    NotAsked {
        /// Its number.
        version: i64,
    },
    /// It wasn't installed.
    NotInstalled(Decline),
}

/// Nothing runs for now, although it isn't paused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hold {
    /// It waits for its computer to confirm the version. Otherwise it's a reason that this version doesn't know.
    pub waits_for_computer: bool,
    /// Since when, if the computer says it.
    pub since: Option<Millis>,
}

/// What a person can do with an automation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Pause it.
    Pause,
    /// Let it go on.
    Resume,
    /// Take it away.
    Uninstall,
}

/// What can be done with an automation now. While something is under way it's nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Offer {
    /// [`Action::Pause`].
    pub pause: bool,
    /// [`Action::Resume`].
    pub resume: bool,
    /// [`Action::Uninstall`].
    pub uninstall: bool,
}

impl Offer {
    /// Whether this can be done.
    pub fn has(self, action: Action) -> bool {
        match action {
            Action::Pause => self.pause,
            Action::Resume => self.resume,
            Action::Uninstall => self.uninstall,
        }
    }
}

/// What became of a tap. It's gone as soon as the computer has said that it's done: then the card says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tapped {
    /// It's on its way, or its computer is being asked what became of it.
    UnderWay(Action),
    /// Nobody can tell whether it worked. Another try does no harm.
    NotKnown(Action),
    /// The computer wasn't there, and nothing was changed.
    NotReached(Action),
    /// The computer has refused it.
    Refused(Action, Refusal),
}

/// Why a computer has refused something.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// It comes with a persona or a package, and would be put back.
    ManagedByCore,
    /// The switch of its persona is off.
    PersonaOff,
    /// Its Fonso has retired.
    FonsoRetired,
    /// It was uninstalled.
    Removed,
    /// The computer has it no more.
    NotFound,
    /// The computer lets only its owner do this, and took this phone for somebody else.
    NotPermitted,
    /// The computer couldn't confirm that the request came from a paired phone.
    NotConfirmed,
    /// Any other reason.
    Other {
        /// The code, for the record and not for the person. `None` if there's none that can be read.
        code: Option<Arc<str>>,
    },
}

/// One automation, as it stands in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// What it's known by.
    pub key: AutomationKey,
    /// Its computer. Only there with more than one paired computer.
    pub computer: Option<Arc<ComputerName>>,
    /// What it's called.
    pub name: Name,
    /// The name of an icon of Lucide's. It can be any, also one that the app doesn't have.
    pub icon: Option<Arc<str>>,
    /// What it does. `None` also if that already is its name.
    pub does: Option<TheirWords>,
    /// What somebody has written into this copy, for example what a reminder is about.
    pub words: Arc<[TheirWords]>,
    /// Whom it serves.
    pub reaches: Reaches,
    /// The Fonso that the list says installed a standalone flow.
    pub installed_by: Option<FonsoId>,
    /// The installer's name from the phone's list of Fonsos. Without a name there is no installer badge.
    pub installer_name: Option<Arc<str>>,
    /// How it stands.
    pub standing: Standing,
    /// It stands as [`Standing::LastRunFailed`] or [`Standing::NeedsReconciling`], so somebody should look at it. One that is
    /// paused doesn't, whatever its last run was.
    pub has_failed: bool,
    /// The version that runs. `None` if none does.
    pub version: Option<i64>,
    /// `None` if it hasn't run yet.
    pub last_run: Option<LastRun>,
    /// The line about a newer version.
    pub update: Option<Update>,
    /// The line about why nothing runs for now.
    pub hold: Option<Hold>,
    /// What can be done.
    pub offer: Offer,
    /// What became of the last tap.
    pub tapped: Option<Tapped>,
}

/// Several automations on one card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupCard {
    /// Which ones.
    pub key: GroupKey,
    /// What they are called.
    pub title: TheirWords,
    /// The title of the persona, if they come with one. `None` for a persona without a title: then its id has to do.
    pub persona: Option<TheirWords>,
    /// As in [`Card::icon`].
    pub icon: Option<Arc<str>>,
    /// What each of them does.
    pub does: Option<TheirWords>,
    /// For how many different Fonsos they are.
    pub fonsos: u32,
    /// How many there are.
    pub copies: u32,
    /// How many of them say that a run failed or that somebody has to look. One that is paused isn't among them: whoever has
    /// paused it because it fails has dealt with it.
    pub failed: u32,
    /// Their computer, if all are on the same one and more than one is paired.
    pub computer: Option<Arc<ComputerName>>,
}

/// The name of a group over those of it that were found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// The group.
    pub group: GroupKey,
    /// As in [`GroupCard::title`].
    pub title: TheirWords,
    /// How many were found.
    pub found: u32,
    /// How many there are.
    pub copies: u32,
}

/// Something of which copies can be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateCard {
    /// Its name on the computers. It's the same thing on each of them.
    pub key: Arc<str>,
    /// What it's called.
    pub title: TheirWords,
    /// As in [`Card::icon`].
    pub icon: Option<Arc<str>>,
    /// What a copy does.
    pub does: Option<TheirWords>,
    /// Who may make one.
    pub makers: Makers,
    /// How many copies there are, as the computers count them.
    pub made: u64,
    /// The newest version.
    pub version: Option<i64>,
    /// Its computer, if only one has it and more than one is paired.
    pub computer: Option<Arc<ComputerName>>,
}

/// Who may make a copy of a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Makers {
    /// Every Fonso.
    EveryFonso,
    /// Every Fonso with one of these personas.
    Personas(Arc<[PersonaName]>),
    /// None.
    NoFonso,
}

/// A persona.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonaName {
    /// Its id.
    pub id: Arc<str>,
    /// Its title, if its computer has one.
    pub title: Option<TheirWords>,
}

/// One thing that a template asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsksFor {
    /// What it's called: its title, or its name if it has none.
    pub title: TheirWords,
    /// What kind of thing it is.
    pub kind: ParamKind,
    /// Whether a copy needs it.
    pub required: bool,
}

/// The kind of a parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamKind {
    /// One of these.
    Choice(Arc<[TheirWords]>),
    /// A whole number between these.
    Number {
        /// The least.
        min: Option<i64>,
        /// The greatest.
        max: Option<i64>,
    },
    /// A moment.
    Moment {
        /// How far ahead at most, in seconds.
        within: Option<u64>,
    },
    /// A duration between these bounds, including both endpoints.
    Duration {
        /// The least.
        min: DurationBound,
        /// The greatest.
        max: DurationBound,
    },
    /// Anything else.
    Other {
        /// The computer's word. `None` if it's no word.
        word: Option<Arc<str>>,
    },
}

/// One endpoint of a duration range, in the unit supplied by its computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DurationBound {
    /// How many of the unit.
    pub count: u32,
    /// The unit used for this endpoint.
    pub unit: DurationUnit,
}

/// The units that a computer can use for a duration bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DurationUnit {
    /// Seconds.
    Seconds,
    /// Minutes of 60 seconds.
    Minutes,
    /// Hours of 60 minutes.
    Hours,
    /// Days of 24 hours.
    Days,
}

/// What is known about the removed ones of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovedOn {
    /// The computer.
    pub computer: Arc<ComputerName>,
    /// How many there are, by its last word.
    pub total: Option<u32>,
    /// How many of them are here.
    pub here: u32,
    /// Whether there are more.
    pub more: More,
}

/// Whether there's more of something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum More {
    /// No.
    No,
    /// Yes. [`Automations::more_removed`](crate::Automations::more_removed) asks for it.
    Yes,
    /// It's being asked for, or it is as soon as the computer is there.
    OnItsWay,
    /// It couldn't be read. The same call tries it once more.
    NotRead,
}

/// What a line is known by.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LineKey {
    /// A card or a heading of this group.
    Group(GroupKey),
    /// One automation.
    Automation(AutomationKey),
    /// A template.
    Template(Arc<str>),
    /// What stands over the removed ones of this computer.
    Computer(ComputerKey),
}

/// One line of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What it's known by. No two lines of a page have the same key.
    pub key: LineKey,
    /// What stands there.
    pub shows: Shows,
}

impl Keyed for Line {
    type Key = LineKey;

    fn key(&self) -> &LineKey {
        &self.key
    }
}

/// What a line shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shows {
    /// The card of a group.
    Group(Arc<GroupCard>),
    /// The name of a group over what was found in it.
    Heading(Arc<Heading>),
    /// One automation.
    Automation(Arc<Card>, Arc<Marks>),
    /// A template.
    Template(Arc<TemplateCard>, Arc<Marks>),
    /// What stands over the removed ones of a computer.
    Removed(Arc<RemovedOn>),
}

/// Where the words of a search stand, to be set in bold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    /// In [`Card::name`] or [`TemplateCard::title`].
    pub name: Arc<[Mark]>,
    /// In [`Card::does`] or [`TemplateCard::does`].
    pub does: Arc<[Mark]>,
    /// In [`Card::words`].
    pub words: Arc<[Mark]>,
}

/// One found word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mark {
    /// In which of several texts, counted from 0.
    pub text: u32,
    /// Where it begins, in the units of UTF-16.
    pub from: u32,
    /// Where it ends.
    pub to: u32,
}

/// Something that the person has to know about what the page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// It hasn't told its list since the app was started.
    NotYetRead {
        /// The computer.
        computer: Arc<ComputerName>,
    },
    /// It doesn't answer, or its answer can't be read.
    Silent {
        /// The computer.
        computer: Arc<ComputerName>,
        /// When its list was right last. `None` if there is none.
        since: Option<Millis>,
    },
    /// It doesn't show its automations to this phone.
    NotAllowed {
        /// The computer.
        computer: Arc<ComputerName>,
        /// Why.
        why: Refusal,
    },
    /// It has nothing that could show them.
    NotOffered {
        /// The computer.
        computer: Arc<ComputerName>,
    },
    /// Some of its automations can't be read.
    Unreadable {
        /// The computer.
        computer: Arc<ComputerName>,
        /// How many.
        count: u32,
    },
    /// Its templates can't be shown.
    NoTemplates {
        /// The computer.
        computer: Arc<ComputerName>,
    },
    /// Some of its templates can't be read.
    TemplatesUnreadable {
        /// The computer.
        computer: Arc<ComputerName>,
        /// How many.
        count: u32,
    },
    /// With a filter for one Fonso: nobody can tell of so many whether they reach it, because its workspace isn't known, or
    /// because they name somebody whom this version can't read. They aren't on the page.
    MayReach {
        /// How many.
        count: u32,
    },
}

/// Why a page has no line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Empty {
    /// It's being read.
    Reading,
    /// There is nothing. Said only when every computer has told its whole list.
    Nothing,
    /// There is something, and nothing of it fits the search and the filter.
    NoHits,
    /// It can't be said. The notes say why.
    NotKnown,
}

/// What a page has beside its lines. It always comes whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// What stands over the lines.
    pub head: Head,
    /// When the lists were right last, if no watch keeps them so: the oldest moment on the steady clock of the computers
    /// that answer. The others have a [`Note`].
    pub checked_at: Option<Millis>,
    /// What isn't known.
    pub notes: Arc<[Note]>,
    /// `None` if there is a line.
    pub empty: Option<Empty>,
}

/// What a page has over its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Head {
    /// For [`View::Groups`].
    Groups {
        /// How many were removed on all computers, as far as they have said it. 0 has no row.
        removed: u32,
    },
    /// For [`View::Group`]. `None` once it has no copies any more.
    Group(Option<Arc<GroupCard>>),
    /// For [`View::Templates`].
    Templates,
    /// For [`View::Template`]. `None` if no computer has it.
    Template(Option<Arc<TemplatePage>>),
    /// For [`View::Removed`].
    Removed,
}

/// The page of a template, without its newest copies, which are the lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplatePage {
    /// Its card.
    pub card: Arc<TemplateCard>,
    /// What it asks for.
    pub asks_for: Arc<[AsksFor]>,
    /// The groups that have all copies, the largest first.
    pub groups: Vec<GroupKey>,
}

/// What is new on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct News {
    /// The lines, as steps from those of the last time.
    pub lines: ListChange<Line>,
    /// The rest.
    pub facts: Facts,
}

/// One automation in full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// Its card, with its name, how it stands, what it does and what can be done.
    pub card: Arc<Card>,
    /// Its computer.
    pub computer: Arc<ComputerName>,
    /// Where it came from.
    pub came_from: CameFrom,
    /// When or on what it runs.
    pub fires: Fires,
    /// It ends by itself after the first match.
    pub ends_with_first_match: bool,
    /// It ends by itself at this moment.
    pub ends_at: Option<Millis>,
    /// Keys that somebody has to add on its computer before it, or its update, can run.
    pub keys: Arc<[KeyNeeded]>,
    /// Who would put it back if it were uninstalled.
    pub kept_by: Option<KeptBy>,
    /// What only its own page has.
    pub details: Details,
    /// The question before it's uninstalled, while it's asked.
    pub asking: Option<Question>,
}

/// Where an automation came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CameFrom {
    /// It comes with a persona.
    Persona(PersonaName),
    /// It's a copy of a template.
    Template {
        /// The template's name on the computer.
        name: Arc<str>,
        /// Its title, if that is known.
        title: Option<TheirWords>,
        /// Who made the copy. `None` also for a program.
        by: Option<Maker>,
    },
    /// A Fonso has installed it.
    Installed {
        /// The Fonso.
        by: FonsoId,
        /// When the person approved the version that runs. Only known with the details.
        approved_at: Option<Millis>,
    },
    /// Nobody has recorded it.
    NotKnown,
}

/// Who did something.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Maker {
    /// The person.
    You,
    /// A Fonso.
    Fonso(FonsoId),
}

/// Who keeps an automation in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeptBy {
    /// A persona.
    Persona(PersonaName),
    /// A service of the computer, by its id.
    Module(Arc<str>),
    /// Something that this version doesn't know.
    Other,
}

/// When or on what an automation runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fires {
    /// As far as it's understood.
    pub on: FiresOn,
    /// The computer's own line about it, for when [`on`](Self::on) can't be written: it isn't understood, or the phone
    /// doesn't know the zone.
    pub line: Option<TheirWords>,
}

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weekday {
    /// The first one.
    Monday,
    /// The second one.
    Tuesday,
    /// The third one.
    Wednesday,
    /// The fourth one.
    Thursday,
    /// The fifth one.
    Friday,
    /// The sixth one.
    Saturday,
    /// The last one.
    Sunday,
}

impl Weekday {
    pub(crate) const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];
}

/// When or on what an automation runs, in a form that the screen can write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FiresOn {
    /// Once, at this moment.
    Once {
        /// The moment.
        at: Millis,
    },
    /// Every day or every weekday at this time **in this zone**. It stays in its zone: written in another one it would be
    /// wrong as soon as one of them changes its clocks.
    Daily {
        /// Only Monday to Friday.
        on_weekdays: bool,
        /// The hour.
        hour: u8,
        /// The minute.
        minute: u8,
        /// The name of the zone, as `Europe/Madrid`.
        zone: Arc<str>,
    },
    /// Every week on this day at this time **in this zone**, where it stays like [a daily one](Self::Daily).
    Weekly {
        /// The day.
        day: Weekday,
        /// The hour.
        hour: u8,
        /// The minute.
        minute: u8,
        /// The name of the zone, as `Europe/Madrid`.
        zone: Arc<str>,
    },
    /// Every so many seconds. Also for a schedule such as "every 15 minutes", "every hour" or "every 6 hours".
    Every {
        /// So many.
        seconds: u64,
    },
    /// On an event of a service.
    Event {
        /// The service's id.
        module: Arc<str>,
        /// The event's name.
        name: Arc<str>,
    },
    /// Only the computer's own line says it.
    AsItSays,
}

/// A key that somebody has to add.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyNeeded {
    /// Whose key it is, as `openai`.
    pub provider: Arc<str>,
    /// The name of the connection.
    pub connection: TheirWords,
    /// Until when it can be added.
    pub until: Option<Millis>,
}

/// What only the page of one automation has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Details {
    /// They are being read, or are as soon as the computer is there.
    Reading,
    /// They couldn't be read. [`Automations::try_again`](crate::Automations::try_again).
    NotRead,
    /// There are none, because it isn't installed yet.
    NotYet,
    /// The computer has it no more.
    Gone,
    /// Here they are.
    Here(Arc<Full>),
}

/// The details of an automation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Full {
    /// What its author says is new in this version. With its lines.
    pub changes: Option<TheirWords>,
    /// What its author says that it does. With its lines.
    pub explanation: Option<TheirWords>,
    /// The last runs, the newest first.
    pub runs: Arc<[Run]>,
    /// The versions, the newest first.
    pub installs: Arc<[Install]>,
    /// How many runs and installs can't be read.
    pub unreadable: u32,
    /// The manifest, laid out for reading.
    pub manifest: Option<TheirWords>,
}

/// One run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// Its id.
    pub id: Arc<str>,
    /// Why it began.
    pub began: Began,
    /// When it was let in. It may have waited since.
    pub at: Option<Millis>,
    /// When it ended.
    pub ended_at: Option<Millis>,
    /// How it ended or stands. `None` if the computer doesn't say it.
    pub outcome: Option<Outcome>,
    /// Its error, in one line.
    pub error: Option<TheirWords>,
}

/// Why a run began.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Began {
    /// Its time had come.
    Schedule,
    /// Somebody has started it.
    ByHand,
    /// This event.
    Event(TheirWords),
    /// The computer doesn't say it.
    NotKnown,
}

/// One version that was to be installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Install {
    /// Its number.
    pub version: i64,
    /// Who asked for it. `None` if it's nobody that means something to the person.
    pub asked_by: Option<Maker>,
    /// When.
    pub asked_at: Option<Millis>,
    /// How it was approved. `None` if nobody has recorded it.
    pub approval: Option<Approval>,
    /// How it stands.
    pub state: InstallState,
    /// When that was decided.
    pub decided_at: Option<Millis>,
}

/// How a version was approved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Approval {
    /// With a card.
    Card,
    /// With the card of this earlier version, because it asks for nothing more.
    EarlierCard {
        /// The version before it.
        from: Option<i64>,
    },
    /// By a rule.
    Rule(Option<TheirWords>),
    /// In a way that this version doesn't know.
    Other,
}

/// How a version stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallState {
    /// It waits.
    Pending,
    /// It was approved.
    Approved,
    /// It was declined.
    Declined,
    /// It came to nothing because of a key, and nobody has declined it.
    NotInstalled(Decline),
    /// Nobody has answered in time.
    Expired,
    /// The computer has rejected it.
    Rejected,
    /// A newer one came before it.
    Stale,
    /// A word that this version doesn't know.
    Other {
        /// The computer's word. `None` if it's no word.
        word: Option<Arc<str>>,
    },
}

/// Which question an answer is for. A question whose words change becomes another one. A screen only gives it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QuestionId(pub u64);

/// The question before something is uninstalled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// For [`Automations::confirm`](crate::Automations::confirm).
    pub id: QuestionId,
    /// What it's about.
    pub key: AutomationKey,
    /// What that is called.
    pub name: Name,
    /// Where it stops.
    pub computer: Arc<ComputerName>,
    /// It stops for every Fonso there, and not only for one.
    pub for_every_fonso: bool,
}
