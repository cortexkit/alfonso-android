//! What a computer's Model Catalog says about the plans of a provider, and whether that still counts.
//!
//! The catalog stands under a trust that can be withdrawn. Each answer names the trust that it was given under, and one that
//! names none proves nothing: the computer hasn't checked its catalog yet, as in the first seconds of a new one. **A plan is
//! only saved while the plans that the person has seen are still served under the same trust.** Readings can overtake each
//! other, so each has a number, and an answer that is older than what is known changes nothing.

use std::{collections::HashMap, sync::Arc};

use serde_json::value::RawValue;

use crate::{
    json::{Members, Unexpected},
    limits,
    rows::Price,
    words::readable,
};

/// The code with which a catalog says that its list isn't trusted any more. Any other only says that it can't answer now.
pub(crate) const WITHDRAWN: &str = "catalog_withdrawn";

/// The code with which it says that it knows no plan of this provider.
pub(crate) const NO_PLANS: &str = "no_coverage";

/// No currency has more digits behind the point, and ten to this power still fits into a number.
const MOST_DIGITS: u32 = 18;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Offered {
    pub tier: Arc<str>,
    pub name: Option<Arc<str>>,
    pub price: Option<Price>,
}

/// What an answer to `plan.prices` says about one provider.
#[derive(Debug, Default)]
pub(crate) struct Prices {
    trust: Option<Arc<str>>,
    provider_name: Option<Arc<str>>,
    plans: Vec<Offered>,
}

/// Reads an answer to `plan.prices`, or the code of its refusal. A refusal comes bare or as `error`.
pub(crate) fn read_prices(
    body: &[u8],
    provider: &str,
) -> Result<Result<Prices, String>, Unexpected> {
    let members = Members::of_answer(body)?;
    let error = members.object("error");
    if let Some(code) = error.as_ref().unwrap_or(&members).text("code")
        && !members.has("prices")
    {
        return Ok(Err(code));
    }
    let rows =
        (members.list("prices")).ok_or_else(|| Unexpected::new("the list `prices` is missing"))?;
    let trust = members.id("trust_id");
    if members.has("trust_id") && trust.is_none() {
        return Err(Unexpected::new("`trust_id` can't be read"));
    }
    let mut prices = Prices {
        trust,
        ..Prices::default()
    };
    for raw in rows.into_iter().take(limits::PRICES) {
        prices.take(raw, provider);
    }
    Ok(Ok(prices))
}

impl Prices {
    /// Takes a row, if it can be read and is about this provider.
    fn take(&mut self, raw: &RawValue, provider: &str) -> Option<()> {
        let row = Members::of(raw)?;
        if *row.id("provider_id")? != *provider {
            return None;
        }
        let words = |member| Some(readable(&row.text(member)?, limits::NAME)?.into());
        self.provider_name = self.provider_name.take().or_else(|| words("provider_name"));
        let plan = Offered {
            tier: row.id("tier")?,
            name: words("name"),
            price: row.object("price").and_then(|price| {
                Some(Price {
                    currency: readable(&price.text("currency")?, limits::NAME)?.into(),
                    exponent: u32::try_from(price.number("exponent")?)
                        .ok()
                        .filter(|exponent| *exponent <= MOST_DIGITS)?,
                    minor_units: price.number("minor_units")?,
                    period: (price.text("period"))
                        .and_then(|period| readable(&period, limits::NAME))
                        .map(Into::into),
                })
            }),
        };
        // Without a price and a name it's only a word of an interface, and no plan that somebody has.
        let has_price = !matches!(
            row.get("price"),
            crate::json::Member::Absent | crate::json::Member::Null
        );
        let is_new = self.plans.iter().all(|other| other.tier != plan.tier);
        if is_new && (has_price || plan.name.is_some()) {
            self.plans.push(plan);
        }
        Some(())
    }
}

/// The plans that a sheet was opened with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Draft {
    pub provider: Arc<str>,
    pub plans: Arc<[Offered]>,
    /// The number under which these plans came. Other plans, another trust or a withdrawal give another one.
    since: u64,
}

#[derive(Debug)]
struct Known {
    plans: Arc<[Offered]>,
    name: Option<Arc<str>>,
    since: u64,
    /// The newest reading that was accepted.
    read: u64,
}

/// What is known of one computer's catalog.
#[derive(Debug, Default)]
pub(crate) struct Book {
    trust: Option<Arc<str>>,
    pub withdrawn: bool,
    /// The newest reading that has decided about the trust.
    applied: u64,
    /// The readings up to this one were asked before the last withdrawal was known. Their prices can be older than it.
    withdrawn_through: u64,
    known: HashMap<Arc<str>, Known>,
}

impl Book {
    pub(crate) fn accept(&mut self, prices: Prices, provider: &Arc<str>, read: u64) {
        if read <= self.withdrawn_through || prices.trust.is_none() {
            return;
        }
        if self.withdrawn || prices.trust != self.trust {
            if read <= self.applied {
                return;
            }
            self.known.clear();
            self.withdrawn = false;
            self.trust = prices.trust;
        } else if self
            .known
            .get(provider)
            .is_some_and(|known| read <= known.read)
        {
            return;
        }
        self.applied = self.applied.max(read);
        self.put(provider, prices.plans, prices.provider_name, read);
    }

    /// The catalog has said that it knows no plan of this provider.
    pub(crate) fn has_none(&mut self, provider: &Arc<str>, read: u64) {
        let is_old = self
            .known
            .get(provider)
            .is_some_and(|known| read <= known.read);
        if !self.withdrawn && read > self.withdrawn_through && !is_old {
            self.put(provider, Vec::new(), None, read);
        }
    }

    fn put(&mut self, provider: &Arc<str>, plans: Vec<Offered>, name: Option<Arc<str>>, read: u64) {
        let before = self.known.get(provider);
        let same = before.filter(|before| *before.plans == *plans);
        let known = Known {
            since: same.map_or(read, |same| same.since),
            plans: same.map_or_else(|| plans.into(), |same| same.plans.clone()),
            name,
            read,
        };
        self.known.insert(provider.clone(), known);
    }

    /// `last` is the number of the newest reading that was asked for.
    pub(crate) fn withdraw(&mut self, read: u64, last: u64) {
        if read <= self.withdrawn_through || read <= self.applied {
            return;
        }
        self.known.clear();
        self.trust = None;
        self.withdrawn = true;
        self.applied = last;
        self.withdrawn_through = last;
    }

    /// `None` if there's nothing to choose from.
    pub(crate) fn draft(&self, provider: &str) -> Option<Draft> {
        let (provider, known) = self.known.get_key_value(provider)?;
        (!known.plans.is_empty()).then(|| Draft {
            provider: provider.clone(),
            plans: known.plans.clone(),
            since: known.since,
        })
    }

    pub(crate) fn holds(&self, draft: &Draft) -> bool {
        (self.known.get(&draft.provider)).is_some_and(|known| known.since == draft.since)
    }

    /// Whether an answer of this reading or of a later one counts.
    pub(crate) fn was_read(&self, provider: &str, since: u64) -> bool {
        self.known
            .get(provider)
            .is_some_and(|known| known.read >= since)
    }

    pub(crate) fn is_known(&self, provider: &str) -> bool {
        self.known.contains_key(provider)
    }

    pub(crate) fn name(&self, provider: &str) -> Option<&Arc<str>> {
        self.known.get(provider)?.name.as_ref()
    }
}
