//! The folders of the worlds as they lie beside this crate, so that a test can also break one.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use phone_core::{Call, Millis};
use phone_demo::{Files, Mistake, World};
use serde_json::Value;

/// A world on the disk.
#[derive(Clone)]
pub struct Folder {
    files: BTreeMap<String, Vec<u8>>,
}

impl Folder {
    /// The folder with this name.
    pub fn read(name: &str) -> Self {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        let mut files = BTreeMap::new();
        gather(&folder, &folder, &mut files);
        Self { files }
    }

    pub fn json(&self, name: &str) -> Value {
        serde_json::from_slice(&self.files[name]).expect("it's JSON")
    }

    pub fn put(&mut self, name: &str, content: impl Into<Vec<u8>>) {
        self.files.insert(name.to_owned(), content.into());
    }

    /// Changes the index.
    pub fn index(&mut self, change: impl FnOnce(&mut Value)) {
        let mut index = self.json("index.json");
        change(&mut index);
        self.put("index.json", index.to_string());
    }

    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.files.keys().filter(|name| name.ends_with(".json"))
    }

    pub fn world(&self, now: Millis) -> Result<World, Mistake> {
        let files: Files<'_> = (self.files.iter())
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        World::read(&files, phone_demo::DEMO_MARK, now)
    }
}

fn gather(top: &Path, folder: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(folder).expect("the folder is there") {
        let path = entry.expect("a file").path();
        if path.is_dir() {
            gather(top, &path, files);
        } else {
            let name = path.strip_prefix(top).expect("it's in there");
            let name = name.to_string_lossy().replace('\\', "/");
            files.insert(name, fs::read(&path).expect("a file that can be read"));
        }
    }
}

/// A call as the core makes one.
pub fn call(operation: &str, params: &Value) -> Call {
    Call {
        service: "somebody",
        // The core has all its operations as constants. A test reads some from a file.
        operation: Box::leak(operation.to_owned().into_boxed_str()),
        params: params.to_string(),
    }
}
