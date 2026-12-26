//! The values of a card: what the person has put in, what of it goes out, and what isn't taken.

use std::collections::BTreeMap;

use serde_json::{Number, Value};

use crate::events::Given;
use crate::page::{ChoiceOption, Field, Row};
use crate::wire::{Arg, ArgKind, Args, LONGEST_TEXT, is_a_fonso};

/// What the person has changed since the card was opened.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Values {
    given: BTreeMap<String, Given>,
    /// The service has refused this value. It holds until it's changed.
    refused: Option<String>,
}

/// What one value is for a request.
enum Resolved {
    /// It isn't sent, so the service takes its own default.
    Default,
    Changed(Value),
    /// The service needs it, and nothing is there.
    Missing,
    NotTaken,
}

impl Values {
    /// Says whether it's another value now.
    pub fn set(&mut self, args: &[Arg], key: &str, given: Given) -> bool {
        let Some(arg) = args.iter().find(|arg| arg.key == key) else {
            return false;
        };
        let fits = matches!(
            (&arg.kind, &given),
            (
                ArgKind::Text(_) | ArgKind::Number(_) | ArgKind::Fonso(_),
                Given::Text(_)
            ) | (ArgKind::Choice(..), Given::Choice(_))
                | (ArgKind::Switch(_), Given::Switch(_))
        );
        if !fits || self.shown(arg).as_ref() == Some(&given) {
            return false;
        }
        self.given.insert(key.to_owned(), given);
        self.refused.take_if(|refused| refused == key);
        true
    }

    /// The service doesn't take this value. Says whether the card has it.
    pub fn refuse(&mut self, args: &[Arg], key: &str) -> bool {
        let is_there = args.iter().any(|arg| arg.key == key);
        if is_there {
            self.refused = Some(key.to_owned());
        }
        is_there
    }

    /// What goes out: only the changed ones. `None` as long as one is missing or isn't taken.
    pub fn args(&self, args: &[Arg], decimal: char) -> Option<Args> {
        if self.refused.is_some() {
            return None;
        }
        let mut changed = Args::new();
        for arg in args {
            match self.resolve(arg, decimal) {
                Resolved::Default => {}
                Resolved::Changed(value) => {
                    changed.insert(arg.key.clone(), value);
                }
                Resolved::Missing | Resolved::NotTaken => return None,
            }
        }
        Some(changed)
    }

    pub fn rows(&self, args: &[Arg], decimal: char) -> Vec<Row> {
        let row = |arg: &Arg| Row {
            key: arg.key.clone(),
            label: arg.label.clone(),
            field: self.field(arg, decimal),
            is_not_taken: self.refused.as_ref() == Some(&arg.key)
                || matches!(self.resolve(arg, decimal), Resolved::NotTaken),
        };
        args.iter().map(row).collect()
    }

    /// What stands there, if it was given or has a default.
    fn shown(&self, arg: &Arg) -> Option<Given> {
        let given = self.given.get(&arg.key).cloned();
        given.or_else(|| match &arg.kind {
            ArgKind::Text(text) | ArgKind::Fonso(text) => text.clone().map(Given::Text),
            ArgKind::Choice(_, chosen) => chosen.clone().map(Given::Choice),
            // One without a default shows "off", and what it shows is sent.
            ArgKind::Switch(is_on) => Some(Given::Switch(is_on.unwrap_or_default())),
            // It's shown in the digits of this phone's language, which isn't what the person has typed.
            ArgKind::Number(_) | ArgKind::Fixed => None,
        })
    }

    fn field(&self, arg: &Arg, decimal: char) -> Field {
        let shown = self.shown(arg);
        let text = || match &shown {
            Some(Given::Text(text)) => text.clone(),
            _ => String::new(),
        };
        match &arg.kind {
            ArgKind::Text(_) => Field::Text(text()),
            ArgKind::Fonso(_) => Field::Fonso(text()),
            ArgKind::Number(default) => Field::Number(match (&shown, default) {
                (None, Some(number)) => written(number, decimal),
                _ => text(),
            }),
            ArgKind::Choice(options, _) => Field::Choice {
                options: (options.iter())
                    .map(|(value, label)| ChoiceOption {
                        value: value.clone(),
                        label: label.clone(),
                    })
                    .collect(),
                chosen: match shown {
                    Some(Given::Choice(chosen)) => Some(chosen),
                    _ => None,
                },
            },
            ArgKind::Switch(_) => Field::Switch(shown == Some(Given::Switch(true))),
            ArgKind::Fixed => Field::Fixed,
        }
    }

    fn resolve(&self, arg: &Arg, decimal: char) -> Resolved {
        let changed = |value: Value, is_default: bool| match is_default {
            true => Resolved::Default,
            false => Resolved::Changed(value),
        };
        let shown = self.shown(arg);
        match (&arg.kind, shown) {
            (ArgKind::Fixed, _) => Resolved::Default,
            (ArgKind::Number(Some(_)), None) => Resolved::Default,
            (_, None) => Resolved::Missing,
            (ArgKind::Text(default), Some(Given::Text(text))) => {
                if text.chars().count() > LONGEST_TEXT {
                    return Resolved::NotTaken;
                }
                let is_default = default.as_ref() == Some(&text);
                changed(text.into(), is_default)
            }
            (ArgKind::Fonso(default), Some(Given::Text(name))) => {
                if name.is_empty() {
                    return Resolved::Missing;
                } else if !is_a_fonso(&name) {
                    return Resolved::NotTaken;
                }
                let is_default = default.as_ref() == Some(&name);
                changed(name.into(), is_default)
            }
            (ArgKind::Number(default), Some(Given::Text(text))) => {
                if text.is_empty() {
                    return Resolved::Missing;
                }
                let Some(number) = read_number(&text, decimal) else {
                    return Resolved::NotTaken;
                };
                let is_default = default
                    .as_ref()
                    .is_some_and(|its| its.as_f64() == number.as_f64());
                changed(number.into(), is_default)
            }
            (ArgKind::Choice(options, default), Some(Given::Choice(chosen))) => {
                if !options.iter().any(|(value, _)| *value == chosen) {
                    return Resolved::NotTaken;
                }
                let is_default = default.as_ref() == Some(&chosen);
                changed(chosen.into(), is_default)
            }
            (ArgKind::Switch(default), Some(Given::Switch(is_on))) => {
                changed(is_on.into(), *default == Some(is_on))
            }
            (_, Some(_)) => Resolved::NotTaken,
        }
    }
}

/// The largest number up to which every whole one can be told from the next.
const LARGEST_WHOLE: f64 = 9_007_199_254_740_992.0;

/// Reads digits with an optional sign, decimals and an exponent. The keyboard of the phone has the decimal sign of its language.
fn read_number(text: &str, decimal: char) -> Option<Number> {
    let text = text.replace(decimal, ".");
    let digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    let unsigned = |text: &str| text.strip_prefix(['+', '-']).unwrap_or(text).to_owned();
    let (number, exponent) = match text.split_once(['e', 'E']) {
        Some((number, exponent)) => (unsigned(number), Some(unsigned(exponent))),
        None => (unsigned(&text), None),
    };
    let (whole, rest) = number.split_once('.').unwrap_or((&number, ""));
    let is_number = digits(whole) && digits(rest) && !(whole.is_empty() && rest.is_empty());
    let is_exponent = exponent.is_none_or(|exponent| !exponent.is_empty() && digits(&exponent));
    if !is_number || !is_exponent {
        return None;
    }
    // Rust's own reader would also take "inf" and "nan".
    let value: f64 = text.parse().ok()?;
    if value.fract() == 0.0 && value.abs() < LARGEST_WHOLE {
        // As the services write it: 20 and not 20.0.
        return Some((value as i64).into());
    }
    Number::from_f64(value)
}

fn written(number: &Number, decimal: char) -> String {
    let whole = number
        .as_f64()
        .filter(|value| value.fract() == 0.0 && value.abs() < LARGEST_WHOLE);
    match whole {
        Some(value) => (value as i64).to_string(),
        None => number.to_string().replace('.', &decimal.to_string()),
    }
}
