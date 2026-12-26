//! Writes everything between Rust and Kotlin from the types of `phone-core` and `phone-all`. No part of the app: `scripts/mirror.sh` runs it, and what it
//! writes is in the repository.

mod choices;
mod crates;
mod docs;
mod kotlin_bytes;
mod kotlin_pages;
mod kotlin_types;
mod model;
mod rust_side;
mod schema;
mod source;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crates::{Crates, dependencies_of_bytes};
use model::Model;
use source::Sources;

/// The first line of each file. `{from}` is what it was made from.
const MADE_BY: &str = "// Made by rust/phone-mirror from {from}. To change it, change the type there and run scripts/mirror.sh.\n";

/// What is wrong, for whoever has changed a type. It names the type.
type Trouble = String;

/// Writes one file below the folder of the repository.
fn write(root: &Path, name: &str, text: &str) -> Result<(), Trouble> {
    // The crate that gets the code can't call itself by its name.
    let text = if name.ends_with(".rs") {
        text.replace("phone_bytes::", "crate::")
    } else {
        text.to_owned()
    };
    let file = root.join(name);
    let folder = file.parent().unwrap_or(root);
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(&file, text))
        .map_err(|error| format!("{}: {error}", file.display()))
}

fn run() -> Result<(), Trouble> {
    let mut arguments = std::env::args().skip(1).map(PathBuf::from);
    let (Some(from), Some(to)) = (arguments.next(), arguments.next()) else {
        return Err(
            "phone-mirror <the folder with all crates> <the folder of a repository to write into>"
                .to_owned(),
        );
    };
    let crates = Crates::find(&from)?;
    let model = Model::new(Sources::read(&from, &crates)?, &crates)?;
    kotlin_types::are_free(&model)?;
    let for_tests = "bridge/src/generatedTest/kotlin/io/cortexkit/alfonso/bridge/bytes";
    let (down, up) = (
        model.reached_from(&model.down),
        model.reached_from(&model.up),
    );
    let only_up = &up - &down;
    if let Some(id) = down
        .iter()
        .find(|id| model.types[**id].has_fewer_variants())
    {
        return Err(format!(
            "{} goes down to Kotlin, so all of its variants have to cross",
            model.types[*id].path
        ));
    }

    write(&to, "rust/phone-flat/bridge.fbs", &model.schema()?)?;
    let rust = "rust/phone-bytes/src/generated";
    write(
        &to,
        &format!("{rust}/write.rs"),
        &rust_side::writers(&model, &down, "the types that go down", ""),
    )?;
    write(
        &to,
        &format!("{rust}/read.rs"),
        &rust_side::readers(&model, &up, "the types that come up")?,
    )?;
    write(
        &to,
        &format!("{rust}/write_up.rs"),
        &rust_side::writers(
            &model,
            &only_up,
            "the types that only come up, for tests",
            "use crate::generated::write::*;\n",
        ),
    )?;
    write(
        &to,
        &format!("{rust}/examples.rs"),
        &rust_side::examples(&model),
    )?;

    let kotlin = "bridge/src/generated/kotlin/io/cortexkit/alfonso/bridge";
    for (name, text) in kotlin_types::files(&model) {
        write(&to, &format!("{kotlin}/{name}"), &text)?;
    }
    let pages = kotlin_pages::pages(&model)?;
    write(&to, &format!("{kotlin}/Pages.kt"), &pages)?;
    let reader = kotlin_bytes::reader(
        &model,
        &down,
        "DownReader",
        "Reads what the core gives.",
        "the types that go down",
    );
    write(&to, &format!("{kotlin}/bytes/DownReader.kt"), &reader)?;
    let writer = kotlin_bytes::writer(
        &model,
        &up,
        "UpWriter",
        "Writes what goes to the core.",
        "the types that come up",
    );
    write(&to, &format!("{kotlin}/bytes/UpWriter.kt"), &writer)?;
    let says =
        "Reads what goes to the core, so that a test can compare it with what Rust has made.";
    let reader = kotlin_bytes::reader(
        &model,
        &up,
        "UpReader",
        says,
        "the types that come up, for tests",
    );
    write(&to, &format!("{for_tests}/UpReader.kt"), &reader)?;
    let writer = kotlin_bytes::writer(
        &model,
        &down,
        "DownWriter",
        "Writes what the core gives, for a core that is made for tests.",
        "the types that go down, for tests",
    );
    write(&to, &format!("{for_tests}/DownWriter.kt"), &writer)?;
    // The generated code names the types by their crates, so phone-bytes has to have exactly these.
    let used = (model.types.iter()).filter_map(|ty| ty.path.split("::").next());
    let used = used.filter(|its| crates.all.contains_key(*its) && *its != "phone_bytes");
    let used = used.map(Into::into).collect();
    let (manifest, lock) = dependencies_of_bytes(&from, &crates, &used)?;
    write(&to, "rust/phone-bytes/Cargo.toml", &manifest)?;
    write(&to, "rust/Cargo.lock", &lock)?;
    for note in &model.notes {
        println!("  {note}");
    }
    let can = model.can_be_made();
    for (id, ty) in model.types.iter().enumerate() {
        if !can.contains(&id) {
            println!(
                "  the tests can't make a {}: with `pub fn for_tests` in its crate they could",
                ty.path
            );
        }
    }
    println!(
        "{} types, {} of them go down and {} come up",
        model.types.len(),
        down.len(),
        up.len()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(trouble) => {
            eprintln!("phone-mirror: {trouble}");
            ExitCode::FAILURE
        }
    }
}
