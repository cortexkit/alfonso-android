//! What a page says, in a few lines that a person can compare.

use std::fmt::Write as _;

use phone_commands::{Card, Ended, Fact, Field, Page, Summary, Tone};

pub fn page(page: &Page) -> String {
    let mut said = String::new();
    for row in &page.list {
        let _ = writeln!(
            said,
            "list: {} [{}/{}]",
            row.title, row.key.service, row.key.id
        );
    }
    if let Some(card) = &page.card {
        said += &card_of(card);
    }
    if let Some(end) = &page.end {
        said += &end_of(end);
    }
    if let Some(run) = &page.open_run {
        let _ = writeln!(said, "open run: {}", run.title);
    }
    if let Some(its) = &page.summary {
        let _ = writeln!(said, "line: {}", summary(its));
    }
    said
}

fn card_of(card: &Card) -> String {
    let mut said = format!("card: {}\n", card.title);
    for row in &card.rows {
        let field = match &row.field {
            Field::Choice { options, chosen } => {
                let labels: Vec<_> = options.iter().map(|option| &option.label[..]).collect();
                format!("Choice({:?} of {})", chosen, labels.join(", "))
            }
            // The type itself never shows what somebody has typed.
            Field::Text(text) => format!("Text({text:?})"),
            Field::Number(text) => format!("Number({text:?})"),
            Field::Fonso(name) => format!("Fonso({name:?})"),
            Field::Switch(is_on) => format!("Switch({is_on})"),
            Field::Fixed => "Fixed".to_owned(),
        };
        let mark = if row.is_not_taken { ", not taken" } else { "" };
        let _ = writeln!(said, "  value {}: {field}{mark}", row.label);
    }
    let _ = writeln!(said, "  preview: {:?}", card.preview.state);
    if let Some(shown) = &card.preview.shown {
        if !shown.is_possible {
            let _ = writeln!(said, "  can't run: {:?}", shown.reason);
        }
        if let Some(effect) = &shown.effect {
            let _ = writeln!(said, "  effect: {effect}");
        }
        for its in &shown.facts {
            let _ = writeln!(said, "  {}", fact(its));
        }
        if let Some(figure) = &shown.figure {
            let _ = writeln!(
                said,
                "  figure: {}, was {:?}",
                fact(&figure.then),
                figure.was
            );
        }
        if let Some(table) = &shown.table {
            let _ = writeln!(said, "  table: {}", table.columns.join(" | "));
            for row in &table.rows {
                let cells: Vec<_> = row.cells.iter().map(value).collect();
                let _ = writeln!(said, "    {}: {}", row.label, cells.join(" | "));
            }
        }
    }
    let _ = match card.run {
        Some(run) => writeln!(said, "  run: {:?}, on: {}", run.press, run.is_on),
        None => writeln!(said, "  no run"),
    };
    if let Some(doing) = &card.doing {
        let _ = writeln!(said, "  doing: {doing:?}");
    }
    if let Some(notice) = &card.notice {
        let _ = writeln!(said, "  notice: {notice:?}");
    }
    said
}

pub fn end_of(end: &Ended) -> String {
    let mut said = format!("end: {:?} of {}\n", end.how, end.title);
    for its in &end.facts {
        let _ = writeln!(said, "  {}", fact(its));
    }
    if let Some(opens) = &end.opens {
        let _ = writeln!(said, "  opens {:?} {}", opens.kind, opens.id);
    }
    said
}

fn fact(fact: &Fact) -> String {
    format!("{}: {}", fact.label, value(fact))
}

fn value(fact: &Fact) -> String {
    let text = fact.text.as_deref().unwrap_or("—");
    match fact.tone {
        Tone::Neutral => text.to_owned(),
        tone => format!("{text} ({tone:?})"),
    }
}

pub fn summary(summary: &Summary) -> String {
    let number = |name: &str, number: Option<u64>| match number {
        Some(number) => format!(", {name} {number}"),
        None => String::new(),
    };
    format!(
        "{:?}{}{}{}{}{}",
        summary.step,
        number("total", summary.total),
        number("done", summary.done),
        number("runs", summary.runs),
        number("waiting", summary.waiting),
        summary
            .started
            .map(|at| format!(", since {at}"))
            .unwrap_or_default(),
    )
}
