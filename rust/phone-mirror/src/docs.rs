//! Turns the comments of Rust into those of Kotlin: other links, `null` instead of `None`, and lines of the right length.

use std::fmt::Write as _;

use crate::kotlin_types::{WIDTH, package_name};
use crate::model::{Id, Model, Shape, camel};
use crate::source::ModuleName;

/// Writes the comment of a type or of something in it. Nothing for an empty one.
pub fn write(
    model: &Model,
    id: Id,
    module: &ModuleName,
    docs: &str,
    indent: &str,
    out: &mut String,
) {
    if docs.is_empty() {
        return;
    }
    // Where a link leads stands at the end of some comments, in a line of its own that only rustdoc reads.
    let docs = (docs.lines())
        .filter(|line| !(line.starts_with('[') && line.contains("]: ")))
        .collect::<Vec<_>>()
        .join("\n");
    let docs = with_links(model, id, module, docs.trim_end())
        .replace("`None`", "`null`")
        .replace("*/", "* /");
    let lines = wrapped(&docs, WIDTH - indent.len() - 3);
    if let [line] = lines.as_slice()
        && indent.len() + line.len() + 7 <= WIDTH
    {
        let _ = writeln!(out, "{indent}/** {line} */");
        return;
    }
    let _ = writeln!(out, "{indent}/**");
    for line in lines {
        let _ = writeln!(out, "{}", format!("{indent} * {line}").trim_end());
    }
    let _ = writeln!(out, "{indent} */");
}

/// Paragraphs are filled anew. Lists, tables and headings stay as they are.
fn wrapped(docs: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut paragraph = String::new();
    for line in docs.lines().chain([""]) {
        let is_text = !line.is_empty() && !line.starts_with(['|', '#']);
        let begins_item = line.starts_with("- ")
            || line.starts_with("* ")
            || line
                .split_once(". ")
                .is_some_and(|(number, _)| number.parse::<u8>().is_ok());
        if (!is_text || begins_item) && !paragraph.is_empty() {
            fill(&std::mem::take(&mut paragraph), width, &mut lines);
        }
        if is_text {
            if !paragraph.is_empty() {
                paragraph.push(' ');
            }
            paragraph.push_str(line.trim());
        } else {
            lines.push(line.to_owned());
        }
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

fn fill(paragraph: &str, width: usize, lines: &mut Vec<String>) {
    let further = if paragraph.starts_with("- ") {
        "  "
    } else {
        ""
    };
    let mut line = String::new();
    for word in paragraph.split_whitespace() {
        if !line.trim().is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::replace(&mut line, further.to_owned()));
        }
        if !line.trim().is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    lines.push(line);
}

/// Each `[text](target)` and `[text]` of Rust. What has no counterpart in Kotlin becomes its plain text.
fn with_links(model: &Model, id: Id, module: &ModuleName, docs: &str) -> String {
    let mut out = String::new();
    let mut rest = docs;
    while let Some(start) = rest.find('[') {
        out.push_str(&rest[..start]);
        let from = &rest[start..];
        // `[None]` in code, or a list like `[u8; 3]`, isn't a link.
        let Some(end) = from
            .find(']')
            .filter(|_| !is_in_code(&docs[..docs.len() - from.len()]))
        else {
            out.push('[');
            rest = &from[1..];
            continue;
        };
        let text = &from[1..end];
        let behind = &from[end + 1..];
        let (target, behind) = match behind
            .strip_prefix('(')
            .and_then(|inside| inside.split_once(')'))
        {
            Some((target, behind)) => (target, behind),
            None => (text, behind),
        };
        rest = behind;
        match link(model, id, module, target.trim_matches('`')) {
            // Words that lead somewhere stay the words of the sentence.
            Some(link) if target != text && !text.contains('`') => {
                let link = link
                    .trim_start_matches('[')
                    .split(']')
                    .next()
                    .unwrap_or_default();
                let _ = write!(out, "[{text}][{link}]");
            }
            Some(link) => out.push_str(&link),
            None => out.push_str(text),
        }
    }
    out.push_str(rest);
    out
}

fn is_in_code(before: &str) -> bool {
    before
        .lines()
        .last()
        .is_some_and(|line| line.matches('`').count() % 2 == 1)
}

fn link(model: &Model, from: Id, module: &ModuleName, target: &str) -> Option<String> {
    let mut way: Vec<String> = target
        .split("::")
        .map(|part| part.trim_end_matches("()").to_owned())
        .collect();
    let here = &model.types[from];
    let (id, rest) = if way[0] == "Self" {
        way.remove(0);
        (from, way)
    } else {
        model.named_in_docs(module, &way)?
    };
    let ty = &model.types[id];
    let mut name = ty.kotlin.clone();
    let has = |members: &[crate::model::Member], name: &str| {
        members.iter().any(|member| member.name == *name)
    };
    match (rest.as_slice(), &ty.shape) {
        ([], _) => {}
        ([member], Shape::Struct(members)) if has(members, member) => {
            let _ = write!(name, ".{}", camel(member));
        }
        ([variant], Shape::Words(variants) | Shape::Variants(variants))
            if variants.iter().any(|its| its.name == *variant) =>
        {
            let _ = write!(name, ".{variant}");
        }
        ([variant, member], Shape::Variants(variants))
            if variants
                .iter()
                .any(|its| its.name == *variant && has(&its.members, member)) =>
        {
            let _ = write!(name, ".{variant}.{}", camel(member));
        }
        _ => return None,
    }
    Some(if ty.package == here.package {
        format!("[{name}]")
    } else {
        format!("[{name}][{}.{name}]", package_name(ty.package))
    })
}
