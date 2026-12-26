//! Writes the pages as the screens have them: a class for each content of the core, and the flows with the newest one of each.
//!
//! The list of the pages is the one of the core, [`Content`](CONTENT) with its [`View`](VIEW). Nobody writes a second one.

use std::fmt::Write as _;

use crate::Trouble;
use crate::choices::{MERGED, PAGE_OF_FEATURE, PART_OF, RENAMED};
use crate::docs;
use crate::kotlin_types::{Scope, member_name, package_name, small_first};
use crate::model::{Id, Member, Model, Shape, Ty, Variant};
use crate::source::ModuleName;

const CONTENT: &str = "phone_core::Content";
const VIEW: &str = "phone_core::View";
/// The page of a feature isn't one page, see [`features`].
const FEATURE: &str = "Feature";
const OPEN: &str = "phone_all::Open";

fn variants<'a>(model: &'a Model, path: &str) -> Result<(Id, &'a [Variant]), Trouble> {
    let found = model
        .types
        .iter()
        .enumerate()
        .find(|(_, ty)| ty.path == path);
    match found.map(|(id, ty)| (id, &ty.shape)) {
        Some((id, Shape::Variants(variants))) => Ok((id, variants)),
        _ => Err(format!("{path} doesn't have the pages any more")),
    }
}

/// What a page shows, and the type in whose module its comments stand. A content that is one struct with lists of rows, or one that
/// would have the name of the page's own class, is that struct: its members are those of the page.
fn shown<'a>(model: &'a Model, content: Id, variant: &'a Variant) -> (Id, &'a [Member], String) {
    if let [only] = variant.members.as_slice()
        && let Ty::Named(id) = only.ty.bare()
        && let Shape::Struct(members) = &model.types[*id].shape
        && (RENAMED.iter().any(|(of, _)| *of == model.types[*id].path)
            || members
                .iter()
                .any(|member| matches!(member.ty.bare(), Ty::Rows(_))))
    {
        return (*id, members, format!("content.{}.", member_name(only)));
    }
    (content, &variant.members, "content.".to_owned())
}

pub fn pages(model: &Model) -> Result<String, Trouble> {
    let (view_id, views) = variants(model, VIEW)?;
    let (content_id, contents) = variants(model, CONTENT)?;
    let names = |of: &[Variant]| of.iter().map(|its| its.name.clone()).collect::<Vec<_>>();
    let (mut in_views, mut in_contents) = (names(views), names(contents));
    in_contents.retain(|name| !PART_OF.iter().any(|(part, _)| part == name));
    let features = features(model, &in_views)?;
    in_views.sort();
    in_contents.sort();
    if in_views != in_contents {
        return Err(format!(
            "each view needs a content of the same name: {in_views:?} and {in_contents:?}"
        ));
    }
    let mut scope = Scope::new(None);
    // What all of them have in common has this name here.
    scope.taken.insert("Page");
    let (mut classes, mut flows, mut takes, mut forgets, mut leaves) = (
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    );
    for view in views {
        if view.name == FEATURE {
            // It needs more than the batch, see the function below.
            takes.push_str("            is Content.Feature -> {}\n");
            leaves.push_str("            is View.Feature -> {}\n");
            continue;
        }
        let Some(content) = contents.iter().find(|its| its.name == view.name) else {
            continue;
        };
        let class = format!("{}Page", view.name);
        let is_it = if view.members.is_empty() {
            format!("View.{}", view.name)
        } else {
            format!("is View.{}", view.name)
        };
        let flow = small_first(&view.name);

        let _ = write!(
            flows,
            "\n    private val {flow}Now = MutableStateFlow<{class}?>(null)\n\n"
        );
        docs::write(
            model,
            view_id,
            &view.docs_in,
            &view.docs,
            "    ",
            &mut flows,
        );
        let _ = writeln!(
            flows,
            "    val {flow}: StateFlow<{class}?> get() = {flow}Now"
        );
        let _ = writeln!(forgets, "        {flow}Now.value = null");
        let _ = writeln!(leaves, "            {is_it} -> {flow}Now.value = null");
        for (part, _) in PART_OF.iter().filter(|(_, of)| *of == view.name) {
            let _ = writeln!(
                takes,
                "            is Content.{part} -> {{\n\
                 \x20               val last = {flow}Now.value?.takeIf {{ it.core == core }}\n\
                 \x20               if (last != null) {flow}Now.value = {flow}With{part}(last, Made(core, batch, null), content)\n\
                 \x20           }}"
            );
        }
        let _ = writeln!(takes, "            is Content.{} -> {{", view.name);
        if MERGED.contains(&view.name.as_str()) {
            let _ = writeln!(
                takes,
                "                val last = {flow}Now.value?.takeIf {{ it.core == core }}\n\
                 \x20               {flow}Now.value = {flow}PageAfter(last, Made(core, batch, null), content)\n            }}"
            );
            continue;
        }

        let (docs_of, members, from) = shown(model, content_id, content);
        classes.push('\n');
        docs::write(model, view_id, &view.docs_in, &view.docs, "", &mut classes);
        let _ = writeln!(
            classes,
            "class {class} internal constructor(\n    made: Made,"
        );
        let mut values = Vec::new();
        let mut lists = Vec::new();
        for member in members {
            let module = &model.types[docs_of].module;
            docs::write(model, docs_of, module, &member.docs, "    ", &mut classes);
            let name = member_name(member);
            let ty = if let Ty::Rows(row) = member.ty.bare() {
                lists.push(format!("{from}{name}"));
                values.push(format!("rowsAfter(last?.{name}, {from}{name})"));
                format!("Rows<{}>", scope.name(model, *row))
            } else {
                values.push(format!("{from}{name}"));
                scope.ty(model, &member.ty)
            };
            let _ = writeln!(classes, "    val {name}: {ty},");
        }
        classes.push_str(") : Page(made)\n");

        let made = if lists.is_empty() {
            "Made(core, batch, null)".to_owned()
        } else {
            let _ = writeln!(
                takes,
                "                val last = {flow}Now.value?.takeIf {{ it.core == core }}"
            );
            format!("Made(core, batch, last, {})", lists.join(", "))
        };
        let on_one_line = format!("{class}({made}, {})", values.join(", "));
        let value = if on_one_line.len() < 85 {
            on_one_line
        } else {
            format!(
                "{class}(\n                    {made},\n                    {},\n                )",
                values.join(",\n                    ")
            )
        };
        let _ = writeln!(
            takes,
            "                {flow}Now.value = {value}\n            }}"
        );
    }
    let (mut takes_features, mut leaves_features) = (String::new(), String::new());
    for feature in &features {
        let page = scope.ty(model, &feature.page);
        let Feature {
            name, flow, docs, ..
        } = feature;
        let _ = write!(
            flows,
            "\n    private val {flow}Now = MutableStateFlow<FeaturePage<{page}>?>(null)\n\n"
        );
        docs::write(model, docs.0, &docs.1, docs.2, "    ", &mut flows);
        let _ = writeln!(
            flows,
            "    val {flow}: StateFlow<FeaturePage<{page}>?> get() = {flow}Now"
        );
        let _ = writeln!(forgets, "        {flow}Now.value = null");
        let is = if feature.opens_with_something {
            "is "
        } else {
            ""
        };
        let _ = writeln!(
            takes_features,
            "            {is}{OPENS}.{name} -> {flow}Now.value = FeaturePage(made, opening, (page as {PAGES}.{name}?)?.{})",
            feature.member
        );
        let _ = writeln!(
            leaves_features,
            "            {is}{OPENS}.{name} -> {flow}Now.value = null"
        );
    }
    let mut out = crate::MADE_BY.replace(
        "{from}",
        "Content and View in rust/phone-core/src/kotlin.rs and the list in rust/phone-all/src/lib.rs",
    );
    let _ = write!(out, "package {}\n\n", package_name(None));
    scope
        .imports
        .insert("kotlinx.coroutines.flow.MutableStateFlow".to_owned());
    scope
        .imports
        .insert("kotlinx.coroutines.flow.StateFlow".to_owned());
    for import in &scope.imports {
        let _ = writeln!(out, "import {import}");
    }
    let _ = write!(
        out,
        "{classes}\n\
         /** The newest state of each page. Null until the core has said something about it. */\n\
         class Pages internal constructor() {{{flows}\n\
         \x20   /** Only for the thread that reads from the core. It throws when a step doesn't fit, and then the page stays as it was. */\n\
         \x20   internal fun take(core: Int, batch: Batch) {{\n\
         \x20       when (val content = batch.content) {{\n{takes}\
         \x20       }}\n    }}\n\n\
         \x20   /** The page has ended with its core, and no other core can open it again. */\n\
         \x20   internal fun leave(view: View) {{\n\
         \x20       when (view) {{\n{leaves}\
         \x20       }}\n    }}\n\n\
         \x20   /** The newest page of a feature, whose page was opened by [opening] with [open]. */\n\
         \x20   internal fun take(made: Made, opening: Long, open: {OPENS}, page: {PAGES}?) {{\n\
         \x20       when (open) {{\n{takes_features}\
         \x20       }}\n    }}\n\n\
         \x20   /** The page of this feature was left, or another one of it takes its place. */\n\
         \x20   internal fun leave(open: {OPENS}) {{\n\
         \x20       when (open) {{\n{leaves_features}\
         \x20       }}\n    }}\n\n\
         \x20   /** The phone has left its account, and nothing of it may be seen any more. */\n\
         \x20   internal fun forget() {{\n{forgets}    }}\n}}\n"
    );
    Ok(out.replace("internal constructor() {\n\n", "internal constructor() {\n"))
}

const OPENS: &str = "io.cortexkit.alfonso.bridge.features.Open";
const PAGES: &str = "io.cortexkit.alfonso.bridge.features.Page";

struct Feature<'a> {
    name: String,
    /// What the screens call its page.
    flow: String,
    page: Ty,
    /// The comment of its page, and where that stands.
    docs: (Id, ModuleName, &'a str),
    /// The page in its variant.
    member: String,
    /// Which page of it has to be said.
    opens_with_something: bool,
}

/// The pages of the features, from their list in `phone-all`.
fn features<'a>(model: &'a Model, views: &[String]) -> Result<Vec<Feature<'a>>, Trouble> {
    let (id, pages) = variants(model, PAGE_OF_FEATURE)?;
    let (_, opens) = variants(model, OPEN)?;
    let mut all = Vec::new();
    for page in pages {
        let [member] = page.members.as_slice() else {
            return Err(format!("the page of {} has nothing in it", page.name));
        };
        if views.contains(&page.name) {
            return Err(format!(
                "a feature and a page of the core are called {}: give the feature another name in its line in phone-all",
                page.name
            ));
        }
        let docs = match member.ty.bare() {
            Ty::Named(its) => {
                let ty = &model.types[*its];
                (*its, ty.module.clone(), ty.docs.as_str())
            }
            _ => (id, page.docs_in.clone(), page.docs.as_str()),
        };
        let open = opens.iter().find(|open| open.name == page.name);
        all.push(Feature {
            name: page.name.clone(),
            flow: small_first(&page.name),
            page: member.ty.clone(),
            docs,
            member: member_name(member),
            opens_with_something: open.is_some_and(|open| !open.members.is_empty()),
        });
    }
    Ok(all)
}
