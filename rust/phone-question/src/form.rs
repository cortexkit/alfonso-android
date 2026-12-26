//! A form: its questions, and which answers they take.

use std::{collections::HashSet, sync::Arc};

use serde_json::Value;

use crate::{
    answer::{Given, own_words},
    events::DecimalMark,
    limits::{LONG_TEXT, OWN, TEXT},
    page::{ChosenBy, Problem, RecordedAnswer, RecordedItem, Round},
    record::{list, number, text, whole},
};

/// The questions that wait now, and the rounds that were answered before.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Form {
    pub round: i64,
    pub questions: Vec<Asked>,
}

/// One question of a form.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Asked {
    /// It goes back letter for letter.
    pub id: String,
    pub title: Arc<str>,
    pub subtitle: Option<Arc<str>>,
    pub kind: Kind,
    pub recommended: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    One(Vec<Choice>),
    Several(Vec<Choice>),
    Text {
        limit: usize,
    },
    Number(Numbers),
    /// A kind that this version doesn't know.
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub id: String,
    pub label: Arc<str>,
    pub detail: Option<Arc<str>>,
}

/// Which numbers a question takes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Numbers {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub is_whole: bool,
    pub unit: Option<Arc<str>>,
}

/// What stands in the fields of one question.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Stands {
    /// Options and, if they are wanted, the person's own words.
    Options {
        chosen: Vec<String>,
        own: Option<String>,
    },
    Text(String),
    /// There is no field.
    Nothing,
}

impl Form {
    /// The round that waits. `None` if a part of it can't be read: a form is answered as a whole, so without one question
    /// the others can't be sent either.
    pub fn read(record: &Value) -> Option<Self> {
        let rounds = list(record, "rounds");
        let waits = match record.get("round") {
            None | Some(Value::Null) => rounds.last()?,
            Some(_) => {
                let current = whole(record, "round")?;
                rounds
                    .iter()
                    .find(|round| whole(round, "round") == Some(current))?
            }
        };
        let questions = waits.get("questions")?.as_array()?;
        let questions: Vec<Asked> = questions.iter().map(Asked::read).collect::<Option<_>>()?;
        let mut ids = HashSet::new();
        // Two questions with one id couldn't be told apart in the answer.
        let are_told_apart = questions.iter().all(|asked| ids.insert(asked.id.as_str()));
        (are_told_apart && !questions.is_empty()).then_some(Self {
            round: whole(waits, "round")?,
            questions,
        })
    }

    pub fn find(&self, id: &str) -> Option<&Asked> {
        self.questions.iter().find(|asked| asked.id == id)
    }
}

/// The recorded answers of the rounds that `wanted` names, the oldest first. A question that can't be read is left out:
/// here nothing is answered any more.
pub(crate) fn rounds(
    record: &Value,
    mark: DecimalMark,
    wanted: impl Fn(i64) -> bool,
) -> Vec<Round> {
    let round = |round: &Value| {
        let number = whole(round, "round").filter(|number| wanted(*number))?;
        let answers = round.get("answers");
        let item = |asked: Asked| {
            let entry = answers.and_then(|answers| answers.get(&asked.id));
            let value = entry.and_then(|entry| entry.get("value"));
            RecordedItem {
                title: asked.title.clone(),
                answer: value.map(|value| asked.recorded(value, mark)),
                by: entry.and_then(|entry| text(entry, "source")).map(|source| {
                    match source.as_str() {
                        "person" => ChosenBy::Person,
                        "recommended" => ChosenBy::Recommended,
                        _ => ChosenBy::Other(source),
                    }
                }),
            }
        };
        let questions = list(round, "questions").iter().filter_map(Asked::read);
        Some(Round {
            round: number,
            items: questions.map(item).collect(),
        })
    };
    let mut rounds: Vec<Round> = list(record, "rounds").iter().filter_map(round).collect();
    rounds.sort_by_key(|round| round.round);
    rounds
}

impl Asked {
    fn read(from: &Value) -> Option<Self> {
        let options = || -> Option<Vec<Choice>> {
            let option = |option: &Value| {
                Some(Choice {
                    id: option.get("id")?.as_str()?.to_owned(),
                    label: text(option, "label")?.into(),
                    detail: text(option, "detail").map(Into::into),
                })
            };
            from.get("options")?
                .as_array()?
                .iter()
                .map(option)
                .collect()
        };
        let kind = match from.get("kind")?.as_str()? {
            "single" => Kind::One(options()?),
            "multi" => Kind::Several(options()?),
            "text" => Kind::Text { limit: TEXT },
            "long_text" => Kind::Text { limit: LONG_TEXT },
            "number" => Kind::Number(Numbers {
                min: number(from, "min"),
                max: number(from, "max"),
                step: number(from, "step").filter(|step| *step > 0.0),
                is_whole: from.get("integer").and_then(Value::as_bool) == Some(true),
                unit: text(from, "unit").map(Into::into),
            }),
            _ => Kind::Unknown,
        };
        let id = from.get("id")?.as_str()?;
        (!id.is_empty()).then_some(Self {
            id: id.to_owned(),
            title: text(from, "title")?.into(),
            subtitle: text(from, "subtitle").map(Into::into),
            kind,
            recommended: from.get("recommended").cloned().unwrap_or(Value::Null),
        })
    }

    pub fn options(&self) -> &[Choice] {
        match &self.kind {
            Kind::One(options) | Kind::Several(options) => options,
            _ => &[],
        }
    }

    /// What stands in the fields before the person has touched them: what the Fonso recommends.
    pub fn recommendation(&self, mark: DecimalMark) -> Stands {
        let is_option = |id: &str| self.options().iter().any(|option| option.id == id);
        match &self.kind {
            Kind::One(_) => Stands::Options {
                chosen: (self.recommended.as_str().into_iter())
                    .filter(|id| is_option(id))
                    .map(str::to_owned)
                    .collect(),
                own: None,
            },
            Kind::Several(_) => {
                let ids = self.recommended.as_array().into_iter().flatten();
                Stands::Options {
                    chosen: (ids.filter_map(Value::as_str))
                        .filter(|id| is_option(id))
                        .map(str::to_owned)
                        .collect(),
                    own: None,
                }
            }
            Kind::Text { .. } => {
                Stands::Text(self.recommended.as_str().unwrap_or_default().to_owned())
            }
            Kind::Number(_) => {
                let number = self.recommended.as_f64();
                Stands::Text(number.map_or_else(String::new, |number| written(number, mark)))
            }
            Kind::Unknown => Stands::Nothing,
        }
    }

    /// The answer that goes out, `None` for a kind that this version leaves to the recommendation, or why there's none yet.
    pub fn judge(&self, stands: &Stands) -> Result<Option<Given>, Problem> {
        match (&self.kind, stands) {
            (Kind::One(_) | Kind::Several(_), Stands::Options { chosen, own }) => {
                let own = own.as_deref().map(own_answer).transpose()?;
                if let Kind::Several(options) = &self.kind {
                    let ids = options.iter().map(|option| &option.id);
                    return Ok(Some(Given::Several {
                        options: ids.filter(|id| chosen.contains(id)).cloned().collect(),
                        own,
                    }));
                }
                if let Some(own) = own {
                    return Ok(Some(Given::Own(own)));
                }
                let chosen = chosen.first().ok_or(Problem::ChooseOne)?;
                Ok(Some(Given::Option(chosen.clone())))
            }
            (Kind::Text { limit }, Stands::Text(text)) => {
                let text = text.trim();
                if text.chars().count() > *limit {
                    return Err(Problem::TooLong { limit: *limit });
                }
                Ok(Some(Given::Text(text.to_owned())))
            }
            (Kind::Number(numbers), Stands::Text(text)) => {
                let number = read(text).ok_or(Problem::NotANumber)?;
                numbers.judge(number)?;
                Ok(Some(Given::Number(number)))
            }
            _ => Ok(None),
        }
    }

    /// The number one step further from what is typed. Without a readable number it begins at the recommended one.
    pub fn stepped(&self, typed: &str, up: bool) -> Option<f64> {
        let Kind::Number(numbers) = &self.kind else {
            return None;
        };
        numbers.stepped(read(typed).or_else(|| self.recommended.as_f64()), up)
    }

    /// What the computer's word for a refused answer means here.
    pub fn refused(&self, reason: String) -> Problem {
        let numbers = match &self.kind {
            Kind::Number(numbers) => numbers.clone(),
            _ => Numbers::default(),
        };
        let is_choice = matches!(self.kind, Kind::One(_) | Kind::Several(_));
        match reason.as_str() {
            "not_an_option" => Problem::NotAnOption,
            "out_of_range" => numbers.out_of_range(),
            "off_step" => numbers.off_step().unwrap_or(Problem::NotWhole),
            "too_long" => Problem::TooLong {
                limit: match self.kind {
                    Kind::Text { limit } => limit,
                    _ => TEXT,
                },
            },
            "own_answer_empty" => Problem::OwnEmpty,
            "own_answer_too_long" => Problem::OwnTooLong { limit: OWN },
            "own_answer_repeated" => Problem::OwnRepeated,
            // A computer from before the answers in one's own words takes them for something broken.
            "wrong_type" if is_choice => Problem::OwnNotTaken,
            _ => Problem::Refused(reason),
        }
    }

    fn recorded(&self, value: &Value, mark: DecimalMark) -> RecordedAnswer {
        let label = |id: &str| -> Arc<str> {
            let option = self.options().iter().find(|option| option.id == id);
            option.map_or_else(|| id.into(), |option| option.label.clone())
        };
        let other = || RecordedAnswer::Other(value.to_string());
        match &self.kind {
            Kind::One(_) => match (value.as_str(), own_words(value)) {
                (Some(id), _) => RecordedAnswer::Options {
                    labels: vec![label(id)],
                    own: None,
                },
                (None, Some(own)) => RecordedAnswer::Options {
                    labels: Vec::new(),
                    own: Some(own.into()),
                },
                (None, None) => other(),
            },
            Kind::Several(_) => match value.as_array() {
                Some(values) => RecordedAnswer::Options {
                    labels: values.iter().filter_map(Value::as_str).map(label).collect(),
                    own: values.iter().find_map(own_words).map(Into::into),
                },
                None => other(),
            },
            Kind::Text { .. } => value
                .as_str()
                .map_or_else(other, |text| RecordedAnswer::Text(text.into())),
            Kind::Number(numbers) => {
                value
                    .as_f64()
                    .map_or_else(other, |number| RecordedAnswer::Number {
                        number: written(number, mark).into(),
                        unit: numbers.unit.clone(),
                    })
            }
            Kind::Unknown => other(),
        }
    }

    /// The recommendation of a kind that this version doesn't know, as text.
    pub fn as_text(&self) -> Arc<str> {
        match &self.recommended {
            Value::String(text) => text.as_str().into(),
            Value::Null => "".into(),
            other => other.to_string().into(),
        }
    }
}

fn own_answer(text: &str) -> Result<String, Problem> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Problem::OwnEmpty);
    }
    if text.chars().count() > OWN {
        return Err(Problem::OwnTooLong { limit: OWN });
    }
    Ok(text.to_owned())
}

impl Numbers {
    fn judge(&self, number: f64) -> Result<(), Problem> {
        let is_below = self.min.is_some_and(|min| number < min);
        if is_below || self.max.is_some_and(|max| number > max) {
            return Err(self.out_of_range());
        }
        if self.is_whole && number.fract() != 0.0 {
            return Err(Problem::NotWhole);
        }
        if let Some(step) = self.step {
            let steps = (number - self.start()) / step;
            if (steps - steps.round()).abs() > CLOSE {
                return Err(self.off_step().unwrap_or(Problem::NotANumber));
            }
        }
        Ok(())
    }

    fn out_of_range(&self) -> Problem {
        Problem::OutOfRange {
            min: self.min,
            max: self.max,
        }
    }

    fn off_step(&self) -> Option<Problem> {
        let from = self.start();
        self.step.map(|step| Problem::OffStep { step, from })
    }

    /// Where the steps are counted from.
    fn start(&self) -> f64 {
        self.min.unwrap_or(0.0)
    }

    /// The number one step further, on the steps and within the limits. `None` if there are no steps or no way further.
    pub fn stepped(&self, from: Option<f64>, up: bool) -> Option<f64> {
        let step = self.step.or(self.is_whole.then_some(1.0))?;
        let from = from.unwrap_or(self.start());
        let steps = ((from - self.start()) / step).round() + if up { 1.0 } else { -1.0 };
        let next = rounded(self.start() + steps * step, step, self.start());
        let last = |limit: f64| {
            // The highest step may lie below the highest number.
            let steps = ((limit - self.start()) / step + CLOSE).floor();
            rounded(self.start() + steps * step, step, self.start())
        };
        let next = self.max.map_or(next, |max| next.min(last(max)));
        let next = self.min.map_or(next, |min| next.max(min));
        let is_further = if up { next > from } else { next < from };
        (is_further && next.is_finite()).then_some(next)
    }
}

/// How far a number may be from a step, in steps, because 0.1 has no exact form.
const CLOSE: f64 = 1e-9;

/// Without the dust that adding up steps leaves, such as 0.30000000000000004.
fn rounded(number: f64, step: f64, start: f64) -> f64 {
    let digits = decimals(step).max(decimals(start));
    format!("{number:.digits$}").parse().unwrap_or(number)
}

fn decimals(number: f64) -> usize {
    let text = number.abs().to_string();
    text.split_once('.')
        .map_or(0, |(_, decimals)| decimals.len())
}

/// A number as the person writes it, without marks between the thousands: they read as another number elsewhere.
pub(crate) fn written(number: f64, mark: DecimalMark) -> String {
    let text = number.to_string();
    match mark {
        DecimalMark::Point => text,
        DecimalMark::Comma => text.replace('.', ","),
    }
}

/// A typed number. People type either mark whatever their phone says, so a single one of both is read as the decimal one.
pub(crate) fn read(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".").replace('\u{2212}', "-");
    let digits = text.strip_prefix(['-', '+']).unwrap_or(&text);
    let is_plain = (digits.chars()).all(|sign| sign.is_ascii_digit() || sign == '.');
    if !is_plain || digits.matches('.').count() > 1 {
        return None;
    }
    text.parse().ok().filter(|number: &f64| number.is_finite())
}
