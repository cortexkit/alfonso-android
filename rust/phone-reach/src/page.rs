//! What the pages show: values, always whole. The sentences are the screen's.

use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};

/// The page "What this phone may use" of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The computer.
    pub computer: ComputerKey,
    /// Its services, in the order of the computer. `None` until it has answered: no answer isn't the same as no service.
    pub services: Option<Arc<[ServiceRow]>>,
    /// How sure all of this is. It holds for the pages of the services and groups, too.
    pub reading: Reading,
}

/// How sure is what the pages show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The computer is being asked.
    pub is_under_way: bool,
    /// When it has answered last. "Not checked since 14:05"
    pub checked_at: Option<Millis>,
    /// Why the last answer isn't the newest that there could be, if so. What is shown stays.
    pub trouble: Option<Trouble>,
    /// So many services and things of the answer can't be shown.
    pub unreadable: u32,
}

/// Why there is no new answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// There's no session with the computer. It's asked by itself as soon as there is one.
    Away,
    /// The computer is too old for this page.
    NotOffered,
    /// It hasn't answered in time.
    NoAnswer,
    /// It has refused to say it.
    Refused,
    /// Its answer can't be read.
    Unreadable,
}

/// What a service or a group allows this phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// "All on"
    AllOn,
    /// "Some on"
    SomeOn,
    /// "View only"
    ViewOnly,
    /// "Off"
    Off,
}

/// A name from the computer. The screen draws it as plain text on one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Title {
    /// Words for a person.
    Words(Arc<str>),
    /// The name that programs use, because there are no words. The screen draws it as code.
    Code(Arc<str>),
}

/// A service in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceRow {
    /// Its id, for [`Reach::service`](crate::Reach::service).
    pub id: Arc<str>,
    /// Its name.
    pub title: Title,
    /// `None` for a word that this version doesn't know. Then the row says nothing about it.
    pub stands: Option<Stands>,
}

/// The page of one service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServicePage {
    /// Its name. It stays when the service goes. `None` if the computer has never named it.
    pub title: Option<Title>,
    /// The computer has answered, and doesn't have the service now. It can come back while the page is open.
    pub is_gone: bool,
    /// Its groups.
    pub groups: Arc<[GroupRow]>,
    /// The things in no group.
    pub things: Arc<[Thing]>,
    /// As in [`Page::reading`].
    pub reading: Reading,
}

/// A group in the page of its service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupRow {
    /// Its id, for [`Reach::group`](crate::Reach::group).
    pub id: Arc<str>,
    /// Its name.
    pub title: Title,
    /// What it's about.
    pub detail: Option<Arc<str>>,
    /// As in [`ServiceRow::stands`].
    pub stands: Option<Stands>,
}

/// The page of one group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupPage {
    /// As in [`ServicePage::title`].
    pub title: Option<Title>,
    /// As in [`ServicePage::is_gone`].
    pub is_gone: bool,
    /// The things in it.
    pub things: Arc<[Thing]>,
    /// As in [`Page::reading`].
    pub reading: Reading,
}

/// Something that this phone may do there, or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thing {
    /// Its name among the programs, with the way on which it's reached. No two things of a service have the same.
    pub id: Arc<str>,
    /// Its name.
    pub title: Title,
    /// What it's about.
    pub detail: Option<Arc<str>>,
    /// Whether the phone may use it.
    pub is: Is,
}

/// Whether this phone may use something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Is {
    /// "On"
    On,
    /// "Off"
    Off,
    /// It isn't there, whatever is switched. The reason stands in place of [`Thing::detail`].
    NotThere(Because),
    /// A word that this version doesn't know. The row says nothing about it.
    NotKnown,
}

/// Why something isn't there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Because {
    /// "Not available: needs Voice and Media and 2 more"
    Needs {
        /// The first thing or service that is missing.
        first: Title,
        /// How many others are.
        more: usize,
    },
    /// "Not available: Notes isn't running", with the name of the service that it belongs to.
    NotRunning(Title),
    /// "Only in the release version of the app"
    OnlyInRelease,
    /// "Not available"
    NotSaid,
}
