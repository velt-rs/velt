//! `velt new <name> --template plugin`: Gerüst für ein eigenes UI-Paket (`velt-<name>`), das
//! andere mit `velt add <name>` installieren – wie ein npm-Paket.

use std::fs;
use std::path::Path;

use crate::new::{VeltSource, toml_str};

/// Paketname mit `velt-`-Präfix (Konvention, damit `velt add`/`velt search` es finden).
pub fn crate_name(name: &str) -> String {
    if name.starts_with("velt-") { name.to_string() } else { format!("velt-{name}") }
}

/// Erzeugt das Plugin-Projekt in `dir`. Die Version gilt immer (für `cargo publish`); ein lokaler
/// Checkout oder Git kommt vor dem crates.io-Release als Ort dazu.
pub fn create(dir: &Path, name: &str, source: &VeltSource) -> Result<String, String> {
    let krate = crate_name(name);
    let short = krate.trim_start_matches("velt-").to_string();
    let module = krate.replace('-', "_");
    let msrv = env!("CARGO_PKG_RUST_VERSION");
    let version = toml_str(&source.version_req());
    let location = match source.location() {
        loc if loc.is_empty() => String::new(),
        loc => format!(", {loc}"),
    };
    let velt_dep =
        format!("velt = {{ version = {version}{location}, default-features = false, features = [\"a11y\"] }}");
    let cargo = format!(
        r#"[package]
name = "{krate}"
version = "0.1.0"
edition = "2024"
rust-version = "{msrv}"
description = "Velt components: {short}"
license = "MIT OR Apache-2.0"
readme = "README.md"
# `velt-plugin` makes the package show up in `velt search` and on the Velt package page.
keywords = ["velt", "velt-plugin", "gui", "ui", "components"]
categories = ["gui"]
# repository = "https://github.com/<you>/{krate}"

[dependencies]
# Only what the components need: apps choose kit, cloud, updater … themselves.
{velt_dep}

[dev-dependencies]
velt = {{ version = {version}{location} }}
"#,
    );
    let lib = format!(
        r#"//! # {krate}
//!
//! Velt components. Install: `velt add {short}` (or `cargo add {krate}`).
//!
//! ```ignore
//! use velt::prelude::*;
//! use {module}::*;
//!
//! stat_tile("Revenue", "$12,480", 8.2)
//! ```

use velt::prelude::*;

/// KPI tile: label, large value and change in percent (green/red).
///
/// Built only from Velt elements and theme tokens – so it follows light/dark mode and every
/// accent color automatically.
pub fn stat_tile(label: &str, value: impl Into<String>, delta_percent: f32) -> Element {{
    let t = theme();
    let (color, arrow) = if delta_percent >= 0.0 {{
        (t.success, "▲")
    }} else {{
        (t.destructive, "▼")
    }};
    // `format_number` follows the app language: 8,2 (de) / 8.2 (en).
    let delta = format!("{{arrow}} {{}} %", format_number(delta_percent.abs() as f64, 1));
    card()
        .gap(6.0)
        .min_w(180.0)
        .child(caption(label.to_string()))
        .child(
            text(value.into())
                .font_size(28.0)
                .bold()
                .tabular()
                .tracking(-0.02),
        )
        .child(text(delta.clone()).font_size(12.0).medium().color(color))
        // Screen readers announce the tile as one unit.
        .aria_label(format!("{{label}}: {{delta}}"))
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn builds_for_positive_and_negative_values() {{
        let _ = stat_tile("Revenue", "$12,480", 8.2);
        let _ = stat_tile("Returns", "3.1%", -1.4);
    }}
}}
"#
    );
    let demo = format!(
        r#"//! Demo: `cargo run --example demo` – screenshot for the README:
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
            .child(stat_tile("Revenue", "$12,480", 8.2))
            .child(stat_tile("Orders", "342", 3.9))
            .child(stat_tile("Returns", "3.1%", -1.4))
    }})
    .title("{krate} – Demo")
    .size(720.0, 320.0)
    .run();
}}
"#
    );
    // Englisch wie die Projekt-Extras (AGENTS.md, CI) – das Paket landet öffentlich auf crates.io.
    let readme = format!(
        r#"# {krate}

Components for [Velt](https://velt.edgarkessler.de) – GPU-native desktop UI in Rust.

![Demo](screenshot.png)

## Install

```bash
velt add {short}        # or: cargo add {krate}
```

```rust
use velt::prelude::*;
use {module}::*;

stat_tile("Revenue", "$12,480", 8.2)
```

## Develop

```bash
cargo run --example demo                                              # the demo in a window
cargo run --example demo -- --screenshot screenshot.png --size 720x320  # screenshot for this README
cargo test
```

## Publish

1. `Cargo.toml`: keep `description`, `repository` and the version up to date; keep the keyword `velt-plugin`.
2. `cargo publish --dry-run`, then `cargo publish`.
3. From then on `velt search {short}` finds it and `velt add {short}` installs it.

Good Velt packages use theme tokens instead of fixed colors (light/dark), work with keyboard and
screen readers (`.role()`, `.aria_label()`), depend on `velt` with `default-features = false` and
only the features they need, and show a screenshot in the README.

## License

MIT or Apache-2.0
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn names_get_the_velt_prefix_once() {
        assert_eq!(crate_name("charts"), "velt-charts");
        assert_eq!(crate_name("velt-charts"), "velt-charts");
    }

    #[test]
    fn scaffold_has_keyword_lib_demo_and_readme() {
        let dir = std::env::temp_dir().join(format!("velt-plugin-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let krate = create(&dir, "kpi", &VeltSource::Path(PathBuf::from("/x/velt"))).unwrap();
        assert_eq!(krate, "velt-kpi");
        let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        let req = crate::new::default_req();
        assert!(cargo.contains("name = \"velt-kpi\""));
        assert!(cargo.contains(&format!("rust-version = \"{}\"", env!("CARGO_PKG_RUST_VERSION"))));
        assert!(cargo.contains("\"velt-plugin\""));
        assert!(cargo.contains(&format!(
            "velt = {{ version = \"{req}\", path = \"/x/velt\", default-features = false, features = [\"a11y\"] }}"
        )));
        assert!(cargo.contains(&format!("[dev-dependencies]\nvelt = {{ version = \"{req}\", path = \"/x/velt\" }}")));
        assert!(fs::read_to_string(dir.join("examples/demo.rs")).unwrap().contains("use velt_kpi::*;"));
        assert!(fs::read_to_string(dir.join("README.md")).unwrap().contains("velt add kpi"));
        let _ = fs::remove_dir_all(&dir);
    }
}
