//! Commit in den Bericht, Icon und Versionsinfo in die Windows-.exe.

use std::path::Path;
use std::process::Command;

fn main() {
    velt_build::windows_resources()
        .name("Velt Check")
        .description("Velt Check – prüft Darstellung, Bedienung und Leistung von Velt")
        .icon("../../brand/app-icon.ico")
        .compile();

    println!("cargo:rerun-if-env-changed=VELT_CHECK_COMMIT");
    let commit = std::env::var("VELT_CHECK_COMMIT").ok().filter(|c| !c.trim().is_empty()).or_else(git_commit);
    println!("cargo:rustc-env=VELT_CHECK_COMMIT={}", commit.as_deref().unwrap_or("unknown"));
}

/// Kurzer Commit samt `-dirty` bei ungespeicherten Änderungen; ohne git `None`.
fn git_commit() -> Option<String> {
    let git = |args: &[&str]| {
        let out = Command::new("git").args(args).output().ok().filter(|o| o.status.success())?;
        Some(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    };
    // Neu bauen, sobald sich der Stand ändert (Commit, Checkout, Index).
    for name in ["HEAD", "logs/HEAD", "index"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name]).filter(|p| Path::new(p).exists()) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    let commit = git(&["rev-parse", "--short=9", "HEAD"]).filter(|c| !c.is_empty())?;
    let dirty = git(&["status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| !s.is_empty());
    Some(if dirty { format!("{commit}-dirty") } else { commit })
}
