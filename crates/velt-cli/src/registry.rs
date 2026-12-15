use std::fs;
use std::path::{Path, PathBuf};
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
                .child(stat_card("Active users", "14,820", "+18.4% vs. last month", Icon::Sparkles))
                .child(stat_card("Frame time (p95)", "0.48 ms", "120 Hz ProMotion", Icon::Zap))
                .child(stat_card("Crash-free rate", "99.97%", "Auto-rollback on", Icon::CheckCircle)),
        )
        .child(
            row()
                .w_full()
                .gap(12.0)
                .items_stretch()
                .child(
                    card()
                        .grow(1.4)
                        .child(card_header("Growth & traffic", "Interactive GPU spline curve with scrubbing"))
                        .child(area_chart(
                            &[
                                ("Requests", &[28.0, 34.0, 41.0, 39.0, 52.0, 64.0, 61.0, 78.0, 86.0, 94.0]),
                                ("Cache hits", &[18.0, 24.0, 29.0, 31.0, 40.0, 50.0, 49.0, 63.0, 71.0, 79.0]),
                            ],
                            &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun", "Mon2", "Tue2", "Wed2"],
                            150.0,
                        )),
                )
                .child(
                    card()
                        .grow(1.0)
                        .child(card_header("Breakdown", "GPU donut & utilization"))
                        .child(donut_chart(
                            &[("Desktop", 64.0), ("Cloud Sync", 24.0), ("CLI Agents", 12.0)],
                            116.0,
                            "Total",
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
        summary: "⌘K command palette overlay with live filter & frosted backdrop",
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
                    input(query, "Search commands …")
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
        summary: "Clean auto-updater modal + status banner for `velt::update_status()`",
        usage: "components::updater_ui::updater_modal(open)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn updater_modal(open: Signal<bool>) -> Element {
    let t = theme();
    let st = update_status();
    let (title_s, desc_s, pct, ready) = match &st {
        UpdateStatus::Available { version, current, delta_bytes, .. } => (
            format!("Update available · v{version}"),
            format!("v{current} → v{version} · {} bsdiff delta", velt::update::format_bytes(*delta_bytes)),
            None,
            false,
        ),
        UpdateStatus::Downloading { version, percent, .. } => (
            format!("Downloading v{version} …"),
            "Verifying signed packages".into(),
            Some(*percent),
            false,
        ),
        UpdateStatus::ReadyToRestart { version, saved_pct, .. } => (
            format!("v{version} ready"),
            format!("Installed atomically ({saved_pct}% smaller download) · auto-rollback on"),
            Some(100),
            true,
        ),
        _ => (
            "Software update".into(),
            format!("Installed: v{}", update_current_version()),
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
                .child(badge("Ed25519 verified", t.success))
                .child(theme_switcher_width(60.0)),
        )
        .child_opt(pct.map(|p| {
            col()
                .w_full()
                .gap(6.0)
                .child(caption(format!("Progress: {p}%")))
                .child(progress(p as f32 / 100.0))
        }));

    let footer = card_footer()
        .child(button_outline("Close").on_click(move |_| open.set(false)))
        .child(if ready {
            button_icon(Icon::Zap, "Restart").on_click(|_| relaunch_app())
        } else {
            button_primary("Check for updates").on_click(|_| check_for_updates())
        });

    Dialog::new(open)
        .width(480.0)
        .title(&title_s)
        .description(&desc_s)
        .child(content)
        .footer(footer)
        .into()
}
"#,
    },
    PackageSpec {
        id: "data-table",
        mod_name: "data_table",
        summary: "Data table (kit): virtualized, sortable & filterable, resizable columns, multi-select, status badges",
        usage: "components::data_table::data_table(rows_signal, search_signal)",
        code: r#"#![allow(dead_code)]
//! Data table built on the kit's `DataTable`: builds only the visible rows (even 100,000
//! entries scroll smoothly), sorts by a click on the column header, column widths can be
//! dragged, selection with ⇧/⌘-click and keyboard (↑↓, Space, ⌘A, Enter, Esc).
use velt::prelude::*;

#[derive(Clone)]
pub struct DataRow {
    pub name: String,
    pub status: String,
    pub metric: String,
}

#[track_caller]
pub fn data_table(rows: Signal<Vec<DataRow>>, query: Signal<String>) -> Element {
    let state = use_table_state();
    let selected = state.selected_count();
    let status_color = |s: &str| match s {
        "Active" => theme().success,
        "Error" => theme().destructive,
        _ => theme().muted_foreground,
    };
    col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(search_input(query, "Filter entries …").grow(1.0))
                .child_if(selected > 0, || badge_secondary(&format!("{selected} selected"))),
        )
        .child(
            DataTable::new(rows)
                .column(Column::text("Name", |r: &DataRow| r.name.clone()).grow().min_width(160.0))
                .column(
                    Column::new("Status", move |r: &DataRow| badge(&r.status, status_color(&r.status)))
                        .width(130.0)
                        .sort_by_key(|r: &DataRow| r.status.clone())
                        .search_text(|r: &DataRow| r.status.clone()),
                )
                .column(Column::text("Value", |r: &DataRow| r.metric.clone()).width(110.0).align_end())
                .state(state)
                .selection(SelectionMode::Multi)
                .search(query)
                .empty("No matches", "Change the search term or reset the filters.")
                .label("Entries")
                .height(420.0),
        )
}
"#,
    },
    PackageSpec {
        id: "kanban",
        mod_name: "kanban",
        summary: "3-column kanban board with status columns and interactive cards",
        usage: "components::kanban::kanban_board(tasks)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

#[derive(Clone)]
pub struct KanbanCard {
    pub id: u64,
    pub title: String,
    pub tag: String,
    pub col: usize, // 0 = To do, 1 = In progress, 2 = Done
}

pub fn kanban_board(cards: Signal<Vec<KanbanCard>>) -> Element {
    let t = theme();
    let cols = [("To do", t.muted_foreground), ("In progress", t.info), ("Done", t.success)];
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
                        .child(row().justify_between().child(badge_secondary(&c.tag)).child(caption("Next →")))
                }))
        }))
}
"#,
    },
    PackageSpec {
        id: "ai-chat",
        mod_name: "ai_chat",
        summary: "Streaming chat + Markdown renderer + cloud HTTP worker",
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
        summary: "Native macOS-style settings panel incl. `theme_switcher()` & BaseColor",
        usage: "components::settings_panel::settings_panel()",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn settings_panel() -> Element {
    let t = theme();
    card()
        .w_full()
        .gap(12.0)
        .child(card_header("Appearance & system", "Syncs live with macOS light/dark mode"))
        .child(separator())
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    col()
                        .child(field_label("Color mode"))
                        .child(caption("Auto follows macOS System Settings instantly")),
                )
                .child(theme_switcher()),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(field_label("Color palette"))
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
        summary: "Sign-in/API key modal with password field; the key lives in the system keychain",
        usage: "components::auth_modal::auth_modal(\"com.example.app\", open, api_key)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

/// Name of the keychain entry (per app ID).
const SECRET: &str = "api-key";

/// Load the saved key at startup: `let api_key = Signal::new(load_api_key(APP_ID));`
pub fn load_api_key(app_id: &'static str) -> String {
    velt::secrets::get(app_id, SECRET).ok().flatten().unwrap_or_default()
}

/// The key is never written to a file: macOS Keychain, Windows Credential Manager,
/// Linux Secret Service. Empty field + Save = remove the key.
pub fn auth_modal(app_id: &'static str, open: Signal<bool>, api_key: Signal<String>) -> Element {
    let error = use_state(|| None::<String>);
    let mut content = col()
        .w_full()
        .gap(10.0)
        .child(field_label("API key"))
        .child(input(api_key, "sk-…").secure().w_full())
        .child(caption("Stored in the system keychain, not in a file."));
    if let Some(e) = error.get() {
        content = content.child(text(e).font_size(12.0).color(theme().destructive));
    }
    let footer = card_footer()
        .child(button_outline("Cancel").on_click(move |_| open.set(false)))
        .child(button_primary("Save").on_click(move |_| {
            match velt::secrets::set(app_id, SECRET, api_key.get().trim()) {
                Ok(()) => {
                    error.set(None);
                    open.set(false);
                }
                Err(e) => error.set(Some(e)),
            }
        }));
    Dialog::new(open)
        .width(420.0)
        .title("Sign in")
        .description("Connect with a workspace or an API key.")
        .child(content)
        .footer(footer)
        .into()
}
"#,
    },
    PackageSpec {
        id: "cloud-sync",
        mod_name: "cloud_sync",
        summary: "Background cloud HTTP + `prefs.json` persistence in the local app folder",
        usage: "components::cloud_sync::sync_card(app_id, status)",
        code: r#"#![allow(dead_code)]
use velt::prelude::*;

pub fn sync_card(app_id: &'static str, status: Signal<String>) -> Element {
    let t = theme();
    card()
        .w_full()
        .gap(10.0)
        .child(row().justify_between().child(card_header("Cloud sync", "Background HTTP that never blocks the UI")).child(badge("Async", t.info)))
        .child(caption(status.get()))
        .child(
            button_outline("Save status").on_click(move |_| {
                let _ = cloud::pref_set_str(app_id, "last_sync", "ok");
                status.set("Saved locally to prefs.json ✓".into());
            }),
        )
}
"#,
    },
];

pub fn cmd_list() -> Result<(), String> {
    println!("Available Velt packages (`velt add <package>`):\n");
    for p in PACKAGES {
        println!("  {:<18} {}", p.id, p.summary);
    }
    println!("\nTemplates for `velt new <name> --template <t>`:");
    println!("  minimal            Minimal counter + dark/light theme");
    println!("  dashboard          Analytics dashboard with GPU area spline, donut & theme switcher");
    println!("  ai-chat            Chat workspace with Markdown, composer & cloud sync");
    println!("  plugin             Your own UI package `velt-<name>` to publish (lib + examples/demo.rs)");
    println!("\nPlugins (separate packages, like npm packages):");
    println!("  kit                Component kit: toasts, menus, combobox, date picker, sheets, tree …");
    println!("                     (optional package `velt-kit`, enable it with `velt add kit`)");
    println!("  velt-<name>        Component packages from crates.io: `velt add <name>` installs `velt-<name>`");
    println!("\nSearch: `velt search <term>` · Any crate: `velt add --crate reqwest serde`");
    Ok(())
}

/// `velt search <begriff>`: Velt-Pakete (`velt-*`) auf crates.io finden.
pub fn cmd_search(args: &[String]) -> Result<(), String> {
    let query = args.iter().filter(|a| !a.starts_with('-')).cloned().collect::<Vec<_>>().join(" ");
    let out = Command::new("cargo")
        .args(["search", "--limit", "50", format!("velt {query}").trim()])
        .output()
        .map_err(|e| format!("cargo search: {e}"))?;
    if !out.status.success() {
        return Err(format!("cargo search failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let hits = velt_search_hits(&String::from_utf8_lossy(&out.stdout));
    if hits.is_empty() {
        println!("No Velt packages found for \"{}\".", query.trim());
    } else {
        println!("Velt packages on crates.io (install with `velt add <name>`):\n");
        for (name, version, about) in hits {
            let short = name.strip_prefix("velt-").unwrap_or(&name);
            println!("  {short:<18} {version:<9} {about}");
        }
    }
    Ok(())
}

/// Zeilen von `cargo search` (`name = "1.2.3"    # Beschreibung`) → nur `velt-*`-Pakete.
fn velt_search_hits(stdout: &str) -> Vec<(String, String, String)> {
    stdout
        .lines()
        .filter_map(|l| {
            let (name, rest) = l.split_once(" = ")?;
            let name = name.trim();
            if !name.starts_with("velt-") {
                return None;
            }
            let (ver, about) = rest.split_once('#').unwrap_or((rest, ""));
            Some((name.to_string(), ver.trim().trim_matches('"').to_string(), about.trim().to_string()))
        })
        .collect()
}

/// Gibt es das Paket auf crates.io (bzw. im lokalen Index)?
fn crate_exists(name: &str) -> bool {
    Command::new("cargo")
        .args(["info", "--quiet", name])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Ähnlichster bekannter Paketname (für „meintest du …?“).
fn closest_package(name: &str) -> Option<&'static str> {
    fn dist(a: &str, b: &str) -> usize {
        let b: Vec<char> = b.chars().collect();
        let mut prev: Vec<usize> = (0..=b.len()).collect();
        for (i, ca) in a.chars().enumerate() {
            let mut cur = vec![i + 1];
            for (j, cb) in b.iter().enumerate() {
                cur.push((prev[j] + usize::from(ca != *cb)).min(prev[j + 1] + 1).min(cur[j] + 1));
            }
            prev = cur;
        }
        prev[b.len()]
    }
    PACKAGES
        .iter()
        .map(|p| p.id)
        .chain(["kit"])
        .map(|id| (dist(name, id), id))
        .filter(|(d, _)| *d <= 2)
        .min()
        .map(|(_, id)| id)
}

pub fn cmd_add(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        return Err("Please give a package name, e.g. `velt add analytics kanban` (list: `velt list`)".into());
    }
    if let Some(pos) = args.iter().position(|a| a == "--crate") {
        let crates: Vec<&str> = args[pos + 1..].iter().map(|s| s.as_str()).filter(|s| !s.starts_with("--")).collect();
        if crates.is_empty() {
            return Err("Please give a crate name after `--crate`".into());
        }
        let status = Command::new("cargo").arg("add").args(&crates).status().map_err(|e| format!("cargo add: {e}"))?;
        if !status.success() {
            return Err("cargo add failed".into());
        }
        return Ok(());
    }

    let mut force = false;
    let mut names = Vec::new();
    for a in args {
        match a.as_str() {
            "--force" | "-f" => force = true,
            opt if opt.starts_with('-') => {
                return Err(format!("Unknown option '{opt}' for `velt add` (allowed: --force, --crate <crate…>)"));
            }
            name => names.push(name),
        }
    }
    if names.is_empty() {
        return Err("Please give a package name, e.g. `velt add kanban` (list: `velt list`)".into());
    }
    // Erst alle Namen prüfen – bei einem Tippfehler wird gar nichts geschrieben.
    let mut pkgs: Vec<&'static PackageSpec> = Vec::new();
    let mut want_kit = false;
    let mut plugins: Vec<String> = Vec::new();
    for name in &names {
        if *name == "kit" || *name == "velt-kit" {
            want_kit = true;
            continue;
        }
        if let Some(pkg) = find_package(name) {
            if !pkgs.iter().any(|p| p.id == pkg.id) {
                pkgs.push(pkg);
            }
            continue;
        }
        // Tippfehler nie still als fremdes Paket installieren.
        if let Some(near) = closest_package(name) {
            return Err(format!("Unknown package '{name}' – did you mean `{near}`? (list: `velt list`)"));
        }
        // Wie npm: `velt add charts-pro` holt das Plugin `velt-charts-pro` von crates.io.
        // Nur der `velt-`-Namensraum wird automatisch aufgelöst; alles andere braucht `--crate`.
        let krate = if name.starts_with("velt-") { name.to_string() } else { format!("velt-{name}") };
        if !crate_exists(&krate) {
            return Err(format!(
                "Unknown package '{name}': neither built in (`velt list`) nor `{krate}` on crates.io \
                 (`velt search {name}`). Other crates: `velt add --crate {name}`."
            ));
        }
        plugins.push(krate);
    }

    let root = Path::new(".");
    if want_kit {
        ensure_velt_features(root, &["kit"])?;
        println!("  ✓ Kit ready: toast_success(..), combobox(..), date_picker(..) … straight from `velt::prelude`");
    }
    if !pkgs.is_empty() {
        let report = add_packages(root, &pkgs, force)?;
        print_add_report(&report, &pkgs);
    }
    if !plugins.is_empty() {
        let status = Command::new("cargo").arg("add").args(&plugins).status().map_err(|e| format!("cargo add: {e}"))?;
        if !status.success() {
            return Err(format!("cargo add {} failed", plugins.join(" ")));
        }
        for p in &plugins {
            println!("  ✓ Plugin `{p}` installed from crates.io – use it with `use {}::*;`", p.replace('-', "_"));
        }
    }

    let need_cloud = pkgs.iter().any(|p| matches!(p.id, "ai-chat" | "cloud-sync"));
    let need_updater = pkgs.iter().any(|p| p.id == "updater-ui");
    let need_secrets = pkgs.iter().any(|p| p.id == "auth-modal");
    let need_kit = pkgs.iter().any(|p| p.id == "data-table") && !want_kit;
    let feats: Vec<&str> =
        [("cloud", need_cloud), ("updater", need_updater), ("secrets", need_secrets), ("kit", need_kit)]
            .into_iter()
            .filter(|(_, on)| *on)
            .map(|(f, _)| f)
            .collect();
    if !feats.is_empty()
        && let Err(e) = ensure_velt_features(root, &feats)
    {
        eprintln!("  ⚠ {e}");
    }
    Ok(())
}

fn find_package(name: &str) -> Option<&'static PackageSpec> {
    PACKAGES.iter().find(|p| p.id == name || p.mod_name == name)
}

// ---------------------------------------------------------------- Lock-Datei

/// Merkt sich je installierter Datei den SHA-256 der Fassung, die `velt add` geschrieben hat.
/// Nur so lässt sich bei einem erneuten `velt add` unterscheiden zwischen „unverändert, darf
/// aktualisiert werden“ und „vom Nutzer bearbeitet, nicht anfassen“.
pub const LOCK_FILE: &str = "velt-components.lock";

#[derive(Default, Debug)]
struct Lock {
    /// Projekt-relativer Pfad (mit `/`) → SHA-256 der installierten Fassung.
    files: std::collections::BTreeMap<String, String>,
}

impl Lock {
    /// Format: eine Zeile je Datei, `<sha256>  <pfad>` (wie `shasum -a 256`); `#` = Kommentar.
    fn load(root: &Path) -> Lock {
        let mut lock = Lock::default();
        let Ok(text) = fs::read_to_string(root.join(LOCK_FILE)) else { return lock };
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            if let Some((hash, path)) = line.split_once(char::is_whitespace)
                && hash.len() == 64
                && hash.bytes().all(|b| b.is_ascii_hexdigit())
            {
                lock.files.insert(path.trim().to_string(), hash.to_ascii_lowercase());
            }
        }
        lock
    }

    fn save(&self, root: &Path) -> Result<(), String> {
        let mut out = String::from(
            "# velt-components.lock – managed by `velt add`, please commit it.\n\
             # SHA-256 of the version `velt add` installed. This is how `velt add` notices that you\n\
             # changed a file since, and then leaves it alone (unless you pass --force).\n",
        );
        for (path, hash) in &self.files {
            out.push_str(&format!("{hash}  {path}\n"));
        }
        write_file(&root.join(LOCK_FILE), out.as_bytes())
    }
}

// ---------------------------------------------------------------- Installieren

#[derive(Debug, PartialEq, Eq)]
enum FileOutcome {
    /// Datei gab es noch nicht.
    Created,
    /// Gleicher Inhalt wie die neue Fassung.
    Unchanged,
    /// Seit der Installation unverändert → durch die neue Fassung ersetzt.
    Updated,
    /// Vom Nutzer geändert (oder unbekannte Herkunft) → nicht angefasst.
    Skipped,
    /// Vom Nutzer geändert, mit `--force` ersetzt; alte Fassung unter `backup`.
    Overwritten { backup: PathBuf },
}

#[derive(Debug, Default)]
struct AddReport {
    /// Je Paket (in Aufruf-Reihenfolge): Ziel-Datei (projekt-relativ) und Ergebnis.
    files: Vec<(String, FileOutcome)>,
    /// Neu in `mod.rs` eingetragene Module.
    mods_added: Vec<String>,
    /// `mod components;` wurde in `src/main.rs` ergänzt.
    main_rs_patched: bool,
}

/// Installiert die Pakete unter `<root>/src/components/`, ohne Nutzerarbeit zu zerstören.
fn add_packages(root: &Path, pkgs: &[&PackageSpec], force: bool) -> Result<AddReport, String> {
    let comp_dir = root.join("src/components");
    fs::create_dir_all(&comp_dir).map_err(|e| format!("create src/components: {e}"))?;
    let mut lock = Lock::load(root);
    let mut report = AddReport::default();
    let mut result = Ok(());
    for pkg in pkgs {
        let rel = format!("src/components/{}.rs", pkg.mod_name);
        match install_file(root, &rel, pkg.code.as_bytes(), &mut lock, force) {
            Ok(outcome) => report.files.push((rel, outcome)),
            Err(e) => {
                result = Err(e);
                break;
            }
        }
    }
    // Lock auch nach einem Fehler sichern: was schon geschrieben wurde, ist darin vermerkt.
    lock.save(root)?;
    result?;

    let mods: Vec<&str> = pkgs.iter().map(|p| p.mod_name).collect();
    report.mods_added = ensure_mod_decls(&comp_dir, &mods)?;
    report.main_rs_patched = ensure_components_mod(&root.join("src/main.rs"))?;
    Ok(report)
}

fn install_file(root: &Path, rel: &str, content: &[u8], lock: &mut Lock, force: bool) -> Result<FileOutcome, String> {
    let path = root.join(rel);
    let new_hash = velt_update::sha256_hex(content);
    let current = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            write_file(&path, content)?;
            lock.files.insert(rel.to_string(), new_hash);
            return Ok(FileOutcome::Created);
        }
        Err(e) => return Err(format!("read {}: {e}", path.display())),
    };
    let cur_hash = velt_update::sha256_hex(&current);
    if cur_hash == new_hash {
        lock.files.insert(rel.to_string(), new_hash);
        return Ok(FileOutcome::Unchanged);
    }
    if lock.files.get(rel) == Some(&cur_hash) {
        // Noch genau so, wie `velt add` sie geschrieben hat → gefahrlos aktualisieren.
        write_file(&path, content)?;
        lock.files.insert(rel.to_string(), new_hash);
        return Ok(FileOutcome::Updated);
    }
    if !force {
        // Geändert – oder ohne Eintrag im Lock und anders als die neue Fassung. Nicht anfassen;
        // der Lock behält den alten Stand, damit die Änderung erkennbar bleibt.
        return Ok(FileOutcome::Skipped);
    }
    let backup = backup_path(&path);
    write_file(&backup, &current)?;
    write_file(&path, content)?;
    lock.files.insert(rel.to_string(), new_hash);
    Ok(FileOutcome::Overwritten { backup })
}

/// `kanban.rs` → `kanban.rs.bak`, gibt es die schon: `kanban.rs.bak.2`, `.bak.3` …
/// (nie auf `.rs` endend, damit Cargo/`mod.rs` sie nicht für ein Modul halten).
fn backup_path(path: &Path) -> PathBuf {
    let base = path.as_os_str().to_os_string();
    let with = |suffix: &str| {
        let mut s = base.clone();
        s.push(suffix);
        PathBuf::from(s)
    };
    let first = with(".bak");
    if !first.exists() {
        return first;
    }
    (2..).map(|n| with(&format!(".bak.{n}"))).find(|p| !p.exists()).expect("endless supply of names")
}

/// Schreibt über eine temporäre Datei + `rename`: kein halb geschriebener Stand, und ein
/// Symlink an der Zielstelle wird ersetzt statt verfolgt.
fn write_file(path: &Path, body: &[u8]) -> Result<(), String> {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(format!(".velt-tmp-{}-{nanos}", std::process::id()));
    let tmp = PathBuf::from(tmp);
    {
        use std::io::Write;
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| format!("write {}: {e}", path.display()))?;
        f.write_all(body).map_err(|e| format!("write {}: {e}", path.display()))?;
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("write {}: {e}", path.display())
    })
}

fn print_add_report(report: &AddReport, pkgs: &[&PackageSpec]) {
    let mut skipped = Vec::new();
    for ((rel, outcome), pkg) in report.files.iter().zip(pkgs) {
        match outcome {
            FileOutcome::Created => println!("✓ Package `{}` installed -> {rel}", pkg.id),
            FileOutcome::Updated => println!("✓ Package `{}` updated -> {rel}", pkg.id),
            FileOutcome::Unchanged => println!("✓ Package `{}` is already up to date -> {rel}", pkg.id),
            FileOutcome::Overwritten { backup } => println!(
                "✓ Package `{}` reinstalled -> {rel} (your version is backed up: {})",
                pkg.id,
                backup.strip_prefix(".").unwrap_or(backup).display()
            ),
            FileOutcome::Skipped => {
                skipped.push((rel.as_str(), pkg.id));
                continue;
            }
        }
        println!("  Usage: {}", pkg.usage);
    }
    for m in &report.mods_added {
        println!("  ✓ src/components/mod.rs: added `pub mod {m};`");
    }
    if report.main_rs_patched {
        println!("  ✓ src/main.rs: added `mod components;`");
    }
    if !skipped.is_empty() {
        if skipped.len() < report.files.len() {
            eprintln!();
        }
        eprintln!("⚠ Not overwritten – these files were changed since they were installed:");
        for (rel, _) in &skipped {
            eprintln!("    {rel}");
        }
        let ids: Vec<&str> = skipped.iter().map(|(_, id)| *id).collect();
        eprintln!("  Your changes are kept. To install the new version anyway:");
        eprintln!("    velt add {} --force", ids.join(" "));
        eprintln!("  (--force first backs up your version as <file>.bak)");
    }
}

// ---------------------------------------------------------------- mod.rs & main.rs

/// Namen aller Module, die `src` deklariert (`mod x;`, `pub mod x;`, `pub(crate) mod x { … }`,
/// auch hinter Attributen wie `#[cfg(…)]`).
fn declared_mods(src: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for line in src.lines() {
        let mut l = line.trim();
        while l.starts_with("#[") {
            match l.find(']') {
                Some(i) => l = l[i + 1..].trim_start(),
                None => break,
            }
        }
        if let Some(rest) = l.strip_prefix("pub") {
            let rest = rest.trim_start();
            l = match rest.strip_prefix('(') {
                Some(r) => r.find(')').map(|i| r[i + 1..].trim_start()).unwrap_or(rest),
                None => rest,
            };
        }
        if let Some(rest) = l.strip_prefix("mod ") {
            let rest = rest.trim_start();
            let rest = rest.strip_prefix("r#").unwrap_or(rest);
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if !name.is_empty() {
                out.insert(name);
            }
        }
    }
    out
}

/// Trägt fehlende `pub mod x;` in `mod.rs` ein. Bestehende Zeilen (eigene Module, `pub use`,
/// Kommentare) bleiben unangetastet – es wird nur angehängt. Liefert die neuen Module.
fn ensure_mod_decls(comp_dir: &Path, mods: &[&str]) -> Result<Vec<String>, String> {
    let path = comp_dir.join("mod.rs");
    let existing = match fs::read_to_string(&path) {
        Ok(s) => Some(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("read {}: {e}", path.display())),
    };
    let mut wanted: Vec<String> = mods.iter().map(|m| m.to_string()).collect();
    if existing.is_none() {
        // Neue mod.rs: auch schon vorhandene Komponenten-Dateien eintragen (wie bisher).
        if let Ok(rd) = fs::read_dir(comp_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) == Some("rs")
                    && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                    && stem != "mod"
                    && stem.chars().all(|c| c.is_alphanumeric() || c == '_')
                {
                    wanted.push(stem.to_string());
                }
            }
        }
        wanted.sort();
    }
    let src = existing.unwrap_or_default();
    let declared = declared_mods(&src);
    let mut missing: Vec<String> = Vec::new();
    for m in wanted {
        if !declared.contains(&m) && !missing.contains(&m) {
            missing.push(m);
        }
    }
    if missing.is_empty() {
        return Ok(missing);
    }
    let nl = if src.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = src;
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(nl);
    }
    for m in &missing {
        out.push_str(&format!("pub mod {m};{nl}"));
    }
    write_file(&path, out.as_bytes())?;
    Ok(missing)
}

/// Fügt `mod components;` in `src/main.rs` ein, falls es fehlt – hinter innere Attribute
/// (`#![…]`) und Modul-Doku (`//!`), die ganz oben stehen müssen.
fn ensure_components_mod(main_path: &Path) -> Result<bool, String> {
    let Ok(src) = fs::read_to_string(main_path) else { return Ok(false) };
    if declared_mods(&src).contains("components") {
        return Ok(false);
    }
    let nl = if src.contains("\r\n") { "\r\n" } else { "\n" };
    let mut offset = 0;
    let mut depth = 0i32; // offene Klammern eines mehrzeiligen `#![…]`
    for line in src.split_inclusive('\n') {
        let t = line.trim();
        let header = depth > 0 || t.starts_with("#![") || t.starts_with("//!") || t.is_empty();
        if !header {
            break;
        }
        if depth > 0 || t.starts_with("#![") {
            depth += t.matches('[').count() as i32 - t.matches(']').count() as i32;
        }
        offset += line.len();
    }
    // Leerzeilen am Ende des Kopfes gehören zum Code darunter.
    let head = src[..offset].trim_end_matches(['\n', '\r', ' ', '\t']);
    let (head, rest) = (head, src[head.len()..].trim_start_matches(['\n', '\r']));
    let updated = if head.is_empty() {
        format!("mod components;{nl}{rest}")
    } else {
        format!("{head}{nl}{nl}mod components;{nl}{rest}")
    };
    write_file(main_path, updated.as_bytes())?;
    Ok(true)
}

// ---------------------------------------------------------------- Cargo-Features

#[derive(Debug, PartialEq, Eq)]
enum FeatureEdit {
    /// Alle Features sind schon aktiv.
    Unchanged,
    /// Neuer Inhalt der Cargo.toml (nur die eine Zeile geändert).
    Changed(String),
    /// Konnte nicht sicher automatisch geändert werden – Hinweis für den Nutzer.
    Manual(String),
}

/// Aktiviert `feats` an der `velt`-Abhängigkeit, ändert dabei nur die betroffene Zeile
/// (Kommentare, Reihenfolge, Zeilenenden bleiben). Unterstützt `velt = "0.1"`,
/// `velt = { … }` (mit oder ohne `features`) und `[dependencies.velt]`. Alles andere
/// (z. B. `velt.workspace = true`, mehrzeilige Arrays) wird nicht geraten, sondern gemeldet.
fn add_velt_features(src: &str, feats: &[&str]) -> FeatureEdit {
    let manual = |why: &str| {
        let list = feats.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", ");
        FeatureEdit::Manual(format!("{why} – please add `features = [{list}]` to the velt dependency in Cargo.toml"))
    };
    let lines: Vec<&str> = src.split_inclusive('\n').collect();
    let mut section = String::new();
    for (i, line) in lines.iter().enumerate() {
        let t = split_comment(line).0.trim();
        if t.starts_with('[') {
            section = t.trim_matches(['[', ']']).replace([' ', '"', '\'', '\t'], "");
            if section == "dependencies.velt" || section.ends_with(".dependencies.velt") {
                return edit_velt_table(&lines, i, feats)
                    .unwrap_or_else(|| manual("`[dependencies.velt]` is ambiguous"));
            }
            continue;
        }
        let in_deps = section == "dependencies" || section.ends_with(".dependencies");
        if !in_deps {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = key.trim().trim_matches('"');
        if key.starts_with("velt.") {
            return manual("the `velt.…` form is not changed automatically");
        }
        if key != "velt" {
            continue;
        }
        let Some(new_value) = edit_dep_value(value, feats) else {
            return manual("unknown form of the velt dependency");
        };
        let Some(new_value) = new_value else { return FeatureEdit::Unchanged };
        let eq = line.find('=').expect("contains '='");
        let mut out: String = lines[..i].concat();
        out.push_str(&line[..=eq]);
        out.push_str(&new_value);
        out.push_str(&lines[i + 1..].concat());
        return FeatureEdit::Changed(out);
    }
    manual("no `velt` dependency found under [dependencies]")
}

/// Wert hinter `velt =` (inkl. Zeilenende/Kommentar). `None` = unbekannte Form,
/// `Some(None)` = nichts zu tun, `Some(Some(neu))` = geänderter Wert.
fn edit_dep_value(value: &str, feats: &[&str]) -> Option<Option<String>> {
    let (body, tail) = split_comment(value);
    let lead = &body[..body.len() - body.trim_start().len()];
    let b = body.trim();
    let trail = &body[lead.len() + b.len()..];
    let quoted = |f: &str| format!("\"{f}\"");
    if let Some(ver) = b.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        let list = feats.iter().map(|f| quoted(f)).collect::<Vec<_>>().join(", ");
        return Some(Some(format!("{lead}{{ version = \"{ver}\", features = [{list}] }}{trail}{tail}")));
    }
    let inner = b.strip_prefix('{')?.strip_suffix('}')?;
    if let Some(edited) = edit_features_array(inner, feats) {
        return Some(edited.map(|new_inner| format!("{lead}{{{new_inner}}}{trail}{tail}")));
    }
    if find_features_key(inner).is_some() {
        return None; // `features = …` ohne einzeiliges Array – lieber nicht raten
    }
    let list = feats.iter().map(|f| quoted(f)).collect::<Vec<_>>().join(", ");
    let core = inner.trim_end();
    let new_inner = if core.trim().is_empty() {
        format!(" features = [{list}] ")
    } else {
        let sep = if core.ends_with(',') { " " } else { ", " };
        format!("{core}{sep}features = [{list}]{}", &inner[core.len()..])
    };
    Some(Some(format!("{lead}{{{new_inner}}}{trail}{tail}")))
}

/// Trennt einen `#`-Kommentar ab (außerhalb von Strings).
fn split_comment(s: &str) -> (&str, &str) {
    let mut in_str = false;
    for (i, c) in s.char_indices() {
        match c {
            '"' => in_str = !in_str,
            '#' if !in_str => return (&s[..i], &s[i..]),
            '\n' | '\r' if !in_str => return (&s[..i], &s[i..]),
            _ => {}
        }
    }
    (s, "")
}

/// Position direkt hinter `features =` (außerhalb von Strings), falls vorhanden.
fn find_features_key(s: &str) -> Option<usize> {
    let mut in_str = false;
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => in_str = !in_str,
            b'f' if !in_str && s[i..].starts_with("features") => {
                let before_ok = i == 0 || matches!(bytes[i - 1], b' ' | b'\t' | b',' | b'{');
                let after = s[i + "features".len()..].trim_start();
                if before_ok && after.starts_with('=') {
                    let eq = s.len() - after.len();
                    return Some(eq + 1);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Ergänzt fehlende Features in einem einzeiligen `features = [ … ]` in `s`.
/// `None` = kein solches Array; `Some(None)` = schon alles da; `Some(Some(neu))` = geändert.
fn edit_features_array(s: &str, feats: &[&str]) -> Option<Option<String>> {
    let after_eq = find_features_key(s)?;
    let open = after_eq + s[after_eq..].find('[')?;
    if !s[after_eq..open].trim().is_empty() {
        return None;
    }
    let close = open + s[open..].find(']')?;
    let inner = &s[open + 1..close];
    let present: Vec<String> =
        inner.split(',').map(|x| x.trim().trim_matches(['"', '\'']).to_string()).filter(|x| !x.is_empty()).collect();
    // `full` enthält `kit` erst ab Velt 0.2. Für ältere Abhängigkeiten `kit` explizit ergänzen.
    let has_full = present.iter().any(|p| p == "full");
    let missing: Vec<String> = feats
        .iter()
        .filter(|f| !present.iter().any(|p| p == *f))
        .filter(|f| !(has_full && matches!(**f, "cloud" | "updater" | "secrets")))
        .map(|f| format!("\"{f}\""))
        .collect();
    if missing.is_empty() {
        return Some(None);
    }
    let core = inner.trim_end();
    let new_inner = if core.trim().is_empty() {
        missing.join(", ")
    } else {
        format!("{}, {}{}", core.trim_end_matches(',').trim_end(), missing.join(", "), &inner[core.len()..])
    };
    Some(Some(format!("{}{}{}", &s[..=open], new_inner, &s[close..])))
}

/// `[dependencies.velt]`-Tabelle ab Zeile `header`: vorhandenes `features = [...]` ergänzen
/// oder direkt unter der Überschrift eine neue Zeile einfügen.
fn edit_velt_table(lines: &[&str], header: usize, feats: &[&str]) -> Option<FeatureEdit> {
    let end =
        lines[header + 1..].iter().position(|l| l.trim().starts_with('[')).map_or(lines.len(), |p| header + 1 + p);
    for i in header + 1..end {
        let (body, _) = split_comment(lines[i]);
        if body.trim_start().starts_with("features") {
            let edited = edit_features_array(lines[i], feats)?;
            return Some(match edited {
                None => FeatureEdit::Unchanged,
                Some(new_line) => {
                    FeatureEdit::Changed(format!("{}{}{}", lines[..i].concat(), new_line, lines[i + 1..].concat()))
                }
            });
        }
    }
    let nl = if lines[header].ends_with("\r\n") { "\r\n" } else { "\n" };
    let list = feats.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", ");
    let mut out = lines[..=header].concat();
    if !out.ends_with('\n') {
        out.push_str(nl);
    }
    out.push_str(&format!("features = [{list}]{nl}"));
    out.push_str(&lines[header + 1..].concat());
    Some(FeatureEdit::Changed(out))
}

pub(crate) fn ensure_velt_features(root: &Path, feats: &[&str]) -> Result<(), String> {
    let cargo_path = root.join("Cargo.toml");
    let src = fs::read_to_string(&cargo_path).map_err(|e| format!("read {}: {e}", cargo_path.display()))?;
    match add_velt_features(&src, feats) {
        FeatureEdit::Unchanged => {}
        FeatureEdit::Changed(new_src) => {
            write_file(&cargo_path, new_src.as_bytes())?;
            println!("  ✓ Cargo.toml: enabled velt features ({})", feats.join(", "));
        }
        FeatureEdit::Manual(hint) => return Err(format!("Cargo.toml: {hint}")),
    }
    Ok(())
}

/// Hilfe für `velt add|list|search --help`.
pub fn print_help(cmd: &str) {
    match cmd {
        "add" => println!(
            r#"velt add – bring UI packages, the component kit or any crate into the project

USAGE:
  velt add <package…> [--force]
  velt add --crate <crate…>

  <package>          built-in package (list: `velt list`) – its source code goes to src/components/
  kit                enable the optional component kit (package velt-kit)
  <name>             plugin velt-<name> from crates.io (search: `velt search <term>`)
  --force, -f        also replace files you changed (backup as .bak)
  --crate <crate…>   any crate via `cargo add`

Running `velt add` again updates only unchanged files; your own edits are kept.
{LOCK_FILE} remembers the installed state – commit it.

EXAMPLES:
  velt add command-palette data-table
  velt add kit
  velt add --crate reqwest serde"#
        ),
        "search" => println!(
            r#"velt search – search crates.io for Velt plugins (crates velt-*)

USAGE:
  velt search <term…>

Install with `velt add <name>` (without the velt- prefix). Needs network access (cargo search)."#
        ),
        _ => println!(
            r#"velt list – show built-in packages, templates and plugins

USAGE:
  velt list

Install packages with `velt add <package>`, use templates with `velt new <name> --template <t>`."#
        ),
    }
}

/// `velt docs --quick [thema]`: kurze Spickzettel (der Guide selbst: `velt docs`).
pub fn cmd_docs_quick(args: &[String]) -> Result<(), String> {
    let q = args.first().map(|s| s.to_lowercase());
    let sections: [(&str, &str); 7] = [
        (
            "layout",
            "LAYOUT & STYLING:\n  row(), col(), stack(), grid(cols), scroll(), virtual_list(count, h, fn)\n  .p(16.0), .px(12.0), .gap(8.0), .grow(1.0), .full(), .w(320.0), .h(40.0)\n  .tw(\"flex items-center gap-3 p-4 rounded-xl bg-card border shadow-xs\")\n  .test_id(\"btn-save\")  -> for AI agents (--dump-tree / click-id / assert-id)",
        ),
        (
            "theme",
            "NATIVE DARK & LIGHT MODE:\n  theme_switcher()               // 3-way Auto | Light | Dark (macOS NSAppearance sync)\n  theme_toggle()                 // compact icon toggle\n  set_theme_mode(ThemeMode::System | ThemeMode::Light | ThemeMode::Dark)\n  set_base_color(BaseColor::Zinc | Neutral | Slate | Stone | Gray)\n  All tokens (background, card, popover, muted, border, chart[0..4]) blend seamlessly in OKLab.",
        ),
        (
            "chart",
            "GPU CHARTS & CURVES:\n  line_chart(&[(\"Mon\", 12.0), (\"Tue\", 24.0)], 160.0)\n  area_chart(&[(\"FPS\", &[60.0, 120.0]), (\"Build\", &[12.0, 8.0])], &[\"T1\", \"T2\"], 160.0)\n  donut_chart(&[(\"Velt\", 85.0), (\"Tauri\", 210.0)], 120.0, \"MB\", \"85\")\n  ring_gauge(0.92, 72.0, \"Health\", theme().success)\n  bar_chart(&[(\"A\", 10.0), (\"B\", 20.0)], 120.0)\n  sparkline_curve(&[1.0, 4.0, 3.0, 7.0], theme().chart[0])\n  CanvasCx: c.line(a, b, w, col), c.smooth_curve(&pts, w, col), c.smooth_area(...), c.arc(...)",
        ),
        (
            "modal",
            "MODALS, POPOVERS & OVERLAYS:\n  Dialog::new(open).title(\"Title\").description(\"Description\").child(body).footer(button_primary(\"OK\"))\n  Dialog::new(open).width(520.0) …\n  Sheet::new(open).side(SheetSide::Left) …   Sheet::drawer(open) …  (velt add kit)\n  popover(open, trigger, Placement::BottomEnd, content)\n  markdown(\"# Title\\nText with `inline code` and **bold**\\n```rust\\ncode()\\n```\")",
        ),
        (
            "updater",
            "AUTO-UPDATER (Ed25519 + bsdiff + auto-rollback):\n  App::new(view).updater(APP_ID, \"0.1.0\", MANIFEST_URL, PUBKEY_B64).run()\n  or without code: `velt bundle --update-url MANIFEST_URL --update-key PUBKEY_B64` (Info.plist + embedded in the binary)\n  update_status(), check_for_updates(), install_update(), relaunch_app()\n  Installs: macOS .app (delta) and Windows installs made by the setup (installer runs silently on quit/restart) – Linux and portable copies only report new versions\n  Easiest (GitHub Releases): `velt updates init --github owner/repo`, add the secret VELT_SIGNING_KEY, `git tag v1.1.0 && git push origin v1.1.0` – the workflow runs `velt publish` on each OS; `auto = true` in Cargo.toml (or App::auto_update()): download, install on quit, system notification\n  CLI by hand: `velt keygen`, `velt bundle --dmg`, `velt release --app New.app --prev Old.app --version 0.2.0 --key key --out dir`, `velt release --add-to dir --windows-installer X-setup.exe --key key`",
        ),
        (
            "cloud",
            "CLOUD, HTTP & PERSISTENCE:\n  cloud::spawn_bg(|| { let res = cloud::http_post_json(url, body, &[]); … })\n  cloud::http_get(url, &[]), cloud::pref_get_str(app_id, key), cloud::pref_set_str(app_id, key, val)",
        ),
        (
            "ai",
            "AI AGENT WORKFLOWS & HEADLESS TESTING:\n  app --dump-tree tree.json            // the whole UI tree as JSON incl. coordinates & test_id\n  app --script \"assert-id btn; click-id btn; wait 10; assert-text Ok; resize 900 600; theme light\"\n  app --script @ui-test.txt            // script from a file (one step per line, # = comment)\n  app --script \"right-click-text File; wait 300ms; assert-text Rename\"   // context menu, real-time wait\n  Exit codes: 0 = all passed, 1 = a check failed, 2 = script error (checked up front)\n  app --screenshot out.png --size 1360x860\n  velt add <analytics|kanban|data-table|command-palette|updater-ui|ai-chat|settings-panel|auth-modal|cloud-sync>",
        ),
    ];

    println!("velt docs --quick – cheat sheets (in depth and with examples: velt docs --search <terms>)\n");
    let mut matched = 0;
    for (k, body) in sections {
        if q.as_ref().is_none_or(|needle| k.contains(needle.as_str()) || body.to_lowercase().contains(needle.as_str()))
        {
            println!("{body}\n");
            matched += 1;
        }
    }
    if matched == 0 {
        println!(
            "No match for '{}'. Topics: layout, theme, chart, modal, updater, cloud, ai – \
             search the guide: velt docs --search {}",
            q.as_deref().unwrap_or_default(),
            q.as_deref().unwrap_or_default()
        );
    }
    Ok(())
}

pub fn template_main_rs(name: &str, template: &str) -> String {
    match template {
        "dashboard" => format!(
            r#"use velt::prelude::*;

fn main() {{
    App::new(move |cx| {{
        let width = cx.viewport().w;
        let wide = width >= 1000.0;
        let t = theme();
        col()
            .full()
            .bg(t.background)
            .child(header())
            .child(separator())
            .child(
                scroll().grow(1.0).w_full().child(
                    col()
                        .w_full()
                        .max_w(1040.0)
                        .mx_auto()
                        .p(24.0)
                        .gap(16.0)
                        .child(stats(if width < 540.0 {{ 1 }} else {{ 3 }}))
                        .child(
                            grid(if wide {{ 3 }} else {{ 1 }})
                                .w_full()
                                .gap(12.0)
                                .child(revenue().col_span(if wide {{ 2 }} else {{ 1 }}))
                                .child(channels()),
                        ),
                ),
            )
    }})
    .title("{name}")
    .size(1060.0, 720.0)
    .min_size(420.0, 360.0)
    .run();
}}

fn header() -> Element {{
    row()
        .h(52.0)
        .w_full()
        .pl(window_metrics().controls_clearance_left().max(18.0))
        .pr(16.0)
        .items_center()
        .justify_between()
        .drag_window()
        .child(heading("{name}"))
        .child(theme_switcher())
}}

// Sample data – replace it with your own.

fn stats(columns: u16) -> Element {{
    grid(columns)
        .w_full()
        .gap(12.0)
        .child(stat_card(
            "Revenue",
            "$12,480",
            "+8.2% vs. last month",
            Icon::ArrowUpRight,
        ))
        .child(stat_card(
            "Orders",
            "342",
            "+3.9% vs. last month",
            Icon::List,
        ))
        .child(stat_card(
            "Active users",
            "1,204",
            "+57 since yesterday",
            Icon::Zap,
        ))
}}

fn revenue() -> Element {{
    let weeks = [
        "Wk 1", "Wk 2", "Wk 3", "Wk 4", "Wk 5", "Wk 6", "Wk 7", "Wk 8",
    ];
    let sales = [8.1, 9.4, 9.0, 10.6, 11.2, 10.9, 11.8, 12.5];
    card()
        .child(card_header("Revenue", "Last 8 weeks, in $1,000s"))
        .child(area_chart(&[("Revenue", &sales)], &weeks, 170.0))
}}

fn channels() -> Element {{
    let data = [("Shop", 168.0), ("Marketplace", 102.0), ("Store", 72.0)];
    card()
        .child(card_header("Channels", "Where the orders come from"))
        .child(donut_chart(&data, 104.0, "total", "342"))
}}
"#
        ),
        "ai-chat" => format!(
            r##"use velt::prelude::*;

/// Connect your model here – e.g. with `velt add ai-chat` (cloud access, API key in the system
/// keychain) or on your own via `velt::cloud`. Until then the app replies with an echo.
fn reply(prompt: &str) -> String {{
    format!(
        "**Echo:** {{prompt}}\n\nNo model is connected yet – see `fn reply` in `src/main.rs` to add one."
    )
}}

fn main() {{
    let prompt = Signal::new(String::new());
    let messages = Signal::new(vec![(
        false,
        "# Welcome to **{name}**\nWrite a message below and press Enter. Replies are shown as \
         Markdown – with `code`, **bold text** and lists."
            .to_string(),
    )]);
    // Signals are Copy – and so is this closure: write it once, use it for Enter and the button.
    let send = move || {{
        let q = prompt.get().trim().to_string();
        if q.is_empty() {{
            return;
        }}
        prompt.set(String::new());
        messages.update(|m| {{
            m.push((true, q.clone()));
            m.push((false, reply(&q)));
        }});
    }};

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
                                    div()
                                        .max_w(520.0)
                                        .px(14.0)
                                        .py(10.0)
                                        .bg(t.secondary)
                                        .squircle(t.radius_xl())
                                        .child(body(md)),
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
                    .child(
                        input(prompt, "Write a message …")
                            .grow(1.0)
                            .test_id("chat-input")
                            .on_submit(move |_| send()),
                    )
                    .child(
                        button_primary("Send")
                            .test_id("send-btn")
                            .on_click(move |_| send()),
                    ),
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
                            .child(
                                row()
                                    .justify_between()
                                    .items_center()
                                    .child(heading("{name}"))
                                    .child(theme_switcher()),
                            )
                            .child(caption("Built with Velt – GPU-native desktop UI in Rust."))
                            .child(
                                text(format!("Clicks: {{}}", count.get()))
                                    .font_size(32.0)
                                    .bold()
                                    .tabular(),
                            )
                            .child(
                                row()
                                    .gap(8.0)
                                    .child(
                                        button_outline("Reset")
                                            .test_id("reset-btn")
                                            .on_click(move |_| count.set(0)),
                                    )
                                    .child(
                                        button_primary("+1")
                                            .test_id("inc-btn")
                                            .on_click(move |_| count.update(|n| *n += 1)),
                                    ),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Leeres Test-Projekt mit `src/main.rs`; wird am Ende gelöscht.
    struct Project(PathBuf);

    impl Project {
        fn new(name: &str) -> Project {
            let root = std::env::temp_dir().join(format!("velt-add-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("src")).unwrap();
            fs::write(root.join("src/main.rs"), "use velt::prelude::*;\n\nfn main() {}\n").unwrap();
            Project(root)
        }
        fn path(&self, rel: &str) -> PathBuf {
            self.0.join(rel)
        }
        fn read(&self, rel: &str) -> String {
            fs::read_to_string(self.path(rel)).unwrap()
        }
        fn add(&self, ids: &[&str], force: bool) -> AddReport {
            let pkgs: Vec<&PackageSpec> = ids.iter().map(|id| find_package(id).unwrap()).collect();
            add_packages(&self.0, &pkgs, force).unwrap()
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const KANBAN: &str = "src/components/kanban.rs";

    fn kanban_code() -> &'static str {
        find_package("kanban").unwrap().code
    }

    #[test]
    fn fresh_install_writes_file_lock_and_mod() {
        let p = Project::new("fresh");
        let r = p.add(&["kanban"], false);
        assert_eq!(r.files, vec![(KANBAN.to_string(), FileOutcome::Created)]);
        assert_eq!(p.read(KANBAN), kanban_code());
        assert_eq!(p.read("src/components/mod.rs"), "pub mod kanban;\n");
        assert!(p.read("src/main.rs").starts_with("mod components;\n"));
        let lock = p.read(LOCK_FILE);
        assert!(lock.contains(&format!("{}  {KANBAN}", velt_update::sha256_hex(kanban_code().as_bytes()))), "{lock}");
        // Zweimal hintereinander: nichts ändert sich, nichts doppelt.
        let r = p.add(&["kanban"], false);
        assert_eq!(r.files[0].1, FileOutcome::Unchanged);
        assert!(r.mods_added.is_empty() && !r.main_rs_patched);
        assert_eq!(p.read("src/components/mod.rs"), "pub mod kanban;\n");
    }

    #[test]
    fn user_edits_are_preserved_on_re_add() {
        // Repro aus dem Review: installieren, Datei + mod.rs ändern, erneut `velt add kanban`.
        let p = Project::new("keep");
        p.add(&["kanban"], false);
        let edited = format!("{}\n// meine Anpassung\npub fn extra() {{}}\n", kanban_code());
        fs::write(p.path(KANBAN), &edited).unwrap();
        let mod_rs = "pub mod kanban;\npub use kanban::kanban_board;\n";
        fs::write(p.path("src/components/mod.rs"), mod_rs).unwrap();

        let r = p.add(&["kanban"], false);
        assert_eq!(r.files[0].1, FileOutcome::Skipped);
        assert_eq!(p.read(KANBAN), edited, "eigene Änderung überschrieben");
        assert_eq!(p.read("src/components/mod.rs"), mod_rs, "eigene mod.rs-Zeile überschrieben");
        assert!(!p.path("src/components/kanban.rs.bak").exists());
    }

    #[test]
    fn force_backs_up_then_overwrites() {
        let p = Project::new("force");
        p.add(&["kanban"], false);
        fs::write(p.path(KANBAN), "// komplett eigene Fassung\n").unwrap();
        let r = p.add(&["kanban"], true);
        let backup = p.path("src/components/kanban.rs.bak");
        assert_eq!(r.files[0].1, FileOutcome::Overwritten { backup: backup.clone() });
        assert_eq!(fs::read_to_string(&backup).unwrap(), "// komplett eigene Fassung\n");
        assert_eq!(p.read(KANBAN), kanban_code());
        // Zweite Sicherung überschreibt die erste nicht.
        fs::write(p.path(KANBAN), "// zweite Fassung\n").unwrap();
        p.add(&["kanban"], true);
        assert_eq!(fs::read_to_string(&backup).unwrap(), "// komplett eigene Fassung\n");
        assert_eq!(p.read("src/components/kanban.rs.bak.2"), "// zweite Fassung\n");
        // Sicherungen enden nicht auf `.rs` → kein Modul in mod.rs.
        assert_eq!(p.read("src/components/mod.rs"), "pub mod kanban;\n");
    }

    #[test]
    fn untouched_old_version_is_updated_silently() {
        let p = Project::new("upd");
        p.add(&["kanban"], false);
        // So tun, als hätte eine ältere velt-Version „alt“ installiert (Lock passt dazu).
        fs::write(p.path(KANBAN), "// alte Paketfassung\n").unwrap();
        let mut lock = Lock::load(&p.0);
        lock.files.insert(KANBAN.into(), velt_update::sha256_hex(b"// alte Paketfassung\n"));
        lock.save(&p.0).unwrap();
        let r = p.add(&["kanban"], false);
        assert_eq!(r.files[0].1, FileOutcome::Updated);
        assert_eq!(p.read(KANBAN), kanban_code());
    }

    #[test]
    fn unknown_origin_is_not_overwritten() {
        // Datei schon da (z. B. von einer velt-Version ohne Lock), aber anders → überspringen.
        let p = Project::new("legacy");
        fs::create_dir_all(p.path("src/components")).unwrap();
        fs::write(p.path(KANBAN), "// irgendwas\n").unwrap();
        assert_eq!(p.add(&["kanban"], false).files[0].1, FileOutcome::Skipped);
        assert_eq!(p.read(KANBAN), "// irgendwas\n");
    }

    #[test]
    fn mod_rs_only_gets_appended() {
        let p = Project::new("modrs");
        fs::create_dir_all(p.path("src/components")).unwrap();
        let custom =
            "// Eigene Module\npub mod mine;\npub use mine::Foo;\n#[cfg(test)] mod testhilfe;\npub(crate) mod intern;";
        fs::write(p.path("src/components/mod.rs"), custom).unwrap();
        fs::write(p.path("src/components/helper.rs"), "// nicht deklariert, soll es auch bleiben\n").unwrap();
        let r = p.add(&["analytics", "kanban"], false);
        assert_eq!(r.mods_added, vec!["analytics".to_string(), "kanban".to_string()]);
        assert_eq!(p.read("src/components/mod.rs"), format!("{custom}\npub mod analytics;\npub mod kanban;\n"));
        p.add(&["kanban", "analytics"], false);
        assert_eq!(p.read("src/components/mod.rs"), format!("{custom}\npub mod analytics;\npub mod kanban;\n"));
        let decl = declared_mods("#[path = \"x.rs\"] pub(in crate::a) mod r#type;\nmod  b {\npub mod c;");
        assert_eq!(decl.into_iter().collect::<Vec<_>>(), vec!["b", "c", "type"]);
    }

    #[test]
    fn components_mod_goes_after_inner_attributes() {
        let p = Project::new("mainrs");
        let main = "//! Meine App\n#![allow(\n    dead_code\n)]\n\nuse velt::prelude::*;\nfn main() {}\n";
        fs::write(p.path("src/main.rs"), main).unwrap();
        assert!(ensure_components_mod(&p.path("src/main.rs")).unwrap());
        assert_eq!(
            p.read("src/main.rs"),
            "//! Meine App\n#![allow(\n    dead_code\n)]\n\nmod components;\nuse velt::prelude::*;\nfn main() {}\n"
        );
        assert!(!ensure_components_mod(&p.path("src/main.rs")).unwrap(), "nicht doppelt");
        fs::write(p.path("src/main.rs"), "pub mod components;\nfn main() {}\n").unwrap();
        assert!(!ensure_components_mod(&p.path("src/main.rs")).unwrap());
    }

    fn changed(src: &str, feats: &[&str]) -> String {
        match add_velt_features(src, feats) {
            FeatureEdit::Changed(s) => s,
            other => panic!("erwartet Änderung, bekommen {other:?}"),
        }
    }

    #[test]
    fn cargo_features_touch_only_the_velt_line() {
        let head = "[package]\nname = \"demo\" # Name\n\n[dependencies]\nserde = \"1\"\n";
        let tail = "\n[profile.release]\nlto = \"thin\"\n";
        assert_eq!(
            changed(&format!("{head}velt = \"0.1\"{tail}"), &["cloud"]),
            format!("{head}velt = {{ version = \"0.1\", features = [\"cloud\"] }}{tail}")
        );
        assert_eq!(
            changed(&format!("{head}velt = {{ path = \"../velt\" }} # lokal{tail}"), &["cloud", "updater"]),
            format!("{head}velt = {{ path = \"../velt\", features = [\"cloud\", \"updater\"] }} # lokal{tail}")
        );
        assert_eq!(
            changed(&format!("{head}velt={{path=\"x\",features=[\"updater\"]}}{tail}"), &["cloud", "updater"]),
            format!("{head}velt={{path=\"x\",features=[\"updater\", \"cloud\"]}}{tail}")
        );
        assert_eq!(
            changed(
                &format!("{head}velt = {{ version = \"0.1\", default-features = false, features = [] }}{tail}"),
                &["cloud"]
            ),
            format!("{head}velt = {{ version = \"0.1\", default-features = false, features = [\"cloud\"] }}{tail}")
        );
        // CRLF bleibt CRLF, Rest der Datei byte-gleich.
        let crlf = "[dependencies]\r\nvelt = { workspace = true }\r\nserde = \"1\"\r\n";
        assert_eq!(
            changed(crlf, &["cloud"]),
            "[dependencies]\r\nvelt = { workspace = true, features = [\"cloud\"] }\r\nserde = \"1\"\r\n"
        );
        // Tabellen-Form.
        assert_eq!(
            changed("[dependencies.velt]\npath = \"../velt\"\n", &["cloud"]),
            "[dependencies.velt]\nfeatures = [\"cloud\"]\npath = \"../velt\"\n"
        );
        assert_eq!(
            changed("[dependencies.velt]\npath = \"../velt\"\nfeatures = [\"updater\"]\n[x]\n", &["cloud"]),
            "[dependencies.velt]\npath = \"../velt\"\nfeatures = [\"updater\", \"cloud\"]\n[x]\n"
        );
    }

    #[test]
    fn cargo_features_unchanged_or_manual() {
        let full = "[dependencies]\nvelt = { path = \"../velt\", features = [\"full\"] }\n";
        assert_eq!(add_velt_features(full, &["cloud", "updater"]), FeatureEdit::Unchanged);
        let has = "[dependencies]\nvelt = { path = \"x\", features = [\"cloud\"] }\n";
        assert_eq!(add_velt_features(has, &["cloud"]), FeatureEdit::Unchanged);
        assert!(matches!(
            add_velt_features("[dependencies]\nvelt.workspace = true\n", &["cloud"]),
            FeatureEdit::Manual(_)
        ));
        assert!(matches!(add_velt_features("[dependencies]\nserde = \"1\"\n", &["cloud"]), FeatureEdit::Manual(_)));
        assert!(matches!(
            add_velt_features("[dependencies]\nvelt = { path = \"x\", features = [\n] }\n", &["cloud"]),
            FeatureEdit::Manual(_)
        ));
        // Nur echte Abhängigkeiten, nicht etwa [package.metadata] mit gleichem Schlüssel.
        let meta = "[package.metadata.x]\nvelt = \"egal\"\n[dependencies]\nvelt = \"0.1\"\n";
        assert_eq!(
            changed(meta, &["cloud"]),
            "[package.metadata.x]\nvelt = \"egal\"\n[dependencies]\nvelt = { version = \"0.1\", features = [\"cloud\"] }\n"
        );
    }

    #[test]
    fn kit_is_enabled_explicitly_without_touching_other_features() {
        let project = Project::new("opt-in-kit");
        assert!(ensure_velt_features(&project.0, &["kit"]).is_err());
        fs::write(
            project.path("Cargo.toml"),
            "[dependencies]\nvelt = { path = \"../velt\", features = [\"cloud\"] }\n",
        )
        .unwrap();
        ensure_velt_features(&project.0, &["kit"]).unwrap();
        ensure_velt_features(&project.0, &["kit"]).unwrap();
        assert_eq!(
            project.read("Cargo.toml"),
            "[dependencies]\nvelt = { path = \"../velt\", features = [\"cloud\", \"kit\"] }\n"
        );
    }
}
