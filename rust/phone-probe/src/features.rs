//! The pages that live in crates of their own and that the core only carries, as far as a command of a script opens them.

use std::collections::BTreeMap;

use phone_all::{Input, Open, Page};
use phone_core::phone_feature::{Boxed, Feature, Parcel};
use phone_core::{Kind, OnFeature, PageNumber};

use crate::phone::Phone;

/// The features that this program has, one in each line. **Only those that a command opens:** some others ask and watch by themselves, and
/// every script would see what comes of that.
const WANTED: &[&str] = &[
    phone_all::Panel::NAME,
    phone_all::Threads::NAME,
    phone_all::Artifacts::NAME,
    phone_all::Journey::NAME,
    phone_all::Notices::NAME,
    phone_all::Budgets::NAME,
    phone_all::Context::NAME,
];

/// A new one of each, for a new core.
pub fn wanted() -> Vec<Boxed> {
    let all = phone_all::all().into_iter();
    all.filter(|its| WANTED.contains(&its.name)).collect()
}

/// What has come of the pages of the features, by the names of these.
#[derive(Default)]
pub struct Pages(BTreeMap<&'static str, Shown>);

/// A page as it came last.
struct Shown {
    number: PageNumber,
    /// The core counts what it gives. Another number is another page, also when it looks the same.
    revision: u64,
    page: Page,
}

impl Pages {
    pub fn take(
        &mut self,
        feature: &'static str,
        number: PageNumber,
        revision: u64,
        page: Option<Parcel>,
        is_over: bool,
    ) {
        if is_over {
            self.0.remove(feature);
        } else if let Some(page) = page.and_then(|page| Page::of(feature, page)) {
            let shown = Shown {
                number,
                revision,
                page,
            };
            self.0.insert(feature, shown);
        }
    }

    /// The page with this number, once something of it is there.
    pub fn with(&self, number: PageNumber) -> Option<&Page> {
        Some(&self.shown(number)?.page)
    }

    /// Which one it is of those that came for this number.
    pub fn revision_of(&self, number: PageNumber) -> Option<u64> {
        Some(self.shown(number)?.revision)
    }

    fn shown(&self, number: PageNumber) -> Option<&Shown> {
        self.0.values().find(|its| its.number == number)
    }
}

impl Phone {
    /// Opens the page of a feature over whatever is there, and gives its number. If one of the same feature is open, it's closed.
    pub fn opens_a_feature(&mut self, open: Open) -> PageNumber {
        let (feature, what) = open.addressed();
        if let Some(before) = self.open_page_of(feature) {
            self.closes_a_feature(before);
        }
        let page = self.command(Kind::Feature(OnFeature::Open { feature, what }));
        self.command(Kind::Feature(OnFeature::OnTop(Some(page))));
        self.features.push((feature, page));
        page
    }

    pub fn does_at_a_feature(&mut self, page: PageNumber, input: Input) {
        self.command(Kind::Feature(OnFeature::Input(page, input.parcel())));
    }

    /// Does nothing if it's closed already.
    pub fn closes_a_feature(&mut self, page: PageNumber) {
        let Some(at) = self.features.iter().position(|(_, its)| *its == page) else {
            return;
        };
        self.features.remove(at);
        self.command(Kind::Feature(OnFeature::Close(page)));
        let below = self.features.last().map(|(_, page)| *page);
        self.command(Kind::Feature(OnFeature::OnTop(below)));
    }

    /// The person goes somewhere else, so nothing lies over the page any more.
    pub fn closes_all_features(&mut self) {
        while let Some((_, page)) = self.features.last().copied() {
            self.closes_a_feature(page);
        }
    }

    /// The number of the page of this feature that is open.
    pub fn open_page_of(&self, feature: &str) -> Option<PageNumber> {
        let its = self.features.iter().find(|(name, _)| *name == feature)?;
        Some(its.1)
    }
}
