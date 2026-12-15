//! Controls-Seite: die neueren Kit-Bausteine im Einsatz – Zeitraum & Uhrzeit, Schieberegler,
//! Einmal-Code, Farbwahl, Karussell, Befehlsliste, Toggles & Button-Gruppen, Eingabegruppen,
//! Fortschrittsringe, Collapsible, Alert-Dialog, Datei-Ablage und Navigationsmenü.
//!
//! Headless-Hilfe: `--kit-open alert|palette` öffnet die Dialoge direkt.

use velt::prelude::*;

fn opened(what: &str) -> bool {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--kit-open")
        .and_then(|i| args.get(i + 1))
        .is_some_and(|v| v.split(',').any(|w| w == what))
}

fn demo_card(title_text: &str, description: &str) -> Element {
    card().gap(14.0).child(card_header(title_text, description))
}

fn field(label_text: &str, control: impl Into<Element>) -> Element {
    col().gap(6.0).w_full().items_start().child(field_label(label_text)).child(control.into())
}

fn euro(v: f32) -> String {
    format!("{} €", format_number(v as f64, 0))
}

fn commands(last: Signal<String>) -> Vec<CommandItem> {
    let say = move |key: &'static str| move || last.set(t!(key));
    vec![
        CommandItem::new(&t!("ctl.cmd_calendar"), say("ctl.cmd_calendar"))
            .group(&t!("ctl.cmd_suggestions"))
            .icon(Glyph::Calendar),
        CommandItem::new(&t!("ctl.cmd_search"), say("ctl.cmd_search"))
            .group(&t!("ctl.cmd_suggestions"))
            .icon(Icon::Search),
        CommandItem::new(&t!("ctl.cmd_calculator"), say("ctl.cmd_calculator"))
            .group(&t!("ctl.cmd_suggestions"))
            .icon(Icon::Terminal)
            .disabled(true),
        CommandItem::new(&t!("ctl.cmd_profile"), say("ctl.cmd_profile"))
            .group(&t!("ctl.cmd_settings"))
            .icon(Glyph::User)
            .shortcut("⌘P"),
        CommandItem::new(&t!("ctl.cmd_mail"), say("ctl.cmd_mail"))
            .group(&t!("ctl.cmd_settings"))
            .icon(Glyph::Mail)
            .shortcut("⌘B"),
        CommandItem::new(&t!("ctl.cmd_prefs"), say("ctl.cmd_prefs"))
            .group(&t!("ctl.cmd_settings"))
            .icon(Icon::Settings)
            .shortcut("⌘S")
            .keywords(&["preferences", "einstellungen", "options"]),
    ]
}

fn slides() -> Vec<Element> {
    let t = theme();
    (1..=5)
        .map(|i| {
            let hue = 250.0 + i as f32 * 28.0;
            card()
                .p(0.0)
                .center()
                .gap(6.0)
                .gradient(
                    135.0,
                    Color::oklch(0.62, 0.13, hue).fade(0.16),
                    Color::oklch(0.55, 0.16, hue + 40.0).fade(0.08),
                )
                .child(text(i.to_string()).font_size(40.0).semibold().tabular().color(t.foreground))
                .child(caption(t!("ctl.slide", n = i)))
        })
        .collect()
}

pub fn controls_page() -> Element {
    let range = use_state(|| {
        let today = Date::today();
        Some(DateRange::new(today.add_days(-3), today.add_days(9)))
    });
    let trip = use_state(|| None::<DateRange>);
    let start = use_state(|| Some(Time::hm(9, 30)));
    let alarm = use_state(|| None::<Time>);
    let volume = use_state(|| 64.0f32);
    let price = use_state(|| (200.0f32, 800.0f32));
    let opacity = use_state(|| 0.8f32);
    let code = use_state(String::new);
    let pin = use_state(|| String::from("12"));
    let color = use_state(|| Color::oklch(0.62, 0.19, 259.0));
    let accent = use_state(|| Color::hex(0x10b981));
    let bold = use_state(|| true);
    let italic = use_state(|| false);
    let underline = use_state(|| false);
    let starred = use_state(|| false);
    let query = use_state(String::new);
    let url = use_state(|| String::from("velt.dev"));
    let amount = use_state(|| String::from("49.00"));
    let secret = use_state(|| String::from("hunter2"));
    let repos = use_state(|| false);
    let alert_open = use_state(|| opened("alert"));
    let palette = use_state(|| opened("palette"));
    let last = use_state(|| String::from("–"));
    let dragging = use_state(|| false);
    let rail = use_state(|| false);
    let notify = use_state(|| true);
    let t = theme();

    let date_card = demo_card(&t!("ctl.range"), &t!("ctl.range_desc")).w(560.0).child(calendar_range(range)).child(
        caption(match range.get() {
            Some(r) => t!("ctl.range_sel", range = r.format_long(), n = r.days()),
            None => t!("ctl.range_none"),
        }),
    );
    let pickers_card = demo_card(&t!("ctl.pickers"), &t!("ctl.pickers_desc"))
        .grow(1.0)
        .min_w(0.0)
        .child(field(&t!("ctl.trip"), date_range_picker(trip, &t!("ctl.trip_ph"))))
        .child(field(&t!("ctl.start"), time_picker(start)))
        .child(field(&t!("ctl.alarm"), time_picker(alarm).hour12().step(15).placeholder(&t!("ctl.alarm_ph"))))
        .child(caption(match (start.get(), alarm.get()) {
            (Some(s), Some(a)) => t!("ctl.times", start = s.format_24h(), alarm = a.format_12h()),
            (Some(s), None) => t!("ctl.time_one", start = s.format_24h()),
            _ => t!("ctl.time_none"),
        }));

    let (lo, hi) = price.get();
    let sliders_card = demo_card(&t!("ctl.sliders"), &t!("ctl.sliders_desc"))
        .child(
            col()
                .gap(8.0)
                .w_full()
                .child(
                    row().justify_between().child(field_label(t!("ctl.volume"))).child(
                        text(format!("{:.0}", volume.get())).font_size(12.5).tabular().color(t.muted_foreground),
                    ),
                )
                .child(slider_with(volume, 0.0, 100.0, 1.0)),
        )
        .child(
            col()
                .gap(8.0)
                .w_full()
                .child(row().justify_between().child(field_label(t!("ctl.price"))).child(
                    text(format!("{} – {}", euro(lo), euro(hi))).font_size(12.5).tabular().color(t.muted_foreground),
                ))
                .child(slider_range(price, 0.0, 1000.0, 10.0)),
        )
        .child(
            col()
                .gap(8.0)
                .w_full()
                .child(row().justify_between().child(field_label(t!("ctl.opacity"))).child(
                    text(format!("{:.0} %", opacity.get() * 100.0)).font_size(12.5).tabular().color(t.muted_foreground),
                ))
                .child(slider_with(opacity, 0.0, 1.0, 0.05)),
        );

    let pin_val = pin.get();
    let otp_card = demo_card(&t!("ctl.otp"), &t!("ctl.otp_desc"))
        .child(field(
            &t!("ctl.otp_code"),
            input_otp(code, 6).groups(&[3, 3]).on_complete(|c| {
                toast_success(t!("ctl.otp_done", code = c));
            }),
        ))
        .child(field(
            &t!("ctl.otp_pin"),
            input_otp(pin, 4).alphanumeric().invalid(pin_val.len() == 4 && pin_val != "1234"),
        ))
        .child(caption(t!("ctl.otp_hint")));

    let color_card = demo_card(&t!("ctl.color"), &t!("ctl.color_desc")).child(color_panel(color)).child(field(
        &t!("ctl.accent"),
        row().gap(8.0).items_center().child(color_picker(accent)).child(color_swatch(accent.get(), 20.0)),
    ));

    let carousel_card = demo_card(&t!("ctl.carousel"), &t!("ctl.carousel_desc"))
        .grow(1.0)
        .min_w(0.0)
        .child(carousel(slides()).height(150.0).per_view(2).label(&t!("ctl.carousel")));
    let command_card = demo_card(&t!("ctl.command"), &t!("ctl.command_desc"))
        .w(340.0)
        .child(command(commands(last)))
        .child(caption(t!("ctl.last", what = last.get())));

    let toggles_card = demo_card(&t!("ctl.toggles"), &t!("ctl.toggles_desc"))
        .child(
            row()
                .gap(4.0)
                .child(toggle_button(bold, &t!("ctl.bold")).icon(Glyph::Bold).icon_only())
                .child(toggle_button(italic, &t!("ctl.italic")).icon(Glyph::Italic).icon_only())
                .child(toggle_button(underline, &t!("ctl.underline")).icon(Glyph::Underline).icon_only())
                .child(div().w(8.0))
                .child(toggle_button(starred, &t!("ctl.star")).icon(Glyph::Star).outline()),
        )
        .child(button_group(vec![
            button_outline(&t!("ctl.archive")),
            button_outline(&t!("ctl.report")),
            button_outline(&t!("ctl.snooze")),
        ]))
        .child(
            row()
                .gap(12.0)
                .items_start()
                .child(button_group_vertical(vec![
                    button_outline(&t!("ctl.top")),
                    button_outline(&t!("ctl.middle")),
                    button_outline(&t!("ctl.bottom")),
                ]))
                .child(
                    col()
                        .gap(10.0)
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(kbd_group(&["⌘", "⇧", "P"]))
                                .child(caption(t!("ctl.kbd_palette"))),
                        )
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(kbd_group(&["Ctrl", "B"]))
                                .child(caption(t!("ctl.kbd_sidebar"))),
                        ),
                ),
        );

    let inputs_card = demo_card(&t!("ctl.input_group"), &t!("ctl.input_group_desc"))
        .child(input_group(query, &t!("ctl.search_ph")).leading_icon(Icon::Search).trailing(kbd_group(&["⌘", "K"])))
        .child(input_group(url, "example.com").leading_text("https://").trailing_text(".com"))
        .child(input_group(amount, "0.00").leading_text("€").trailing_text("EUR"))
        .child(input_group(secret, &t!("ctl.password")).leading_icon(Glyph::User).secure().trailing(
            button_ghost(&t!("ctl.show")).h(26.0).px(8.0).on_click(|_| {
                toast_info(t!("ctl.no_peek"));
            }),
        ));

    let status_card = demo_card(&t!("ctl.status"), &t!("ctl.status_desc"))
        .child(
            row()
                .gap(18.0)
                .items_center()
                .child(progress_circle(0.25, 56.0))
                .child(progress_circle(0.62, 56.0))
                .child(progress_circle(1.0, 56.0))
                .child(progress_circle(0.7, 22.0)),
        )
        .child(avatar_group(&[("EK", 250.0), ("AL", 20.0), ("MS", 150.0), ("JT", 300.0), ("RB", 80.0)], 34.0, 4))
        .child(
            row()
                .h(20.0)
                .gap(12.0)
                .items_center()
                .child(text(t!("ctl.blog")).font_size(13.0))
                .child(separator_vertical())
                .child(text(t!("ctl.docs")).font_size(13.0))
                .child(separator_vertical())
                .child(text(t!("ctl.source")).font_size(13.0)),
        );

    let typo_card = demo_card(&t!("ctl.typo"), &t!("ctl.typo_desc"))
        .child(lead(&t!("ctl.lead")))
        .child(blockquote(&t!("ctl.quote")))
        .child(collapsible(
            repos,
            row()
                .w_full()
                .h(32.0)
                .px(4.0)
                .justify_between()
                .items_center()
                .child(text(t!("ctl.starred")).font_size(13.0).medium())
                .child(glyph(Glyph::ChevronsUpDown, 14.0, t.muted_foreground)),
            col().gap(6.0).children(["velt/velt", "velt/kit", "velt/examples"].map(|r| {
                row().h(34.0).px(12.0).items_center().squircle(t.radius_md()).hairline(t.border).child(code_inline(r))
            })),
        ));

    let dialogs_card = demo_card(&t!("ctl.dialogs"), &t!("ctl.dialogs_desc"))
        .child(
            row()
                .gap(8.0)
                .child(button_destructive(&t!("ctl.delete")).on_click(move |_| alert_open.set(true)))
                .child(button_outline(&t!("ctl.open_palette")).on_click(move |_| palette.set(true))),
        )
        .child(caption(t!("ctl.last", what = last.get())))
        .child(alert_dialog(alert_open, &t!("ctl.alert_title"), &t!("ctl.alert_desc")).destructive().action(
            &t!("ctl.delete_confirm"),
            move || {
                last.set(t!("ctl.deleted"));
                toast_success(t!("ctl.deleted"));
            },
        ))
        .child(command_dialog(palette, commands(last)));

    let drop_card = demo_card(&t!("ctl.drop"), &t!("ctl.drop_desc"))
        .child(drop_zone(&t!("ctl.drop_title"), &t!("ctl.drop_hint")).active(dragging.get()).height(150.0).on_browse(
            || {
                toast_info(t!("ctl.browse"));
            },
        ))
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(switch(dragging).aria_label(t!("ctl.simulate_drag")))
                .child(caption(t!("ctl.simulate_drag"))),
        );

    let nav = navigation_menu(vec![
        NavItem::menu(
            &t!("ctl.nav_start"),
            col()
                .w(320.0)
                .gap(2.0)
                .child(nav_link(&t!("ctl.nav_intro"), &t!("ctl.nav_intro_desc"), || {}))
                .child(nav_link(&t!("ctl.nav_install"), &t!("ctl.nav_install_desc"), || {}))
                .child(nav_link(&t!("ctl.nav_type"), &t!("ctl.nav_type_desc"), || {})),
        ),
        NavItem::menu(
            &t!("ctl.nav_components"),
            grid(2)
                .w(460.0)
                .gap(2.0)
                .child(nav_link("Data Table", &t!("ctl.nav_dt"), || {}))
                .child(nav_link("Resizable", &t!("ctl.nav_rs"), || {}))
                .child(nav_link("Color Picker", &t!("ctl.nav_cp"), || {}))
                .child(nav_link("Carousel", &t!("ctl.nav_cr"), || {})),
        ),
        NavItem::link(&t!("ctl.nav_docs"), || {}).active(true),
    ]);
    let nav_card = demo_card(&t!("ctl.nav"), &t!("ctl.nav_desc")).h(300.0).grow(1.0).min_w(0.0).child(nav);

    let side = sidebar()
        .collapsed(rail)
        .width(220.0)
        .header(
            row()
                .h(36.0)
                .px(6.0)
                .gap(9.0)
                .items_center()
                .child(avatar("V", 250.0, 26.0))
                .child(text("Velt Studio").font_size(13.0).semibold()),
        )
        .group(
            &t!("ctl.side_workspace"),
            vec![
                SidebarItem::new(&t!("ctl.side_inbox")).icon(Glyph::Inbox).badge("12").active(true).on_click(|| {}),
                SidebarItem::new(&t!("ctl.side_projects")).icon(Glyph::Folder).on_click(|| {}),
                SidebarItem::new(&t!("ctl.side_calendar")).icon(Glyph::Calendar).badge("3").on_click(|| {}),
            ],
        )
        .group(
            &t!("ctl.side_account"),
            vec![
                SidebarItem::new(&t!("ctl.side_profile")).icon(Glyph::User).on_click(|| {}),
                SidebarItem::new(&t!("ctl.side_settings")).icon(Icon::Settings).on_click(|| {}),
            ],
        );
    let sidebar_card = demo_card(&t!("ctl.sidebar"), &t!("ctl.sidebar_desc")).w(420.0).child(
        row().h(300.0).items_stretch().w_full().squircle(t.radius_lg()).hairline(t.border).clip().child(side).child(
            col().grow(1.0).p(10.0).gap(10.0).child(sidebar_trigger(rail)).child(caption(t!("ctl.sidebar_hint"))),
        ),
    );
    let items_card = demo_card(&t!("ctl.items"), &t!("ctl.items_desc"))
        .grow(1.0)
        .min_w(0.0)
        .child(
            item(&t!("ctl.item_2fa"))
                .description(&t!("ctl.item_2fa_desc"))
                .icon(Glyph::User)
                .outline()
                .actions(button_outline(&t!("ctl.item_enable")).h(30.0)),
        )
        .child(
            item(&t!("ctl.item_notify"))
                .description(&t!("ctl.item_notify_desc"))
                .icon(Icon::Bell)
                .muted()
                .actions(switch(notify).aria_label(t!("ctl.item_notify"))),
        )
        .child(
            item(&t!("ctl.item_profile"))
                .icon(Glyph::Mail)
                .on_click(|| {})
                .actions(icon(Icon::ChevronRight).icon_size(15.0)),
        );

    col()
        .gap(16.0)
        .w_full()
        .child(row().gap(16.0).w_full().items_stretch().child(date_card).child(pickers_card))
        .child(grid(3).gap(16.0).w_full().child(sliders_card).child(otp_card).child(color_card))
        .child(row().gap(16.0).w_full().items_stretch().child(carousel_card).child(command_card))
        .child(grid(3).gap(16.0).w_full().child(toggles_card).child(inputs_card).child(status_card))
        .child(grid(3).gap(16.0).w_full().child(typo_card).child(dialogs_card).child(drop_card))
        .child(row().gap(16.0).w_full().items_stretch().child(sidebar_card).child(items_card))
        .child(nav_card)
}
