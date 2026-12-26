//! Puts the `system.c` of `phone-store` between a child process and the system.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Runs a test in a child that doesn't wait for the storage, and says whether it has. In that child it says no, and the
/// test does its work there. It's for the tests that begin many files.
pub fn runs_faster(test: &str) -> bool {
    const FASTER: &str = "ALERTS_TEST_FASTER";
    if std::env::var_os(FASTER).is_some() {
        return false;
    }
    let mut child = Command::new(std::env::current_exe().unwrap());
    through_our_system(&mut child);
    let ran = (child.args(["--exact", test]).env(FASTER, "yes").output()).unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success() && said.contains("1 passed"), "{said}");
    true
}

pub fn through_our_system(command: &mut Command) {
    let variable = if cfg!(target_os = "macos") {
        "DYLD_INSERT_LIBRARIES"
    } else {
        "LD_PRELOAD"
    };
    command.env(variable, library());
}

fn library() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
        let library = folder.join(format!("alerts-system-{}.so", std::process::id()));
        let compiler = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
        let source = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../phone-store/tests/store/system.c"
        );
        let built = Command::new(compiler)
            .args(["-shared", "-fPIC", "-O1", "-o"])
            .arg(&library)
            .arg(source)
            .args(cfg!(target_os = "linux").then_some("-ldl"))
            .status()
            .expect("the C compiler that has built SQLite");
        assert!(built.success());
        library
    })
}
