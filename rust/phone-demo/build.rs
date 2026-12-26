//! Puts the files of the worlds into the library, so that the app needs no folder for them.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

use flate2::{Compression, write::DeflateEncoder};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets it"));
    pack_demo(&out);
    if env::var_os("CARGO_FEATURE_TEST_WORLD").is_some() {
        embed_test_world(&out);
    }
}

fn files_of(folder: &str) -> Vec<(String, PathBuf)> {
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets it"));
    let world = here.join(folder);
    println!("cargo::rerun-if-changed={}", world.display());
    let mut files = Vec::new();
    gather(&world, &mut files);
    let mut files: Vec<_> = files
        .into_iter()
        .filter_map(|file| {
            let name = file.strip_prefix(&world).expect("it's in there");
            // The index uses forward slashes even on a computer that doesn't.
            let name = name.to_str().expect("a UTF-8 path").replace('\\', "/");
            // The player doesn't need the checksum file or the documentation.
            (!matches!(name.as_str(), "README.md" | "SHA256SUMS")).then_some((name, file))
        })
        .collect();
    files.sort_unstable();
    files
}

fn pack_demo(out: &Path) {
    let archive = fs::File::create(out.join("demo.deflate")).expect("Cargo has made this folder");
    // One stream lets repeated text in different replies share the same compression dictionary.
    let mut pack = DeflateEncoder::new(archive, Compression::best());
    for (name, file) in files_of("alfonso") {
        let body = fs::read(file).expect("a file of the demo");
        for bytes in [name.as_bytes(), &body] {
            let len = u32::try_from(bytes.len()).expect("a file entry fits in 32 bits");
            pack.write_all(&len.to_le_bytes()).expect("write length");
            pack.write_all(bytes).expect("write bytes");
        }
    }
    pack.finish().expect("finish the demo stream");
}

fn embed_test_world(out: &Path) {
    let mut code = String::from("const TEST_WORLD: &[(&str, &[u8])] = &[\n");
    for (name, file) in files_of("world") {
        writeln!(code, "    ({name:?}, include_bytes!({file:?})),")
            .expect("a text takes everything");
    }
    code.push_str("];\n");
    fs::write(out.join("files.rs"), code).expect("Cargo has made this folder");
}

fn gather(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("a folder of the world") {
        let path = entry.expect("a file of the world").path();
        if path.is_dir() {
            gather(&path, files);
        } else {
            files.push(path);
        }
    }
}
