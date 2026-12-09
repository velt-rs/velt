use std::fs;
use std::path::Path;
use std::process::Command;

pub struct PackageSpec {
    pub id: &'static str,
    pub mod_name: &'static str,
    pub summary: &'static str,
    pub usage: &'static str,
    pub code: &'static str,
}

pub const PACKAGES: &[PackageSpec] = &[
    PackageSpec {
        id: "analytics",
        mod_name: "analytics",
        summary: "KPI-Grid, GPU-Area-Spline, Donut-Breakdown & Ring-Gauge",
        usage: "components::analytics::analytics_overview()",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn analytics_overview() -> Element {
    let t = theme();
    col()
        .w_full()
        .gap(14.0)
        .child(
            grid(3)
                .gap(12.0)
                .w_full()
                .child(stat_card("Aktive Nutzer", "14.820", "+18,4 % ggü. Vormonat", Icon::Sparkles))
                .child(stat_card("Frame-Zeit (p95)", "0,48 ms", "120 Hz ProMotion", Icon::Zap))
                .child(stat_card("Crash-Free Rate", "99,97 %", "Auto-Rollback aktiv", Icon::CheckCircle)),
        )
        .child(
            row()
                .w_full()
                .gap(12.0)
                .items_stretch()
                .child(
                    card()
                        .grow(1.4)
                        .child(card_header("Wachstum & Traffic", "Interaktive GPU-Spline-Kurve mit Scrubbing"))
                        .child(area_chart(
                            &[
                                ("Anfragen", &[28.0, 34.0, 41.0, 39.0, 52.0, 64.0, 61.0, 78.0, 86.0, 94.0]),
                                ("Cache-Hits", &[18.0, 24.0, 29.0, 31.0, 40.0, 50.0, 49.0, 63.0, 71.0, 79.0]),
                            ],
                            &["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So", "Mo2", "Di2", "Mi2"],
                            150.0,
                        )),
                )
                .child(
                    card()
                        .grow(1.0)
                        .child(card_header("Verteilung", "GPU-Donut & Auslastung"))
                        .child(donut_chart(
                            &[("Desktop", 64.0), ("Cloud Sync", 24.0), ("CLI Agents", 12.0)],
                            116.0,
                            "Gesamt",
                            "100%",
                        ))
                        .child(separator())
                        .child(
                            row()
                                .w_full()
                                .justify_around()
                                .child(ring_gauge(0.92, 68.0, "Health", t.success))
                                .child(ring_gauge(0.34, 68.0, "CPU", t.info)),
                        ),
                ),
        )
}
"#,
    },
    PackageSpec {
        id: "command-palette",
        mod_name: "command_palette",
        summary: "⌘K Command-Palette Overlay mit Live-Filter & Frosted Backdrop",
        usage: "components::command_palette::command_palette_modal(open, query, &items)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub struct CmdItem {
    pub icon: Icon,
    pub label: &'static str,
    pub shortcut: &'static str,
    pub action: fn(),
}

pub fn command_palette_modal(open: Signal<bool>, query: Signal<String>, items: &[CmdItem]) -> Element {
    if !open.get() {
        return div().hidden(true);
    }
    let t = theme();
    let q = query.get().to_lowercase();
    let mut list = col().p(6.0).gap(2.0).w_full();
    for item in items {
        if q.is_empty() || item.label.to_lowercase().contains(&q) {
            let act = item.action;
            let sc = (!item.shortcut.is_empty()).then_some(item.shortcut);
            list = list.child(menu_item(Some(item.icon), item.label, sc).on_click(move |_| {
                open.set(false);
                act();
            }));
        }
    }

    let box_el = col()
        .w(480.0)
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_xl())
        .hairline(t.elevated_border())
        .shadows(t.shadow_2xl())
        .clip()
        .opaque()
        .enter(Enter { opacity: 0.0, scale: 0.96, offset: Point::new(0.0, 8.0) })
        .child(
            row()
                .h(44.0)
                .px(14.0)
                .gap(10.0)
                .items_center()
                .child(icon(Icon::Search).icon_size(14.5).color(t.muted_foreground))
                .child(
                    input(query, "Befehl suchen …")
                        .bg(Color::TRANSPARENT)
                        .border(0.0, Color::TRANSPARENT)
                        .shadows([Shadow::NONE, Shadow::NONE])
                        .px(0.0)
                        .grow(1.0),
                )
                .child(kbd("ESC")),
        )
        .child(separator())
        .child(list);

    viewport_portal(
        col()
            .full()
            .glass(t.overlay)
            .pt(110.0)
            .items_center()
            .opaque()
            .on_click(move |_| open.set(false))
            .on_key(move |k| {
                if k.key == Key::Escape {
                    open.set(false);
                    return true;
                }
                false
            })
            .enter(Enter::FADE)
            .child(box_el),
    )
}
"#,
    },
    PackageSpec {
        id: "updater-ui",
        mod_name: "updater_ui",
        summary: "Cleanes Auto-Updater-Modal + Status-Banner für `velt::update_status()`",
        usage: "components::updater_ui::updater_modal(open)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn updater_modal(open: Signal<bool>) -> Element {
    let t = theme();
    let st = update_status();
    let (title_s, desc_s, pct, ready) = match &st {
        UpdateStatus::Available { version, current, delta_bytes, .. } => (
            format!("Update verfügbar · v{version}"),
            format!("v{current} → v{version} · {} bsdiff-Delta", velt::update::format_bytes(*delta_bytes)),
            None,
            false,
        ),
        UpdateStatus::Downloading { version, percent, .. } => (
            format!("Lade v{version} …"),
            "Signierte Pakete werden verifiziert".into(),
            Some(*percent),
            false,
        ),
        UpdateStatus::ReadyToRestart { version, saved_pct, .. } => (
            format!("v{version} bereit"),
            format!("Atomar installiert (-{saved_pct}% gespart) · Auto-Rollback aktiv"),
            Some(100),
            true,
        ),
        _ => (
            "Software-Update".into(),
            format!("Installiert: v{}", update_current_version()),
            None,
            false,
        ),
    };

    let content = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(badge("Ed25519 Verifiziert", t.success))
                .child(theme_switcher_width(60.0)),
        )
        .child_opt(pct.map(|p| {
            col()
                .w_full()
                .gap(6.0)
                .child(caption(format!("Fortschritt: {p}%")))
                .child(progress(p as f32 / 100.0))
        }));

    let footer = card_footer()
        .child(button_outline("Schließen").on_click(move |_| open.set(false)))
        .child(if ready {
            button_icon(Icon::Zap, "Neustart").on_click(|_| relaunch_app())
        } else {
            button_primary("Nach Updates suchen").on_click(|_| check_for_updates())
        });

    dialog_with_width(open, 480.0, &title_s, &desc_s, content, footer)
}
"#,
    },
    PackageSpec {
        id: "data-table",
        mod_name: "data_table",
        summary: "Sortier- & filterbare Datentabelle mit Suchfeld und Status-Badges",
        usage: "components::data_table::data_table(&rows, search_signal)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

#[derive(Clone)]
pub struct DataRow {
    pub name: String,
    pub status: String,
    pub metric: String,
}

pub fn data_table(rows: &[DataRow], query: Signal<String>) -> Element {
    let t = theme();
    let q = query.get().to_lowercase();
    let filtered: Vec<&DataRow> = rows
        .iter()
        .filter(|r| q.is_empty() || r.name.to_lowercase().contains(&q) || r.status.to_lowercase().contains(&q))
        .collect();

    col()
        .w_full()
        .gap(10.0)
        .child(search_input(query, "Einträge filtern …"))
        .child(
            col()
                .w_full()
                .bg(t.card)
                .squircle(t.radius_lg())
                .hairline(t.border)
                .clip()
                .child(
                    row()
                        .w_full()
                        .px(12.0)
                        .py(9.0)
                        .bg(t.muted.fade(0.5))
                        .border_b(HAIRLINE, t.border)
                        .child(label("NAME").grow(1.0))
                        .child(label("STATUS").w(110.0))
                        .child(label("WERT").w(90.0)),
                )
                .children(filtered.into_iter().map(|r| {
                    let hover = t.accent.fade(0.45);
                    row()
                        .w_full()
                        .px(12.0)
                        .py(9.0)
                        .items_center()
                        .border_b(HAIRLINE, t.border)
                        .hover(move |v| v.bg(hover))
                        .child(text(r.name.clone()).font_size(13.0).medium().grow(1.0))
                        .child(div().w(110.0).child(badge_outline(&r.status)))
                        .child(text(r.metric.clone()).mono().font_size(12.0).tabular().w(90.0))
                })),
        )
}
"#,
    },
    PackageSpec {
        id: "kanban",
        mod_name: "kanban",
        summary: "3-Spalten Kanban-Board mit Status-Spalten und interaktiven Karten",
        usage: "components::kanban::kanban_board(tasks)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

#[derive(Clone)]
pub struct KanbanCard {
    pub id: u64,
    pub title: String,
    pub tag: String,
    pub col: usize, // 0 = Offen, 1 = In Arbeit, 2 = Fertig
}

pub fn kanban_board(cards: Signal<Vec<KanbanCard>>) -> Element {
    let t = theme();
    let cols = [("Offen", t.muted_foreground), ("In Arbeit", t.info), ("Fertig", t.success)];
    let items = cards.get();
    row()
        .w_full()
        .gap(12.0)
        .items_start()
        .children(cols.into_iter().enumerate().map(|(col_idx, (title_s, col_c))| {
            let list: Vec<KanbanCard> = items.iter().filter(|c| c.col == col_idx).cloned().collect();
            col()
                .grow(1.0)
                .p(12.0)
                .gap(8.0)
                .bg(t.sidebar)
                .squircle(t.radius_lg())
                .hairline(t.border)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(text(title_s).font_size(13.0).semibold())
                        .child(badge(&list.len().to_string(), col_c)),
                )
                .children(list.into_iter().map(|c| {
                    let cid = c.id;
                    card()
                        .p(12.0)
                        .gap(6.0)
                        .cursor(Cursor::Pointer)
                        .on_click(move |_| {
                            cards.update(|all| {
                                if let Some(item) = all.iter_mut().find(|x| x.id == cid) {
                                    item.col = (item.col + 1) % 3;
                                }
                            });
                        })
                        .child(text(c.title).font_size(13.0).medium())
                        .child(row().justify_between().child(badge_secondary(&c.tag)).child(caption("Weiter →")))
                }))
        }))
}
"#,
    },
    PackageSpec {
        id: "ai-chat",
        mod_name: "ai_chat",
        summary: "Streaming Chat-Stream + Markdown-Renderer + Cloud HTTP-Worker",
        usage: "components::ai_chat::chat_bubble(from_user, &markdown_body)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn chat_bubble(from_user: bool, body_md: &str) -> Element {
    let t = theme();
    if from_user {
        row().w_full().justify_end().child(
            div()
                .max_w(540.0)
                .px(15.0)
                .py(11.0)
                .bg(t.secondary)
                .color(t.secondary_foreground)
                .squircle(t.radius_xl())
                .child(body(body_md)),
        )
    } else {
        col().w_full().gap(6.0).child(markdown(body_md))
    }
}

pub fn call_llm_async(endpoint: String, payload_json: String, on_done: impl FnOnce(Result<String, String>) + Send + 'static) {
    cloud::spawn_bg(move || {
        let res = cloud::http_post_json(&endpoint, &payload_json, &[]);
        on_done(res);
    });
}
"#,
    },
    PackageSpec {
        id: "settings-panel",
        mod_name: "settings_panel",
        summary: "Natives macOS-Einstellungs-Panel inkl. `theme_switcher()` & BaseColor",
        usage: "components::settings_panel::settings_panel()",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn settings_panel() -> Element {
    let t = theme();
    card()
        .w_full()
        .gap(12.0)
        .child(card_header("Erscheinungsbild & System", "Synchronisiert live mit macOS Light/Dark Mode"))
        .child(separator())
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    col()
                        .child(field_label("Farbmodus"))
                        .child(caption("Auto folgt macOS System Settings sofort")),
                )
                .child(theme_switcher()),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(field_label("Farbpalette"))
                .child(
                    row().gap(4.0).children([BaseColor::Zinc, BaseColor::Neutral, BaseColor::Slate].into_iter().map(|b| {
                        let active = base_color() == b;
                        row()
                            .h(26.0)
                            .px(9.0)
                            .center()
                            .squircle(6.0)
                            .bg(if active { t.primary } else { t.muted })
                            .color(if active { t.primary_foreground } else { t.muted_foreground })
                            .cursor(Cursor::Pointer)
                            .on_click(move |_| set_base_color(b))
                            .child(text(b.name()).font_size(11.5).medium())
                    })),
                ),
        )
}
"#,
    },
    PackageSpec {
        id: "auth-modal",
        mod_name: "auth_modal",
        summary: "Anmelde-/API-Key-Modal mit Passwort-Feld & sicherer Speicherung",
        usage: "components::auth_modal::auth_modal(open, api_key)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn auth_modal(open: Signal<bool>, api_key: Signal<String>) -> Element {
    let content = col()
        .w_full()
        .gap(10.0)
        .child(field_label("API-Key"))
        .child(input(api_key, "sk-…").secure().w_full())
        .child(caption("Wird lokal unter ~/Library/Application Support/ gespeichert."));
    let footer = card_footer()
        .child(button_outline("Abbrechen").on_click(move |_| open.set(false)))
        .child(button_primary("Speichern").on_click(move |_| open.set(false)));
    dialog_with_width(open, 420.0, "Anmelden", "Mit Workspace oder API-Schlüssel verbinden.", content, footer)
}
"#,
    },
    PackageSpec {
        id: "cloud-sync",
        mod_name: "cloud_sync",
        summary: "Background Cloud-HTTP + `prefs.json` Persistenz im lokalen App-Ordner",
        usage: "components::cloud_sync::sync_card(app_id, status)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn sync_card(app_id: &'static str, status: Signal<String>) -> Element {
    let t = theme();
    card()
        .w_full()
        .gap(10.0)
        .child(row().justify_between().child(card_header("Cloud Sync", "Hintergrund-HTTP ohne UI-Blockade")).child(badge("Async", t.info)))
        .child(caption(status.get()))
        .child(
            button_outline("Status speichern").on_click(move |_| {
                let _ = cloud::pref_set_str(app_id, "last_sync", "ok");
                status.set("Lokal gespeichert in prefs.json ✓".into());
            }),
        )
}
"#,
    },
];

pub fn cmd_list() -> Result<(), String> {
    println!("Verfügbare Velt-Pakete (`velt add <paket>`):\n");
    for p in PACKAGES {
        println!("  {:<18} {}", p.id, p.summary);
    }
    println!("\nTemplates für `velt new <name> --template <t>`:");
    println!("  minimal            Minimaler Counter + Dark/Light-Theme");
    println!("  dashboard          Analytics-Dashboard mit GPU-Area-Spline, Donut & Theme-Switcher");
    println!("  ai-chat            Chat-Workspace mit Markdown, Composer & Cloud-Sync");
    println!("\nBeliebige Cargo-Crates installieren: `velt add --crate reqwest serde`");
    Ok(())
}

pub fn cmd_add(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        return Err("Bitte Paketnamen angeben, z. B. `velt add analytics kanban` (Liste mit `velt list`)".into());
    }
    if let Some(pos) = args.iter().position(|a| a == "--crate") {
        let crates: Vec<&str> = args[pos + 1..].iter().map(|s| s.as_str()).filter(|s| !s.starts_with("--")).collect();
        if crates.is_empty() {
            return Err("Bitte Crate-Name nach `--crate` angeben".into());
        }
        let status = Command::new("cargo")
            .arg("add")
            .args(&crates)
            .status()
            .map_err(|e| format!("cargo add: {e}"))?;
        if !status.success() {
            return Err("cargo add fehlgeschlagen".into());
        }
        return Ok(());
    }

    let comp_dir = Path::new("src/components");
    fs::create_dir_all(comp_dir).map_err(|e| format!("src/components anlegen: {e}"))?;

    let mut installed_mods = Vec::new();
    let mut need_cloud = false;
    let mut need_updater = false;
    for name in args {
        if let Some(pkg) = PACKAGES.iter().find(|p| p.id == name.as_str() || p.mod_name == name.as_str()) {
            let dest = comp_dir.join(format!("{}.rs", pkg.mod_name));
            fs::write(&dest, pkg.code).map_err(|e| e.to_string())?;
            println!("✓ Paket `{}` installiert -> {}", pkg.id, dest.display());
            println!("  Aufruf: {}", pkg.usage);
            installed_mods.push(pkg.mod_name.to_string());
            if matches!(pkg.id, "ai-chat" | "cloud-sync") {
                need_cloud = true;
            }
            if pkg.id == "updater-ui" {
                need_updater = true;
            }
        } else {
            return Err(format!("Unbekanntes Paket '{name}'. Alle Pakete: `velt list` oder Cargo-Crate mit `velt add --crate {name}`."));
        }
    }
    if need_cloud || need_updater {
        ensure_velt_features(need_cloud, need_updater);
    }

    // src/components/mod.rs aktuell halten (alle vorhandenen .rs Dateien außer mod.rs eintragen).
    let mut mods: Vec<String> = fs::read_dir(comp_dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("rs") {
                let stem = p.file_stem()?.to_str()?.to_string();
                if stem != "mod" {
                    return Some(stem);
                }
            }
            None
        })
        .collect();
    mods.sort();
    mods.dedup();
    let mod_rs = mods.into_iter().map(|m| format!("pub mod {m};")).collect::<Vec<_>>().join("\n") + "\n";
    fs::write(comp_dir.join("mod.rs"), mod_rs).map_err(|e| e.to_string())?;

    // Automatisch `mod components;` in src/main.rs einfügen falls fehlend.
    let main_path = Path::new("src/main.rs");
    if main_path.exists()
        && let Ok(src) = fs::read_to_string(main_path)
        && !src.contains("mod components;")
    {
        let updated = format!("mod components;\n{src}");
        let _ = fs::write(main_path, updated);
    }
    Ok(())
}

fn ensure_velt_features(need_cloud: bool, need_updater: bool) {
    let cargo_path = Path::new("Cargo.toml");
    let Ok(src) = fs::read_to_string(cargo_path) else { return };
    let mut feats: Vec<&str> = Vec::new();
    if need_cloud {
        feats.push("cloud");
    }
    if need_updater {
        feats.push("updater");
    }
    let mut out = Vec::new();
    let mut changed = false;
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("velt =") && !trimmed.contains("full") {
            let missing: Vec<&str> = feats.iter().copied().filter(|f| !trimmed.contains(&format!("\"{f}\""))).collect();
            if !missing.is_empty() {
                if let Some(idx) = line.find("features = [") {
                    let insert_at = idx + "features = [".len();
                    let add = missing.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", ");
                    let sep = if line[insert_at..].trim_start().starts_with(']') { "" } else { ", " };
                    let new_line = format!("{}{}{}{}", &line[..insert_at], add, sep, &line[insert_at..]);
                    out.push(new_line);
                    changed = true;
                    continue;
                } else if let Some(brace) = line.rfind('}') {
                    let add = missing.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", ");
                    let new_line = format!("{}, features = [{add}] }}", line[..brace].trim_end());
                    out.push(new_line);
                    changed = true;
                    continue;
                } else if let Some(ver) = trimmed.strip_prefix("velt = \"").and_then(|s| s.strip_suffix('"')) {
                    let add = missing.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", ");
                    out.push(format!("velt = {{ version = \"{ver}\", features = [{add}] }}"));
                    changed = true;
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    if changed {
        let _ = fs::write(cargo_path, out.join("\n") + "\n");
        println!("  ✓ Cargo.toml: velt-Features ({}) aktiviert", feats.join(", "));
    }
}

pub fn cmd_docs(args: &[String]) -> Result<(), String> {
    let q = args.first().map(|s| s.to_lowercase());
    let sections: [(&str, &str); 7] = [
        (
            "layout",
            "LAYOUT & STYLING:\n  row(), col(), stack(), grid(cols), scroll(), virtual_list(count, h, fn)\n  .p(16.0), .px(12.0), .gap(8.0), .grow(1.0), .full(), .w(320.0), .h(40.0)\n  .tw(\"flex items-center gap-3 p-4 rounded-xl bg-card border shadow-xs\")\n  .test_id(\"btn-save\")  -> für AI-Agents (--dump-tree / click-id / assert-id)",
        ),
        (
            "theme",
            "NATIVES DARK & LIGHT MODE:\n  theme_switcher()               // 3-Wege Auto | Hell | Dunkel (macOS NSAppearance Sync)\n  theme_toggle()                 // kompakter Icon-Toggle\n  set_theme_mode(ThemeMode::System | ThemeMode::Light | ThemeMode::Dark)\n  set_base_color(BaseColor::Zinc | Neutral | Slate | Stone | Gray)\n  Alle Tokens (background, card, popover, muted, border, chart[0..4]) blenden nahtlos in OKLab.",
        ),
        (
            "chart",
            "GPU CHARTS & KURVEN:\n  line_chart(&[(\"Mo\", 12.0), (\"Di\", 24.0)], 160.0)\n  area_chart(&[(\"FPS\", &[60.0, 120.0]), (\"Build\", &[12.0, 8.0])], &[\"T1\", \"T2\"], 160.0)\n  donut_chart(&[(\"Velt\", 85.0), (\"Tauri\", 210.0)], 120.0, \"MB\", \"85\")\n  ring_gauge(0.92, 72.0, \"Health\", theme().success)\n  bar_chart(&[(\"A\", 10.0), (\"B\", 20.0)], 120.0)\n  sparkline_curve(&[1.0, 4.0, 3.0, 7.0], theme().chart[0])\n  CanvasCx: c.line(a, b, w, col), c.smooth_curve(&pts, w, col), c.smooth_area(...), c.arc(...)",
        ),
        (
            "modal",
            "MODALS, POPOVERS & OVERLAYS:\n  dialog(open, \"Titel\", \"Beschreibung\", body, footer)\n  dialog_with_width(open, 520.0, \"Titel\", \"Beschreibung\", body, footer)\n  popover(open, trigger, Placement::BottomEnd, content)\n  markdown(\"# Titel\\nText mit `inline code` und **fett**\\n```rust\\ncode()\\n```\")",
        ),
        (
            "updater",
            "AUTO-UPDATER (Ed25519 + bsdiff + Auto-Rollback):\n  App::new(view).updater(APP_ID, \"0.1.0\", MANIFEST_URL, PUBKEY_B64).run()\n  update_status(), check_for_updates(), install_update(), relaunch_app()\n  CLI: `velt keygen`, `velt bundle --dmg`, `velt release --app Neu.app --prev Alt.app --version 0.2.0 --key key --out dir`",
        ),
        (
            "cloud",
            "CLOUD, HTTP & PERSISTENZ:\n  cloud::spawn_bg(|| { let res = cloud::http_post_json(url, body, &[]); … })\n  cloud::http_get(url, &[]), cloud::pref_get_str(app_id, key), cloud::pref_set_str(app_id, key, val)",
        ),
        (
            "ai",
            "AI-AGENT WORKFLOWS & HEADLESS TESTING:\n  app --dump-tree tree.json            // Kompletter UI-Baum als JSON inkl. Koordinaten & test_id\n  app --script \"assert-id btn; click-id btn; wait 10; assert-text Ok; resize 900 600; theme light\"\n  app --screenshot out.png --size 1360x860\n  velt add <analytics|kanban|data-table|command-palette|updater-ui|ai-chat|settings-panel|auth-modal|cloud-sync>",
        ),
    ];

    println!("velt docs – KI- & Entwickler-Referenz\n");
    let mut matched = 0;
    for (k, body) in sections {
        if q.as_ref().is_none_or(|needle| k.contains(needle.as_str()) || body.to_lowercase().contains(needle.as_str())) {
            println!("{body}\n");
            matched += 1;
        }
    }
    if matched == 0 {
        println!("Kein Treffer für '{}'. Themen: layout, theme, chart, modal, updater, cloud, ai", q.unwrap_or_default());
    }
    Ok(())
}

pub fn template_main_rs(name: &str, template: &str) -> String {
    match template {
        "dashboard" => format!(
            r#"use velt::prelude::*;

fn main() {{
    App::new(move |_cx| {{
        let t = theme();
        col()
            .full()
            .bg(t.background)
            .child(
                row()
                    .h(52.0)
                    .w_full()
                    .pl(window_metrics().controls_clearance_left().max(18.0))
                    .pr(16.0)
                    .items_center()
                    .justify_between()
                    .drag_window()
                    .child(heading("{name}"))
                    .child(theme_switcher()),
            )
            .child(separator())
            .child(
                scroll().grow(1.0).w_full().child(
                    col()
                        .w_full()
                        .max_w(1040.0)
                        .mx_auto()
                        .p(24.0)
                        .gap(16.0)
                        .child(
                            grid(3)
                                .w_full()
                                .gap(12.0)
                                .child(stat_card("FPS", "120", "Metal ProMotion", Icon::Zap))
                                .child(stat_card("Frame-Zeit", "0,48 ms", "0 µs Idle", Icon::Layers))
                                .child(stat_card("RAM", "85 MB", "Natives Binary", Icon::CheckCircle)),
                        )
                        .child(
                            card()
                                .child(card_header("Performance-Verlauf", "Glatte monotone GPU-Spline-Kurve"))
                                .child(area_chart(
                                    &[("Durchsatz", &[34.0, 48.0, 44.0, 62.0, 74.0, 71.0, 88.0, 96.0])],
                                    &["T1", "T2", "T3", "T4", "T5", "T6", "T7", "T8"],
                                    170.0,
                                )),
                        )
                        .child(
                            card()
                                .child(card_header("Verteilung", "GPU Donut-Chart"))
                                .child(donut_chart(&[("UI", 42.0), ("Render", 28.0), ("Text", 30.0)], 118.0, "Gesamt", "100%")),
                        ),
                ),
            )
    }})
    .title("{name}")
    .size(1060.0, 720.0)
    .run();
}}
"#
        ),
        "ai-chat" => format!(
            r##"use velt::prelude::*;

fn main() {{
    let prompt = Signal::new(String::new());
    let messages = Signal::new(vec![
        (false, "# Willkommen in **{name}**\nBereit für Prompts, `Markdown`-Code und Cloud-Calls.".to_string()),
    ]);

    App::new(move |_cx| {{
        let t = theme();
        col()
            .full()
            .bg(t.background)
            .child(
                row()
                    .h(52.0)
                    .w_full()
                    .pl(window_metrics().controls_clearance_left().max(18.0))
                    .pr(16.0)
                    .items_center()
                    .justify_between()
                    .drag_window()
                    .child(heading("{name}"))
                    .child(theme_switcher()),
            )
            .child(separator())
            .child(
                scroll().grow(1.0).w_full().child(
                    col()
                        .w_full()
                        .max_w(780.0)
                        .mx_auto()
                        .p(24.0)
                        .gap(14.0)
                        .children(messages.get().into_iter().map(|(user, md)| {{
                            if user {{
                                row().w_full().justify_end().child(
                                    div().max_w(520.0).px(14.0).py(10.0).bg(t.secondary).squircle(t.radius_xl()).child(body(md)),
                                )
                            }} else {{
                                markdown(&md)
                            }}
                        }})),
                ),
            )
            .child(
                row()
                    .w_full()
                    .max_w(780.0)
                    .mx_auto()
                    .p(16.0)
                    .gap(8.0)
                    .child(input(prompt, "Nachricht an KI senden …").grow(1.0).test_id("chat-input"))
                    .child(button_primary("Senden").test_id("send-btn").on_click(move |_| {{
                        let q = prompt.get().trim().to_string();
                        if q.is_empty() {{ return; }}
                        prompt.set(String::new());
                        messages.update(|m| {{
                            m.push((true, q.clone()));
                            m.push((false, format!("Antwort auf `{{q}}` – direkt über `cloud::spawn_bg` bereit.")));
                        }});
                    }})),
            )
    }})
    .title("{name}")
    .size(980.0, 680.0)
    .run();
}}
"##
        ),
        _ => format!(
            r#"use velt::prelude::*;

fn main() {{
    let count = Signal::new(0);

    App::new(move |_cx| {{
        col()
            .tw("w-full h-full bg-background")
            .child(titlebar_spacer())
            .child(
                col()
                    .tw("w-full flex-1 items-center justify-center gap-4")
                    .child(
                        card()
                            .w(380.0)
                            .child(row().justify_between().items_center().child(heading("{name}")).child(theme_switcher_width(58.0)))
                            .child(caption("Gebaut mit Velt – GPU-native, 120 FPS & shadcn/ui."))
                            .child(text(format!("Klicks: {{}}", count.get())).font_size(32.0).bold().tabular())
                            .child(
                                row()
                                    .gap(8.0)
                                    .child(button_outline("Reset").test_id("reset-btn").on_click(move |_| count.set(0)))
                                    .child(button_primary("+1").test_id("inc-btn").on_click(move |_| count.update(|n| *n += 1))),
                            ),
                    ),
            )
    }})
    .title("{name}")
    .size(860.0, 580.0)
    .run();
}}
"#
        ),
    }
}

pub fn agents_md(name: &str, template: &str) -> String {
    format!(
        r#"# {name} – Velt Agent Guide

Dieses Projekt nutzt **Velt** (GPU-native Rust UI, Metal/wgpu, kein WebView, shadcn/ui-Tokens).
Template: `{template}`

## Schnelle Befehle
- **Prüfen / Bauen:** `cargo check` / `cargo run --release`
- **KI-UI-Baum als JSON dumpen:** `cargo run -- --dump-tree tree.json`
- **Headless UI-Test ausführen:**
  `cargo run -- --script "assert-id ...; click-id ...; wait 10; assert-text ...; theme light" --screenshot check.png`
- **Fertige UI-Pakete installieren (`src/components/`):**
  `velt list`
  `velt add analytics kanban data-table command-palette updater-ui ai-chat`
- **API-Kurzreferenz:** `velt docs [chart|theme|modal|cloud|updater|ai]`
- **macOS Bundle + gestyltes DMG:** `velt bundle --bin {name} --name "{name}" --dmg`

## Konventionen für Agents
- Setze `.test_id("eindeutige-id")` auf alle wichtigen Buttons/Inputs/Tabs.
- Nutze semantische Theme-Tokens (`theme().background`, `theme().card`, `theme().popover`, `theme().border`) statt fester Hex-Farben – dann funktioniert der animierte Dark/Light-Wechsel automatisch perfekt.
- Blockierende Cloud-/HTTP-Calls immer über `cloud::spawn_bg(|| {{ ... }})` starten (ruft automatisch `wake_ui()` auf).
"#
    )
}
