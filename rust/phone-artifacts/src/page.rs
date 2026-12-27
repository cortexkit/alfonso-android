//! The page: finished rows, and what stands beside them.

use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use phone_documents::{Opening, Source, Within};
use phone_merge::{ComputerKey, Millis, QuestionId};
use phone_notes::{Document, ListedReview, ReviewId, Reviewed};
use phone_wire::paths::last_part;
use phone_words::{Misled, Target, signs};

use crate::kind::{Kind, ShortType};
use crate::reply::Artifact;

/// The tab "Artifacts" on the page of a Fonso.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// Whether the tab is there at all. It isn't when the computer doesn't have these lists for this phone.
    pub is_there: bool,
    /// Whether the list is known.
    pub phase: Phase,
    /// The reviews in which a Fonso has answered since the person has seen them on this phone.
    pub new_replies: Arc<[Row]>,
    /// All others.
    pub recent: Arc<[Row]>,
    /// How many rows there are in both.
    pub count: u32,
    /// The computer has older ones.
    pub has_more: bool,
    /// Older ones are being read.
    pub is_loading_older: bool,
    /// The last reading has failed. The rows are older then, or there are none.
    pub has_failed: bool,
}

/// Whether the list is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// At least one of the two lists has never been here.
    Reading,
    /// Both have.
    Read,
}

/// One row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Its name in the list. It stays the same as long as the row is there.
    pub key: Arc<str>,
    /// Its title.
    pub title: Arc<str>,
    /// What kind of thing it is.
    pub kind: Kind,
    /// What the second line says.
    pub about: About,
    /// When something has happened with it last, in Unix milliseconds of its computer.
    pub at: Option<Millis>,
    /// What a tap opens.
    pub opens: Opens,
    /// For a review whose notes this phone can't show: why. So an answer in it stays new. `None` for everything else.
    pub without_notes: Option<WithoutNotes>,
}

/// The second line of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    /// "3 open notes", "Done · 2 notes" when none of them is open, or "No notes".
    Notes {
        /// So many are open.
        open: u32,
        /// So many there are.
        all: u32,
    },
    /// "PNG · 412 KB".
    File {
        /// Its type.
        short: ShortType,
        /// Its size, if the computer says it.
        bytes: Option<u64>,
    },
    /// The host of the address, exactly the one that the browser will ask. `None` if it isn't an address of the web.
    Link(Option<Arc<str>>),
}

/// What a tap on a row opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opens {
    /// The document with its notes. **The review is named, too,** because one document can have several, and only the notes of this one
    /// are meant.
    Review {
        /// The review.
        review: ReviewId,
        /// The computer that has it.
        computer: ComputerKey,
        /// The document that it's on.
        document: Document,
    },
    /// An artifact.
    Artifact(Opening),
    /// An artifact that is a finished page of the web, and is shown as one.
    WebPage(Opening),
    /// An address in the browser.
    Web {
        /// The address that opens, even if the title names another site.
        address: Arc<str>,
        /// The warning to show if the title and the address name different sites.
        misled: Option<Misled>,
    },
    /// Nothing that this phone can show.
    Nothing,
}

/// Why the notes of a review can't be shown on this phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WithoutNotes {
    /// It's on a change of code.
    CodeChange,
    /// It's on an artifact that hangs on no question, and the notes on an artifact are only known together with one.
    NoQuestion,
    /// It's on something that this version doesn't know, or the computer doesn't say on what.
    Unknown,
}

/// What the rows are made of.
pub(crate) struct Known<'a> {
    pub computer: &'a ComputerKey,
    pub reviews: &'a [ListedReview],
    pub artifacts: &'a [Artifact],
    pub questions: &'a [QuestionId],
}

/// A title for one line, if there is anything to see in it.
fn line(text: Option<&str>) -> Option<Arc<str>> {
    let text = signs::plain(text?);
    (!text.is_empty()).then(|| text.into())
}

/// The host in an address of the web. What stands before an `@` is no part of it, and a browser takes `\` for `/`.
fn host_of(url: &str) -> Option<Arc<str>> {
    let (_, rest) = url.split_once("://")?;
    let place = rest.split(['/', '\\', '?', '#']).next()?;
    let place = place.rsplit('@').next()?;
    let host = match place.strip_prefix('[') {
        // An IPv6 address has colons of its own.
        Some(rest) => &place[..rest.find(']')? + 2],
        None => place.split(':').next()?,
    };
    line(Some(&host.to_ascii_lowercase()))
}

impl Known<'_> {
    /// The rows with a new answer, and all others. `is_new` says whether the person has seen the answers of a review.
    ///
    /// An artifact that has a review never has a row of its own, also when that review waits with its question above the list.
    pub fn rows(&self, is_new: impl Fn(&ListedReview) -> bool) -> (Vec<Row>, Vec<Row>) {
        let mut by_copy: HashMap<&str, &Artifact> = HashMap::new();
        for artifact in self.artifacts {
            for id in [&artifact.id].into_iter().chain(&artifact.copies) {
                by_copy.entry(id).or_insert(artifact);
            }
        }
        let mut reviewed = BTreeSet::new();
        let (mut new, mut others) = (Vec::new(), Vec::new());
        for review in self.reviews {
            let artifact = match &review.on {
                Reviewed::Artifact { id: Some(id), .. } => by_copy.get(&**id).copied(),
                _ => None,
            };
            reviewed.extend(artifact.map(|its| &its.id));
            let waits = |question: &QuestionId| self.questions.contains(question);
            if review.question.as_ref().is_some_and(waits) {
                continue;
            }
            let row = self.of_a_review(review, artifact);
            if is_new(review) {
                new.push(row);
            } else {
                others.push(row);
            }
        }
        let made = self.artifacts.iter();
        let made = made.filter(|its| !reviewed.contains(&its.id));
        others.extend(made.map(|its| self.of_an_artifact(its)));
        for rows in [&mut new, &mut others] {
            rows.sort_by(|one, other| {
                (Reverse(one.at), &one.key).cmp(&(Reverse(other.at), &other.key))
            });
        }
        (new, others)
    }

    fn of_a_review(&self, review: &ListedReview, artifact: Option<&Artifact>) -> Row {
        let titled = line(review.title.as_deref());
        let (kind, name, without_notes) = match &review.on {
            Reviewed::File { path } => {
                let name = path.as_deref().map(last_part);
                let named = name.or(titled.as_deref()).unwrap_or_default();
                (Kind::of_a_name(named), name, WithoutNotes::Unknown)
            }
            Reviewed::CodeChange { folder } => {
                let name = folder.as_deref().map(last_part);
                (Kind::CodeChange, name, WithoutNotes::CodeChange)
            }
            Reviewed::Artifact { id, mime } => {
                let listed = artifact.and_then(|its| its.title.as_deref());
                let named = titled.as_deref().or(listed).unwrap_or_default();
                let mime = mime.as_deref();
                let mime = mime.or_else(|| artifact.and_then(|its| its.mime.as_deref()));
                let kind = match artifact {
                    Some(its) if its.is_link => Kind::Link,
                    _ => Kind::of_a_file(mime, named),
                };
                let why = match id {
                    Some(_) => WithoutNotes::NoQuestion,
                    None => WithoutNotes::Unknown,
                };
                (kind, listed, why)
            }
            Reviewed::Other => (Kind::Other, None, WithoutNotes::Unknown),
        };
        let title = titled.or_else(|| line(name));
        let title = title.unwrap_or_else(|| review.id.as_str().into());
        let opens = match (&review.document, &review.on) {
            (Some(document), _) => Opens::Review {
                review: review.id.clone(),
                computer: self.computer.clone(),
                document: document.clone(),
            },
            (None, Reviewed::Artifact { id: Some(id), mime }) => {
                let page = artifact
                    .filter(|row| row.id == *id)
                    .map(|row| row.opens_as_page);
                Opens::Artifact(self.opening(id, &title, mime.as_ref(), page))
            }
            (None, _) => Opens::Nothing,
        };
        Row {
            key: format!("review:{}", review.id).into(),
            title,
            kind,
            about: About::Notes {
                open: review.open,
                all: review.notes,
            },
            at: (review.updated_at.max(review.answered_at)).or(review.created_at),
            opens,
            without_notes: review.document.is_none().then_some(without_notes),
        }
    }

    fn of_an_artifact(&self, artifact: &Artifact) -> Row {
        let title = line(artifact.title.as_deref()).unwrap_or_else(|| artifact.id.clone());
        let mime = artifact.mime.as_deref();
        let (kind, about, opens) = if artifact.is_link {
            // Only an address of the web goes to the browser, and none that would start another app.
            let url = match artifact.url.as_deref().map(Target::of) {
                Some(Target::Web { address: url, .. }) => Some(url),
                _ => None,
            };
            let host = url.as_deref().and_then(host_of);
            let opens = match &host {
                Some(_) => url.map_or(Opens::Nothing, |address| Opens::Web {
                    misled: Misled::between(&title, &address),
                    address,
                }),
                None => Opens::Nothing,
            };
            (Kind::Link, About::Link(host), opens)
        } else {
            let name = artifact.title.as_deref().unwrap_or_default();
            let kind = Kind::of_a_file(mime, name);
            let about = About::File {
                short: ShortType::of(mime, name, kind),
                bytes: artifact.bytes,
            };
            let opening = self.opening(
                &artifact.id,
                &title,
                artifact.mime.as_ref(),
                Some(artifact.opens_as_page),
            );
            let opens = match artifact.opens_as_page {
                true => Opens::WebPage(opening),
                false => Opens::Artifact(opening),
            };
            (kind, about, opens)
        };
        Row {
            key: format!("artifact:{}", artifact.id).into(),
            title,
            kind,
            about,
            at: artifact.created_at,
            opens,
            without_notes: None,
        }
    }

    fn opening(
        &self,
        id: &Arc<str>,
        title: &Arc<str>,
        mime: Option<&Arc<str>>,
        artifact_is_page: Option<bool>,
    ) -> Opening {
        Opening {
            source: Source::Artifact {
                computer: self.computer.clone(),
                id: id.clone(),
            },
            name: Some(title.clone()),
            mime: mime.cloned(),
            line: None,
            within: Within::Elsewhere,
            artifact_is_page,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_host_is_the_one_that_the_browser_asks() {
        let all = [
            ("https://example.com/plan", "example.com"),
            ("http://Example.org:8080?x=1", "example.org"),
            ("https://example.com@example.net/", "example.net"),
            (r"https://example.net\@example.com/", "example.net"),
            ("https://[2001:db8::1]:443/a", "[2001:db8::1]"),
        ];
        for (url, host) in all {
            assert_eq!(host_of(url).as_deref(), Some(host), "{url}");
        }
        assert_eq!(host_of("https://[2001:db8"), None);
    }
}
