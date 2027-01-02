//! Names, and the rows of the list.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::choice::Choice;
use crate::events::Name;
use crate::models::Listed;
use crate::page::{Apart, EffortChip, Provider, Row, Speed, SpeedChip, capitalized};
use crate::search::plain;

/// The efforts that this version knows, from none to the most.
const EFFORTS: [&str; 7] = ["none", "minimal", "low", "medium", "high", "xhigh", "max"];

/// How the catalog calls a model in one word.
pub(crate) fn id(provider: &str, model: &str) -> Arc<str> {
    format!("{provider}/{model}").into()
}

/// Everything that the catalog has said so far. A model is called the same on every computer.
#[derive(Debug, Default)]
pub(crate) struct Names(BTreeMap<Arc<str>, Name>);

impl Names {
    pub fn hears(&mut self, names: Vec<Name>) {
        let names = names.into_iter().map(|name| (name.id.clone(), name));
        self.0.extend(names);
    }

    pub fn has(&self, id: &str) -> bool {
        self.0.contains_key(id)
    }

    pub fn model(&self, provider: &str, model: &str) -> Arc<str> {
        let id = id(provider, model);
        self.0.get(&id).map_or(id, |its| its.name.clone())
    }

    /// A model by its id, with the effort that the id may name.
    pub fn whole(&self, id: &Arc<str>) -> Arc<str> {
        match self.0.get(id) {
            None => id.clone(),
            Some(its) => match &its.variant {
                Some(variant) => format!("{} ({variant})", its.name).into(),
                None => its.name.clone(),
            },
        }
    }

    pub fn provider(&self, provider: &Arc<str>, model: &str) -> Provider {
        let its = self.0.get(&id(provider, model));
        let name = its.and_then(|its| its.provider.clone());
        Provider {
            id: provider.clone(),
            is_named: name.is_some(),
            name: name.unwrap_or_else(|| capitalized(provider).into()),
        }
    }
}

/// All rows of a list. `current` is the choice that is checked. Without `with_speeds`, a choice has no way to say one.
pub(crate) fn rows(
    models: &[Listed],
    names: &Names,
    current: Option<&Choice>,
    with_speeds: bool,
) -> Vec<Row> {
    let shown: Vec<_> = (models.iter())
        .map(|its| names.model(&its.provider, &its.model))
        .collect();
    let mut called: HashMap<&str, usize> = HashMap::new();
    for name in &shown {
        *called.entry(name).or_default() += 1;
    }
    let rows = models.iter().zip(&shown).map(|(its, name)| {
        let current = current.filter(|current| current.is_model(&its.provider, &its.model));
        let is_shared = called.get(&**name).is_some_and(|times| *times > 1);
        let apart = Apart {
            provider: is_shared.then(|| names.provider(&its.provider, &its.model)),
            per_token: its.per_token,
        };
        Row {
            provider: its.provider.clone(),
            model: its.model.clone(),
            name: name.clone(),
            apart: Some(apart).filter(|its| its.provider.is_some() || its.per_token),
            is_current: current.is_some(),
            efforts: efforts(its, current),
            speeds: match with_speeds {
                true => speeds(its, current),
                false => Vec::new(),
            },
        }
    });
    rows.collect()
}

/// The rows that the search finds, by the shown name, by who offers the model, and by the id of that one.
pub(crate) fn found(rows: Vec<Row>, names: &Names, search: &str) -> Vec<Row> {
    let wanted = plain(search.trim());
    if wanted.is_empty() {
        return rows;
    }
    let has = |text: &str| plain(text).contains(&wanted);
    let is_found = |row: &Row| {
        has(&row.name) || has(&row.provider) || has(&names.provider(&row.provider, &row.model).name)
    };
    rows.into_iter().filter(is_found).collect()
}

fn efforts(its: &Listed, current: Option<&Choice>) -> Vec<EffortChip> {
    let place = |effort: &Arc<str>| {
        let known = EFFORTS.iter().position(|known| **known == **effort);
        known.unwrap_or(EFFORTS.len())
    };
    let mut all: Vec<_> = its.variants.iter().collect();
    all.sort_by_key(|effort| place(effort));
    let chosen = current.and_then(|current| current.variant.as_ref());
    let chips = all.into_iter().map(|effort| EffortChip {
        effort: effort.clone(),
        is_default: its.default_variant.as_ref() == Some(effort),
        is_chosen: chosen == Some(effort),
    });
    chips.collect()
}

fn speeds(its: &Listed, current: Option<&Choice>) -> Vec<SpeedChip> {
    let mut all: Vec<_> = its
        .service_tiers
        .iter()
        .map(|word| Speed::of(word))
        .collect();
    all.sort_by_key(Speed::place);
    if all == [Speed::Standard] {
        return Vec::new();
    }
    let chosen = current.map(Choice::speed);
    let chips = all.into_iter().map(|speed| SpeedChip {
        is_chosen: chosen == Some(speed.word()),
        speed,
    });
    chips.collect()
}
