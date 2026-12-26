//! Writes the Rust code of phone-bytes: from a value to its bytes, back again, and values for tests with their texts.
//!
//! Every value is taken apart with all of its members by name. So when a type has a new member and nobody has run this tool, the
//! code doesn't compile any more. `rustfmt` puts the lines into shape.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::Trouble;
use crate::choices::{self, CrossAs};
use crate::model::{Bytes, Id, List, Member, Model, Shape, Text, Ty, TypeDef, Variant, small};
use crate::schema::{Form, Place, same};

const HEAD: &str = "#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports, unused_parens, unused_variables, missing_docs)]\n\n";

/// What several functions of a file have in common.
struct Names<'a>(&'a Model);

impl Names<'_> {
    /// `home_row`, with the package in front if it has one.
    fn function(&self, id: Id) -> String {
        small(&self.0.flat_name(id))
    }
}

/// How a struct or a variant is taken apart, or put together from values with the same names.
fn braces(path: &str, members: &[(String, String)], is_tuple: bool, hides: bool) -> String {
    let end = if hides { ".." } else { "" };
    if members.is_empty() && !hides {
        return path.to_owned();
    }
    let mut all = String::new();
    for (rust, name) in members {
        if is_tuple {
            let _ = write!(all, "{name}, ");
        } else {
            let _ = write!(all, "{rust}: {name}, ");
        }
    }
    if is_tuple {
        format!("{path}({all}{end})")
    } else {
        format!("{path} {{ {all}{end} }}")
    }
}

fn own_names(members: &[Member]) -> Vec<(String, String)> {
    members
        .iter()
        .map(|member| (member.rust.clone(), format!("its_{}", member.name)))
        .collect()
}

fn hides(ty: &TypeDef, path: &str) -> bool {
    ty.leaves_out_of(path).next().is_some()
}

/// The last arm of a match when some variants never cross. `main` makes sure that such a type only comes up, so this code is for the
/// values that a test has made, and those have none of them.
fn the_others(ty: &TypeDef) -> &'static str {
    if ["phone_all::Open", "phone_all::Input", "phone_all::Page"].contains(&ty.path.as_str()) {
        // `phone-all` has a feature called `small` that only its own tests switch on. When the whole workspace is tested, Cargo
        // builds `phone-all` once for all crates, so `small` is in these types here, too.
        "#[allow(unreachable_patterns)]\n_ => unreachable!(\"a feature that isn't in the app\"),\n"
    } else if ty.has_fewer_variants() {
        "_ => unreachable!(\"Kotlin never gives this one\"),\n"
    } else {
        ""
    }
}

// ---- Writing ----

pub fn writers(model: &Model, ids: &BTreeSet<Id>, from: &str, more: &str) -> String {
    let names = Names(model);
    let mut out = crate::MADE_BY.replace("{from}", from)
        + "\n//! From the types of the core to bytes.\n"
        + HEAD;
    out.push_str(
        "use phone_flat as flat;\nuse phone_flat::flatbuffers::WIPOffset;\n\nuse crate::pieces::{To, blob, ip_bytes, rgb, vector};\n",
    );
    out.push_str(more);
    out.push('\n');
    for id in ids {
        let ty = &model.types[*id];
        let (function, flat, path) = (names.function(*id), model.flat_name(*id), &ty.path);
        match &ty.shape {
            Shape::Wrapper(_) | Shape::Leaf(_) => {}
            Shape::Words(variants) => {
                let _ = writeln!(
                    out,
                    "pub(crate) fn {function}(from: &{path}) -> flat::{flat} {{ match from {{"
                );
                for Variant { name, .. } in variants {
                    let _ = writeln!(out, "{path}::{name} => flat::{flat}::{name},");
                }
                out.push_str(the_others(ty));
                out.push_str("} }\n\n");
            }
            Shape::Struct(members) => {
                let apart = braces(
                    ty.constructor(),
                    &own_names(members),
                    ty.is_tuple,
                    hides(ty, path),
                );
                let last = last_parameter(&names, *id);
                let _ = writeln!(
                    out,
                    "pub(crate) fn {function}<'a>(to: &mut To<'a>, from: &{path}{last}) -> WIPOffset<flat::{flat}<'a>> {{\nlet {apart} = from;"
                );
                out.push_str(&lasts(ty.constructor(), members, ty.is_tuple));
                let _ = writeln!(out, "let args = flat::{flat}Args {{");
                for (member, place) in members.iter().zip(model.places(members)) {
                    for (place, value) in write_member(&names, member, &place) {
                        let _ = writeln!(out, "{place}: {value},");
                    }
                }
                let _ = writeln!(out, "}};\nflat::{flat}::create(to, &args)\n}}\n");
            }
            Shape::Variants(variants) => {
                let _ = writeln!(
                    out,
                    "pub(crate) fn {function}<'a>(to: &mut To<'a>, from: &{path}{}) -> WIPOffset<flat::{flat}<'a>> {{\n\
                     let mut args = flat::{flat}Args::default();\nmatch from {{",
                    last_parameter(&names, *id)
                );
                for (variant, places) in variants.iter().zip(model.variant_places(ty).1) {
                    let its_path = format!("{path}::{}", variant.name);
                    let apart = braces(
                        &its_path,
                        &own_names(&variant.members),
                        variant.is_tuple,
                        hides(ty, &its_path),
                    );
                    let _ = writeln!(
                        out,
                        "{apart} => {{\nargs.variant = flat::{}::{};",
                        model.variant_name(*id),
                        variant.name
                    );
                    out.push_str(&lasts(&its_path, &variant.members, variant.is_tuple));
                    for (member, place) in variant.members.iter().zip(places) {
                        for (place, value) in write_member(&names, member, &place) {
                            let _ = writeln!(out, "args.{place} = {value};");
                        }
                    }
                    out.push_str("}\n");
                }
                out.push_str(the_others(ty));
                let _ = writeln!(out, "}}\nflat::{flat}::create(to, &args)\n}}\n");
            }
        }
    }
    let (pairs, rows) = model.pairs_and_rows(ids);
    for (name, (first, second)) in pairs {
        // Whether Rust holds one of them in a `Box` or an `Arc` makes no other pair of it.
        let (first, second) = (first.bare(), second.bare());
        let _ = writeln!(
            out,
            "fn {}<'a>(to: &mut To<'a>, first: &{}, second: &{}) -> WIPOffset<flat::{name}<'a>> {{\n\
             let args = flat::{name}Args {{ first: {}, second: {} }};\nflat::{name}::create(to, &args)\n}}\n",
            small(&name),
            in_a_pair(model, first),
            in_a_pair(model, second),
            write_field(&names, first, "first"),
            write_field(&names, second, "second"),
        );
    }
    for row in rows {
        let ty = &model.types[row];
        let Some((_, key)) = &ty.key else { continue };
        let (step, list) = (model.step_name(row), model.rows_name(row));
        let args = |variant: &str, key: &str, after: &str, row: &str| {
            format!(
                "flat::{step}Args {{ step: flat::Step::{variant}, key: {key}, after: {after}, row: {row} }}"
            )
        };
        let the_row = format!("Some({}(to, row))", names.function(row));
        let put = write_field(&names, &Ty::Maybe(Box::new(key.clone())), "after");
        let _ = writeln!(
            out,
            "fn {function}<'a>(to: &mut To<'a>, from: &phone_core::ListChange<{path}>) -> WIPOffset<flat::{list}<'a>> {{\n\
             let (fresh, steps) = match from {{\n\
             phone_core::ListChange::Fresh(rows) => (true, vector(to, rows.iter(), |to, row| {{\n\
             let args = {fresh_row};\nflat::{step}::create(to, &args) }})),\n\
             phone_core::ListChange::Changes(steps) => (false, vector(to, steps.iter(), |to, step| {{\n\
             let args = match step {{\n\
             phone_core::Change::Remove(key) => {remove},\n\
             phone_core::Change::Put {{ after, row }} => {put},\n\
             phone_core::Change::Replace(row) => {replace},\n\
             }};\nflat::{step}::create(to, &args) }})),\n}};\n\
             flat::{list}::create(to, &flat::{list}Args {{ fresh, steps: Some(steps) }})\n}}\n",
            function = small(&list),
            path = ty.path,
            fresh_row = args("Put", "None", "None", &the_row),
            remove = args("Remove", &write_field(&names, key, "key"), "None", "None"),
            put = args("Put", "None", &put, &the_row),
            replace = args("Replace", "None", "None", &the_row),
        );
    }
    out
}

/// A page of a feature is written with the one before it beside it.
fn last_parameter(names: &Names<'_>, id: Id) -> String {
    if names.0.followed.contains(&id) {
        format!(", last: Option<&{}>", names.0.types[id].path)
    } else {
        String::new()
    }
}

/// Takes the last page apart in the same way, as far as its members are compared.
fn lasts(path: &str, members: &[Member], is_tuple: bool) -> String {
    let followed: Vec<&Member> = members.iter().filter(|its| its.is_followed).collect();
    if followed.is_empty() {
        return String::new();
    }
    let all: String = (followed.iter())
        .map(|its| format!("last_{}, ", its.name))
        .collect();
    let (some, none): (String, String) = (followed.iter())
        .map(|its| (format!("Some(last_{}), ", its.name), "None, "))
        .unzip();
    let apart = if is_tuple {
        let each = members.iter().map(|its| {
            if its.is_followed {
                format!("last_{}, ", its.name)
            } else {
                "_, ".to_owned()
            }
        });
        format!("{path}({}..)", each.collect::<String>())
    } else {
        let each = followed
            .iter()
            .map(|its| format!("{}: last_{}, ", its.rust, its.name));
        format!("{path} {{ {}.. }}", each.collect::<String>())
    };
    format!("let ({all}) = match last {{ Some({apart}) => ({some}), _ => ({none}) }};\n")
}

/// What stands in the places of a member. One that hasn't changed since the last page is left out, and beside it stands that it's the same.
fn write_member(names: &Names<'_>, member: &Member, place: &Place) -> Vec<(String, String)> {
    let (from, last) = (
        format!("its_{}", member.name),
        format!("last_{}", member.name),
    );
    if !member.is_followed {
        return vec![(place.name.clone(), write_field(names, &member.ty, &from))];
    }
    let value = write_followed(names, &member.ty, &from, &last);
    if !member.is_piece {
        return vec![(place.name.clone(), value)];
    }
    let is_same = if matches!(member.ty, Ty::Maybe(_)) {
        format!(
            "matches!(({from}, {last}), (Some(one), Some(Some(other))) if std::sync::Arc::ptr_eq(one, other))"
        )
    } else {
        format!("{last}.is_some_and(|last| std::sync::Arc::ptr_eq({from}, last))")
    };
    vec![
        (
            place.name.clone(),
            format!("if {is_same} {{ None }} else {{ {value} }}"),
        ),
        (same(&place.name), is_same),
    ]
}

/// The same as [`write_field`], with the value of the last page.
fn write_followed(names: &Names<'_>, ty: &Ty, from: &str, last: &str) -> String {
    match ty {
        Ty::Held(inner) => write_followed(
            names,
            inner,
            &format!("(&**{from})"),
            &format!("{last}.map(|last| &**last)"),
        ),
        Ty::Maybe(inner) => match names.0.beside(inner) {
            Some(id) if names.0.followed.contains(&id) => format!(
                "match {from} {{ Some(it) => {{ let last = {last}.and_then(|last| last.as_ref()); {} }} None => None }}",
                write_followed(names, inner, "it", "last")
            ),
            _ => write_field(names, ty, from),
        },
        Ty::Named(id) if names.0.followed.contains(id) => {
            format!("Some({}(to, {from}, {last}))", names.function(*id))
        }
        _ => write_field(names, ty, from),
    }
}

/// What stands in a table for the value behind this reference.
fn write_field(names: &Names<'_>, ty: &Ty, from: &str) -> String {
    let (form, _) = names.0.form(ty);
    match ty {
        Ty::Held(inner) => write_field(names, inner, &format!("(&**{from})")),
        Ty::CrossesAs(its, inner) => crossing(its, from, &write_field(names, inner, "(&crossing)")),
        Ty::Maybe(inner) if form.is_apart() => {
            // A list that is there and empty isn't the same as none.
            format!(
                "match {from} {{ Some(it) => Some({}), None => None }}",
                write_apart(names, inner, "it")
            )
        }
        Ty::Maybe(inner) => format!(
            "{from}.as_ref().map(|it| {})",
            write_plain(names, inner, "it")
        ),
        Ty::Allowed(why) if form.is_apart() => {
            format!(
                "match {from} {{ Ok(()) => None, Err(it) => Some({}) }}",
                write_apart(names, why, "it")
            )
        }
        Ty::Allowed(why) => format!(
            "{from}.as_ref().err().map(|it| {})",
            write_plain(names, why, "it")
        ),
        Ty::List(..) | Ty::Map(..) => format!(
            "if {from}.is_empty() {{ None }} else {{ Some({}) }}",
            write_apart(names, ty, from)
        ),
        _ if form.is_apart() => format!("Some({})", write_apart(names, ty, from)),
        _ => write_plain(names, ty, from),
    }
}

/// First makes the value that crosses, and then does this with it.
fn crossing(its: &CrossAs, from: &str, then: &str) -> String {
    format!(
        "{{ let crossing = {}; {then} }}",
        its.how.replace("{}", from)
    )
}

/// A number, `bool` or word.
fn write_plain(names: &Names<'_>, ty: &Ty, from: &str) -> String {
    match ty {
        Ty::Whole("usize") => format!("(*{from} as u64)"),
        // Kotlin has no longer number, so it's held at the largest that there is.
        Ty::Whole("u128") => format!("i64::try_from(*{from}).unwrap_or(i64::MAX)"),
        Ty::Whole("u8" | "u16") => format!("u32::from(*{from})"),
        Ty::Whole("i32") => format!("i64::from(*{from})"),
        Ty::Color => format!("rgb({from})"),
        Ty::Held(inner) => write_plain(names, inner, &format!("(&**{from})")),
        Ty::CrossesAs(its, inner) => crossing(its, from, &write_plain(names, inner, "(&crossing)")),
        Ty::Named(id) => match &names.0.types[*id].shape {
            Shape::Wrapper(inner) => write_plain(names, inner, &format!("(&{from}.0)")),
            _ => format!("{}({from})", names.function(*id)),
        },
        _ => format!("*{from}"),
    }
}

/// Something that lies apart. It gives the place where it was written.
fn write_apart(names: &Names<'_>, ty: &Ty, from: &str) -> String {
    match ty {
        Ty::Text(Text::Path) => format!("to.create_string(&{from}.to_string_lossy())"),
        Ty::Text(_) => format!("to.create_string({from})"),
        Ty::Bytes(Bytes::Ip) => {
            format!("{{ let bytes = ip_bytes({from}); to.create_vector(&bytes) }}")
        }
        Ty::Bytes(_) => format!("to.create_vector(&{from}[..])"),
        Ty::Held(inner) => write_apart(names, inner, &format!("(&**{from})")),
        Ty::CrossesAs(its, inner) => crossing(its, from, &write_apart(names, inner, "(&crossing)")),
        Ty::Named(id) => match &names.0.types[*id].shape {
            Shape::Wrapper(inner) => write_apart(names, inner, &format!("(&{from}.0)")),
            Shape::Leaf(leaf) => format!("to.create_string({})", leaf.write.replace("{}", from)),
            // In a list, nobody knows which item of the last page it was.
            _ if names.0.followed.contains(id) => {
                format!("{}(to, {from}, None)", names.function(*id))
            }
            _ => format!("{}(to, {from})", names.function(*id)),
        },
        Ty::Pair(first, second) => {
            format!(
                "{}(to, {}, {})",
                small(&names.0.pair_name(first, second)),
                held(first, &format!("(&{from}.0)")),
                held(second, &format!("(&{from}.1)"))
            )
        }
        Ty::Map(key, value) => format!(
            "vector(to, {from}.iter(), |to, (key, value)| {}(to, {}, {}))",
            small(&names.0.pair_name(key, value)),
            held(key, "key"),
            held(value, "value")
        ),
        Ty::Rows(row) => format!("{}(to, {from})", small(&names.0.rows_name(*row))),
        Ty::List(item, _) => {
            let (form, _) = names.0.form(item);
            match form {
                Form::Bytes => format!("vector(to, {from}.iter(), |to, it| blob(to, it))"),
                form if form.is_apart() => {
                    format!(
                        "vector(to, {from}.iter(), |to, it| {})",
                        write_apart(names, item, "it")
                    )
                }
                _ => format!(
                    "{{ let them: Vec<_> = {from}.iter().map(|it| {}).collect(); to.create_vector(&them) }}",
                    write_plain(names, item, "it")
                ),
            }
        }
        _ => unreachable!("it doesn't lie apart: {ty:?}"),
    }
}

/// What a function for a pair takes. The same text can be a `String` in one pair and an `Arc<str>` in another.
fn in_a_pair(model: &Model, ty: &Ty) -> String {
    match ty {
        Ty::Text(Text::Plain) => "str".to_owned(),
        _ => rust_type(model, ty),
    }
}

/// The reference to what is in a `Box` or an `Arc`.
fn held(ty: &Ty, from: &str) -> String {
    match ty {
        Ty::Held(inner) => held(inner, &format!("(&**{from})")),
        _ => from.to_owned(),
    }
}

/// How the type is called in the code of phone-bytes.
pub fn rust_type(model: &Model, ty: &Ty) -> String {
    match ty {
        Ty::Bool => "bool".into(),
        Ty::Whole(name) => (*name).into(),
        Ty::Fraction => "f64".into(),
        Ty::SmallFraction => "f32".into(),
        Ty::Text(Text::Plain) => "String".into(),
        Ty::Text(Text::Fixed) => "&'static str".into(),
        Ty::Text(Text::Path) => "std::path::PathBuf".into(),
        Ty::Bytes(Bytes::Any) => "Vec<u8>".into(),
        Ty::Bytes(Bytes::Shared) => "std::sync::Arc<[u8]>".into(),
        Ty::Named(id) => model.types[*id].path.clone(),
        Ty::Maybe(inner) => format!("Option<{}>", rust_type(model, inner)),
        Ty::Held(inner) => format!("Box<{}>", rust_type(model, inner)),
        Ty::CrossesAs(_, inner) => rust_type(model, inner),
        Ty::List(item, List::InOrder) => format!("Vec<{}>", rust_type(model, item)),
        _ => format!("/* {ty:?} in a pair */"),
    }
}

// ---- Reading ----

pub fn readers(model: &Model, ids: &BTreeSet<Id>, from: &str) -> Result<String, Trouble> {
    let names = Names(model);
    let mut out = crate::MADE_BY.replace("{from}", from)
        + "\n//! From bytes to the types of the core.\n"
        + HEAD;
    out.push_str("use phone_flat as flat;\n\nuse crate::pieces::{fresh_random_bytes, ip, json};\nuse crate::up::Malformed;\n\n");
    let mut troubles = Vec::new();
    for id in ids {
        if let Err(trouble) = reader(&names, *id, &mut out) {
            troubles.push(trouble);
        }
    }
    if !troubles.is_empty() {
        return Err(troubles.join("\n  "));
    }
    let (pairs, rows) = model.pairs_and_rows(ids);
    if let Some(row) = rows.first() {
        return Err(format!("rows of {} can't come up", model.types[*row].path));
    }
    for (name, (first, second)) in pairs {
        let place = |name: &str, ty: &Ty| {
            let (form, is_optional) = model.form(ty);
            Place {
                name: name.to_owned(),
                form,
                is_optional,
                is_piece: false,
            }
        };
        let _ = writeln!(
            out,
            "fn {}(from: flat::{name}<'_>) -> Result<({}, {}), Malformed> {{ Ok(({}, {})) }}\n",
            small(&name),
            rust_type(model, &first),
            rust_type(model, &second),
            read_field(&names, &first, &place("first", &first), true)?,
            read_field(&names, &second, &place("second", &second), true)?,
        );
    }
    Ok(out)
}

/// The function that reads one type.
fn reader(names: &Names<'_>, id: Id, out: &mut String) -> Result<(), Trouble> {
    let model = names.0;
    let ty = &model.types[id];
    let (function, flat, path) = (names.function(id), model.flat_name(id), &ty.path);
    let trouble = |trouble: Trouble| format!("{path} can't come up: {trouble}");
    match &ty.shape {
        Shape::Wrapper(_) | Shape::Leaf(_) => {}
        Shape::Words(variants) => {
            let _ = writeln!(
                out,
                "pub(crate) fn {function}(from: flat::{flat}) -> Result<{path}, Malformed> {{ Ok(match from {{"
            );
            for Variant { name, .. } in variants {
                let _ = writeln!(out, "flat::{flat}::{name} => {path}::{name},");
            }
            out.push_str("_ => return Err(Malformed),\n}) }\n\n");
        }
        Shape::Struct(members) => {
            let _ = writeln!(
                out,
                "pub(crate) fn {function}(from: flat::{flat}<'_>) -> Result<{path}, Malformed> {{ Ok({path} {{"
            );
            for (member, place) in members.iter().zip(model.places(members)) {
                let _ = writeln!(
                    out,
                    "{}: {},",
                    member.rust,
                    read_field(names, &member.ty, &place, true).map_err(trouble)?
                );
            }
            out.push_str(&filled_in(ty, path).map_err(trouble)?);
            out.push_str("}) }\n\n");
        }
        Shape::Variants(variants) => {
            let _ = writeln!(
                out,
                "pub(crate) fn {function}(from: flat::{flat}<'_>) -> Result<{path}, Malformed> {{ Ok(match from.variant() {{"
            );
            for (variant, places) in variants.iter().zip(model.variant_places(ty).1) {
                let its_path = format!("{path}::{}", variant.name);
                let _ = write!(
                    out,
                    "flat::{}::{} => {its_path}",
                    model.variant_name(id),
                    variant.name
                );
                let mut inside = String::new();
                for (member, place) in variant.members.iter().zip(places) {
                    let value = read_field(names, &member.ty, &place, false).map_err(trouble)?;
                    let _ = if variant.is_tuple {
                        writeln!(inside, "{value},")
                    } else {
                        writeln!(inside, "{}: {value},", member.rust)
                    };
                }
                let mut others = filled_in(ty, &its_path).map_err(trouble)?;
                if variant.is_tuple {
                    others = others.replace("0: ", "");
                }
                inside.push_str(&others);
                let _ = match (inside.is_empty(), variant.is_tuple) {
                    (true, _) => writeln!(out, ","),
                    (_, true) => writeln!(out, "({inside}),"),
                    _ => writeln!(out, " {{ {inside} }},"),
                };
            }
            out.push_str("_ => return Err(Malformed),\n}) }\n\n");
        }
    }
    Ok(())
}

/// The members that Rust puts there by itself.
fn filled_in(ty: &TypeDef, path: &str) -> Result<String, Trouble> {
    let mut out = String::new();
    for (member, its) in ty.leaves_out_of(path) {
        let with = its.up.as_ref().ok_or_else(|| {
            format!("its member {member} is hidden, so nobody outside of its crate can make one")
        })?;
        let _ = writeln!(out, "{member}: {with},");
    }
    Ok(out)
}

fn read_field(
    names: &Names<'_>,
    ty: &Ty,
    place: &Place,
    can_be_required: bool,
) -> Result<String, Trouble> {
    let from = format!("from.{}()", place.name);
    match ty {
        Ty::Held(inner) => Ok(format!(
            "({}).into()",
            read_field(names, inner, place, can_be_required)?
        )),
        Ty::Maybe(inner) => Ok(format!(
            "match {from} {{ Some(it) => Some({}), None => None }}",
            read(names, inner, "it")?
        )),
        Ty::Named(id) if matches!(names.0.types[*id].shape, Shape::Wrapper(_)) => {
            read(names, ty, &must_be(&from, place, can_be_required))
        }
        Ty::List(_, List::Exactly(_)) => read(names, ty, &format!("{from}.ok_or(Malformed)?")),
        Ty::List(..) => Ok(format!(
            "match {from} {{ Some(it) => {}, None => Default::default() }}",
            read(names, ty, "it")?
        )),
        _ => read(names, ty, &must_be(&from, place, can_be_required)),
    }
}

/// In a table of variants nothing can be demanded by the schema.
fn must_be(from: &str, place: &Place, can_be_required: bool) -> String {
    if place.form.is_apart() && (!can_be_required || place.is_piece) {
        format!("{from}.ok_or(Malformed)?")
    } else {
        from.to_owned()
    }
}

/// The value of the core from what the library has given.
fn read(names: &Names<'_>, ty: &Ty, from: &str) -> Result<String, Trouble> {
    Ok(match ty {
        Ty::Bool | Ty::Fraction | Ty::SmallFraction | Ty::Whole("i64" | "u64" | "u32") => {
            from.to_owned()
        }
        Ty::Whole(name) => format!("{name}::try_from({from}).map_err(|_| Malformed)?"),
        Ty::Text(Text::Plain) => format!("{from}.into()"),
        Ty::Text(Text::Path) => format!("std::path::PathBuf::from({from})"),
        Ty::Bytes(Bytes::Any) => format!("{from}.bytes().to_vec()"),
        Ty::Bytes(Bytes::Shared) => format!("{from}.bytes().into()"),
        Ty::Bytes(Bytes::Wiped) => format!("phone_core::Zeroizing::new({from}.bytes().to_vec())"),
        Ty::Bytes(Bytes::Exactly(_)) => {
            format!("{from}.bytes().try_into().map_err(|_| Malformed)?")
        }
        Ty::Bytes(Bytes::Ip) => format!("ip({from}.bytes())?"),
        Ty::Held(inner) => format!("({}).into()", read(names, inner, from)?),
        Ty::Named(id) => {
            let its = &names.0.types[*id];
            match &its.shape {
                Shape::Wrapper(inner) => format!("{}({})", its.path, read(names, inner, from)?),
                Shape::Leaf(leaf) if leaf.read.is_empty() => {
                    return Err(format!(
                        "nobody outside of its crate can make a {}. Give it `impl From<&str>`",
                        its.path
                    ));
                }
                Shape::Leaf(leaf) => leaf.read.replace("{}", from),
                _ => format!("{}({from})?", names.function(*id)),
            }
        }
        Ty::Pair(first, second) => format!("{}({from})?", small(&names.0.pair_name(first, second))),
        Ty::List(item, list) => {
            let (from, item) = if names.0.form(item).0 == Form::Bytes {
                (from.to_owned(), read(names, item, "it.bytes()")?)
            } else {
                (from.to_owned(), read(names, item, "it")?)
            };
            let all = format!("{from}.iter().map(|it| Ok({item})).collect::<Result<");
            match list {
                List::Exactly(_) => {
                    format!("{all}Vec<_>, Malformed>>()?.try_into().map_err(|_| Malformed)?")
                }
                List::InOrder | List::Set => format!("{all}_, Malformed>>()?"),
                List::Fixed => return Err("a list that is written in Rust's code".to_owned()),
            }
        }
        Ty::CrossesAs(
            CrossAs {
                back: Some(back), ..
            },
            inner,
        ) => back.replace("{}", &read(names, inner, from)?),
        Ty::Text(Text::Fixed) => return Err("a text that is written in Rust's code".to_owned()),
        Ty::Color
        | Ty::Maybe(_)
        | Ty::Allowed(_)
        | Ty::Rows(_)
        | Ty::Map(..)
        | Ty::CrossesAs(..) => {
            return Err(format!("nobody has needed {ty:?} upwards yet"));
        }
    })
}

// ---- Examples ----

/// Random values, and their texts as Kotlin writes them.
pub fn examples(model: &Model) -> String {
    let names = Names(model);
    let mut out = crate::MADE_BY.replace("{from}", "the types that cross")
        + "\n//! For tests: a value of every type, and its text as Kotlin's `toString` gives it.\n"
        + HEAD
        + "use std::fmt::Write as _;\n\nuse crate::examples::{Random, some_json, their_words};\nuse crate::pieces::fresh_random_bytes;\n\n";
    let can = model.can_be_made();
    for (id, ty) in model.types.iter().enumerate() {
        let (function, path) = (names.function(id), &ty.path);
        let mut make = |body: &str| {
            if !can.contains(&id) {
                let _ = writeln!(out, "// Only its own crate can make a {path}.\n");
                return;
            }
            let _ = writeln!(
                out,
                "pub(crate) fn make_{function}(random: &mut Random) -> {path} {{ {body} }}\n"
            );
        };
        let example = |ty: &Ty| example(&names, ty, &can);
        let build = |members: &[Member], path: &str, of: &str, is_tuple| {
            let made = members
                .iter()
                .map(|member| (member.rust.clone(), example(&member.ty)));
            let others = ty.leaves_out_of(of).map(|(member, its)| {
                let value = its.test.clone().unwrap_or_default();
                (member.to_owned(), value)
            });
            let mut values: Vec<(String, String)> = made.chain(others).collect();
            if is_tuple {
                values.sort_by_key(|(place, _)| place.parse::<usize>().unwrap_or_default());
            }
            braces(path, &values, is_tuple, false)
        };
        match &ty.shape {
            Shape::Wrapper(inner) => make(&format!("{path}({})", example(inner))),
            Shape::Leaf(leaf) => make(leaf.random),
            Shape::Struct(members) => {
                if let Some((_, how)) = choices::MADE_FOR_TESTS.iter().find(|(of, _)| of == path) {
                    let each: String = members
                        .iter()
                        .map(|member| {
                            // The line in the choices can make it in another way.
                            if !how.contains(&member.name) {
                                return String::new();
                            }
                            format!("let {} = {};\n", member.name, example(&member.ty))
                        })
                        .collect();
                    make(&format!("{each}{how}"));
                } else {
                    make(&build(members, ty.constructor(), path, ty.is_tuple));
                }
            }
            Shape::Words(variants) | Shape::Variants(variants) => {
                let variants: Vec<&Variant> = (variants.iter())
                    .filter(|variant| {
                        let path = format!("{path}::{}", variant.name);
                        ty.leaves_out_of(&path).all(|(_, its)| its.test.is_some())
                            && (variant.members.iter()).all(|its| model.can_make(&its.ty, &can))
                    })
                    .collect();
                let mut body = format!("match random.variant(\"{path}\", {}) {{\n", variants.len());
                for (place, variant) in variants.iter().enumerate() {
                    let its_path = format!("{path}::{}", variant.name);
                    let value = build(&variant.members, &its_path, &its_path, variant.is_tuple);
                    let _ = writeln!(
                        body,
                        "{} => {value},",
                        if place + 1 == variants.len() {
                            "_".to_owned()
                        } else {
                            place.to_string()
                        }
                    );
                }
                make(&(body + "}"));
            }
        }
        write_text(&names, id, ty, &mut out);
        if model.followed.contains(&id) && !choices::AROUND_THE_PAGE.contains(&path.as_str()) {
            write_keep(&names, id, ty, &mut out);
        }
    }
    out
}

/// Takes some pieces from the page before, as the rules of a feature do for what hasn't changed.
fn write_keep(names: &Names<'_>, id: Id, ty: &TypeDef, out: &mut String) {
    let _ = writeln!(
        out,
        "pub(crate) fn keep_{}(random: &mut Random, new: &mut {path}, last: &{path}) {{",
        names.function(id),
        path = ty.path
    );
    let keep = |member: &Member| {
        let (new, last) = (
            format!("new_{}", member.name),
            format!("last_{}", member.name),
        );
        let inner = names
            .0
            .beside(&member.ty)
            .filter(|its| names.0.followed.contains(its));
        let inner = inner.map(|its| {
            let call = |new: &str, last: &str| {
                format!("keep_{}(random, {new}, {last});", names.function(its))
            };
            let behind = |ty: &Ty, new: &str| match (ty, member.is_shared) {
                (Ty::Held(_), true) => format!("std::sync::Arc::make_mut({new})"),
                (Ty::Held(_), false) => format!("&mut **{new}"),
                _ => new.to_owned(),
            };
            match &member.ty {
                Ty::Maybe(inner) => format!(
                    "if let (Some(new), Some(last)) = ({new}, {last}) {{ {} }}",
                    call(&behind(inner, "new"), "last")
                ),
                ty => call(&behind(ty, &new), &last),
            }
        });
        let inner = inner.unwrap_or_default();
        if member.is_piece {
            format!("if random.yes() {{ *{new} = {last}.clone(); }} else {{ {inner} }}\n")
        } else {
            inner + "\n"
        }
    };
    let arm = |path: &str, members: &[Member], is_tuple| {
        let apart = |which: &str| {
            let each = members.iter().map(|its| {
                if !its.is_followed {
                    return if is_tuple {
                        "_, ".to_owned()
                    } else {
                        String::new()
                    };
                }
                if is_tuple {
                    format!("{which}_{}, ", its.name)
                } else {
                    format!("{}: {which}_{}, ", its.rust, its.name)
                }
            });
            let each: String = each.collect();
            if is_tuple {
                format!("{path}({each}..)")
            } else {
                format!("{path} {{ {each}.. }}")
            }
        };
        let lines: String = members
            .iter()
            .filter(|its| its.is_followed)
            .map(keep)
            .collect();
        format!("({}, {}) => {{ {lines} }}\n", apart("new"), apart("last"))
    };
    out.push_str("match (new, last) {\n");
    match &ty.shape {
        Shape::Struct(members) => out.push_str(&arm(ty.constructor(), members, ty.is_tuple)),
        Shape::Variants(variants) => {
            for variant in variants {
                if variant.members.iter().any(|its| its.is_followed) {
                    out.push_str(&arm(
                        &format!("{}::{}", ty.path, variant.name),
                        &variant.members,
                        variant.is_tuple,
                    ));
                }
            }
            out.push_str("#[allow(unreachable_patterns)]\n_ => {}\n");
        }
        _ => {}
    }
    out.push_str("}\n}\n\n");
}

fn example(names: &Names<'_>, ty: &Ty, can: &BTreeSet<Id>) -> String {
    // Where nothing can stand, nothing stands when nobody can make something.
    match ty {
        Ty::Maybe(inner) if !names.0.can_make(inner, can) => return "None".into(),
        Ty::List(item, List::InOrder | List::Set) if !names.0.can_make(item, can) => {
            return "Default::default()".into();
        }
        Ty::Allowed(why) if !names.0.can_make(why, can) => return "Ok(())".into(),
        Ty::Map(key, value) if !(names.0.can_make(key, can) && names.0.can_make(value, can)) => {
            return "Default::default()".into();
        }
        _ => {}
    }
    let example = |names, ty| example(names, ty, can);
    match ty {
        Ty::Bool => "random.yes()".into(),
        Ty::Whole("i64") => "random.number()".into(),
        Ty::Whole("u64") => "(random.number() as u64)".into(),
        Ty::Whole("u128") => "u128::from(random.number() as u64)".into(),
        Ty::Whole(name) => format!("(random.count() as {name})"),
        Ty::Fraction => "random.fraction()".into(),
        Ty::SmallFraction => "(random.fraction() as f32)".into(),
        Ty::List(_, List::Fixed) => "&[]".into(),
        Ty::Text(Text::Plain) => "random.text()".into(),
        Ty::Text(Text::Fixed) => "\"a fixed text\"".into(),
        Ty::Text(Text::Path) => "random.text::<String>().into()".into(),
        Ty::Bytes(Bytes::Any) => "random.bytes()".into(),
        Ty::Bytes(Bytes::Shared) => "random.bytes().into()".into(),
        Ty::Bytes(Bytes::Wiped) => "phone_core::Zeroizing::new(random.bytes())".into(),
        Ty::Bytes(Bytes::Exactly(_)) => "random.exactly()".into(),
        Ty::Bytes(Bytes::Ip) => "random.ip()".into(),
        Ty::Color => "random.exactly()".into(),
        Ty::Held(inner) => match (&**inner, example(names, inner)) {
            // Rust couldn't tell which list is to go into the `Arc`.
            (_, made) if made == "Default::default()" => made,
            (Ty::List(_, List::InOrder), made) => {
                format!(
                    "({}).into()",
                    made.replacen("random.some(", "random.some::<_, Vec<_>>(", 1)
                )
            }
            (_, made) => format!("({made}).into()"),
        },
        Ty::CrossesAs(its, _) => its.example.into(),
        Ty::Named(id) => format!("make_{}(random)", names.function(*id)),
        Ty::Maybe(inner) => format!("random.maybe(|random| {})", example(names, inner)),
        Ty::Allowed(why) => format!(
            "if random.yes() {{ Ok(()) }} else {{ Err({}) }}",
            example(names, why)
        ),
        Ty::Pair(first, second) => {
            format!("({}, {})", example(names, first), example(names, second))
        }
        Ty::Map(key, value) => format!(
            "random.some::<_, Vec<_>>(|random| ({}, {})).into_iter().collect::<std::collections::BTreeMap<_, _>>()",
            example(names, key),
            example(names, value)
        ),
        Ty::List(item, List::Exactly(_)) => {
            format!("std::array::from_fn(|_| {})", example(names, item))
        }
        Ty::List(item, list) if *list == List::Set => {
            format!(
                "random.some::<_, Vec<_>>(|random| {}).into_iter().collect()",
                example(names, item)
            )
        }
        Ty::List(item, _) => format!("random.some(|random| {})", example(names, item)),
        Ty::Rows(row) => {
            let key = names.0.types[*row]
                .key
                .as_ref()
                .map(|(_, ty)| example(names, ty))
                .unwrap_or_default();
            format!(
                "random.rows(|random| make_{}(random), |random| {key})",
                names.function(*row)
            )
        }
    }
}

fn write_text(names: &Names<'_>, id: Id, ty: &TypeDef, out: &mut String) {
    let _ = writeln!(
        out,
        "pub(crate) fn text_{}(out: &mut String, from: &{}) {{",
        names.function(id),
        ty.path
    );
    let hidden = |name: &str| format!("out.push_str(\"{name}(..)\");");
    let shown = |name: &str, members: &[Member]| {
        let mut body = format!("out.push_str(\"{name}(\");\n");
        for (place, member) in members.iter().enumerate() {
            let comma = if place == 0 { "" } else { ", " };
            let _ = writeln!(
                body,
                "out.push_str(\"{comma}{}=\");",
                // Kotlin puts a name that is a word of its own in backquotes, but not in a text.
                crate::model::camel(&member.name)
            );
            body.push_str(&text(names, &member.ty, &format!("its_{}", member.name)));
        }
        body + "out.push(')');"
    };
    match &ty.shape {
        Shape::Wrapper(_) | Shape::Leaf(_) if ty.is_quiet => out.push_str(&hidden(&ty.kotlin)),
        Shape::Wrapper(inner) => {
            let name = crate::kotlin_types::wrapped_name(names.0, ty);
            let _ = write!(
                out,
                "out.push_str(\"{}({name}=\");\n{}out.push(')');",
                ty.kotlin,
                text(names, inner, "(&from.0)")
            );
        }
        Shape::Leaf(leaf) => {
            let _ = write!(
                out,
                "let _ = write!(out, \"{}(text={{}})\", {});",
                ty.kotlin,
                leaf.write.replace("{}", "from")
            );
        }
        Shape::Struct(members) => {
            let _ = writeln!(
                out,
                "let {} = from;",
                braces(
                    ty.constructor(),
                    &own_names(members),
                    ty.is_tuple,
                    hides(ty, &ty.path)
                )
            );
            out.push_str(&if ty.is_quiet {
                hidden(&ty.kotlin)
            } else {
                shown(&ty.kotlin, members)
            });
        }
        Shape::Words(variants) | Shape::Variants(variants) => {
            out.push_str("match from {\n");
            for variant in variants {
                let path = format!("{}::{}", ty.path, variant.name);
                let apart = braces(
                    &path,
                    &own_names(&variant.members),
                    variant.is_tuple,
                    hides(ty, &path),
                );
                let body = if variant.members.is_empty() {
                    format!("out.push_str(\"{}\");", variant.name)
                } else if ty.is_quiet {
                    hidden(&variant.name)
                } else {
                    shown(&variant.name, &variant.members)
                };
                let _ = writeln!(out, "{apart} => {{ {body} }}");
            }
            out.push_str(the_others(ty));
            out.push('}');
        }
    }
    out.push_str("\n}\n\n");
}

/// Lines that add the text of a value to `out`.
fn text(names: &Names<'_>, ty: &Ty, from: &str) -> String {
    let maybe = |some: &str, inner: &str, none: &str| {
        format!("match {from} {{ {some}(it) => {{ {inner} }} _ => out.push_str(\"{none}\"), }}\n")
    };
    match ty {
        // Kotlin has no number without a sign that is as long.
        Ty::Whole("u64" | "usize") => format!("let _ = write!(out, \"{{}}\", *{from} as i64);\n"),
        Ty::Whole("u128") => {
            format!("let _ = write!(out, \"{{}}\", i64::try_from(*{from}).unwrap_or(i64::MAX));\n")
        }
        Ty::Bool | Ty::Whole(_) => format!("let _ = write!(out, \"{{}}\", {from});\n"),
        Ty::Fraction | Ty::SmallFraction => format!("let _ = write!(out, \"{{:?}}\", {from});\n"),
        Ty::Text(Text::Path) => format!("out.push_str(&{from}.to_string_lossy());\n"),
        Ty::Text(_) => format!("out.push_str({from});\n"),
        Ty::Bytes(Bytes::Ip) => {
            format!("let _ = write!(out, \"{{}} bytes\", crate::pieces::ip_bytes({from}).len());\n")
        }
        Ty::Bytes(_) => format!("let _ = write!(out, \"{{}} bytes\", {from}.len());\n"),
        Ty::Color => {
            format!("let _ = write!(out, \"Rgb(number={{}})\", crate::pieces::rgb({from}));\n")
        }
        Ty::Held(inner) => text(names, inner, &format!("(&**{from})")),
        Ty::CrossesAs(its, inner) => crossing(its, from, &text(names, inner, "(&crossing)")) + "\n",
        Ty::Named(id) => format!("text_{}(out, {from});\n", names.function(*id)),
        Ty::Maybe(inner) => maybe("Some", &text(names, inner, "it"), "null"),
        Ty::Allowed(why) => maybe(
            "Err",
            &format!(
                "out.push_str(\"No(why=\"); {} out.push(')');",
                text(names, why, "it")
            ),
            "Yes",
        ),
        Ty::Pair(first, second) => format!(
            "out.push('('); {} out.push_str(\", \"); {} out.push(')');\n",
            text(names, first, &format!("(&{from}.0)")),
            text(names, second, &format!("(&{from}.1)"))
        ),
        Ty::List(item, _) => {
            format!(
                "crate::examples::list(out, {from}.iter(), |out, it| {{ {} }});\n",
                text(names, item, "it")
            )
        }
        Ty::Map(key, value) => format!(
            "crate::examples::map(out, {from}.iter(), |out, it| {{ {} }}, |out, it| {{ {} }});\n",
            text(names, key, "it"),
            text(names, value, "it")
        ),
        Ty::Rows(row) => {
            let key = names.0.types[*row]
                .key
                .as_ref()
                .map(|(_, ty)| text(names, ty, "it"))
                .unwrap_or_default();
            format!(
                "crate::examples::rows(out, {from}, |out, it| text_{}(out, it), |out, it| {{ {key} }});\n",
                names.function(*row)
            )
        }
    }
}
