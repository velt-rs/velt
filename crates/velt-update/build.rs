//! Update-Konfiguration einbetten, die `velt bundle` (Flags `--update-url … --update-key …` oder
//! `[package.metadata.velt.updates]` in der Cargo.toml) beim Bauen setzt (`VELT_BUNDLE_*`).
//! Gelesen von `Config::embedded` und `Config::embedded_auto_update` – auf allen Systemen, auch
//! dort, wo es keine Info.plist gibt. Ohne diese Variablen bettet der Build nichts ein.
//!
//! Die Werte gehen über `cargo:rustc-env` statt direkt über `option_env!`: so baut Cargo
//! velt-update auch als Abhängigkeit aus crates.io neu, wenn sich eine Variable ändert.

const VARS: [(&str, &str); 5] = [
    ("VELT_BUNDLE_APP_ID", "VELT_EMBEDDED_APP_ID"),
    ("VELT_BUNDLE_VERSION", "VELT_EMBEDDED_VERSION"),
    ("VELT_BUNDLE_UPDATE_URL", "VELT_EMBEDDED_UPDATE_URL"),
    ("VELT_BUNDLE_UPDATE_KEY", "VELT_EMBEDDED_UPDATE_KEY"),
    // `auto = true` in der Cargo.toml: laden, beim Beenden installieren, Bescheid geben.
    ("VELT_BUNDLE_UPDATE_AUTO", "VELT_EMBEDDED_UPDATE_AUTO"),
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    for (from, to) in VARS {
        println!("cargo:rerun-if-env-changed={from}");
        if let Ok(v) = std::env::var(from) {
            let v = v.trim();
            if !v.is_empty() && !v.contains(['\n', '\r']) {
                println!("cargo:rustc-env={to}={v}");
            }
        }
    }
}
