//! A template of a tool's maker: the check of its bytes, and what it makes of a call.

use std::sync::Arc;

use alfonso_chat::tool_display::View;
use occipital_lang::{
    CatalogVersion, CheckContext, Decimal, HostProjection, HostValues, Profile, Schema, ToolInputs,
    Tree, evaluate_template,
};
use occipital_registry::Template;
use occipital_registry::view::{check_notice_view, check_view, view as schema_of_view};
use serde_json::{Value, json};

use crate::facts::{Needs, Seen};

/// Which of a view's two templates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Side {
    Row,
    Page,
}

impl Side {
    fn name(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Page => "page",
        }
    }

    fn profile(self) -> Profile {
        match self {
            Self::Row => Profile::ToolRow,
            Self::Page => Profile::ToolPage,
        }
    }
}

/// The document of a template, whose bytes are those that its digest names.
#[derive(Debug)]
pub(crate) struct Document {
    template: Template,
    /// As it's kept.
    pub bytes: Arc<[u8]>,
}

impl Document {
    /// `None` if these bytes aren't the template with this digest.
    pub fn read(bytes: &[u8], digest: &str) -> Option<Self> {
        let template = Template::parse(bytes).ok()?;
        let bytes = template.to_canonical().ok()?;
        (occipital_registry::sha256_digest(&bytes) == digest).then(|| Self {
            template,
            bytes: bytes.into(),
        })
    }
}

/// A template that has passed all checks, for the calls of one view.
#[derive(Debug)]
pub(crate) struct Design {
    /// It draws what a module has sent, and not a call.
    is_notice: bool,
    source: String,
    dialect: String,
    profile: Profile,
    /// What the calls' records look like.
    schema: Schema,
    /// What it reads beside the call. A row reads nothing.
    pub needs: Needs,
}

impl Design {
    /// Checks a template as the computer does before it serves one. `None` if this version can't draw it: it's for another
    /// profile, catalog or dialect, or something in it is wrong.
    pub fn new(view: &View, is_notice: bool, side: Side, document: &Document) -> Option<Self> {
        let whole: Value = serde_json::from_slice(&document.bytes).ok()?;
        let record_schema = if is_notice {
            // A notice has no record beside its data.
            json!({ "name": "notice", "revision": 0, "fields": {} })
        } else {
            view.record_schema.clone()
        };
        let record_schema = serde_json::from_value(record_schema).ok()?;
        // Nobody sends the schema of the tool's arguments to an app. The computer has checked the template with it.
        let arguments = json!({});
        let check = if is_notice {
            check_notice_view
        } else {
            check_view
        };
        let reports = check(&json!({ side.name(): whole }), &record_schema, &arguments).ok()?;
        let has_passed = !reports.is_empty() && reports.iter().all(|report| report.passed());
        let source = &document.template.source;
        let needs = match side {
            Side::Row => Needs::default(),
            Side::Page => Needs {
                output: reads_of_view(source, "output"),
                detail: reads_of_view(source, "detail"),
                live: reads_of_view(source, "live"),
                reads: names_of_reads(&view.reads),
            },
        };
        has_passed.then(|| Self {
            is_notice,
            source: source.clone(),
            dialect: document.template.execution_dialect.clone(),
            profile: side.profile(),
            schema: schema_of_view(&record_schema, side.profile()),
            needs,
        })
    }

    /// What the template makes of a call. `None` if it can't, or if one of the library's limits has stopped it.
    pub fn tree(&self, seen: Seen) -> Option<Tree> {
        debug_assert_eq!(seen.profile, self.profile);
        if seen.is_notice != self.is_notice {
            return None;
        }
        let mut context = CheckContext::new(self.profile);
        context.catalog = CatalogVersion::Tool1_1;
        context.notice = self.is_notice;
        context.execution_dialect.clone_from(&self.dialect);
        context.tool = Some(ToolInputs {
            input: HostProjection {
                value: seen.input,
                schema: Schema::default(),
            },
            view: HostProjection {
                value: seen.view,
                schema: self.schema.clone(),
            },
            truncated: !seen.shortened.is_empty(),
            truncated_fields: seen.shortened,
        });
        let host = HostValues {
            // No address of a card opens by itself.
            network: false,
            now: Decimal::from_integer(seen.now.into()).ok()?,
            zone: seen.zone,
            ..HostValues::default()
        };
        let made = evaluate_template(self.source.as_bytes(), &context, &host).ok()?;
        made.tree.filter(|_| made.abort.is_none())
    }
}

/// What the view declares to be read for its page, each name once. One without a name is for the module alone, and no app asks for it.
fn names_of_reads(reads: &[Value]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for read in reads {
        let name = read.get("name").and_then(Value::as_str).unwrap_or_default();
        if !name.is_empty() && names.iter().all(|its| its != name) {
            names.push(name.to_owned());
        }
    }
    names
}

/// Whether a program reads this member of `view`. The library doesn't say it, so it's looked for in the text. Where that names `view` in any
/// other way, the member can be read, too: a question too many does no harm, and one that is missing would leave a hole in the page.
fn reads_of_view(source: &str, member: &str) -> bool {
    let is_in_a_name = |sign: char| sign.is_alphanumeric() || sign == '_';
    source.match_indices("view").any(|(at, view)| {
        let (before, after) = (&source[..at], &source[at + view.len()..]);
        if before.ends_with(|sign| is_in_a_name(sign) || sign == '.')
            || after.starts_with(is_in_a_name)
        {
            return false;
        }
        let after = after.trim_start().trim_start_matches('?');
        let Some(name) = after.strip_prefix('.') else {
            return true;
        };
        let name = name.trim_start();
        let end = name.find(|sign| !is_in_a_name(sign));
        &name[..end.unwrap_or(name.len())] == member
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_says_which_members_of_the_view_it_reads() {
        for (source, reads_detail) in [
            ("<Text text={view.detail.stdout ?? \"\"} />", true),
            ("Count(view\n  .detail.files)", true),
            ("view.detail", true),
            // Whoever has the whole view can read it from there.
            ("export const all = view\nall.detail", true),
            ("view[\"detail\"]", true),
            ("<Text text={view.output} detail={view.details} />", false),
            ("review.detail + input.view.detail + view_detail", false),
            ("", false),
        ] {
            assert_eq!(reads_of_view(source, "detail"), reads_detail, "{source}");
        }
    }

    #[test]
    fn a_read_is_asked_for_by_its_name_once() {
        let reads = [
            json!({ "name": "output", "op": "a" }),
            json!({ "op": "b" }),
            json!({ "name": "" }),
            json!({ "name": 3 }),
            json!({ "name": "files" }),
            json!({ "name": "output" }),
        ];
        assert_eq!(names_of_reads(&reads), ["output", "files"]);
    }
}
