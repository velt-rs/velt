//! `velt new <name> --template plugin`: Gerüst für ein eigenes UI-Paket (`velt-<name>`), das
//! andere mit `velt add <name>` installieren – wie ein npm-Paket.

use std::fs;
use std::path::{Path, PathBuf};

/// Paketname mit `velt-`-Präfix (Konvention, damit `velt add`/`velt search` es finden).
pub fn crate_name(name: &str) -> String {
    if name.starts_with("velt-") { name.to_string() } else { format!("velt-{name}") }
}

/// Erzeugt das Plugin-Projekt in `dir`. `velt_path` = lokaler Velt-Checkout (vor dem crates.io-Release).
pub fn create(dir: &Path, name: &str, velt_path: Option<PathBuf>) -> Result<String, String> {
    let krate = crate_name(name);
    let short = krate.trim_start_matches("velt-").to_string();
    let module = krate.replace('-', "_");
    let velt_dep = match velt_path {
        Some(p) => format!(
            "velt = {{ version = \"0.1\", path = \"{}\", default-features = false, features = [\"a11y\"] }}",
            p.display()
        ),
        None => "velt = { version = \"0.1\", default-features = false, features = [\"a11y\"] }".to_string(),
    };
    let cargo = format!(
        r#"[package]
name = "{krate}"
version = "0.1.0"
edition = "2024"
description = "Velt-Komponenten: {short}"
license = "MIT OR Apache-2.0"
readme = "README.md"
# `velt-plugin` macht das Paket in `velt search` und auf der Velt-Paketseite auffindbar.
keywords = ["velt", "velt-plugin", "gui", "ui", "components"]
categories = ["gui"]
# repository = "https://github.com/<du>/{krate}"

[dependencies]
# Nur das Nötigste: Apps entscheiden selbst über Kit, Cloud, Updater …
{velt_dep}

[dev-dependencies]
velt = {{ version = "0.1"{dev_path} }}
"#,
        dev_path = velt_dep_path_suffix(&velt_dep),
    );
    let lib = format!(
        r#"//! # {krate}
//!
//! Velt-Komponenten. Installieren: `velt add {short}` (oder `cargo add {krate}`).
//!
//! ```ignore
//! use velt::prelude::*;
//! use {module}::*;
//!
//! stat_tile("Umsatz", "12.480 €", 8.2)
//! ```

use velt::prelude::*;

/// Kennzahl-Kachel: Titel, großer Wert und Veränderung in Prozent (grün/rot).
///
/// Baut nur aus Velt-Bausteinen und Theme-Tokens – passt sich damit automatisch an
/// Hell/Dunkel und jede Akzentfarbe an.
pub fn stat_tile(label: &str, value: impl Into<String>, delta_percent: f32) -> Element {{
    let t = theme();
    let (color, arrow) = if delta_percent >= 0.0 {{ (t.success, "▲") }} else {{ (t.destructive, "▼") }};
    // `format_number` folgt der App-Sprache: 8,2 (de) / 8.2 (en).
    let delta = format!("{{arrow}} {{}} %", format_number(delta_percent.abs() as f64, 1));
    card()
        .gap(6.0)
        .min_w(180.0)
        .child(caption(label.to_string()))
        .child(text(value.into()).font_size(28.0).bold().tabular().tracking(-0.02))
        .child(text(delta.clone()).font_size(12.0).medium().color(color))
        // Screenreader lesen die Kachel als eine Einheit vor.
        .aria_label(format!("{{label}}: {{delta}}"))
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn builds_for_positive_and_negative_values() {{
        let _ = stat_tile("Umsatz", "12.480 €", 8.2);
        let _ = stat_tile("Retouren", "3,1 %", -1.4);
    }}
}}
"#
    );
    let demo = format!(
        r#"//! Demo: `cargo run --example demo` – Screenshot für die README:
//! `cargo run --example demo -- --screenshot screenshot.png --size 720x320`

use velt::prelude::*;
use {module}::*;

fn main() {{
    App::new(|_cx| {{
        row()
            .full()
            .center()
            .gap(16.0)
            .bg(theme().background)
            .child(stat_tile("Umsatz", "12.480 €", 8.2))
            .child(stat_tile("Bestellungen", "342", 3.9))
            .child(stat_tile("Retouren", "3,1 %", -1.4))
    }})
    .title("{krate} – Demo")
    .size(720.0, 320.0)
    .run();
}}
"#
    );
    let readme = format!(
        r#"# {krate}

Komponenten für [Velt](https://velt.edgarkessler.de) – GPU-native Desktop-UI in Rust.

![Demo](screenshot.png)

## Installieren

```bash
velt add {short}        # oder: cargo add {krate}
```

```rust
use velt::prelude::*;
use {module}::*;

stat_tile("Umsatz", "12.480 €", 8.2)
```

## Entwickeln

```bash
cargo run --example demo                                              # Demo im Fenster
cargo run --example demo -- --screenshot screenshot.png --size 720x320  # Screenshot für diese README
cargo test
```

## Veröffentlichen

1. `Cargo.toml`: `description`, `repository` und Version pflegen; das Keyword `velt-plugin` drinlassen.
2. `cargo publish --dry-run`, dann `cargo publish`.
3. Ab dann findet man es mit `velt search {short}` und installiert es mit `velt add {short}`.

Regeln für gute Velt-Pakete: nur Theme-Tokens statt fester Farben (Hell/Dunkel), Tastatur &
Screenreader mitdenken (`.role()`, `.aria_label()`), `velt` mit `default-features = false` und
nur den nötigen Features einbinden, Screenshot in der README.

## Lizenz

MIT oder Apache-2.0
"#
    );
    fs::create_dir_all(dir.join("src")).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir.join("examples")).map_err(|e| e.to_string())?;
    fs::write(dir.join("Cargo.toml"), cargo).map_err(|e| e.to_string())?;
    fs::write(dir.join("src/lib.rs"), lib).map_err(|e| e.to_string())?;
    fs::write(dir.join("examples/demo.rs"), demo).map_err(|e| e.to_string())?;
    fs::write(dir.join("README.md"), readme).map_err(|e| e.to_string())?;
    fs::write(dir.join(".gitignore"), "/target\n/Cargo.lock\n").map_err(|e| e.to_string())?;
    Ok(krate)
}

/// Für die Demo braucht es das volle `velt` (Fenster, Kit) – gleicher Pfad wie oben, falls lokal.
fn velt_dep_path_suffix(dep: &str) -> String {
    dep.split("path = \"")
        .nth(1)
        .and_then(|r| r.split('"').next())
        .map(|p| format!(", path = \"{p}\""))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_get_the_velt_prefix_once() {
        assert_eq!(crate_name("charts"), "velt-charts");
        assert_eq!(crate_name("velt-charts"), "velt-charts");
    }

    #[test]
    fn scaffold_has_keyword_lib_demo_and_readme() {
        let dir = std::env::temp_dir().join(format!("velt-plugin-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let krate = create(&dir, "kpi", Some(PathBuf::from("/x/velt"))).unwrap();
        assert_eq!(krate, "velt-kpi");
        let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        assert!(cargo.contains("name = \"velt-kpi\""));
        assert!(cargo.contains("\"velt-plugin\""));
        assert!(cargo.contains("default-features = false"));
        assert!(cargo.contains("[dev-dependencies]\nvelt = { version = \"0.1\", path = \"/x/velt\" }"));
        assert!(fs::read_to_string(dir.join("examples/demo.rs")).unwrap().contains("use velt_kpi::*;"));
        assert!(fs::read_to_string(dir.join("README.md")).unwrap().contains("velt add kpi"));
        let _ = fs::remove_dir_all(&dir);
    }
}
