//! Which crates have types that can cross. Nobody writes a list: it follows from what the core and the features are made of.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::Trouble;

pub struct Crates {
    /// Each with its folder, by the name that Rust code has for it.
    pub all: BTreeMap<String, PathBuf>,
    /// Those that the core doesn't have.
    pub only_of_features: BTreeSet<String>,
    /// Those that all apps share, from the repository `alfonso-rules`.
    shared: BTreeSet<String>,
}

/// How the `Cargo.toml` at the top names the repository of the rules that all apps share.
const SHARED: &str = "git = \"https://github.com/cortexkit/alfonso-rules.git\"";

impl Crates {
    /// Follows the `Cargo.toml` files from the core and from the list of the features.
    pub fn find(root: &Path) -> Result<Self, Trouble> {
        let mut workspace = Manifest::read(root)?;
        let shared = folders_of_shared(root, &mut workspace)?;
        let mut all = BTreeMap::new();
        follow(&root.join("phone-core"), &workspace, &mut all)?;
        let of_core: BTreeSet<String> = all.keys().cloned().collect();
        follow(&root.join("phone-all"), &workspace, &mut all)?;
        let only_of_features = all.keys().filter(|its| !of_core.contains(*its));
        let only_of_features = only_of_features.cloned().collect();
        // It has the types of the bridge itself. Its own dependencies are written by this tool.
        all.insert("phone_bytes".to_owned(), root.join("phone-bytes"));
        Ok(Self {
            all,
            only_of_features,
            shared,
        })
    }
}

/// Puts in where Cargo has the shared crates, and says which they are. They lie in a store of Cargo's own, or beside this repository while
/// somebody tries a change of them (scripts/rules-from-disk.sh).
fn folders_of_shared(root: &Path, workspace: &mut Manifest) -> Result<BTreeSet<String>, Trouble> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let said = Command::new(cargo)
        .args(["metadata", "--locked", "--format-version", "1"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cargo metadata: {error}"))?;
    if !said.status.success() {
        let why = String::from_utf8_lossy(&said.stderr);
        return Err(format!("cargo metadata: {why}"));
    }
    let said: Value =
        serde_json::from_slice(&said.stdout).map_err(|error| format!("cargo metadata: {error}"))?;
    let mut shared = BTreeSet::new();
    for (name, way) in &mut workspace.dependencies {
        if !matches!(way, Way::Shared) {
            continue;
        }
        let mut packages = said["packages"].as_array().into_iter().flatten();
        let its = packages.find(|its| its["name"] == name.as_str());
        let manifest = its.and_then(|its| its["manifest_path"].as_str());
        let folder = manifest.and_then(|file| file.strip_suffix("/Cargo.toml"));
        let folder = folder.ok_or_else(|| format!("Cargo has no folder for {name}"))?;
        *way = Way::Path(folder.to_owned());
        shared.insert(name.replace('-', "_"));
    }
    Ok(shared)
}

fn follow(
    folder: &Path,
    workspace: &Manifest,
    all: &mut BTreeMap<String, PathBuf>,
) -> Result<(), Trouble> {
    let folder = &straight(folder);
    let manifest = Manifest::read(folder)?;
    if (all.insert(manifest.name.replace('-', "_"), folder.to_owned())).is_some() {
        return Ok(());
    }
    for (name, way) in &manifest.dependencies {
        let its = match way {
            Way::Path(path) => Some(folder.join(path)),
            Way::Workspace => match workspace.dependencies.get(name) {
                Some(Way::Path(path)) => Some(workspace.folder.join(path)),
                _ => None,
            },
            Way::Shared | Way::Elsewhere => None,
        };
        if let Some(its) = its {
            follow(&its, workspace, all)?;
        }
    }
    Ok(())
}

/// Without `..`, so that a crate has the same folder on each way to it.
fn straight(folder: &Path) -> PathBuf {
    let mut straight = PathBuf::new();
    for part in folder.components() {
        if part == std::path::Component::ParentDir && straight.file_name().is_some() {
            straight.pop();
        } else {
            straight.push(part);
        }
    }
    straight
}

enum Way {
    Path(String),
    /// As the `Cargo.toml` at the top says.
    Workspace,
    /// From the repository of the rules that all apps share. Only the `Cargo.toml` at the top has such lines.
    Shared,
    /// It isn't ours.
    Elsewhere,
}

/// What is needed of a `Cargo.toml`. All of ours have one line for each dependency.
struct Manifest {
    folder: PathBuf,
    name: String,
    dependencies: BTreeMap<String, Way>,
}

impl Manifest {
    fn read(folder: &Path) -> Result<Self, Trouble> {
        let file = folder.join("Cargo.toml");
        let text =
            fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        let mut manifest = Self {
            folder: folder.to_owned(),
            name: String::new(),
            dependencies: BTreeMap::new(),
        };
        let mut section = "";
        for line in text.lines() {
            if line.starts_with('[') {
                section = line.trim();
                continue;
            }
            let Some((name, value)) = line.split_once('=') else {
                continue;
            };
            let (name, value) = (name.trim(), value.trim());
            match section {
                "[package]" if name == "name" => {
                    value.trim_matches('"').clone_into(&mut manifest.name);
                }
                // What is optional is for tests, or for something that isn't the app.
                "[dependencies]" | "[workspace.dependencies]"
                    if !value.contains("optional = true") =>
                {
                    let path = value.split_once("path = \"").map(|(_, path)| path);
                    let path = path.and_then(|path| path.split('"').next());
                    let way = match path {
                        Some(path) => Way::Path(path.to_owned()),
                        None if value.contains(SHARED) => Way::Shared,
                        None if name.ends_with(".workspace")
                            || value.contains("workspace = true") =>
                        {
                            Way::Workspace
                        }
                        None => Way::Elsewhere,
                    };
                    let name = name.trim_end_matches(".workspace").to_owned();
                    manifest.dependencies.insert(name, way);
                }
                _ => {}
            }
        }
        Ok(manifest)
    }
}

/// In front of the lines that this tool writes into the `Cargo.toml` of phone-bytes, and behind them.
const BEGIN: &str = "# From here to the end mark, scripts/mirror.sh writes the lines: every crate whose types cross.\n";
const END: &str = "# The end mark.\n";

/// The `Cargo.toml` of phone-bytes and the lock file, with exactly the crates of ours that its generated code names.
pub fn dependencies_of_bytes(
    root: &Path,
    crates: &Crates,
    used: &BTreeSet<String>,
) -> Result<(String, String), Trouble> {
    let read = |file: &str| {
        fs::read_to_string(root.join(file)).map_err(|error| format!("{file}: {error}"))
    };
    let manifest = read("phone-bytes/Cargo.toml")?;
    let parts = manifest
        .split_once(BEGIN)
        .and_then(|(before, rest)| Some((before, rest.split_once(END)?.1)));
    let (before, after) = parts.ok_or("phone-bytes/Cargo.toml has lost its two marks")?;
    let (mut lines, mut names) = (String::new(), BTreeSet::new());
    for its in used {
        let folder = (crates.all.get(its)).ok_or_else(|| format!("{its} isn't a crate of ours"))?;
        let below = folder.strip_prefix(root).unwrap_or(folder);
        let name = its.replace('_', "-");
        lines.push_str(&match crates.shared.contains(its) {
            true => format!("{name}.workspace = true\n"),
            false => format!("{name} = {{ path = \"../{}\" }}\n", below.display()),
        });
        names.insert(name);
    }
    let manifest_now = format!("{before}{BEGIN}{lines}{END}{after}");

    // Cargo would do the same, but here nothing may need a network or a folder that can be written.
    let lock = read("Cargo.lock")?;
    let begin = lock
        .find("name = \"phone-bytes\"\n")
        .ok_or("the lock file has no phone-bytes")?;
    let from = begin
        + lock[begin..]
            .find("dependencies = [\n")
            .ok_or("it has no list")?
        + 17;
    let to = from + lock[from..].find(']').ok_or("its list has no end")?;
    // Those that aren't ours, and those that its own code needs, stand outside of the marks.
    for line in (before.lines().chain(after.lines()))
        .filter(|line| line.contains(" = {") || line.contains(".workspace"))
    {
        let name = line.split([' ', '.']).next().unwrap_or_default();
        if lock.contains(&format!("name = \"{name}\"\n")) {
            names.insert(name.to_owned());
        }
    }
    let list: String = names.iter().map(|name| format!(" \"{name}\",\n")).collect();
    Ok((
        manifest_now,
        format!("{}{list}{}", &lock[..from], &lock[to..]),
    ))
}
