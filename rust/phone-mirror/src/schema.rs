//! The form that everything has in the bytes, as a schema for FlatBuffers.
//!
//! - A struct is a table.
//! - Variants that hold nothing are an `enum`. If some hold something, it's a table with a `variant` and the members of all
//!   variants, because a table for each one would cost another object for each row. Members with the same name and form share a place.
//! - A type that holds one text or number is that text or number.
//! - A list of rows is a table with the steps, or with all rows when it's `fresh`.
//!
//! Both sides are always built together, so nothing here has to stay as it is.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::Trouble;
use crate::model::{Id, Member, Model, Shape, Ty, TypeDef, camel};

/// What a value is in the bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    /// A number or `bool`, by its name in the schema.
    Plain(&'static str),
    Text,
    Bytes,
    /// An `enum` of the schema.
    Word(String),
    Table(String),
    /// A list of one of the others.
    Many(Box<Form>),
}

impl Form {
    /// Whether it lies somewhere else in the bytes, and the table only says where.
    pub fn is_apart(&self) -> bool {
        !matches!(self, Self::Plain(_) | Self::Word(_))
    }

    fn name(&self) -> String {
        match self {
            Self::Plain(name) => (*name).to_owned(),
            Self::Text => "string".to_owned(),
            Self::Bytes => "[ubyte]".to_owned(),
            Self::Word(name) | Self::Table(name) => name.clone(),
            Self::Many(of) => format!("[{}]", of.name()),
        }
    }
}

/// The place of a member in its table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub name: String,
    pub form: Form,
    /// It can be missing.
    pub is_optional: bool,
    /// Beside it stands whether it's the same as in the page before, see [`Model::followed`]. Then it's left out.
    pub is_piece: bool,
}

/// The name of the place that says so.
pub fn same(place: &str) -> String {
    format!("{place}_same")
}

/// Words that one of the two languages wants for itself, and names that every table has already.
const TAKEN: &[&str] = &[
    "as",
    "break",
    "case",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "final",
    "float",
    "for",
    "get_class",
    "goto",
    "if",
    "import",
    "in",
    "int",
    "interface",
    "is",
    "long",
    "loop",
    "match",
    "mod",
    "move",
    "native",
    "new",
    "notify",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "ref",
    "return",
    "self",
    "short",
    "static",
    "string",
    "super",
    "switch",
    "this",
    "throw",
    "trait",
    "try",
    "type",
    "union",
    "use",
    "variant",
    "void",
    "wait",
    "where",
    "while",
    "yield",
];

/// The names of tables that no type has made.
pub const BLOB: &str = "Blob";

impl Model {
    /// What a type is called in the schema.
    pub fn flat_name(&self, id: Id) -> String {
        let ty = &self.types[id];
        if ty.is_twin {
            // Only for the names of functions: it crosses as a text.
            return format!("Other{}", ty.kotlin);
        }
        ty.package.map_or_else(
            || ty.kotlin.clone(),
            |package| format!("In{}{}", large(package), ty.kotlin),
        )
    }

    /// The `enum` that says which variant a table holds.
    pub fn variant_name(&self, id: Id) -> String {
        format!("{}Variant", self.flat_name(id))
    }

    pub fn pair_name(&self, first: &Ty, second: &Ty) -> String {
        format!("PairOf{}And{}", self.word_for(first), self.word_for(second))
    }

    pub fn rows_name(&self, row: Id) -> String {
        format!("{}Rows", self.flat_name(row))
    }

    pub fn step_name(&self, row: Id) -> String {
        format!("{}Step", self.flat_name(row))
    }

    fn word_for(&self, ty: &Ty) -> String {
        match ty.bare() {
            Ty::Named(id) => self.flat_name(*id),
            Ty::Whole(name) => large(name),
            // For Rust they are different types.
            Ty::Text(crate::model::Text::Fixed) => "FixedText".to_owned(),
            Ty::Text(_) => "Text".to_owned(),
            other => format!("{other:?}")
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect(),
        }
    }

    /// The form of a value, and whether it can be missing.
    pub fn form(&self, ty: &Ty) -> (Form, bool) {
        let form = match ty {
            Ty::Bool => Form::Plain("bool"),
            Ty::Whole("i64" | "i32" | "u128") => Form::Plain("long"),
            Ty::Whole("u64" | "usize") => Form::Plain("ulong"),
            Ty::Whole(_) | Ty::Color => Form::Plain("uint"),
            Ty::Fraction => Form::Plain("double"),
            Ty::SmallFraction => Form::Plain("float"),
            Ty::Text(_) => Form::Text,
            Ty::Bytes(_) => Form::Bytes,
            Ty::Held(inner) | Ty::CrossesAs(_, inner) => return self.form(inner),
            Ty::Maybe(inner) | Ty::Allowed(inner) => return (self.form(inner).0, true),
            Ty::Named(id) => match &self.types[*id].shape {
                Shape::Wrapper(inner) => return self.form(inner),
                Shape::Leaf(_) => Form::Text,
                Shape::Words(_) => Form::Word(self.flat_name(*id)),
                Shape::Struct(_) | Shape::Variants(_) => Form::Table(self.flat_name(*id)),
            },
            Ty::Pair(first, second) => Form::Table(self.pair_name(first, second)),
            Ty::Map(key, value) => Form::Many(Box::new(Form::Table(self.pair_name(key, value)))),
            Ty::Rows(row) => Form::Table(self.rows_name(*row)),
            Ty::List(item, _) => Form::Many(Box::new(match self.form(item).0 {
                // A list of lists isn't possible.
                Form::Bytes => Form::Table(BLOB.to_owned()),
                form => form,
            })),
        };
        (form, false)
    }

    /// The places of the members of a struct.
    pub fn places(&self, members: &[Member]) -> Vec<Place> {
        members
            .iter()
            .map(|member| Place {
                is_piece: member.is_piece,
                ..self.place(&member.name, &member.ty)
            })
            .collect()
    }

    fn place(&self, name: &str, ty: &Ty) -> Place {
        let (form, is_optional) = self.form(ty);
        let is_taken = TAKEN.contains(&name);
        let name = crate::model::small(name);
        Place {
            name: if is_taken { format!("{name}_it") } else { name },
            form,
            is_optional,
            is_piece: false,
        }
    }

    /// The places of all members of all variants, and for each variant those of its own.
    pub fn variant_places(&self, ty: &TypeDef) -> (Vec<Place>, Vec<Vec<Place>>) {
        let Shape::Variants(variants) = &ty.shape else {
            return (Vec::new(), Vec::new());
        };
        let mut all: Vec<Place> = Vec::new();
        let mut each = Vec::new();
        for variant in variants {
            let its: Vec<Place> = (self.places(&variant.members).into_iter())
                .map(|mut place| {
                    if all
                        .iter()
                        .any(|other| other.name == place.name && *other != place)
                    {
                        place.name =
                            format!("{}_{}", crate::model::small(&variant.name), place.name);
                    }
                    if !all.contains(&place) {
                        all.push(place.clone());
                    }
                    place
                })
                .collect();
            each.push(its);
        }
        (all, each)
    }

    /// All pairs, and all types that stand in lists of rows, among these types.
    pub fn pairs_and_rows(&self, ids: &BTreeSet<Id>) -> (BTreeMap<String, (Ty, Ty)>, BTreeSet<Id>) {
        let (mut pairs, mut rows) = (BTreeMap::new(), BTreeSet::new());
        for id in ids {
            for ty in self.types[*id].holds() {
                self.look_for_them(ty, &mut pairs, &mut rows);
            }
        }
        (pairs, rows)
    }

    fn look_for_them(
        &self,
        ty: &Ty,
        pairs: &mut BTreeMap<String, (Ty, Ty)>,
        rows: &mut BTreeSet<Id>,
    ) {
        match ty {
            Ty::Pair(first, second) | Ty::Map(first, second) => {
                pairs.insert(
                    self.pair_name(first, second),
                    ((**first).clone(), (**second).clone()),
                );
                self.look_for_them(first, pairs, rows);
                self.look_for_them(second, pairs, rows);
            }
            Ty::Rows(row) => {
                rows.insert(*row);
            }
            Ty::Maybe(inner)
            | Ty::Held(inner)
            | Ty::CrossesAs(_, inner)
            | Ty::Allowed(inner)
            | Ty::List(inner, _) => {
                self.look_for_them(inner, pairs, rows);
            }
            _ => {}
        }
    }

    /// The whole schema.
    pub fn schema(&self) -> Result<String, Trouble> {
        let everything: BTreeSet<Id> = (0..self.types.len()).collect();
        let (pairs, rows) = self.pairs_and_rows(&everything);
        let mut out = String::from(
            crate::MADE_BY
                .replace(
                    "{from}",
                    "the types of phone-core and of the crates below it",
                )
                .as_str(),
        );
        out.push_str(
            "//\n// Only phone-flat, phone-bytes and the package `bytes` in bridge/ know that the bytes look like this. How each type gets its form\n\
             // stands in rust/phone-mirror/src/schema.rs. `= null` marks what can be missing. A list that is missing is empty.\n\
             namespace io.cortexkit.alfonso.bridge.flat;\n\n\
             table Blob {\n  bytes: [ubyte] (required);\n}\n\n\
             enum Step : ubyte { Remove, Put, Replace }\n",
        );
        // The compiler of the schema has to know an enum before a member of it can be missing.
        let mut tables = String::new();
        let mut names = BTreeSet::from([BLOB.to_owned(), "Step".to_owned()]);
        let mut is_new = |name: &str| {
            if names.insert(name.to_owned()) {
                Ok(())
            } else {
                Err(format!("two things are called {name} in the schema"))
            }
        };
        for (id, ty) in self.types.iter().enumerate() {
            let name = self.flat_name(id);
            match &ty.shape {
                Shape::Wrapper(_) | Shape::Leaf(_) => continue,
                Shape::Struct(members) => {
                    write_table(&mut tables, &name, &self.places(members), true);
                }
                Shape::Words(variants) => write_enum(&mut out, &name, variants),
                Shape::Variants(variants) => {
                    is_new(&self.variant_name(id))?;
                    write_enum(&mut out, &self.variant_name(id), variants);
                    let tag = Place {
                        name: "variant".to_owned(),
                        form: Form::Word(self.variant_name(id)),
                        is_optional: false,
                        is_piece: false,
                    };
                    let places = [vec![tag], self.variant_places(ty).0].concat();
                    write_table(&mut tables, &name, &places, false);
                }
            }
            is_new(&name)?;
        }
        for (name, (first, second)) in &pairs {
            is_new(name)?;
            write_table(
                &mut tables,
                name,
                &[self.place("first", first), self.place("second", second)],
                true,
            );
        }
        for row in &rows {
            let Some((_, key)) = &self.types[*row].key else {
                continue;
            };
            is_new(&self.step_name(*row))?;
            is_new(&self.rows_name(*row))?;
            let optional = |name: &str, form| Place {
                name: name.to_owned(),
                form,
                is_optional: true,
                is_piece: false,
            };
            let key = self.form(key).0;
            let step = [
                Place {
                    name: "step".to_owned(),
                    form: Form::Word("Step".to_owned()),
                    is_optional: false,
                    is_piece: false,
                },
                optional("key", key.clone()),
                optional("after", key),
                optional("row", Form::Table(self.flat_name(*row))),
            ];
            write_table(&mut tables, &self.step_name(*row), &step, false);
            let steps = Form::Many(Box::new(Form::Table(self.step_name(*row))));
            let list = [
                Place {
                    name: "fresh".to_owned(),
                    form: Form::Plain("bool"),
                    is_optional: false,
                    is_piece: false,
                },
                Place {
                    name: "steps".to_owned(),
                    form: steps,
                    is_optional: false,
                    is_piece: false,
                },
            ];
            write_table(&mut tables, &self.rows_name(*row), &list, false);
        }
        let mut table = "";
        for line in tables.lines() {
            table = line.strip_prefix("table ").unwrap_or(table);
            if line.contains(": [[") {
                return Err(format!(
                    "a list of lists, in the table {table}{line}: the bytes have none. Give the inner one a type of its own with a \
                     member that has a name"
                ));
            }
        }
        out.push_str(&tables);
        Ok(out)
    }
}

fn write_table(out: &mut String, name: &str, places: &[Place], can_be_required: bool) {
    let _ = writeln!(out, "\ntable {name} {{");
    for place in places {
        let end = match (&place.form, place.is_optional) {
            (Form::Plain(_) | Form::Word(_), true) => " = null",
            (Form::Text | Form::Bytes | Form::Table(_), false)
                if can_be_required && !place.is_piece =>
            {
                " (required)"
            }
            _ => "",
        };
        let _ = writeln!(out, "  {}: {}{end};", place.name, place.form.name());
        if place.is_piece {
            let _ = writeln!(out, "  {}: bool;", same(&place.name));
        }
    }
    out.push_str("}\n");
}

fn write_enum(out: &mut String, name: &str, variants: &[crate::model::Variant]) {
    let _ = writeln!(out, "\nenum {name} : ubyte {{");
    for variant in variants {
        let _ = writeln!(out, "  {},", variant.name);
    }
    out.push_str("}\n");
}

/// `question` becomes `Question`, `home_row` becomes `HomeRow`.
pub fn large(name: &str) -> String {
    let name = camel(name);
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
