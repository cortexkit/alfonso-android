//! Facts and tables of a service. The shared library words them, so that all three apps read the same.

use occipital_lang::{Tone, format_fact};
use phone_wire::Json;
use serde_json::{Map, Value};

use crate::json::Members;

/// One fact, ready to be shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    /// What it's about, in the words of the service.
    pub label: String,
    /// What it says. `None` if the shared library refuses the fact. Then a dash stands there, and never what has come.
    pub text: Option<String>,
    /// How it looks.
    pub tone: Tone,
    /// What it counts. `None` for a refused one.
    pub kind: Option<FactKind>,
}

/// What a fact counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactKind {
    /// Things.
    Count,
    /// Tokens.
    Tokens,
    /// The size of data.
    Bytes,
    /// A span of time.
    Duration,
    /// A part of a whole.
    Ratio,
    /// It's no number, but how something stands.
    State,
}

/// The one number that a command would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Figure {
    /// The number as it would be.
    pub then: Fact,
    /// The words for the number as it is now, if the service says it.
    pub was: Option<String>,
}

/// A table. Each row has one cell for each column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// The names of the columns, without the first one, where the rows have their names.
    pub columns: Vec<String>,
    /// The rows. A cell is a fact with its row's name.
    pub rows: Vec<TableRow>,
}

/// A row of a [`Table`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableRow {
    /// Its name.
    pub label: String,
    /// One for each column.
    pub cells: Vec<Fact>,
}

/// Reads the member `facts`.
pub(crate) fn read_facts(of: &Members) -> Vec<Fact> {
    let facts = of.list("facts").unwrap_or_default();
    let read = |raw: &Json| match serde_json::from_str(raw.get()) {
        Ok(fact) => worded(&fact),
        // For example a number that no computer can hold.
        Err(_) => {
            let label = Members::of(raw.get()).and_then(|fact| fact.text("label"));
            refused(label.unwrap_or_default())
        }
    };
    facts.into_iter().map(|raw| read(&raw.into())).collect()
}

fn worded(fact: &Value) -> Fact {
    let Ok(words) = format_fact(fact) else {
        let label = fact["label"].as_str().unwrap_or_default();
        return refused(label.to_owned());
    };
    let kind = match fact["unit"].as_str() {
        _ if fact["state"].is_string() => FactKind::State,
        Some("tokens") => FactKind::Tokens,
        Some("bytes") => FactKind::Bytes,
        Some("duration") => FactKind::Duration,
        Some("ratio") => FactKind::Ratio,
        _ => FactKind::Count,
    };
    Fact {
        label: words.label,
        text: Some(words.text),
        tone: words.tone,
        kind: Some(kind),
    }
}

fn refused(label: String) -> Fact {
    Fact {
        label,
        text: None,
        tone: Tone::Neutral,
        kind: None,
    }
}

/// Reads the member `figure`.
pub(crate) fn read_figure(of: &Members) -> Option<Figure> {
    let figure = of.members("figure")?;
    let label = figure.text("label")?;
    let unit = figure.text("unit").unwrap_or_else(|| "count".to_owned());
    let of_number = |name: &str| {
        let value: serde_json::Number = figure.get(name)?;
        let fact = [
            ("label", label.clone().into()),
            ("value", Value::Number(value)),
            ("unit", unit.clone().into()),
        ];
        let fact: Map<_, _> = fact
            .map(|(name, value)| (name.to_owned(), value))
            .into_iter()
            .collect();
        Some(worded(&fact.into()))
    };
    Some(Figure {
        then: of_number("value").unwrap_or_else(|| refused(label.clone())),
        was: of_number("was").and_then(|was| was.text),
    })
}

/// Reads the member `table`. A null is none.
pub(crate) fn read_table(of: &Members) -> Option<Table> {
    let table = of.members("table")?;
    let columns: Vec<String> = table.get("columns")?;
    let rows = table.list("rows")?;
    let row = |raw: Json| {
        let row = Members::of(raw.get())?;
        let label = row.text("label")?;
        let cells = row.list("cells").unwrap_or_default();
        let cells = if cells.len() == columns.len() {
            cells
                .into_iter()
                .map(|cell| read_cell(&cell.into(), &label))
                .collect()
        } else {
            // Nobody knows which cell belongs to which column, and a number under the wrong name is worse than none.
            columns.iter().map(|_| refused(label.clone())).collect()
        };
        Some(TableRow { label, cells })
    };
    let rows = rows.into_iter().filter_map(|raw| row(raw.into())).collect();
    Some(Table { columns, rows })
}

/// A cell is a fact without a label. It gets that of its row, because the shared library takes no fact without one.
fn read_cell(raw: &Json, label: &str) -> Fact {
    match serde_json::from_str(raw.get()) {
        Ok(Value::Object(mut cell)) if !cell.contains_key("label") => {
            cell.insert("label".to_owned(), label.into());
            worded(&cell.into())
        }
        _ => refused(label.to_owned()),
    }
}
