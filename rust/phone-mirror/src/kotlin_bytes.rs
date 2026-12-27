//! Writes Kotlin's readers and writers of the bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::kotlin_types::{PACKAGE, Scope, full_name, small_first};
use crate::model::{Id, List, Member, Model, Shape, Ty, camel};
use crate::schema::{BLOB, Form, Place, large, same};

/// A facade keeps the bridge's entry points; each crate has its own cache of table accessors.
pub fn codecs(
    model: &Model,
    ids: &BTreeSet<Id>,
    roots: &[Id],
    class: &str,
    suffix: &str,
    from: &str,
    writes: bool,
) -> Result<BTreeMap<String, String>, String> {
    let mut groups = BTreeMap::<String, BTreeSet<Id>>::new();
    for &id in ids {
        if matches!(model.types[id].shape, Shape::Leaf(_) | Shape::Wrapper(_))
            || writes && matches!(model.types[id].shape, Shape::Words(_))
        {
            continue;
        }
        groups.entry(group(model, id)).or_default().insert(id);
    }
    let mut files = BTreeMap::new();
    let mut names = Names::new(model, "", class);
    let mut entries = String::new();
    for &id in roots {
        let reader = small_first(&group(model, id));
        let function = names.function(id);
        let ty = names.ty(id);
        if writes {
            let _ = writeln!(
                entries,
                "    fun {function}(from: {ty}): Int = {reader}.{function}(from)"
            );
        } else {
            let flat = names.flat(&model.flat_name(id));
            let last = last_parameter(&names, id, &ty);
            let args = if last.is_empty() {
                "from"
            } else {
                "from, last"
            };
            let _ = writeln!(
                entries,
                "    fun {function}(from: {flat}{last}): {ty} = {reader}.{function}({args})"
            );
        }
    }
    if writes {
        names
            .imports
            .insert("com.google.flatbuffers.FlatBufferBuilder".to_owned());
    }
    let mut facade = names.head(from);
    let args = if writes {
        "private val to: FlatBufferBuilder"
    } else {
        ""
    };
    let buffer = if writes { ", to" } else { "" };
    let _ = writeln!(facade, "internal class {class}({args}) {{");
    for (group, ids) in groups {
        let codec = format!("{group}{suffix}");
        let property = small_first(&group);
        let _ = writeln!(
            facade,
            "    private var cached{group}: {codec}? = null\n    internal val {property}: {codec}\n        get() = cached{group} ?: {codec}(this{buffer}).also {{ cached{group} = it }}"
        );
        let names = Names::new(model, &group, class);
        let text = if writes {
            writer(names, &ids, &codec, from)
        } else {
            reader(names, &ids, &codec, from)
        }?;
        files.insert(format!("{codec}.kt"), text);
    }
    let _ = write!(facade, "\n{entries}}}\n");
    files.insert(format!("{class}.kt"), facade);
    Ok(files)
}

fn group(model: &Model, id: Id) -> String {
    let ty = &model.types[id];
    let krate = ty.path.split("::").next().unwrap();
    ty.package.map(large).unwrap_or_else(|| {
        krate
            .trim_start_matches("phone_")
            .split('_')
            .map(large)
            .collect()
    })
}

fn fits_jvm(class: &str, body: &str, accessors: usize, imports: usize) -> Result<(), String> {
    let functions = body
        .lines()
        .filter(|line| line.starts_with("    fun ") || line.starts_with("    private fun "))
        .count();
    // Field and method references, names and descriptors dominate the pool. Repeated instructions share their entries.
    let estimated_pool = accessors * 12 + functions * 16 + imports * 4 + body.len() / 20;
    if functions > 2_500 || estimated_pool > 32_767 {
        Err(format!(
            "{class} is too large for the JVM: {functions} functions, approximately {estimated_pool} constant pool entries"
        ))
    } else {
        Ok(())
    }
}

struct Names<'a> {
    model: &'a Model,
    group: &'a str,
    facade: &'a str,
    /// The types are in many packages, and many of their names are in more than one. So each stands with its package.
    imports: BTreeSet<String>,
    /// The accessors that are used again and again, one for each place where one is needed.
    accessors: Vec<(String, String)>,
    /// The same member of the page before, while a member is read that is compared with it.
    last: Option<String>,
}

impl<'a> Names<'a> {
    fn new(model: &'a Model, group: &'a str, facade: &'a str) -> Self {
        Self {
            model,
            group,
            facade,
            imports: BTreeSet::new(),
            accessors: Vec::new(),
            last: None,
        }
    }

    /// `HomeRow` in the package of the bridge, and `PageOfQuestion` for `question.Page`, with an import that says so.
    fn ty(&mut self, id: Id) -> String {
        let ty = &self.model.types[id];
        match ty.package {
            None => {
                self.imports.insert(full_name(ty));
                ty.kotlin.clone()
            }
            Some(package) => {
                let alias = format!("{}Of{}", ty.kotlin, large(package));
                self.imports.insert(format!("{} as {alias}", full_name(ty)));
                alias
            }
        }
    }

    /// A type as it stands behind a colon. Its own types have the names that this file gives them, because two of them can be called
    /// the same.
    fn written(&mut self, ty: &Ty) -> String {
        match ty {
            Ty::Named(id) => self.ty(*id),
            Ty::Held(inner) => self.written(inner),
            Ty::Maybe(inner) => format!("{}?", self.written(inner)),
            Ty::List(inner, _) => format!("List<{}>", self.written(inner)),
            _ => {
                let mut scope = Scope::new(Some("bytes"));
                let written = scope.ty(self.model, ty);
                self.imports.extend(scope.imports);
                written
            }
        }
    }

    /// The generated class for a table or an `enum` of the schema.
    fn flat(&mut self, name: &str) -> String {
        self.imports
            .insert(format!("{PACKAGE}.flat.{name} as Flat{name}"));
        format!("Flat{name}")
    }

    fn accessor(&mut self, of: &str, function: &str, place: &str) -> String {
        let name = format!("{function}{}", large(place));
        let class = self.flat(of);
        self.accessors.push((name.clone(), class));
        name
    }

    /// An accessor for a table of this type. While the table of a type that holds itself is read, the same place is read once more
    /// further inside. So there each reading gets an accessor of its own.
    fn accessor_for(&mut self, ty: &Ty, of: &str, function: &str, place: &str) -> String {
        if self.model.holds_itself(ty) {
            format!("{}()", self.flat(of))
        } else {
            self.accessor(of, function, place)
        }
    }

    fn function(&self, id: Id) -> String {
        small_first(&self.model.flat_name(id))
    }

    fn calls(&self, id: Id) -> String {
        let function = self.function(id);
        let group = group(self.model, id);
        if group == self.group {
            function
        } else {
            format!("all.{}.{function}", small_first(&group))
        }
    }

    fn by_hand(&mut self, name: &str) -> String {
        self.imports.insert(format!("{PACKAGE}.{name}"));
        name.to_owned()
    }

    fn head(&self, from: &str) -> String {
        let mut out = crate::MADE_BY.replace("{from}", from);
        let _ = write!(out, "package {PACKAGE}.bytes\n\n");
        for import in &self.imports {
            let _ = writeln!(out, "import {import}");
        }
        out.push('\n');
        out
    }
}

// ---- Reading ----

fn reader(
    mut names: Names<'_>,
    ids: &BTreeSet<Id>,
    class: &str,
    from: &str,
) -> Result<String, String> {
    let model = names.model;
    let mut body = String::new();
    for id in ids {
        let ty = &model.types[*id];
        let (function, flat) = (names.function(*id), model.flat_name(*id));
        match &ty.shape {
            Shape::Wrapper(_) | Shape::Leaf(_) => {}
            Shape::Words(_) => {
                let its = names.ty(*id);
                let _ = writeln!(
                    body,
                    "\n    fun {function}(number: Int): {its} = {its}.entries[number]"
                );
            }
            Shape::Struct(members) => {
                let (its, flat) = (names.ty(*id), names.flat(&flat));
                if members.is_empty() {
                    let _ = writeln!(body, "\n    fun {function}(from: {flat}) = {its}()");
                    continue;
                }
                let last = last_parameter(&names, *id, &its);
                let _ = writeln!(
                    body,
                    "\n    fun {function}(from: {flat}{last}): {its} = {its}("
                );
                for (member, place) in members.iter().zip(model.places(members)) {
                    let value = read_member(&mut names, &function, member, &place, "last");
                    let _ = writeln!(
                        body,
                        "        {} = {value},",
                        crate::kotlin_types::member_name(member)
                    );
                }
                body.push_str("    )\n");
            }
            Shape::Variants(variants) => {
                let (its, flat, tag) = (
                    names.ty(*id),
                    names.flat(&flat),
                    names.flat(&model.variant_name(*id)),
                );
                let _ = writeln!(
                    body,
                    "\n    fun {function}(from: {flat}{}): {its} = when (val variant = from.variant()) {{",
                    last_parameter(&names, *id, &its)
                );
                for (variant, places) in variants.iter().zip(model.variant_places(ty).1) {
                    let _ = write!(body, "        {tag}.{0} -> {its}.{0}", variant.name);
                    if !variant.members.is_empty() {
                        let its_function = format!("{function}{}", variant.name);
                        let values: Vec<String> = (variant.members.iter().zip(places))
                            .map(|(member, place)| {
                                let last = format!("(last as? {its}.{})", variant.name);
                                let value =
                                    read_member(&mut names, &its_function, member, &place, &last);
                                format!("{} = {value}", crate::kotlin_types::member_name(member))
                            })
                            .collect();
                        let on_one_line = values.join(", ");
                        if on_one_line.len() < 70 {
                            let _ = write!(body, "({on_one_line})");
                        } else {
                            let _ = write!(
                                body,
                                "(\n            {},\n        )",
                                values.join(",\n            ")
                            );
                        }
                    }
                    body.push('\n');
                }
                let _ = writeln!(
                    body,
                    "        else -> throw BadBytes(\"{its} $variant\")\n    }}"
                );
            }
        }
    }
    let (pairs, rows) = model.pairs_and_rows(ids);
    for (name, (first, second)) in &pairs {
        let function = small_first(name);
        let flat = names.flat(name);
        let values: Vec<String> = [("first", first), ("second", second)]
            .into_iter()
            .map(|(name, ty)| {
                let (form, is_optional) = model.form(ty);
                read_field(
                    &mut names,
                    &function,
                    ty,
                    &Place {
                        name: name.to_owned(),
                        form,
                        is_optional,
                        is_piece: false,
                    },
                )
            })
            .collect();
        let _ = writeln!(
            body,
            "\n    private fun {function}(from: {flat}) = Pair({})",
            values.join(", ")
        );
    }
    for row in &rows {
        let Some((_, key)) = &model.types[*row].key else {
            continue;
        };
        let (step_name, list_name) = (model.step_name(*row), model.rows_name(*row));
        let function = small_first(&list_name);
        let (its, step_class, list_class) = (
            names.ty(*row),
            names.flat(&step_name),
            names.flat(&list_name),
        );
        let (steps, changes, change) = (
            names.flat("Step"),
            names.by_hand("ListChange"),
            names.by_hand("Change"),
        );
        let step = names.accessor(&step_name, &function, "Step");
        let row_accessor = names.accessor(&model.flat_name(*row), &function, "Row");
        let place = |name: &str, is_optional| Place {
            name: name.to_owned(),
            form: model.form(key).0,
            is_optional,
            is_piece: false,
        };
        let removed = read_field(&mut names, &function, key, &place("key", false));
        let after = read_field(
            &mut names,
            &function,
            &Ty::Maybe(Box::new(key.clone())),
            &place("after", true),
        );
        let row_function = names.calls(*row);
        let _ = write!(
            body,
            "\n    private fun {function}(from: {list_class}): {changes}<{its}> {{\n\
             \x20       val count = from.stepsLength()\n\
             \x20       if (from.fresh()) return {changes}.Fresh(list(count) {{ {row_function}(from.steps({step}, it).row({row_accessor})) }})\n\
             \x20       return {changes}.Changes(\n\
             \x20           list(count) {{ place ->\n\
             \x20               {function}Step(from.steps({step}, place))\n\
             \x20           }},\n\
             \x20       )\n\
             \x20   }}\n\n\
             \x20   private fun {function}Step(from: {step_class}): {change}<{its}> = when (val step = from.step()) {{\n\
             \x20       {steps}.Remove -> {change}.Remove({removed})\n\
             \x20       {steps}.Put -> {change}.Put({after}, {row_function}(from.row({row_accessor})))\n\
             \x20       {steps}.Replace -> {change}.Replace({row_function}(from.row({row_accessor})))\n\
             \x20       else -> throw BadBytes(\"step $step\")\n\
             \x20   }}\n"
        );
    }
    fits_jvm(class, &body, names.accessors.len(), names.imports.len())?;
    let mut out = names.head(from);
    out.push_str("/**\n");
    out.push_str(
        " * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So\n \
         * only one thread may use it. Only a type that can hold itself gets a new one each time.\n */\n",
    );
    let _ = writeln!(
        out,
        "internal class {class}(private val all: {}) {{",
        names.facade
    );
    let mut lines: Vec<String> = names
        .accessors
        .iter()
        .map(|(name, class)| format!("    private val {name} = {class}()\n"))
        .collect();
    lines.sort();
    lines.dedup();
    out.extend(lines);
    out.push_str(&body);
    out.push_str("}\n");
    Ok(out)
}

/// A page of a feature is read with the one before it beside it.
fn last_parameter(names: &Names<'_>, id: Id, its: &str) -> String {
    if names.model.followed.contains(&id) {
        format!(", last: {its}? = null")
    } else {
        String::new()
    }
}

/// The value of a member. When Rust says that it hasn't changed since the last page, it's the very same object as there, and nothing is
/// read.
fn read_member(
    names: &mut Names<'_>,
    function: &str,
    member: &Member,
    place: &Place,
    last: &str,
) -> String {
    let name = crate::kotlin_types::member_name(member);
    let its = names.model.beside(&member.ty);
    if member.is_followed && its.is_some_and(|its| names.model.followed.contains(&its)) {
        names.last = Some(format!("{last}?.{name}"));
    }
    let value = read_field(names, function, &member.ty, place);
    names.last = None;
    if member.is_piece {
        let same = large(&same(&place.name));
        let same = format!("{}{}", same[..1].to_lowercase(), &same[1..]);
        format!("if (from.{same}()) before({last}).{name} else {value}")
    } else {
        value
    }
}

/// The value of a member from the table `from`.
fn read_field(names: &mut Names<'_>, function: &str, ty: &Ty, place: &Place) -> String {
    let method = camel(&place.name);
    let has = format!("from.has{}()", large(&place.name));
    match ty {
        Ty::Held(inner) | Ty::CrossesAs(_, inner) => read_field(names, function, inner, place),
        Ty::Maybe(inner) => match &place.form {
            Form::Plain(_) | Form::Word(_) => {
                let value = read_field(names, function, inner, place);
                format!("if ({has}) {value} else null")
            }
            Form::Text => {
                let value = read(names, inner, "it");
                if value == "it" {
                    format!("from.{method}()")
                } else {
                    format!("from.{method}()?.let {{ {value} }}")
                }
            }
            Form::Bytes => {
                let value = match inner.bare() {
                    // A type of its own around the bytes.
                    Ty::Named(id) => format!("{}(bytes(it))", names.ty(*id)),
                    _ => "bytes(it)".to_owned(),
                };
                format!("from.{method}AsByteBuffer()?.let {{ {value} }}")
            }
            Form::Table(of) => {
                let accessor = names.accessor_for(inner, of, function, &place.name);
                format!(
                    "from.{method}({accessor})?.let {{ {} }}",
                    read(names, inner, "it")
                )
            }
            Form::Many(_) => {
                let value = read_field(names, function, inner, place);
                format!("if (from.{method}Vector() == null) null else {value}")
            }
        },
        Ty::Allowed(why) => {
            let allowed = names.by_hand("Allowed");
            let inner = Ty::Maybe(why.clone());
            let why = read_field(names, function, &inner, place);
            format!("({why})?.let {{ {allowed}.No(it) }} ?: {allowed}.Yes")
        }
        Ty::Named(id) if matches!(names.model.types[*id].shape, Shape::Wrapper(_)) => {
            let Shape::Wrapper(inner) = names.model.types[*id].shape.clone() else {
                unreachable!()
            };
            let value = read_field(names, function, &inner, place);
            format!("{}({value})", names.ty(*id))
        }
        Ty::Map(key, value) => {
            let pair = names.model.pair_name(key, value);
            let accessor = names.accessor(&pair, function, &place.name);
            format!(
                "list(from.{method}Length()) {{ {}(from.{method}({accessor}, it)) }}.toMap()",
                small_first(&pair)
            )
        }
        Ty::List(item, list) => {
            let end = if *list == List::Set { ".toSet()" } else { "" };
            let (form, _) = names.model.form(item);
            let value = match form {
                Form::Table(of) => {
                    let accessor = names.accessor_for(item, &of, function, &place.name);
                    read(names, item, &format!("from.{method}({accessor}, it)"))
                }
                Form::Bytes => {
                    let accessor = names.accessor(BLOB, function, &place.name);
                    format!("bytes(from.{method}({accessor}, it).bytesAsByteBuffer())")
                }
                _ => read(names, item, &format!("from.{method}(it)")),
            };
            format!("list(from.{method}Length()) {{ {value} }}{end}")
        }
        _ => match &place.form {
            Form::Bytes => format!("bytes(from.{method}AsByteBuffer())"),
            Form::Table(of) => {
                let accessor = names.accessor_for(ty, of, function, &place.name);
                read(names, ty, &format!("from.{method}({accessor})"))
            }
            _ => read(names, ty, &format!("from.{method}()")),
        },
    }
}

fn read(names: &mut Names<'_>, ty: &Ty, from: &str) -> String {
    match ty {
        Ty::Held(inner) | Ty::CrossesAs(_, inner) => read(names, inner, from),
        Ty::Color => format!("{}({from}.toInt())", names.by_hand("Rgb")),
        Ty::Named(id) => match names.model.types[*id].shape.clone() {
            Shape::Wrapper(inner) => {
                let value = read(names, &inner, from);
                format!("{}({value})", names.ty(*id))
            }
            Shape::Leaf(_) => format!("{}({from})", names.ty(*id)),
            _ => match names.last.take() {
                Some(last) => format!("{}({from}, {last})", names.calls(*id)),
                None => format!("{}({from})", names.calls(*id)),
            },
        },
        Ty::Pair(first, second) => format!(
            "{}({from})",
            small_first(&names.model.pair_name(first, second))
        ),
        Ty::Rows(row) => format!("{}({from})", small_first(&names.model.rows_name(*row))),
        _ => from.to_owned(),
    }
}

// ---- Writing ----

fn writer(
    mut names: Names<'_>,
    ids: &BTreeSet<Id>,
    class: &str,
    from: &str,
) -> Result<String, String> {
    let model = names.model;
    let mut body = String::new();
    for id in ids {
        let ty = &model.types[*id];
        let (function, flat) = (names.function(*id), model.flat_name(*id));
        match &ty.shape {
            Shape::Wrapper(_) | Shape::Leaf(_) | Shape::Words(_) => {}
            Shape::Struct(members) => {
                let (its, flat) = (names.ty(*id), names.flat(&flat));
                let _ = writeln!(body, "\n    fun {function}(from: {its}): Int {{");
                write_table(
                    &mut names,
                    &mut body,
                    &flat,
                    None,
                    members,
                    &model.places(members),
                    "        ",
                );
                body.push_str("    }\n");
            }
            Shape::Variants(variants) => {
                let (its, flat, tag) = (
                    names.ty(*id),
                    names.flat(&flat),
                    names.flat(&model.variant_name(*id)),
                );
                let _ = writeln!(
                    body,
                    "\n    fun {function}(from: {its}): Int = when (from) {{"
                );
                for (variant, places) in variants.iter().zip(model.variant_places(ty).1) {
                    let is = if variant.members.is_empty() {
                        ""
                    } else {
                        "is "
                    };
                    let _ = writeln!(body, "        {is}{its}.{} -> {{", variant.name);
                    let tag = format!("{tag}.{}", variant.name);
                    write_table(
                        &mut names,
                        &mut body,
                        &flat,
                        Some(&tag),
                        &variant.members,
                        &places,
                        "            ",
                    );
                    body.push_str("        }\n");
                }
                body.push_str("    }\n");
            }
        }
    }
    for (name, (first, second)) in model.pairs_and_rows(ids).0 {
        let flat = names.flat(&name);
        let types = format!("{}, {}", names.written(&first), names.written(&second));
        let _ = writeln!(
            body,
            "\n    private fun {}(from: Pair<{types}>): Int {{",
            small_first(&name)
        );
        let member = |name: &str, ty: &Ty| Member {
            rust: name.to_owned(),
            name: name.to_owned(),
            docs: String::new(),
            ty: ty.clone(),
            is_shared: false,
            is_piece: false,
            is_followed: false,
        };
        let members = [member("first", &first), member("second", &second)];
        write_table(
            &mut names,
            &mut body,
            &flat,
            None,
            &members,
            &model.places(&members),
            "        ",
        );
        body.push_str("    }\n");
    }
    for row in model.pairs_and_rows(ids).1 {
        let Some((_, key)) = &model.types[row].key else {
            continue;
        };
        let (step_name, list_name) = (model.step_name(row), model.rows_name(row));
        let function = small_first(&list_name);
        let (its, step_class, list_class) = (
            names.ty(row),
            names.flat(&step_name),
            names.flat(&list_name),
        );
        let (steps, changes, change) = (
            names.flat("Step"),
            names.by_hand("ListChange"),
            names.by_hand("Change"),
        );
        let key_type = {
            let mut scope = Scope::new(Some("bytes"));
            let name = scope.ty(model, key);
            names.imports.extend(scope.imports);
            name
        };
        let write_key = write_apart(&names, key, "it", "");
        let row_function = names.calls(row);
        let _ = write!(
            body,
            "\n    private fun {function}(from: {changes}<{its}>): Int {{\n\
             \x20       val steps = when (from) {{\n\
             \x20           is {changes}.Fresh -> places(from.rows) {{ {function}Step({steps}.Put, null, null, it) }}\n\
             \x20           is {changes}.Changes -> places(from.steps) {{ {function}Step(it) }}\n\
             \x20       }}\n\
             \x20       {list_class}.start{list_name}(to)\n\
             \x20       {list_class}.addFresh(to, from is {changes}.Fresh)\n\
             \x20       {list_class}.addSteps(to, steps)\n\
             \x20       return {list_class}.end{list_name}(to)\n\
             \x20   }}\n\n\
             \x20   private fun {function}Step(from: {change}<{its}>): Int = when (from) {{\n\
             \x20       is {change}.Remove -> {function}Step({steps}.Remove, from.key as {key_type}, null, null)\n\
             \x20       is {change}.Put -> {function}Step({steps}.Put, null, from.after as {key_type}?, from.row)\n\
             \x20       is {change}.Replace -> {function}Step({steps}.Replace, null, null, from.row)\n\
             \x20   }}\n\n\
             \x20   private fun {function}Step(step: Int, key: {key_type}?, after: {key_type}?, row: {its}?): Int {{\n\
             \x20       val itsKey = key?.let {{ {write_key} }} ?: 0\n\
             \x20       val itsAfter = after?.let {{ {write_key} }} ?: 0\n\
             \x20       val itsRow = row?.let {{ {row_function}(it) }} ?: 0\n\
             \x20       {step_class}.start{step_name}(to)\n\
             \x20       {step_class}.addStep(to, step)\n\
             \x20       {step_class}.addKey(to, itsKey)\n\
             \x20       {step_class}.addAfter(to, itsAfter)\n\
             \x20       {step_class}.addRow(to, itsRow)\n\
             \x20       return {step_class}.end{step_name}(to)\n\
             \x20   }}\n"
        );
    }
    names
        .imports
        .insert("com.google.flatbuffers.FlatBufferBuilder".to_owned());
    fits_jvm(class, &body, 0, names.imports.len())?;
    let mut out = names.head(from);
    let _ = write!(
        out,
        "/** Each function puts one value into the buffer and returns its place there. */\n\
         internal class {class}(private val all: {}, to: FlatBufferBuilder) : Writing(to) {{",
        names.facade,
    );
    // The first function follows the brace at once.
    out.push('\n');
    out.push_str(body.trim_start_matches('\n'));
    out.push_str("}\n");
    Ok(out)
}

fn write_table(
    names: &mut Names<'_>,
    body: &mut String,
    flat: &str,
    tag: Option<&str>,
    members: &[Member],
    places: &[Place],
    indent: &str,
) {
    let table = flat.trim_start_matches("Flat");
    // Whatever lies apart has to be written before the table begins.
    for (member, place) in members.iter().zip(places) {
        if place.form.is_apart() {
            let from = format!("from.{}", crate::kotlin_types::member_name(member));
            let value = write_apart_or_nothing(names, &member.ty, &from);
            let _ = writeln!(body, "{indent}val {} = {value}", local(&place.name));
        }
    }
    let _ = writeln!(body, "{indent}{flat}.start{table}(to)");
    if let Some(tag) = tag {
        let _ = writeln!(body, "{indent}{flat}.addVariant(to, {tag})");
    }
    for (member, place) in members.iter().zip(places) {
        let from = format!("from.{}", crate::kotlin_types::member_name(member));
        let (name, add) = (
            local(&place.name),
            format!("{flat}.add{}", large(&place.name)),
        );
        let _ = if place.form.is_apart() {
            writeln!(body, "{indent}{add}(to, {name})")
        } else if let Ty::Allowed(why) = member.ty.bare() {
            let why = plain(names, why, "it.why");
            let allowed = names.by_hand("Allowed");
            writeln!(
                body,
                "{indent}({from} as? {allowed}.No)?.let {{ present {{ {add}(to, {why}) }} }}"
            )
        } else if let Ty::Maybe(inner) = member.ty.bare() {
            writeln!(
                body,
                "{indent}{from}?.let {{ present {{ {add}(to, {}) }} }}",
                plain(names, inner, "it")
            )
        } else {
            writeln!(
                body,
                "{indent}{add}(to, {})",
                plain(names, &member.ty, &from)
            )
        };
    }
    let _ = writeln!(
        body,
        "{indent}{}{flat}.end{table}(to)",
        if tag.is_some() { "" } else { "return " }
    );
}

/// The name of a variable in a function that writes. `to` is the buffer, and `from` the value.
fn local(name: &str) -> String {
    match name {
        "to" | "from" => format!("its{}", large(name)),
        _ => camel(name),
    }
}

fn plain(names: &Names<'_>, ty: &Ty, from: &str) -> String {
    match ty.bare() {
        Ty::Named(id) => match &names.model.types[*id].shape {
            Shape::Wrapper(inner) => {
                let its = crate::kotlin_types::wrapped_name(names.model, &names.model.types[*id]);
                plain(names, inner, &format!("{from}.{its}"))
            }
            _ => format!("{from}.ordinal"),
        },
        Ty::Color => format!("{from}.number.toLong()"),
        _ => from.to_owned(),
    }
}

/// 0 is no place, which is how something is left out.
fn write_apart_or_nothing(names: &mut Names<'_>, ty: &Ty, from: &str) -> String {
    match ty.bare() {
        Ty::Maybe(inner) => match inner.bare() {
            // An empty list isn't the same as none.
            Ty::List(..) | Ty::Map(..) => format!(
                "{from}?.let {{ {} }} ?: 0",
                write_apart(names, inner, "it", ", evenIfEmpty = true")
            ),
            _ => format!(
                "{from}?.let {{ {} }} ?: 0",
                write_apart(names, inner, "it", "")
            ),
        },
        Ty::Allowed(why) => {
            let allowed = names.by_hand("Allowed");
            let why = write_apart(names, why, "it.why", "");
            format!("({from} as? {allowed}.No)?.let {{ {why} }} ?: 0")
        }
        _ => write_apart(names, ty, from, ""),
    }
}

fn write_apart(names: &Names<'_>, ty: &Ty, from: &str, end: &str) -> String {
    match ty.bare() {
        Ty::Text(_) => format!("text({from})"),
        Ty::Bytes(_) => format!("bytes({from})"),
        Ty::Named(id) => {
            let its = &names.model.types[*id];
            match &its.shape {
                Shape::Leaf(_) => format!("text({from}.text)"),
                Shape::Wrapper(inner) => {
                    let name = crate::kotlin_types::wrapped_name(names.model, its);
                    write_apart(names, inner, &format!("{from}.{name}"), end)
                }
                _ => format!("{}({from})", names.calls(*id)),
            }
        }
        Ty::Pair(first, second) => format!(
            "{}({from})",
            small_first(&names.model.pair_name(first, second))
        ),
        Ty::Map(key, value) => format!(
            "places({from}.entries{end}) {{ {}(it.toPair()) }}",
            small_first(&names.model.pair_name(key, value))
        ),
        Ty::Rows(row) => format!("{}({from})", small_first(&names.model.rows_name(*row))),
        Ty::List(item, _) => match names.model.form(item).0 {
            Form::Bytes => format!("places({from}{end}) {{ blob(it) }}"),
            form if form.is_apart() => format!(
                "places({from}{end}) {{ {} }}",
                write_apart(names, item, "it", "")
            ),
            Form::Word(_) => format!("ordinals({from}{end}) {{ {} }}", plain(names, item, "it")),
            Form::Plain("uint") => format!("smallNumbers({from}{end})"),
            Form::Plain("long" | "ulong") => format!("numbers({from}{end})"),
            Form::Plain("float") => format!("smallFractions({from}{end})"),
            Form::Plain("double") => format!("fractions({from}{end})"),
            Form::Plain("bool") => format!("yesOrNo({from}{end})"),
            other => unreachable!("nobody has needed a list of {other:?} yet"),
        },
        other => unreachable!(
            "{other:?} doesn't lie apart, or nobody has needed it in Kotlin's writer yet"
        ),
    }
}
