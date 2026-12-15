//! Velt Showcase – modernes shadcn/ui-Designsystem direkt auf der GPU.
//!
//! cargo run --release -p showcase
//! Headless:  cargo run --release -p showcase -- --screenshot out.png [--page components|media|…] [--light] [--modal]

use std::time::{Duration, SystemTime, UNIX_EPOCH};
use velt::prelude::*;

mod controls_page;
mod data_page;
mod kit_page;
mod media_page;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Overview,
    Components,
    Motion,
    Lists,
    Typography,
    Glass,
    Media,
    Kit,
    Data,
    Controls,
}

impl Page {
    const ALL: [Page; 10] = [
        Page::Overview,
        Page::Components,
        Page::Motion,
        Page::Lists,
        Page::Typography,
        Page::Glass,
        Page::Media,
        Page::Kit,
        Page::Data,
        Page::Controls,
    ];

    fn title(self) -> String {
        match self {
            Page::Overview => t!("nav.overview"),
            Page::Components => t!("nav.components"),
            Page::Motion => t!("nav.motion"),
            Page::Lists => t!("nav.lists"),
            Page::Typography => t!("nav.typography"),
            Page::Glass => t!("nav.glass"),
            Page::Media => t!("nav.media"),
            Page::Kit => t!("nav.kit"),
            Page::Data => t!("nav.data"),
            Page::Controls => t!("nav.controls"),
        }
    }

    fn subtitle(self) -> String {
        match self {
            Page::Overview => t!("nav.overview_sub"),
            Page::Components => t!("nav.components_sub"),
            Page::Motion => t!("nav.motion_sub"),
            Page::Lists => t!("nav.lists_sub"),
            Page::Typography => t!("nav.typography_sub"),
            Page::Glass => t!("nav.glass_sub"),
            Page::Media => t!("nav.media_sub"),
            Page::Kit => t!("nav.kit_sub"),
            Page::Data => t!("nav.data_sub"),
            Page::Controls => t!("nav.controls_sub"),
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Overview => Icon::LayoutDashboard,
            Page::Components => Icon::Layers,
            Page::Motion => Icon::Zap,
            Page::Lists => Icon::List,
            Page::Typography => Icon::Type,
            Page::Glass => Icon::Sparkles,
            Page::Media => lucide::image(),
            Page::Kit => Icon::Palette,
            Page::Data => Icon::Sliders,
            Page::Controls => Icon::Command,
        }
    }

    fn from_arg(s: &str) -> Option<Page> {
        Page::ALL.into_iter().find(|p| format!("{p:?}").eq_ignore_ascii_case(s))
    }
}

/// Akzent-Preset (None = reines monochromes shadcn/ui).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Accent {
    Mono,
    Blue,
    Violet,
    Emerald,
    Rose,
    Orange,
}

impl Accent {
    const ALL: [Accent; 6] =
        [Accent::Mono, Accent::Blue, Accent::Violet, Accent::Emerald, Accent::Rose, Accent::Orange];

    fn tw_name(self) -> Option<&'static str> {
        match self {
            Accent::Mono => None,
            Accent::Blue => Some("blue"),
            Accent::Violet => Some("violet"),
            Accent::Emerald => Some("emerald"),
            Accent::Rose => Some("rose"),
            Accent::Orange => Some("orange"),
        }
    }

    fn label(self) -> String {
        match self {
            Accent::Mono => t!("accent.mono"),
            Accent::Blue => t!("accent.blue"),
            Accent::Violet => t!("accent.violet"),
            Accent::Emerald => t!("accent.emerald"),
            Accent::Rose => t!("accent.rose"),
            Accent::Orange => t!("accent.orange"),
        }
    }

    fn swatch_color(self, dark: bool) -> Color {
        match self.tw_name() {
            Some(name) => palette(name, if dark { 500 } else { 600 }).unwrap_or(Color::WHITE),
            None => {
                if dark {
                    Color::oklch(0.92, 0.0, 0.0)
                } else {
                    Color::oklch(0.22, 0.0, 0.0)
                }
            }
        }
    }
}

/// Kompletter App-Zustand – nur `Copy`-Handles, überall frei verwendbar.
#[derive(Clone, Copy)]
struct S {
    page: Signal<Page>,
    base: Signal<BaseColor>,
    accent: Signal<Accent>,
    dark: Signal<bool>,
    notify: Signal<bool>,
    sync: Signal<bool>,
    beta: Signal<bool>,
    volume: Signal<f32>,
    density: Signal<usize>,
    name: Signal<String>,
    email: Signal<String>,
    cmd_open: Signal<bool>,
    cmd_query: Signal<String>,
    menu_open: Signal<bool>,
    agree: Signal<bool>,
    news: Signal<bool>,
    modal: Signal<bool>,
    toasts: Signal<Vec<(u64, String)>>,
    toast_id: Signal<u64>,
    springs_on: Signal<bool>,
    tiles: Signal<Vec<u32>>,
    drag: Signal<Point>,
    dragging: Signal<bool>,
    progress: Signal<f32>,
    stress: Signal<bool>,
    tick: Signal<u64>,
    count: Signal<i64>,
}

fn build_theme(base: BaseColor, accent: Accent, dark: bool) -> Theme {
    let t = Theme::shadcn(base, dark);
    match accent.tw_name() {
        Some(name) => t.with_primary(name),
        None => t,
    }
}

fn toast(s: S, msg: impl Into<String>) {
    let id = s.toast_id.get() + 1;
    s.toast_id.set(id);
    s.toasts.update(|t| t.push((id, msg.into())));
    set_timeout(Duration::from_millis(2600), move || s.toasts.update(|t| t.retain(|(i, _)| *i != id)));
}

fn tick(s: S) {
    set_timeout(Duration::from_millis(1000), move || {
        if s.page.get() == Page::Overview {
            s.tick.update(|v| *v += 1);
        }
        tick(s);
    });
}

fn rng() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(42) | 1
}

fn shuffle(v: &mut [u32]) {
    let mut x = rng();
    for i in (1..v.len()).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.swap(i, (x % (i as u64 + 1)) as usize);
    }
}

/// 1234567 → "12.345,67 €" (de) bzw. "12,345.67 €" (en) – `format_number` kennt das Zahlenformat der Sprache.
fn eur(cents: u64) -> String {
    format!("{} €", format_number(cents as f64 / 100.0, 2))
}

pub fn main() {
    // Kataloge einmal beim Start laden; die Sprache setzt `App::locale(..)` bzw. `--locale`.
    let _ = i18n::load_translations("en", include_str!("../locales/en.txt"));
    let _ = i18n::load_translations("de", include_str!("../locales/de.txt"));

    let args: Vec<String> = std::env::args().collect();
    let start_page = args
        .iter()
        .position(|a| a == "--page")
        .and_then(|i| args.get(i + 1))
        .and_then(|p| Page::from_arg(p))
        .unwrap_or(Page::Overview);
    let light = args.iter().any(|a| a == "--light");
    let cmd_open = args.iter().any(|a| a == "--cmd");

    let s = S {
        page: Signal::new(start_page),
        base: Signal::new(BaseColor::Zinc),
        accent: Signal::new(Accent::Mono),
        dark: Signal::new(!light),
        notify: Signal::new(true),
        sync: Signal::new(true),
        beta: Signal::new(false),
        volume: Signal::new(0.68),
        density: Signal::new(1),
        name: Signal::new(String::from("Velt Desktop")),
        email: Signal::new(String::new()),
        cmd_open: Signal::new(cmd_open),
        cmd_query: Signal::new(String::new()),
        menu_open: Signal::new(false),
        agree: Signal::new(true),
        news: Signal::new(false),
        modal: Signal::new(args.iter().any(|a| a == "--modal")),
        toasts: Signal::new(Vec::new()),
        toast_id: Signal::new(0),
        springs_on: Signal::new(false),
        tiles: Signal::new((1..=12).collect()),
        drag: Signal::new(Point::ZERO),
        dragging: Signal::new(false),
        progress: Signal::new(0.64),
        stress: Signal::new(args.iter().any(|a| a == "--stress")),
        tick: Signal::new(0),
        count: Signal::new(0),
    };
    tick(s);

    App::new(move |cx| app(s, cx))
        .title("Velt")
        .size(1320.0, 840.0)
        .min_size(900.0, 600.0)
        .theme(Theme::zinc(!light))
        .run();
}

// ====================================================================== Gerüst

fn app(s: S, cx: &mut Cx) -> Element {
    let want = build_theme(s.base.get(), s.accent.get(), s.dark.get());
    if target_theme() != want {
        set_theme(want);
    }
    let _ = s.tick.get();

    stack()
        .full()
        .on_key(move |k| {
            if k.key == Key::Escape {
                if s.cmd_open.get() {
                    s.cmd_open.set(false);
                    return true;
                }
                if s.modal.get() {
                    s.modal.set(false);
                    return true;
                }
                if s.menu_open.get() {
                    s.menu_open.set(false);
                    return true;
                }
            }
            if k.modifiers.primary() && k.is_char("k") {
                s.cmd_open.toggle();
                s.cmd_query.set(String::new());
                return true;
            }
            if k.modifiers.primary()
                && let Key::Char(c) = &k.key
                && let Some(d) = c.parse::<usize>().ok().filter(|d| (1..=Page::ALL.len()).contains(d))
            {
                s.page.set(Page::ALL[d - 1]);
                return true;
            }
            false
        })
        .child(
            row()
                .full()
                .items_stretch()
                .child(sidebar(s))
                .child(div().w(0.5).h_full().bg(theme().sidebar_border))
                .child(col().grow(1.0).h_full().child(topbar(s)).child(divider()).child(content(s, cx))),
        )
        .child(share_dialog(s))
        .child(command_dialog(s))
        .child(toasts(s))
}

/// Die Marke aus `brand/` – dieselbe Datei wie überall, gezeichnet von Velts eigenem `svg(…)`.
const MARK_WHITE: &str = include_str!("../../../brand/mark-mono-white.svg");
/// Verlauf der App-Kachel (`brand/README.md`: Tile top → Tile bottom).
const TILE_TOP: Color = Color::hex(0x3379ff);
const TILE_BOTTOM: Color = Color::hex(0x3452f6);

fn sidebar(s: S) -> Element {
    let t = theme();
    let page = s.page.get();
    let idx = Page::ALL.iter().position(|p| *p == page).unwrap_or(0);
    const ITEM_H: f32 = 32.0;
    const GAP: f32 = 2.0;
    let indicator = col().w_full().child(div().h(idx as f32 * (ITEM_H + GAP))).child(
        div()
            .h(ITEM_H)
            .w_full()
            .squircle(t.radius_md().max(6.0))
            .bg(t.sidebar_accent)
            .animate_layout(Spring::new(0.28, 0.85)),
    );
    let items = col().w_full().gap(GAP).children(Page::ALL.iter().map(|&p| nav_item(s, p, p == page)));

    let base_cur = s.base.get();
    let base_pills = row().gap(4.0).children(
        [BaseColor::Zinc, BaseColor::Neutral, BaseColor::Slate, BaseColor::Stone].into_iter().map(move |b| {
            let active = b == base_cur;
            let hover = t.sidebar_accent;
            row()
                .h(24.0)
                .px(7.0)
                .center()
                .squircle(5.0)
                .bg(if active { t.primary } else { Color::TRANSPARENT })
                .color(if active { t.primary_foreground } else { t.muted_foreground })
                .transition(Spring::SNAPPY)
                .hover(move |v| if active { v } else { v.bg(hover) })
                .cursor(Cursor::Pointer)
                .on_click(move |_| s.base.set(b))
                .child(text(b.name()).font_size(11.0).medium().nowrap())
        }),
    );

    col()
        .w(244.0)
        .h_full()
        .bg(t.sidebar)
        .color(t.sidebar_foreground)
        .child(titlebar_spacer())
        .child(
            row()
                .px(16.0)
                .pb(18.0)
                .gap(10.0)
                .items_center()
                .child(
                    // Die Marke weiß auf der App-Kachel, wie das App-Icon in kleinen Größen. Der Name
                    // steht daneben, darum ist sie für Screenreader nur Schmuck.
                    stack()
                        .size(28.0, 28.0)
                        .squircle(7.0)
                        .gradient(180.0, TILE_TOP, TILE_BOTTOM)
                        .center()
                        .aria_hidden()
                        // optische Mitte wie im App-Icon: die Spitze läuft voraus, die Masse liegt hinten
                        .child(svg(MARK_WHITE).w(20.0).offset(0.8, 0.0)),
                )
                .child(
                    col()
                        .child(text("Velt UI").font_size(14.0).semibold().tracking(-0.015))
                        .child(text("shadcn · GPU-native").font_size(11.0).color(t.muted_foreground)),
                )
                .child(spacer())
                .child(badge_outline(concat!("v", env!("CARGO_PKG_VERSION")))),
        )
        .child(
            col()
                .px(10.0)
                .gap(6.0)
                .child(label(t!("sidebar.workspace")).pl(8.0))
                .child(stack().w_full().child(indicator).child(items)),
        )
        .child(spacer())
        .child(divider())
        .child(
            col()
                .p(14.0)
                .gap(11.0)
                .child(label(t!("sidebar.theme")))
                .child(base_pills)
                .child(row().gap(8.0).children(Accent::ALL.iter().map(|&a| accent_dot(s, a))))
                .child(
                    row()
                        .justify_between()
                        .child(text(t!("sidebar.dark_mode")).font_size(12.5).color(t.muted_foreground))
                        .child(toggle(s.dark).aria_label(t!("sidebar.dark_mode"))),
                )
                .child(
                    // Unter Windows sind die Kürzel länger („Strg+Umschalt+I“): lieber umbrechen als überlaufen.
                    row()
                        .wrap()
                        .gap(5.0)
                        .row_gap(6.0)
                        .justify_between()
                        .child(row().gap(5.0).child(kbd("⌘K")).child(caption(t!("sidebar.commands"))))
                        .child(row().gap(5.0).child(kbd("⌘⇧I")).child(caption("Inspector"))),
                ),
        )
}

fn nav_item(s: S, p: Page, active: bool) -> Element {
    let t = theme();
    let hover = t.sidebar_accent.fade(0.6);
    row()
        .h(32.0)
        .w_full()
        .px(9.0)
        .gap(9.0)
        .items_center()
        .squircle(t.radius_md().max(6.0))
        .bg(Color::TRANSPARENT)
        .color(if active { t.sidebar_foreground } else { t.muted_foreground })
        .transition(Spring::SNAPPY)
        .hover(move |v| if active { v } else { v.bg(hover) })
        .on_click(move |_| s.page.set(p))
        .child(icon(p.icon()).icon_size(15.0))
        .child(text(p.title()).font_size(13.0).medium().nowrap())
        .child(spacer())
        .child_if(p == Page::Lists, || badge_secondary("1M"))
}

fn accent_dot(s: S, a: Accent) -> Element {
    let t = theme();
    let sel = s.accent.get() == a;
    let col = a.swatch_color(t.dark);
    stack()
        .size(20.0, 20.0)
        .rounded_full()
        .bg(col)
        .border(if sel { 2.0 } else { 0.0 }, t.sidebar)
        .ring(if sel { 1.5 } else { 0.0 }, t.foreground)
        .tooltip(a.label())
        .transition(Spring::SNAPPY)
        .hover(|v| v.scale(1.15))
        .active(|v| v.scale(0.92))
        .cursor(Cursor::Pointer)
        .on_click(move |_| s.accent.set(a))
}

fn topbar(s: S) -> Element {
    let t = theme();
    let page = s.page.get();
    let hover_cmd = t.accent;
    let cmd_trigger = row()
        .h(32.0)
        .w(230.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .squircle(t.radius_md().max(6.0))
        .bg(if t.dark { t.card } else { t.muted.fade(0.55) })
        .hairline(t.input)
        .color(t.muted_foreground)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover_cmd))
        .cursor(Cursor::Pointer)
        .on_click(move |_| {
            s.cmd_query.set(String::new());
            s.cmd_open.set(true);
        })
        .child(icon(Icon::Search).icon_size(13.5))
        .child(text(t!("topbar.search")).font_size(12.5).nowrap())
        .child(spacer())
        .child(kbd("⌘K"));

    row()
        .h(56.0)
        .w_full()
        .px(24.0)
        .gap(10.0)
        .items_center()
        .drag_window()
        .child(
            col()
                .gap(1.0)
                .child(text(page.title()).font_size(14.5).semibold().tracking(-0.01).nowrap())
                .child(text(page.subtitle()).font_size(11.5).color(t.muted_foreground).nowrap()),
        )
        .child(spacer())
        .child(cmd_trigger)
        .child(
            icon_button_outline(if s.dark.get() { Icon::Sun } else { Icon::Moon })
                .tooltip(t!("topbar.toggle_theme"))
                .on_click(move |_| s.dark.toggle()),
        )
        .child(button_outline_icon(Icon::Terminal, "Inspector").on_click(|_| toggle_inspector()))
        .child(button_icon(Icon::Plus, &t!("topbar.new")).on_click(move |_| s.modal.set(true)))
}

fn content(s: S, cx: &mut Cx) -> Element {
    let page = s.page.get();
    let enter = Enter { opacity: 0.0, scale: 1.0, offset: Point::new(0.0, 6.0) };
    if page == Page::Lists {
        return col().grow(1.0).w_full().px(24.0).py(20.0).key("lists").enter(enter).child(lists_page());
    }
    if page == Page::Data {
        return col().grow(1.0).w_full().px(24.0).py(20.0).key("data").enter(enter).child(data_page::data_page());
    }
    let body = match page {
        Page::Overview => overview(s, cx),
        Page::Components => components(s),
        Page::Motion => motion(s, cx),
        Page::Typography => typography(),
        Page::Glass => glass_page(s),
        Page::Media => media_page::media_page(),
        Page::Kit => kit_page::kit_page(),
        Page::Controls => controls_page::controls_page(),
        Page::Lists | Page::Data => unreachable!(),
    };
    scroll()
        .grow(1.0)
        .w_full()
        .key(format!("{page:?}"))
        .child(col().px(24.0).py(22.0).gap(20.0).w_full().enter(enter).child(body))
}

// ====================================================================== Übersicht

fn overview(s: S, cx: &mut Cx) -> Element {
    let t = theme();
    let st = *cx.stats();
    let cpu_str = format!("{:.2} ms", st.cpu_ms);
    let draw_sub = t!("overview.draw_calls", n = st.draw_calls, p = st.passes);
    let layout_sub =
        if st.layout_us > 0 { t!("overview.layout_us", us = st.layout_us) } else { t!("overview.layout_cached") };
    let start_str = format!("{:.0} ms", st.startup_ms);

    col()
        .gap(18.0)
        .w_full()
        .child(
            row()
                .w_full()
                .justify_between()
                .items_end()
                .child(
                    col()
                        .gap(4.0)
                        .child(
                            row()
                                .gap(8.0)
                                .child(title(t!("overview.title")))
                                .child(badge(&t!("overview.badge"), t.success)),
                        )
                        .child(muted(t!("overview.lead"))),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(button_outline(&t!("nav.components")).on_click(move |_| s.page.set(Page::Components)))
                        .child(button_primary(&t!("overview.share")).on_click(move |_| s.modal.set(true))),
                ),
        )
        .child(
            grid(4)
                .gap(14.0)
                .w_full()
                .child(stat_card(
                    &t!("overview.frame_time"),
                    cpu_str,
                    &t!("overview.budget", ms = format_number(1000.0 / 120.0, 2)),
                    Icon::Zap,
                ))
                .child(stat_card(&t!("overview.gpu_instances"), st.instances.to_string(), &draw_sub, Icon::Layers))
                .child(stat_card(
                    &t!("overview.ui_elements"),
                    st.elements.to_string(),
                    &layout_sub,
                    Icon::LayoutDashboard,
                ))
                .child(stat_card(&t!("overview.cold_start"), start_str, &t!("overview.first_frame"), Icon::Sparkles)),
        )
        .child(row().gap(16.0).w_full().items_start().child(controls_card(s).grow(1.0)).child(team_card(s).w(370.0)))
        .child(alert(Icon::Terminal, &t!("overview.alert_title"), &t!("overview.alert_desc")))
}

fn setting_row(heading_txt: &str, sub: &str, control: Element) -> Element {
    row()
        .gap(16.0)
        .w_full()
        .items_center()
        .child(col().grow(1.0).gap(2.0).child(text(heading_txt).font_size(13.5).medium()).child(caption(sub)))
        .child(control)
}

fn controls_card(s: S) -> Element {
    let t = theme();
    let vol = s.volume.get();
    card()
        .gap(16.0)
        .child(
            row()
                .justify_between()
                .items_start()
                .child(card_header(&t!("controls.title"), &t!("controls.desc")))
                .child(badge_outline(&t!("controls.live"))),
        )
        .child(separator())
        .child(setting_row(
            &t!("controls.notifications"),
            &t!("controls.notifications_desc"),
            toggle(s.notify).aria_label(t!("controls.notifications")),
        ))
        .child(setting_row(
            &t!("controls.sync"),
            &t!("controls.sync_desc"),
            toggle(s.sync).aria_label(t!("controls.sync")),
        ))
        .child(setting_row(
            &t!("controls.beta"),
            &t!("controls.beta_desc"),
            toggle(s.beta).aria_label(t!("controls.beta")),
        ))
        .child(separator())
        .child(
            col()
                .gap(8.0)
                .child(
                    row().justify_between().child(field_label(t!("controls.scale"))).child(
                        text(format!("{} %", format_number(vol as f64 * 100.0, 0)))
                            .font_size(12.5)
                            .tabular()
                            .color(t.muted_foreground),
                    ),
                )
                .child(slider(s.volume).aria_label(t!("controls.scale"))),
        )
        .child(row().justify_between().child(field_label(t!("controls.density"))).child(tabs(
            &[&t!("controls.density_compact"), &t!("controls.density_normal"), &t!("controls.density_airy")],
            s.density,
        )))
        .child(separator())
        .child(row().gap(10.0).child(input(s.name, &t!("controls.project_name")).grow(1.0)).child(
            button_primary(&t!("common.save")).on_click(move |_| {
                let n = s.name.get();
                toast(s, if n.is_empty() { t!("controls.name_required") } else { t!("controls.saved", name = n) });
            }),
        ))
}

fn team_card(s: S) -> Element {
    let t = theme();
    // (Name, Rolle als Schlüssel, Farbton, Status)
    let people = [
        ("Lena Hoffmann", "team.role.design", 220.0, "active"),
        ("Jonas Weber", "team.role.engine", 260.0, "focus"),
        ("Mira Schulz", "team.role.gpu", 165.0, "active"),
        ("Tim Becker", "team.role.ops", 35.0, "offline"),
        ("Ava Klein", "team.role.typography", 300.0, "active"),
    ];
    let hover = t.accent;
    let menu = col()
        .w(188.0)
        .child(menu_item(Some(Icon::Plus), &t!("team.invite"), Some("⌘I")).on_click(move |_| {
            s.menu_open.set(false);
            s.modal.set(true);
        }))
        .child(menu_item(Some(Icon::Copy), &t!("team.copy_link"), None).on_click(move |_| {
            s.menu_open.set(false);
            toast(s, t!("team.link_copied"));
        }))
        .child(separator().my(3.0))
        .child(menu_item(Some(Icon::Settings), &t!("team.manage_roles"), None).on_click(move |_| {
            s.menu_open.set(false);
            toast(s, t!("team.roles_opened"));
        }));

    card()
        .gap(8.0)
        .child(
            row()
                .justify_between()
                .items_start()
                .pb(4.0)
                .child(card_header(&t!("team.title"), &t!("team.members")))
                .child(popover(
                    s.menu_open,
                    icon_button_outline(Icon::MoreHorizontal).aria_label(t!("team.actions")),
                    Placement::BottomEnd,
                    menu,
                )),
        )
        .children(people.into_iter().map(|(name, role, hue, status)| {
            let initials: String = name.split(' ').filter_map(|w| w.chars().next()).collect();
            let st_badge = match status {
                "active" => badge(&t!("common.active"), t.success),
                "focus" => badge(&t!("common.focus"), t.warning),
                _ => badge_secondary(&t!("common.offline")),
            };
            row()
                .h(46.0)
                .px(8.0)
                .gap(11.0)
                .squircle(t.radius_md().max(6.0))
                .bg(Color::TRANSPARENT)
                .transition(Spring::SNAPPY)
                .hover(move |v| v.bg(hover))
                .child(avatar(&initials, hue, 30.0))
                .child(col().grow(1.0).child(text(name).font_size(13.0).medium().nowrap()).child(caption(t!(role))))
                .child(st_badge)
        }))
}

// ====================================================================== Komponenten

fn components(s: S) -> Element {
    let t = theme();
    let count = s.count.get();
    col()
        .gap(16.0)
        .w_full()
        .child(
            grid(2)
                .gap(16.0)
                .w_full()
                .child(
                    card()
                        .child(card_header(&t!("components.buttons"), &t!("components.buttons_desc")))
                        .child(
                            row()
                                .wrap()
                                .gap(8.0)
                                .child(
                                    button_primary("Primary")
                                        .on_click(move |_| toast(s, t!("components.primary_clicked"))),
                                )
                                .child(button_secondary("Secondary"))
                                .child(button_outline("Outline"))
                                .child(button_ghost("Ghost"))
                                .child(
                                    button_destructive("Destructive")
                                        .on_click(move |_| toast(s, t!("components.action_cancelled"))),
                                )
                                .child(button_link("Link")),
                        )
                        .child(separator())
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(
                                    icon_button_outline(Icon::Minus)
                                        .aria_label(t!("components.decrease"))
                                        .on_click(move |_| s.count.update(|c| *c -= 1)),
                                )
                                .child(
                                    text(count.to_string()).font_size(18.0).semibold().tabular().w(44.0).text_center(),
                                )
                                .child(
                                    icon_button_outline(Icon::Plus)
                                        .aria_label(t!("components.increase"))
                                        .on_click(move |_| s.count.update(|c| *c += 1)),
                                )
                                .child(spacer())
                                .child(
                                    button_icon(Icon::Command, &t!("components.command_palette"))
                                        .on_click(move |_| s.cmd_open.set(true)),
                                ),
                        ),
                )
                .child(
                    card()
                        .child(card_header(&t!("components.forms"), &t!("components.forms_desc")))
                        .child(
                            row()
                                .gap(18.0)
                                .child(checkbox(s.agree, &t!("components.accept_terms")))
                                .child(checkbox(s.news, &t!("components.get_updates"))),
                        )
                        .child(
                            row()
                                .justify_between()
                                .child(tabs(
                                    &[&t!("components.day"), &t!("components.week"), &t!("components.month")],
                                    s.density,
                                ))
                                .child(
                                    row()
                                        .gap(8.0)
                                        .child(toggle(s.beta).aria_label(t!("components.beta")))
                                        .child(caption(t!("components.beta"))),
                                ),
                        )
                        .child(
                            grid(2)
                                .gap(10.0)
                                .w_full()
                                .child(
                                    col()
                                        .gap(5.0)
                                        .child(field_label(t!("common.name")))
                                        .child(input(s.name, &t!("components.your_name")).w_full()),
                                )
                                .child(
                                    col().gap(5.0).child(field_label(t!("common.email"))).child(
                                        input(s.email, &t!("common.mail_placeholder"))
                                            .w_full()
                                            .on_submit(move |v| toast(s, t!("components.sent", value = v))),
                                    ),
                                ),
                        ),
                ),
        )
        .child(
            grid(2)
                .gap(16.0)
                .w_full()
                .child(
                    card()
                        .child(card_header(&t!("components.badges"), &t!("components.badges_desc")))
                        .child(
                            row()
                                .wrap()
                                .gap(7.0)
                                .child(badge_primary("Primary"))
                                .child(badge_secondary("Secondary"))
                                .child(badge_outline("Outline"))
                                .child(badge_destructive(&t!("components.error")))
                                .child(badge(&t!("components.success"), t.success))
                                .child(badge(&t!("components.warning"), t.warning)),
                        )
                        .child(progress(s.progress.get()).aria_label(t!("components.progress")))
                        .child(
                            row()
                                .gap(10.0)
                                .items_center()
                                .child(spinner(18.0))
                                .child(caption(t!("components.loading")))
                                .child(spacer())
                                .child(
                                    button_outline(&t!("components.random"))
                                        .on_click(move |_| s.progress.set((rng() % 1000) as f32 / 1000.0)),
                                )
                                .child(button_outline(&t!("components.dialog")).on_click(move |_| s.modal.set(true))),
                        )
                        .child(separator())
                        .child(
                            row().gap(12.0).items_center().child(skeleton(36.0, 36.0).rounded_full()).child(
                                col().gap(6.0).grow(1.0).child(skeleton(180.0, 12.0)).child(skeleton(120.0, 10.0)),
                            ),
                        ),
                )
                .child(
                    // Diese Karte demonstriert die Tailwind-.tw()-Ergonomie direkt!
                    div()
                        .tw("flex flex-col gap-3 rounded-xl border border-border bg-card p-5 shadow-xs")
                        .child(card_header(&t!("components.tw_title"), &t!("components.tw_desc")))
                        .child(
                            div()
                                .tw("flex flex-col gap-2 rounded-lg bg-muted p-3 border border-border")
                                .child(
                                    text(
                                        "row().tw(\"flex items-center justify-between gap-2 p-3 rounded-lg bg-card\")",
                                    )
                                    .mono()
                                    .font_size(11.5),
                                )
                                .child(caption(t!("components.tw_caption"))),
                        )
                        .child(alert_destructive(
                            &t!("components.destructive_title"),
                            &t!("components.destructive_desc"),
                        )),
                ),
        )
}

// ====================================================================== Motion

fn motion(s: S, cx: &mut Cx) -> Element {
    let t = theme();
    let on = s.springs_on.get();
    let springs = [
        ("Snappy", Spring::SNAPPY),
        ("Smooth", Spring::SMOOTH),
        ("Bouncy", Spring::BOUNCY),
        ("Gentle", Spring::GENTLE),
    ];
    let springs_card = card()
        .w_full()
        .child(
            row()
                .justify_between()
                .items_start()
                .child(card_header(&t!("motion.springs"), &t!("motion.springs_desc")))
                .child({
                    let label = if on { t!("motion.back") } else { t!("motion.play") };
                    button_primary(&label).on_click(move |_| s.springs_on.toggle())
                }),
        )
        .children(springs.into_iter().map(|(name, spring)| {
            row().gap(14.0).w_full().child(text(name).font_size(12.5).medium().color(t.muted_foreground).w(64.0)).child(
                row()
                    .grow(1.0)
                    .h(36.0)
                    .px(4.0)
                    .squircle(t.radius_md())
                    .bg(t.muted)
                    .hairline(t.border)
                    .justify(if on { Justify::End } else { Justify::Start })
                    .child(
                        div()
                            .size(28.0, 28.0)
                            .squircle(t.radius_sm().max(5.0))
                            .bg(t.primary)
                            .shadows(t.shadow_sm())
                            .animate_layout(spring),
                    ),
            )
        }));

    let order = s.tiles.get();
    const COLS: usize = 6;
    const TILE: f32 = 64.0;
    const GAP: f32 = 10.0;
    let tile_grid = stack().w(COLS as f32 * (TILE + GAP) - GAP).h(2.0 * (TILE + GAP) - GAP).children(
        order.iter().enumerate().map(|(pos, &id)| {
            let (c, r) = (pos % COLS, pos / COLS);
            stack()
                .size(TILE, TILE)
                .squircle(t.radius_lg())
                .bg(t.secondary)
                .hairline(t.border)
                .shadows(t.shadow_xs())
                .absolute()
                .left(c as f32 * (TILE + GAP))
                .top(r as f32 * (TILE + GAP))
                .key(id)
                .animate_layout(Spring::new(0.45, 0.78))
                .center()
                .child(text(id.to_string()).font_size(16.0).semibold().tabular().color(t.foreground))
        }),
    );
    let shuffle_card = card()
        .grow(1.0)
        .child(
            row()
                .justify_between()
                .items_start()
                .child(card_header(&t!("motion.flip"), &t!("motion.flip_desc")))
                .child(button_outline(&t!("motion.shuffle")).on_click(move |_| s.tiles.update(|v| shuffle(v)))),
        )
        .child(tile_grid);

    let d = s.drag.get();
    let dragging = s.dragging.get();
    let drag_card = card().w(350.0).child(card_header(&t!("motion.gesture"), &t!("motion.gesture_desc"))).child(
        stack().h(150.0).w_full().center().child(
            col()
                .size(168.0, 96.0)
                .squircle(t.radius_xl())
                .bg(t.primary)
                .color(t.primary_foreground)
                .shadows(if dragging { t.shadow_xl() } else { t.shadow_md() })
                .center()
                .gap(2.0)
                .child(text(t!("motion.drag_me")).font_size(14.0).semibold())
                .child(text(t!("motion.release")).font_size(11.5).opacity(0.75))
                .offset(d.x, d.y)
                .scale(if dragging { 1.04 } else { 1.0 })
                .transition(if dragging { Spring::INTERACTIVE } else { Spring::BOUNCY })
                .cursor(if dragging { Cursor::Grabbing } else { Cursor::Grab })
                .on_drag(move |e| match e.phase {
                    DragPhase::Start => s.dragging.set(true),
                    DragPhase::Move => s.drag.set(e.total),
                    DragPhase::End => {
                        s.dragging.set(false);
                        s.drag.set(Point::ZERO);
                    }
                }),
        ),
    );

    let stress = s.stress.get();
    let mut stress_card = card().w_full().child(
        row()
            .justify_between()
            .items_center()
            .child(card_header(&t!("motion.stress"), &t!("motion.stress_desc")))
            .child(toggle(s.stress).aria_label(t!("motion.stress"))),
    );
    if stress {
        request_rebuild();
        let tm = cx.time();
        stress_card = stress_card.child(col().gap(3.0).children((0..40).map(|r| {
            row().gap(3.0).children((0..50).map(move |c| {
                let i = (r * 50 + c) as f32;
                let k = 0.5 + 0.5 * (tm * 2.2 + i * 0.045 + r as f32 * 0.3).sin();
                div().size(13.0, 13.0).squircle(3.0).scale(0.55 + 0.45 * k).bg(Color::oklch(
                    0.52 + 0.28 * k,
                    0.16,
                    (i * 2.1 + tm * 50.0) % 360.0,
                ))
            }))
        })));
    }

    col()
        .gap(16.0)
        .w_full()
        .child(springs_card)
        .child(row().gap(16.0).w_full().items_start().child(shuffle_card).child(drag_card))
        .child(stress_card)
}

// ====================================================================== Listen (Data Table)

const FIRST: [&str; 12] = ["Lena", "Jonas", "Mira", "Tim", "Ava", "Noah", "Emma", "Paul", "Lea", "Finn", "Mia", "Ben"];
const LAST: [&str; 10] =
    ["Hoffmann", "Weber", "Schulz", "Becker", "Klein", "Wolf", "Neumann", "Braun", "Krüger", "Zimmermann"];

fn lists_page() -> Element {
    let t = theme();
    let header = row()
        .h(38.0)
        .px(16.0)
        .gap(14.0)
        .w_full()
        .bg(t.muted.fade(0.45))
        .color(t.muted_foreground)
        .child(text(t!("lists.no")).font_size(11.0).semibold().w(84.0))
        .child(div().w(26.0))
        .child(text(t!("lists.customer")).font_size(11.0).semibold().grow(1.0))
        .child(text(t!("lists.status")).font_size(11.0).semibold().w(100.0))
        .child(text(t!("lists.amount")).font_size(11.0).semibold().w(110.0).text_align(TextAlign::End));
    col()
        .gap(14.0)
        .full()
        .child(
            row()
                .justify_between()
                .items_end()
                .child(
                    col()
                        .gap(3.0)
                        .child(title(format!("{} {}", format_number(1_000_000.0, 0), t!("lists.orders"))))
                        .child(muted(t!("lists.desc"))),
                )
                .child(badge_outline(&format!("{} {}", format_number(1_000_000.0, 0), t!("lists.rows")))),
        )
        .child(
            col()
                .grow(1.0)
                .w_full()
                .bg(t.card)
                .squircle(t.radius_xl())
                .hairline(t.border)
                .shadows(t.shadow_xs())
                .clip()
                .child(header)
                .child(separator())
                .child(virtual_list(1_000_000, 42.0, list_row).grow(1.0).w_full()),
        )
}

fn list_row(i: usize) -> Element {
    let t = theme();
    let first = FIRST[(i * 7 + 3) % FIRST.len()];
    let last = LAST[(i * 13 + 5) % LAST.len()];
    let status_idx = (i * 31 / 7) % 4;
    let st_badge = match status_idx {
        0 => badge(&t!("lists.paid"), t.success),
        1 => badge(&t!("lists.open"), t.warning),
        2 => badge_secondary(&t!("lists.shipped")),
        _ => badge_destructive(&t!("lists.cancelled")),
    };
    let cents = ((i as u64 * 7919 + 1234) % 250_000) + 990;
    let hover = t.accent.fade(0.65);
    row()
        .h(42.0)
        .px(16.0)
        .gap(14.0)
        .w_full()
        .border_b(HAIRLINE, t.border.fade(0.6))
        .bg(Color::TRANSPARENT)
        .transition(Spring::new(0.16, 1.0))
        .hover(move |v| v.bg(hover))
        .child(text(format!("#{:07}", i + 1)).mono().font_size(12.0).color(t.muted_foreground).w(84.0))
        .child(avatar(&format!("{}{}", &first[..1], &last[..1]), ((i * 47) % 360) as f32, 24.0))
        .child(text(format!("{first} {last}")).font_size(13.0).medium().grow(1.0).nowrap())
        .child(row().w(100.0).child(st_badge))
        .child(text(eur(cents)).font_size(13.0).medium().tabular().w(110.0).text_align(TextAlign::End))
}

// ====================================================================== Typografie

fn typography() -> Element {
    let t = theme();
    let weights = [(300, "Light"), (400, "Regular"), (500, "Medium"), (600, "Semibold"), (700, "Bold"), (800, "Heavy")];
    col()
        .gap(16.0)
        .w_full()
        .child(
            card()
                .gap(10.0)
                .child(label(t!("type.scale")))
                .child(display(t!("type.display")))
                .child(title(t!("type.title")))
                .child(heading(t!("type.heading")))
                .child(body(t!("type.body")))
                .child(caption(t!("type.caption"))),
        )
        .child(
            grid(2)
                .gap(16.0)
                .w_full()
                .child(card().child(label(t!("type.weights"))).children(weights.iter().map(|(w, n)| {
                    row()
                        .child(text(format!("{n} {w}")).font_size(17.0).weight(*w).grow(1.0))
                        .child(text("Aa Bb 123").font_size(17.0).weight(*w).color(t.muted_foreground))
                })))
                .child(
                    card()
                        .child(label(t!("type.numbers")))
                        .child(text(format!(
                            "{}: {} € / {} €",
                            t!("type.proportional"),
                            format_number(1111.11, 2),
                            format_number(8888.88, 2)
                        )))
                        .child(
                            text(format!(
                                "{}: {} € / {} €",
                                t!("type.tabular"),
                                format_number(1111.11, 2),
                                format_number(8888.88, 2)
                            ))
                            .font_size(15.0)
                            .tabular(),
                        )
                        .child(separator())
                        .child(text(t!("type.sans")).font_size(15.0))
                        .child(text(t!("type.rounded")).font_size(15.0).rounded().semibold())
                        .child(text(t!("type.serif")).font_size(16.0).serif())
                        .child(text("SF Mono – fn main() { velt::run() }").font_size(13.5).mono())
                        .child(separator())
                        .child(text(t!("type.emoji")).font_size(15.5)),
                ),
        )
}

// ====================================================================== Glas

fn glass_page(s: S) -> Element {
    let t = theme();
    let blobs = canvas(move |c| {
        let (w, hh) = (c.width(), c.height());
        let tm = c.time;
        let blob = |i: f32| {
            let x = w * (0.5 + 0.34 * (tm * 0.31 + i * 2.1).sin());
            let y = hh * (0.5 + 0.32 * (tm * 0.23 + i * 1.3).cos());
            (x, y)
        };
        let colors = [
            (Color::oklch(0.68, 0.18, 250.0), Color::oklch(0.56, 0.20, 285.0)),
            (Color::oklch(0.74, 0.15, 165.0), Color::oklch(0.62, 0.17, 195.0)),
            (Color::oklch(0.72, 0.16, 35.0), Color::oklch(0.60, 0.18, 15.0)),
        ];
        for (i, (a, b)) in colors.iter().enumerate() {
            let (x, y) = blob(i as f32);
            let r = 135.0 + 25.0 * i as f32;
            c.gradient(Rect::new(x - r, y - r, r * 2.0, r * 2.0), r, 135.0, *a, *b);
        }
        c.request_frame();
    })
    .absolute()
    .inset(0.0);

    let glass_card = || {
        col()
            .glass(t.glass)
            .squircle(t.radius_xl() + 4.0)
            .hairline(Color::rgba(1.0, 1.0, 1.0, if t.dark { 0.16 } else { 0.55 }))
            .shadows(t.shadow_lg())
    };

    let info =
        glass_card().w(340.0).p(24.0).gap(12.0).child(title(t!("glass.title"))).child(body(t!("glass.desc"))).child(
            row()
                .gap(8.0)
                .pt(4.0)
                .child(button_primary(&t!("glass.open_dialog")).on_click(move |_| s.modal.set(true)))
                .child(button_outline("Toast").on_click(move |_| toast(s, t!("glass.toast")))),
        );

    let player = glass_card()
        .w(300.0)
        .p(22.0)
        .gap(14.0)
        .child(
            row()
                .gap(12.0)
                .items_center()
                .child(
                    stack()
                        .size(48.0, 48.0)
                        .squircle(10.0)
                        .bg(t.primary)
                        .center()
                        .child(icon(Icon::Sparkles).icon_size(20.0).color(t.primary_foreground)),
                )
                .child(col().gap(2.0).child(heading("Frame Perfect")).child(caption("Velt GPU Engine"))),
        )
        .child(progress(0.42).aria_label(t!("glass.playback")))
        .child(
            row()
                .justify_between()
                .child(text("1:24").font_size(11.0).tabular().color(t.muted_foreground))
                .child(text("3:42").font_size(11.0).tabular().color(t.muted_foreground)),
        )
        .child(
            row()
                .justify_center()
                .gap(12.0)
                .child(icon_button_vec(Icon::ChevronLeft))
                .child(icon_button_outline(Icon::Zap))
                .child(icon_button_vec(Icon::ChevronRight)),
        );

    stack()
        .w_full()
        .h(540.0)
        .squircle(t.radius_xl() + 4.0)
        .clip()
        .bg(t.card)
        .hairline(t.border)
        .child(blobs)
        .child(row().p(32.0).gap(24.0).center().child(info).child(player))
}

// ====================================================================== Overlays (Dialog, ⌘K, Toasts)

fn share_dialog(s: S) -> Element {
    let body_el = col()
        .gap(12.0)
        .child(col().gap(5.0).child(field_label(t!("dialog.email"))).child(
            input(s.email, &t!("common.mail_placeholder")).w_full().on_submit(move |v| {
                s.modal.set(false);
                toast(s, t!("dialog.invited", mail = v));
            }),
        ))
        .child(checkbox(s.agree, &t!("dialog.grant_edit")));

    let footer_el = card_footer()
        .child(button_outline(&t!("common.cancel")).on_click(move |_| s.modal.set(false)))
        .child(button_primary(&t!("dialog.send")).on_click(move |_| {
            s.modal.set(false);
            toast(s, t!("dialog.sent"));
        }));

    Dialog::new(s.modal)
        .title(&t!("overview.share"))
        .description(&t!("dialog.desc"))
        .child(body_el)
        .footer(footer_el)
        .into()
}

fn command_dialog(s: S) -> Element {
    if !s.cmd_open.get() {
        return div().hidden(true);
    }
    let t = theme();
    let q = s.cmd_query.get().to_lowercase();
    let matches = |lbl: &str| q.is_empty() || lbl.to_lowercase().contains(&q);

    let mut list = col().p(6.0).gap(2.0).w_full();
    let mut any = false;
    for (i, &p) in Page::ALL.iter().enumerate() {
        let lbl = t!("cmd.go_to", page = p.title());
        if matches(&lbl) {
            any = true;
            // ⌘1 … ⌘9 für die ersten neun Seiten (wie die Tastenbehandlung), danach ohne Kürzel.
            let sc = (i < 9).then(|| format!("⌘{}", i + 1));
            list = list.child(menu_item(Some(p.icon()), &lbl, sc.as_deref()).on_click(move |_| {
                s.page.set(p);
                s.cmd_open.set(false);
            }));
        }
    }
    if matches(&t!("cmd.theme_keywords")) {
        any = true;
        list = list.child(
            menu_item(Some(if s.dark.get() { Icon::Sun } else { Icon::Moon }), &t!("topbar.toggle_theme"), None)
                .on_click(move |_| {
                    s.dark.toggle();
                    s.cmd_open.set(false);
                }),
        );
    }
    if matches(&t!("cmd.inspector_keywords")) {
        any = true;
        list =
            list.child(menu_item(Some(Icon::Terminal), &t!("cmd.toggle_inspector"), Some("⌘⇧I")).on_click(move |_| {
                toggle_inspector();
                s.cmd_open.set(false);
            }));
    }
    if matches(&t!("cmd.share_keywords")) {
        any = true;
        list = list.child(menu_item(Some(Icon::Plus), &t!("cmd.open_share"), None).on_click(move |_| {
            s.cmd_open.set(false);
            s.modal.set(true);
        }));
    }
    if !any {
        list = list.child(row().h(48.0).center().child(caption(t!("cmd.none"))));
    }

    let palette_box = col()
        .w(500.0)
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_xl())
        .hairline(t.border)
        .shadows(t.shadow_2xl())
        .clip()
        .opaque()
        .enter(Enter::POP)
        .child(
            row()
                .h(46.0)
                .px(14.0)
                .gap(10.0)
                .items_center()
                .child(icon(Icon::Search).icon_size(15.0).color(t.muted_foreground))
                .child(
                    input(s.cmd_query, &t!("cmd.placeholder"))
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
            .bg(t.overlay)
            .pt(110.0)
            .items_center()
            .opaque()
            .on_click(move |_| s.cmd_open.set(false))
            .enter(Enter::FADE)
            .child(palette_box),
    )
}

fn toasts(s: S) -> Element {
    let t = theme();
    col().absolute().right(20.0).bottom(20.0).gap(8.0).items_end().children(s.toasts.get().into_iter().map(
        |(id, msg)| {
            row()
                .key(id)
                .h(42.0)
                .px(14.0)
                .gap(10.0)
                .items_center()
                .bg(t.popover)
                .color(t.popover_foreground)
                .squircle(t.radius_lg())
                .hairline(t.border)
                .shadows(t.shadow_lg())
                .enter(Enter { opacity: 0.0, scale: 0.94, offset: Point::new(0.0, 12.0) })
                .transition(Spring::SNAPPY)
                .child(icon(Icon::CheckCircle).icon_size(15.0).color(t.success))
                .child(text(msg).font_size(13.0).medium().nowrap())
        },
    ))
}
