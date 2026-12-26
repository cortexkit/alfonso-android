//! What the features ask the public catalog in the web.
//!
//! The catalog belongs to no computer, so this has places of its own: three at the same time, for all features together. The uppermost
//! page goes first, as with the questions to a computer.

use std::collections::BTreeMap;

use phone_feature::{Event, Failure, Fetched, Millis, Number};

use super::places::{For, Rank};
use crate::driver::{Order, WebNumber};

const PLACES: usize = 3;

struct One {
    feature: usize,
    number: Number,
    path: String,
    patience: Millis,
    is_out: bool,
}

/// See the head of this module.
#[derive(Default)]
pub(super) struct Web {
    last: u64,
    all: BTreeMap<u64, One>,
}

/// Whether this can only be a path at the catalog. What begins with two slashes would name another host.
pub(super) fn is_a_path(path: &str) -> bool {
    let is_plain = |sign: char| sign.is_ascii_graphic() && sign != '\\';
    path.starts_with('/') && !path.starts_with("//") && path.chars().all(is_plain)
}

impl Web {
    pub fn wants(&mut self, feature: usize, number: Number, path: String, patience: Millis) {
        self.last += 1;
        let one = One {
            feature,
            number,
            path,
            patience,
            is_out: false,
        };
        self.all.insert(self.last, one);
    }

    fn find(&self, feature: usize, number: Number) -> Option<u64> {
        let is_it = |one: &One| one.feature == feature && one.number == number;
        let its = self.all.iter().find(|(_, one)| is_it(one));
        its.map(|(wire, _)| *wire)
    }

    pub fn has(&self, feature: usize, number: Number) -> bool {
        self.find(feature, number).is_some()
    }

    /// Nobody waits for it any more. Gives what the driver has to hear.
    pub fn forgets(&mut self, feature: usize, number: Number) -> Option<Order> {
        let wire = self.find(feature, number)?;
        let one = self.all.remove(&wire)?;
        one.is_out.then_some(Order::ForgetWeb(WebNumber(wire)))
    }

    /// The same for everything.
    pub fn forgets_all(&mut self) -> Vec<Order> {
        let all = std::mem::take(&mut self.all).into_iter();
        let out = all.filter(|(_, one)| one.is_out);
        out.map(|(wire, _)| Order::ForgetWeb(WebNumber(wire)))
            .collect()
    }

    /// Lets go what may go now.
    pub fn go_on(&mut self, rank: impl Fn(usize) -> Rank) -> Vec<Order> {
        let mut orders = Vec::new();
        while self.all.values().filter(|one| one.is_out).count() < PLACES {
            let waiting = self.all.iter_mut().filter(|(_, one)| !one.is_out);
            let next = waiting.min_by_key(|(wire, one)| (rank(one.feature), **wire));
            let Some((wire, one)) = next else { break };
            one.is_out = true;
            orders.push(Order::Web {
                number: WebNumber(*wire),
                path: one.path.clone(),
                patience: one.patience,
            });
        }
        orders
    }

    pub fn hears(&mut self, number: WebNumber, end: Result<Fetched, Failure>) -> Option<For> {
        let one = self.all.remove(&number.0)?;
        Some((one.feature, Event::Fetched(one.number, end)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_path_leads_to_another_host() {
        for path in ["/", "/v1/browse?limit=50&cursor=a%20b", "/a//b"] {
            assert!(is_a_path(path), "{path}");
        }
        for path in [
            "",
            "v1",
            "//example.com/v1",
            "/\\example.com",
            "https://example.com",
            "/a b",
            "/a\nb",
        ] {
            assert!(!is_a_path(path), "{path}");
        }
    }

    #[test]
    fn three_go_at_the_same_time_and_the_uppermost_page_first() {
        let mut web = Web::default();
        for number in 0..5 {
            let feature = usize::from(number != 4);
            web.wants(feature, Number(number), "/".to_owned(), 5);
        }
        let rank = |feature| [Rank::OnTop, Rank::Open][feature];
        let goes = |orders: Vec<Order>| -> Vec<u64> {
            let number = |order| match order {
                Order::Web { number, .. } => number.0,
                other => panic!("{other:?}"),
            };
            orders.into_iter().map(number).collect()
        };
        assert_eq!(goes(web.go_on(rank)), [5, 1, 2]);
        assert_eq!(goes(web.go_on(rank)), Vec::<u64>::new());
        let end = web.hears(WebNumber(5), Err(Failure::TooSlow));
        assert_eq!(
            end,
            Some((0, Event::Fetched(Number(4), Err(Failure::TooSlow))))
        );
        assert_eq!(web.hears(WebNumber(5), Err(Failure::Lost)), None);
        assert_eq!(
            web.forgets(1, Number(0)),
            Some(Order::ForgetWeb(WebNumber(1)))
        );
        assert_eq!(goes(web.go_on(rank)), [3, 4]);
    }
}
