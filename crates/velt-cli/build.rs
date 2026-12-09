//! Bettet `templates/project-extras/` in die CLI ein: Jede Datei dort (Pfad relativ zum Ordner =
//! Pfad im neuen Projekt, auch Punkt-Ordner wie `.github/`) landet in jedem `velt new`-Projekt.
//! Erzeugt `$OUT_DIR/project_extras.rs` mit einer `include_bytes!`-Liste – ohne Abhängigkeiten.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

#[path = "src/extras_walk.rs"]
mod extras_walk;

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let root = manifest_dir.join("templates").join("project-extras");
    // Ordner: Cargo prüft ihn rekursiv – neue, geänderte und gelöschte Dateien lösen einen Neubau aus.
    println!("cargo:rerun-if-changed=templates/project-extras");

    let files = extras_walk::collect(&root)
        .unwrap_or_else(|e| panic!("templates/project-extras nicht lesbar ({}): {e}", root.display()));
    let mut code = String::from(
        "// Von build.rs erzeugt – Quelle: templates/project-extras/ (nicht von Hand ändern).\n\
         pub static EXTRAS: &[ExtraTemplate] = &[\n",
    );
    for f in &files {
        let abs = f.abs.to_str().unwrap_or_else(|| panic!("Pfad ist kein UTF-8: {}", f.abs.display()));
        // `{:?}` erzeugt gültige Rust-Stringliterale (auch für `\` in Windows-Pfaden).
        writeln!(
            code,
            "    ExtraTemplate {{ path: {:?}, bytes: include_bytes!({:?}), executable: {} }},",
            f.rel, abs, f.executable
        )
        .expect("String schreiben");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("project_extras.rs"), code).expect("project_extras.rs schreiben");
}
