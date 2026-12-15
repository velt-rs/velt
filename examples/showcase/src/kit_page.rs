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

/// Stunden ohne unnötige Nachkommastelle: 8 → "8", 7.5 → "7,5" (de) bzw. "7.5" (en).
fn hours(h: f64) -> String {
    format_number(h, if h.fract() == 0.0 { 0 } else { 1 })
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
                .child(demo_card(&t!("kit.calendar"), &t!("kit.calendar_desc")).child(calendar(cal)).child(caption(
                    match cal.get() {
                        Some(d) => t!("kit.selected_date", date = d.format_long()),
                        None => t!("kit.no_date"),
                    },
                )))
                .child(tree_card(tree_sel))
                .child(
                    demo_card(&t!("kit.radio"), &t!("kit.radio_desc"))
                        .child(radio_group(
                            &[&t!("kit.ship_standard"), &t!("kit.ship_express"), &t!("kit.ship_pickup")],
                            ship,
                        ))
                        .child(separator())
                        .child(radio_cards(
                            &[
                                (&t!("kit.plan_monthly"), &t!("kit.plan_monthly_desc")),
                                (&t!("kit.plan_yearly"), &t!("kit.plan_yearly_desc")),
                            ],
                            plan,
                        )),
                )
                .child(
                    demo_card(&t!("kit.toggle"), &t!("kit.toggle_desc"))
                        .child(field(
                            &t!("kit.alignment"),
                            toggle_group(&[&t!("kit.left"), &t!("kit.center"), &t!("kit.right")], align),
                        ))
                        .child(field(
                            &t!("kit.view"),
                            toggle_group_icons(&[Icon::List, Icon::LayoutDashboard, Icon::Layers], view),
                        ))
                        .child(field(
                            &t!("kit.format"),
                            toggle_group_multi(&[&t!("kit.bold"), &t!("kit.italic"), &t!("kit.underline")], fmt),
                        )),
                )
                .child(
                    demo_card(&t!("kit.stepper"), &t!("kit.stepper_desc"))
                        .child(
                            row()
                                .gap(16.0)
                                .child(field(
                                    &t!("kit.guests"),
                                    number_input_labeled(guests, 1.0, 12.0, 1.0, t!("kit.guests")),
                                ))
                                .child(field(
                                    &t!("kit.quantity"),
                                    stepper_labeled(qty, 0.0, 5.0, 0.5, t!("kit.quantity")),
                                )),
                        )
                        .child(separator())
                        .child(field(
                            &t!("kit.your_rating"),
                            row().gap(10.0).items_center().child(rating(stars, 5)).child(caption(t!(
                                "kit.rating_of",
                                n = stars.get(),
                                max = 5
                            ))),
                        ))
                        .child(row().gap(8.0).items_center().child(rating_display(4.5, 5)).child(caption(format!(
                            "{} · {}",
                            format_number(4.5, 1),
                            tr_n("kit.reviews", 128)
                        )))),
                )
                .child(
                    demo_card(&t!("kit.tags_title"), &t!("kit.tags_desc"))
                        .child(tag_input(tags, &t!("kit.add_tag")))
                        .child(caption(tr_n("kit.tags", tags.with(|v| v.len()) as i64)))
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
                    empty_state(Icon::Layers, &t!("kit.empty_title"), &t!("kit.empty_desc")).col_span(2).child(
                        row()
                            .gap(8.0)
                            .child(button_outline(&t!("kit.import")).on_click(|_| {
                                toast_info(t!("kit.import_soon"));
                            }))
                            .child(button_icon(Icon::Plus, &t!("kit.new_project")).on_click(|_| {
                                toast_success(t!("kit.project_created"));
                            })),
                    ),
                ),
        )
        // Modale Panels (Portale) – hängen nur im Baum, sichtbar wenn offen.
        .child(
            Sheet::new(sheet_open)
                .title(&t!("kit.edit_project"))
                .description(&t!("kit.edit_project_desc"))
                .child(
                    col()
                        .gap(14.0)
                        .child(field("Name", input(name, "Projektname").w_full()))
                        .child(field(&t!("kit.contact"), input(mail, "name@firma.de").w_full()))
                        // Portal im Portal: die Liste der Combobox liegt über dem Sheet.
                        .child(field(
                            "Framework",
                            combobox(&FRAMEWORKS, fw, &t!("kit.choose_framework")).test_id("sheet-combobox"),
                        ))
                        .child(field(
                            &t!("kit.visibility"),
                            radio_group(&[&t!("kit.private"), &t!("kit.team"), &t!("kit.public")], visibility),
                        ))
                        .child(checkbox(public, &t!("kit.show_in_search"))),
                )
                .footer(
                    card_footer().child(button_outline("Abbrechen").on_click(move |_| sheet_open.set(false))).child(
                        button_primary("Speichern").on_click(move |_| {
                            sheet_open.set(false);
                            toast_success(t!("kit.project_saved"));
                        }),
                    ),
                ),
        )
        .child(
            Sheet::new(left_open)
                .side(SheetSide::Left)
                .width(320.0)
                .title(&t!("kit.filter"))
                .description(&t!("kit.filter_desc"))
                .child(col().gap(12.0).child(checkbox(show_grid, &t!("kit.only_active"))).child(field(
                    &t!("kit.sort_by"),
                    toggle_group(&[&t!("common.name"), &t!("kit.date"), &t!("kit.size")], align),
                )))
                .footer(card_footer().child(button_primary(&t!("kit.apply")).on_click(move |_| left_open.set(false)))),
        )
        .child(
            Sheet::drawer(drawer_open)
                .title(&t!("kit.daily_goal"))
                .description(&t!("kit.daily_goal_desc"))
                .child(
                    col()
                        .w_full()
                        .gap(10.0)
                        .items_center()
                        .child(
                            text(format!("{} h", hours(goal.get()))).font_size(40.0).bold().tabular().tracking(-0.03),
                        )
                        .child(number_input_labeled(goal, 1.0, 12.0, 0.5, t!("kit.daily_goal")))
                        .child(caption(t!("kit.recommended"))),
                )
                .footer(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(button_outline("Abbrechen").grow(1.0).on_click(move |_| drawer_open.set(false)))
                        .child(button_primary(&t!("kit.set_goal")).grow(1.0).on_click(move |_| {
                            drawer_open.set(false);
                            toast_success(t!("kit.goal_set", hours = hours(goal.get())));
                        })),
                ),
        )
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
                          form.sent = Thanks, {name}!\nform.invalid = Please check the highlighted fields.",
        );
    });
    // Der Umschalter startet in der Sprache, die die App gerade zeigt (System, `--locale`, `App::locale`).
    let lang = use_state(|| if i18n::language() == "de" { 0usize } else { 1 });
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
    demo_card(&t!("kit.toasts"), &t!("kit.toasts_desc")).child(
        row()
            .wrap()
            .gap(8.0)
            .row_gap(8.0)
            .child(button_outline(&t!("kit.toast_standard")).test_id("kit-toast").on_click(|_| {
                toast(t!("kit.toast_created"));
            }))
            .child(button_outline(&t!("kit.toast_success")).test_id("kit-toast-success").on_click(|_| {
                Toast::success(t!("kit.toast_saved")).description(t!("kit.toast_saved_desc")).show();
            }))
            .child(button_outline(&t!("kit.toast_error")).test_id("kit-toast-error").on_click(|_| {
                Toast::error(t!("kit.toast_upload_failed"))
                    .description(t!("kit.toast_connection_lost"))
                    .action(t!("kit.toast_retry"), || {
                        toast_info(t!("kit.toast_retrying"));
                    })
                    .show();
            }))
            .child(button_outline(&t!("kit.toast_info")).on_click(|_| {
                toast_info(t!("kit.toast_new_version"));
            }))
            .child(button_outline(&t!("kit.toast_warning")).on_click(|_| {
                toast_warning(t!("kit.toast_storage"));
            }))
            .child(button_secondary(&t!("kit.toast_loading")).test_id("kit-toast-loading").on_click(|_| {
                let id = toast_loading(t!("kit.toast_exporting"));
                set_timeout(Duration::from_millis(1800), move || {
                    update_toast(
                        id,
                        Toast::success(t!("kit.toast_export_done"))
                            .description(format!("bericht-q4.pdf · {} MB", format_number(2.4, 1))),
                    );
                });
            }))
            .child(button_primary(&t!("kit.toast_with_action")).test_id("kit-toast-action").on_click(|_| {
                Toast::new(t!("kit.toast_file_deleted"))
                    .description(t!("kit.toast_in_trash"))
                    .action(t!("kit.toast_undo"), || {
                        toast_success(t!("kit.toast_restored"));
                    })
                    .show();
            })),
    )
}

fn menu_items(last: Signal<String>, show_grid: Signal<bool>) -> Vec<MenuEntry> {
    let pick = move |key: &'static str| {
        move || {
            last.set(tr(key));
            toast(t!("kit.menu_ran", name = tr(key)));
        }
    };
    vec![
        MenuEntry::label(t!("kit.menu_edit")),
        MenuEntry::item(t!("kit.toast_undo")).glyph(Glyph::Undo).shortcut("⌘Z").on_select(pick("kit.toast_undo")),
        MenuEntry::item(t!("kit.menu_copy")).icon(Icon::Copy).shortcut("⌘C").on_select(pick("kit.menu_copy")),
        MenuEntry::item(t!("kit.menu_paste")).icon(Icon::Layers).shortcut("⌘V").disabled(true),
        MenuEntry::separator(),
        MenuEntry::item(t!("kit.menu_grid"))
            .checked(show_grid.get())
            .shortcut("⌘'")
            .on_select(move || show_grid.toggle()),
        MenuEntry::item(t!("kit.menu_open_browser")).icon(Icon::ExternalLink).on_select(pick("kit.menu_open_browser")),
        MenuEntry::separator(),
        MenuEntry::item(t!("kit.menu_delete"))
            .glyph(Glyph::Trash)
            .shortcut("⌫")
            .destructive()
            .on_select(pick("kit.menu_delete")),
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
                .child(text(t!("kit.right_click")).font_size(13.0).medium().color(t.foreground))
                .child(caption(t!("kit.right_click_desc"))),
        );
    demo_card(&t!("kit.menus"), &t!("kit.menus_desc"))
        .child(context_menu_at(ctx_at, area, menu_items(last, show_grid)))
        .child(
            row()
                .gap(10.0)
                .items_center()
                .child(dropdown_menu(
                    button_outline_icon(Icon::MoreHorizontal, &t!("kit.options")).test_id("kit-dropdown"),
                    menu_items(last, show_grid),
                ))
                .child(caption(t!("kit.last_action", action = last.get()))),
        )
}

fn pickers_card(fw: Signal<Option<usize>>, due: Signal<Option<Date>>) -> Element {
    demo_card(&t!("kit.pickers"), &t!("kit.pickers_desc"))
        .child(field("Framework", combobox(&FRAMEWORKS, fw, &t!("kit.choose_framework")).test_id("kit-combobox")))
        .child(field(&t!("kit.due_date"), date_picker(due, &t!("kit.choose_date")).test_id("kit-datepicker")))
        .child(caption(match (fw.get(), due.get()) {
            (Some(f), Some(d)) => t!("kit.due_on", framework = FRAMEWORKS[f], date = d.format_short()),
            (Some(f), None) => t!("kit.no_due", framework = FRAMEWORKS[f]),
            (None, _) => t!("kit.nothing_selected"),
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
    demo_card(&t!("kit.tree"), &t!("kit.tree_desc"))
        .child(tree_view(&nodes, sel))
        .child(caption(t!("kit.selected", node = sel.get().unwrap_or_else(|| "–".into()))))
}

fn nav_card(step: Signal<usize>, page: Signal<usize>) -> Element {
    let cur = step.get();
    let wizard = [
        (t!("kit.step_account"), t!("kit.step_account_desc")),
        (t!("kit.step_profile"), t!("kit.step_profile_desc")),
        (t!("kit.step_team"), t!("kit.step_team_desc")),
        (t!("kit.step_done"), t!("kit.step_done_desc")),
    ];
    let steps: Vec<(&str, &str)> = wizard.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let last = wizard.len();
    demo_card(&t!("kit.navigation"), &t!("kit.navigation_desc"))
        .child(breadcrumb(
            &[&t!("kit.home"), &t!("kit.projects"), "Velt", &t!("kit.components"), &t!("nav.kit")],
            |i| {
                toast(t!("kit.nav_level", level = i + 1));
            },
        ))
        .child(separator())
        .child(steps_detailed(&steps, cur))
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(caption(if cur >= last {
                    t!("kit.steps_done")
                } else {
                    t!("kit.step_of", n = cur + 1, total = last)
                }))
                .child(spacer())
                .child(
                    button_outline(&t!("kit.back"))
                        .disabled(cur == 0)
                        .on_click(move |_| step.update(|s| *s = s.saturating_sub(1))),
                )
                .child({
                    let label = if cur + 1 >= last { t!("kit.finish") } else { t!("kit.next") };
                    button_primary(&label)
                        .disabled(cur >= last)
                        .test_id("kit-step-next")
                        .on_click(move |_| step.update(|s| *s = (*s + 1).min(last)))
                }),
        )
        .child(separator())
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(caption(t!("kit.page_of", page = page.get(), total = 12)))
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
            .child(text(t!("kit.profile_bio")).font_size(12.5).line_height(1.45).color(t.muted_foreground))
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
    demo_card(&t!("kit.overlays"), &t!("kit.overlays_desc"))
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
                .child(text(t!("kit.built_with")).font_size(13.0).color(t.muted_foreground))
                .child(hover_card(link, profile))
                .child(text(t!("kit.hover_hint")).font_size(13.0).color(t.muted_foreground)),
        )
        .child(alert(Icon::Info, &t!("kit.note"), &t!("kit.note_desc")))
}
