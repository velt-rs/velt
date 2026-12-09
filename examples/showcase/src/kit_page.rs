//! Kit-Seite: alle erweiterten Komponenten aus `velt_ui::kit` in einem Raster aus Karten
//! (Toasts, Menüs, Picker, Kalender, Baum, Auswahl, Navigation, Overlays, Empty State).
//!
//! Headless-Hilfe: `--kit-open ctx|sheet|drawer` öffnet ein Overlay direkt; das Kontextmenü geht
//! auch per Script: `right-click-text Rechtsklick hier`.

use std::time::Duration;
use velt::prelude::*;

const FRAMEWORKS: [&str; 10] =
    ["Velt", "SwiftUI", "Flutter", "Jetpack Compose", "Tauri", "Electron", "Qt Quick", "Slint", "egui", "Iced"];

fn kit_open(what: &str) -> bool {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--kit-open")
        .and_then(|i| args.get(i + 1))
        .is_some_and(|v| v.split(',').any(|w| w == what))
}

fn demo_card(title_text: &str, description: &str) -> Element {
    card().child(card_header(title_text, description))
}

fn field(label_text: &str, control: Element) -> Element {
    col().gap(6.0).items_start().child(field_label(label_text)).child(control)
}

pub fn kit_page() -> Element {
    let fw = use_state(|| Some(0usize));
    let due = use_state(|| None::<Date>);
    let cal = use_state(|| Some(Date::today()));
    let ctx_at = use_state(|| kit_open("ctx").then(|| Point::new(720.0, 236.0)));
    let last_action = use_state(|| String::from("–"));
    let show_grid = use_state(|| true);
    let tree_sel = use_state(|| Some(String::from("toast")));
    let ship = use_state(|| 1usize);
    let plan = use_state(|| 1usize);
    let align = use_state(|| 0usize);
    let view = use_state(|| 1usize);
    let fmt = use_state(|| vec![0usize]);
    let guests = use_state(|| 2.0f64);
    let qty = use_state(|| 1.5f64);
    let stars = use_state(|| 4u8);
    let tags = use_state(|| vec![String::from("Rust"), String::from("GPU"), String::from("Desktop")]);
    let step = use_state(|| 1usize);
    let page = use_state(|| 3usize);
    let sheet_open = use_state(|| kit_open("sheet"));
    let left_open = use_state(|| false);
    let drawer_open = use_state(|| kit_open("drawer"));
    let goal = use_state(|| 8.0f64);
    let name = use_state(|| String::from("Velt Studio"));
    let mail = use_state(|| String::from("team@velt.dev"));
    let public = use_state(|| true);
    let visibility = use_state(|| 1usize);
    let t = theme();

    col()
        .gap(16.0)
        .w_full()
        .child(
            grid(3)
                .gap(16.0)
                .w_full()
                .child(toasts_card())
                .child(menus_card(ctx_at, last_action, show_grid))
                .child(pickers_card(fw, due))
                .child(
                    demo_card("Kalender", "Monatsraster ohne chrono – ←→↑↓ nach Klick, Bild↑/↓ Monat.")
                        .child(calendar(cal))
                        .child(caption(match cal.get() {
                            Some(d) => format!("Gewählt: {}", d.format_long()),
                            None => "Kein Datum gewählt".into(),
                        })),
                )
                .child(tree_card(tree_sel))
                .child(
                    demo_card("Radio Group", "Einfach-Auswahl als Liste oder als Karten.")
                        .child(radio_group(&["Standardversand", "Express (1–2 Tage)", "Abholung im Laden"], ship))
                        .child(separator())
                        .child(radio_cards(
                            &[("Monatlich", "9 € pro Monat, jederzeit kündbar."), ("Jährlich", "90 € pro Jahr – zwei Monate geschenkt.")],
                            plan,
                        )),
                )
                .child(
                    demo_card("Toggle Group", "Einfach- und Mehrfachauswahl, Text oder Icons.")
                        .child(field("Ausrichtung", toggle_group(&["Links", "Mitte", "Rechts"], align)))
                        .child(field("Ansicht", toggle_group_icons(&[Icon::List, Icon::LayoutDashboard, Icon::Layers], view)))
                        .child(field("Format", toggle_group_multi(&["Fett", "Kursiv", "Unterstr."], fmt))),
                )
                .child(
                    demo_card("Stepper & Rating", "−/+ mit Grenzen und Schrittweite, Sterne mit Vorschau.")
                        .child(
                            row()
                                .gap(16.0)
                                .child(field("Gäste", number_input(guests, 1.0, 12.0, 1.0)))
                                .child(field("Menge (kg)", stepper(qty, 0.0, 5.0, 0.5))),
                        )
                        .child(separator())
                        .child(
                            field(
                                "Deine Bewertung",
                                row()
                                    .gap(10.0)
                                    .items_center()
                                    .child(rating(stars, 5))
                                    .child(caption(format!("{} von 5", stars.get()))),
                            ),
                        )
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(rating_display(4.5, 5))
                                .child(caption("4,5 · 128 Bewertungen")),
                        ),
                )
                .child(
                    demo_card("Tags & Chips", "Enter fügt hinzu, × entfernt – Chips rutschen weich nach.")
                        .child(tag_input(tags, "Tag hinzufügen …"))
                        .child(caption(format!("{} Tags", tags.with(|v| v.len()))))
                        .child(separator())
                        .child(
                            row()
                                .wrap()
                                .gap(6.0)
                                .row_gap(6.0)
                                .child(chip("wgpu"))
                                .child(chip("120 Hz"))
                                .child(chip("OKLCH"))
                                .child(chip("SDF-Squircles")),
                        ),
                )
                .child(nav_card(step, page).col_span(2))
                .child(overlays_card(sheet_open, left_open, drawer_open))
                .child(form_card())
                .child(
                    empty_state(
                        Icon::Layers,
                        "Noch keine Projekte",
                        "Lege dein erstes Projekt an oder importiere ein bestehendes – alles bleibt lokal auf deinem Rechner.",
                    )
                    .col_span(2)
                    .child(
                        row()
                            .gap(8.0)
                            .child(button_outline("Importieren").on_click(|_| {
                                toast_info("Import folgt in Kürze");
                            }))
                            .child(button_icon(Icon::Plus, "Neues Projekt").on_click(|_| {
                                toast_success("Projekt angelegt");
                            })),
                    ),
                ),
        )
        // Modale Panels (Portale) – hängen nur im Baum, sichtbar wenn offen.
        .child(sheet(
            sheet_open,
            SheetSide::Right,
            "Projekt bearbeiten",
            "Änderungen werden erst mit „Speichern“ übernommen.",
            col()
                .gap(14.0)
                .child(field("Name", input(name, "Projektname").w_full()))
                .child(field("Kontakt", input(mail, "name@firma.de").w_full()))
                // Portal im Portal: die Liste der Combobox liegt über dem Sheet.
                .child(field("Framework", combobox(&FRAMEWORKS, fw, "Framework wählen …").test_id("sheet-combobox")))
                .child(field("Sichtbarkeit", radio_group(&["Privat", "Team", "Öffentlich"], visibility)))
                .child(checkbox(public, "In der Suche anzeigen")),
            card_footer()
                .child(button_outline("Abbrechen").on_click(move |_| sheet_open.set(false)))
                .child(button_primary("Speichern").on_click(move |_| {
                    sheet_open.set(false);
                    toast_success("Projekt gespeichert");
                })),
        ))
        .child(sheet_with_size(
            left_open,
            SheetSide::Left,
            320.0,
            "Filter",
            "Schränke die Liste ein.",
            col()
                .gap(12.0)
                .child(checkbox(show_grid, "Nur aktive Projekte"))
                .child(field("Sortierung", toggle_group(&["Name", "Datum", "Größe"], align))),
            card_footer().child(button_primary("Anwenden").on_click(move |_| left_open.set(false))),
        ))
        .child(drawer(
            drawer_open,
            "Tagesziel",
            "Wie viele Stunden möchtest du heute konzentriert arbeiten?",
            col()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(text(format!("{} h", goal.get())).font_size(40.0).bold().tabular().tracking(-0.03))
                .child(number_input(goal, 1.0, 12.0, 0.5))
                .child(caption("Empfohlen: 6–8 h mit Pausen")),
            row()
                .w_full()
                .gap(8.0)
                .child(button_outline("Abbrechen").grow(1.0).on_click(move |_| drawer_open.set(false)))
                .child(button_primary("Ziel setzen").grow(1.0).on_click(move |_| {
                    drawer_open.set(false);
                    toast_success(format!("Tagesziel: {} h", goal.get()));
                })),
        ))
        .map(|c| c.color(t.foreground))
}

/// Formular mit Prüfung & Sprachumschaltung (i18n): Fehler erscheinen beim Tippen bzw. Absenden.
fn form_card() -> Element {
    // Kataloge einmal laden (use_state-Init läuft nur beim ersten Build).
    use_state(|| {
        let _ = i18n::load_translations(
            "de",
            "form.title = Formular & i18n\nform.desc = Prüfung beim Tippen, alle Fehler beim Absenden.\n\
             form.name = Name\nform.mail = E-Mail\nform.age = Alter\nform.send = Absenden\n\
             form.sent = Danke, {name}!\nform.invalid = Bitte die markierten Felder prüfen.",
        );
        let _ = i18n::load_translations(
            "en",
            "form.title = Form & i18n\nform.desc = Checked while typing, all errors on submit.\n\
             form.name = Name\nform.mail = Email\nform.age = Age\nform.send = Submit\n\
             form.sent = Thanks, {name}!\nform.invalid = Please check the highlighted fields.\n\
             validate.required = Required.\nvalidate.min_len = At least {n} characters.\n\
             validate.email = Please enter a valid email address.\nvalidate.number = Please enter a number.\n\
             validate.range = Please enter a number from {min} to {max}.",
        );
    });
    let lang = use_state(|| 0usize);
    set_locale(if lang.get() == 0 { "de" } else { "en" });
    let name = use_state(String::new);
    let mail = use_state(String::new);
    let age = use_state(String::new);
    let form = use_form();
    let r_name = [Rule::Required, Rule::MinLen(2)];
    let r_mail = [Rule::Required, Rule::Email];
    let r_age = [Rule::Number, Rule::Range(16.0, 120.0)];
    demo_card(&tr("form.title"), &tr("form.desc"))
        .test_id("form-card")
        .child(toggle_group(&["Deutsch", "English"], lang))
        .child(form.field(&tr("form.name"), name, "Ada Lovelace", &r_name))
        .child(form.field(&tr("form.mail"), mail, "ada@firma.de", &r_mail))
        .child(form.field(&tr("form.age"), age, "36", &r_age))
        .child(button_primary(&tr("form.send")).test_id("form-send").on_click(move |_| {
            if form.submit(&[(name, &r_name[..]), (mail, &r_mail[..]), (age, &r_age[..])]) {
                toast_success(t!("form.sent", name = name.get()));
                form.reset();
            } else {
                toast_error(tr("form.invalid"));
            }
        }))
}

fn toasts_card() -> Element {
    demo_card("Toasts", "Sonner-Stapel unten rechts – Hover pausiert und fächert auf.").child(
        row()
            .wrap()
            .gap(8.0)
            .row_gap(8.0)
            .child(button_outline("Standard").test_id("kit-toast").on_click(|_| {
                toast("Termin wurde angelegt");
            }))
            .child(button_outline("Erfolg").test_id("kit-toast-success").on_click(|_| {
                Toast::success("Änderungen gespeichert").description("Alle 12 Dateien sind synchronisiert.").show();
            }))
            .child(button_outline("Fehler").test_id("kit-toast-error").on_click(|_| {
                Toast::error("Upload fehlgeschlagen")
                    .description("Die Verbindung wurde unterbrochen.")
                    .action("Erneut", || {
                        toast_info("Neuer Versuch …");
                    })
                    .show();
            }))
            .child(button_outline("Info").on_click(|_| {
                toast_info("Version 0.2 ist verfügbar");
            }))
            .child(button_outline("Warnung").on_click(|_| {
                toast_warning("Speicher fast voll");
            }))
            .child(button_secondary("Laden …").test_id("kit-toast-loading").on_click(|_| {
                let id = toast_loading("Exportiere Bericht …");
                set_timeout(Duration::from_millis(1800), move || {
                    update_toast(id, Toast::success("Export fertig").description("bericht-q4.pdf · 2,4 MB"));
                });
            }))
            .child(button_primary("Mit Aktion").test_id("kit-toast-action").on_click(|_| {
                Toast::new("Datei gelöscht")
                    .description("bericht-q4.pdf liegt jetzt im Papierkorb.")
                    .action("Rückgängig", || {
                        toast_success("Wiederhergestellt");
                    })
                    .show();
            })),
    )
}

fn menu_items(last: Signal<String>, show_grid: Signal<bool>) -> Vec<MenuEntry> {
    let pick = move |name: &'static str| {
        move || {
            last.set(name.to_string());
            toast(format!("„{name}“ ausgeführt"));
        }
    };
    vec![
        MenuEntry::label("Bearbeiten"),
        MenuEntry::item("Rückgängig").glyph(Glyph::Undo).shortcut("⌘Z").on_select(pick("Rückgängig")),
        MenuEntry::item("Kopieren").icon(Icon::Copy).shortcut("⌘C").on_select(pick("Kopieren")),
        MenuEntry::item("Einfügen").icon(Icon::Layers).shortcut("⌘V").disabled(true),
        MenuEntry::separator(),
        MenuEntry::item("Raster anzeigen")
            .checked(show_grid.get())
            .shortcut("⌘'")
            .on_select(move || show_grid.toggle()),
        MenuEntry::item("Im Browser öffnen").icon(Icon::ExternalLink).on_select(pick("Im Browser öffnen")),
        MenuEntry::separator(),
        MenuEntry::item("Löschen").glyph(Glyph::Trash).shortcut("⌫").destructive().on_select(pick("Löschen")),
    ]
}

fn menus_card(ctx_at: Signal<Option<Point>>, last: Signal<String>, show_grid: Signal<bool>) -> Element {
    let t = theme();
    let area = stack()
        .w_full()
        .h(96.0)
        .center()
        .squircle(t.radius_lg())
        .bg(t.muted.fade(0.5))
        .hairline(t.border)
        .test_id("kit-context-area")
        .child(
            col()
                .items_center()
                .gap(3.0)
                .child(text("Rechtsklick hier").font_size(13.0).medium().color(t.foreground))
                .child(caption("Kontextmenü an der Mausposition")),
        );
    demo_card("Kontext- & Dropdown-Menü", "Icons, Kürzel, Häkchen, deaktiviert & destruktiv – voll per Tastatur.")
        .child(context_menu_at(ctx_at, area, menu_items(last, show_grid)))
        .child(
            row()
                .gap(10.0)
                .items_center()
                .child(dropdown_menu(
                    button_outline_icon(Icon::MoreHorizontal, "Optionen").test_id("kit-dropdown"),
                    menu_items(last, show_grid),
                ))
                .child(caption(format!("Zuletzt: {}", last.get()))),
        )
}

fn pickers_card(fw: Signal<Option<usize>>, due: Signal<Option<Date>>) -> Element {
    demo_card("Combobox & Date Picker", "Tippen filtert sofort, ↑↓ + Enter wählen, Esc schließt.")
        .child(field("Framework", combobox(&FRAMEWORKS, fw, "Framework wählen …").test_id("kit-combobox")))
        .child(field("Liefertermin", date_picker(due, "Datum wählen …").test_id("kit-datepicker")))
        .child(caption(match (fw.get(), due.get()) {
            (Some(f), Some(d)) => format!("{} · fällig am {}", FRAMEWORKS[f], d.format_short()),
            (Some(f), None) => format!("{} · noch kein Termin", FRAMEWORKS[f]),
            (None, _) => "Noch nichts gewählt".into(),
        }))
}

fn tree_card(sel: Signal<Option<String>>) -> Element {
    let nodes = [TreeNode::new("velt", "velt")
        .expanded(true)
        .child(
            TreeNode::new("crates", "crates")
                .expanded(true)
                .child(
                    TreeNode::new("core", "velt-core")
                        .child(TreeNode::new("signal", "signal.rs"))
                        .child(TreeNode::new("color", "color.rs")),
                )
                .child(
                    TreeNode::new("ui", "velt-ui")
                        .expanded(true)
                        .child(
                            TreeNode::new("kit", "kit")
                                .expanded(true)
                                .badge("8")
                                .child(TreeNode::new("toast", "toast.rs").badge("A"))
                                .child(TreeNode::new("menu", "menu.rs").badge("A"))
                                .child(TreeNode::new("pickers", "pickers.rs").badge("A")),
                        )
                        .child(TreeNode::new("widgets", "widgets.rs").badge("M")),
                ),
        )
        .child(
            TreeNode::new("examples", "examples")
                .child(TreeNode::new("showcase", "showcase").child(TreeNode::new("main", "main.rs"))),
        )
        .child(TreeNode::new("cargo", "Cargo.toml").icon(Icon::Settings))];
    demo_card("Tree View", "Auf-/Zuklappen, Einrückungslinien, Auswahl – ←→↑↓ nach Klick.")
        .child(tree_view(&nodes, sel))
        .child(caption(format!("Ausgewählt: {}", sel.get().unwrap_or_else(|| "–".into()))))
}

fn nav_card(step: Signal<usize>, page: Signal<usize>) -> Element {
    let cur = step.get();
    let wizard = [
        ("Konto", "E-Mail & Passwort"),
        ("Profil", "Name & Avatar"),
        ("Team", "Mitglieder einladen"),
        ("Fertig", "Alles bereit"),
    ];
    let last = wizard.len();
    demo_card("Navigation", "Breadcrumb mit Kürzung, Wizard-Schritte und Pagination mit Lücken.")
        .child(breadcrumb(&["Start", "Projekte", "Velt", "Komponenten", "Kit"], |i| {
            toast(format!("Navigiere zu Ebene {}", i + 1));
        }))
        .child(separator())
        .child(steps_detailed(&wizard, cur))
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(caption(if cur >= last {
                    "Alle Schritte erledigt 🎉".to_string()
                } else {
                    format!("Schritt {} von {}", cur + 1, last)
                }))
                .child(spacer())
                .child(
                    button_outline("Zurück")
                        .disabled(cur == 0)
                        .on_click(move |_| step.update(|s| *s = s.saturating_sub(1))),
                )
                .child(
                    button_primary(if cur + 1 >= last { "Abschließen" } else { "Weiter" })
                        .disabled(cur >= last)
                        .test_id("kit-step-next")
                        .on_click(move |_| step.update(|s| *s = (*s + 1).min(last))),
                ),
        )
        .child(separator())
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(caption(format!("Seite {} von 12", page.get())))
                .child(pagination(page, 12)),
        )
}

fn overlays_card(sheet_open: Signal<bool>, left_open: Signal<bool>, drawer_open: Signal<bool>) -> Element {
    let t = theme();
    let profile = row().gap(12.0).items_start().child(avatar("VE", 262.0, 40.0)).child(
        col()
            .gap(4.0)
            .grow(1.0)
            .child(text("@velt").font_size(13.5).semibold())
            .child(
                text("GPU-native UI für Rust – kein WebView, 120 Hz, 0 % CPU im Leerlauf.")
                    .font_size(12.5)
                    .line_height(1.45)
                    .color(t.muted_foreground),
            )
            .child(
                row()
                    .gap(6.0)
                    .items_center()
                    .pt(2.0)
                    .child(glyph(Glyph::Calendar, 13.0, t.muted_foreground))
                    .child(caption("Dabei seit Dezember 2026")),
            ),
    );
    let hover = t.foreground.fade(0.7);
    let link = row()
        .color(t.foreground)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.color(hover))
        .cursor(Cursor::Pointer)
        .test_id("kit-hovercard")
        .child(text("@velt").font_size(13.0).semibold());
    demo_card("Sheet, Drawer & Hover Card", "Modale Panels mit Ein- und Ausfahr-Feder, Esc schließt.")
        .child(
            row()
                .wrap()
                .gap(8.0)
                .row_gap(8.0)
                .child(button_outline("Sheet rechts").test_id("kit-sheet").on_click(move |_| sheet_open.set(true)))
                .child(button_outline("Sheet links").on_click(move |_| left_open.set(true)))
                .child(button_primary("Drawer").test_id("kit-drawer").on_click(move |_| drawer_open.set(true))),
        )
        .child(separator())
        .child(
            row()
                .gap(5.0)
                .items_center()
                .child(text("Gebaut mit").font_size(13.0).color(t.muted_foreground))
                .child(hover_card(link, profile))
                .child(text("– Maus drüber halten.").font_size(13.0).color(t.muted_foreground)),
        )
        .child(alert(
            Icon::Info,
            "Hinweis",
            "Overlays sind Portale: sie liegen über allem und kennen kein Eltern-Clipping.",
        ))
}
