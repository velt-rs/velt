//! Oberfläche: Kopfzeile, Schrittliste, Fußzeile und die Seiten der einzelnen Prüfungen.

use std::time::{Duration, Instant};
use velt::prelude::*;

use crate::report::{self, WindowFacts};
use crate::{CopyStatus, Session, Step, TimerRun, Verdict, advance_later, bench, live, platform, probe};

/// Text, den der Nutzer abtippt: alle deutschen Sonderzeichen.
pub const PROBE: &str = "Schöne Grüße: Äpfel, Öl, Übermaß, Kälte";
pub const SPECIALS: [char; 7] = ['ä', 'ö', 'ü', 'ß', 'Ä', 'Ö', 'Ü'];
/// Text für die Zwischenablage-Probe.
pub const CLIP_PROBE: &str = "Velt-Zwischenablage: Grüße 42";
pub const CLICKS: u32 = 5;
pub const TIMERS_MS: [u64; 5] = [16, 50, 100, 250, 500];
const LIST_ROW: f32 = 28.0;

pub fn app(cx: &Cx, s: Session) -> Element {
    let size = cx.viewport();
    let win = cx.window();
    // Maximieren zählt auf jedem Schritt (im dritten Bericht war das Fenster maximiert gewesen, aber
    // offenbar nicht auf dem Schritt „Fenster“).
    probe::note_window(size, win.maximized, win.fullscreen);
    let live_phase = live::frame(cx, s.live);
    // Nach der Messung im Fenster folgt die Messung ohne Fenster.
    if s.live.with(|l| matches!(l, live::State::Done(_))) && s.bench.with(|b| matches!(b, bench::State::Idle)) {
        bench::start(s.bench);
    }
    col()
        .full()
        .bg(theme().background)
        .child(header(cx, s))
        .child(row().flex_1().min_h(0.0).child(sidebar(s, compact(cx))).child(main_area(cx, s, live_phase)))
}

const SIDEBAR_W: f32 = 220.0;
const SIDEBAR_W_COMPACT: f32 = 184.0;
/// Breitester Inhalt: wächst mit dem Fenster (auch maximiert auf Full HD), darüber zentriert.
const CONTENT_MAX_W: f32 = 1200.0;
const GRID_GAP: f32 = 14.0;
/// Schmalste Karte, wenn zwei nebeneinander stehen.
const MIN_CARD_W: f32 = 330.0;

fn compact(cx: &Cx) -> bool {
    cx.viewport().w < 900.0
}

fn page_padding(cx: &Cx) -> f32 {
    if compact(cx) { 24.0 } else { 36.0 }
}

/// Breite des Inhalts bei diesem Fenster.
fn content_width(cx: &Cx) -> f32 {
    let sidebar = if compact(cx) { SIDEBAR_W_COMPACT } else { SIDEBAR_W };
    (cx.viewport().w - sidebar - 2.0 * page_padding(cx)).min(CONTENT_MAX_W)
}

/// Zwei Karten nebeneinander, wenn beide breit genug werden; sonst untereinander.
fn pair_columns(cx: &Cx) -> u16 {
    if content_width(cx) >= 2.0 * MIN_CARD_W + GRID_GAP { 2 } else { 1 }
}

/// Für Seiten mit vielen Karten: bei breitem Fenster drei nebeneinander.
fn wide_columns(cx: &Cx) -> u16 {
    if content_width(cx) >= 3.0 * MIN_CARD_W + 2.0 * GRID_GAP { 3 } else { pair_columns(cx) }
}

fn header(cx: &Cx, s: Session) -> Element {
    let t = theme();
    let win = cx.window();
    let dark = t.dark;
    let step = s.current();
    row()
        .h(win.titlebar_height.max(58.0))
        .pl(win.controls_clearance_left().max(20.0))
        .pr(16.0)
        .gap(12.0)
        .items_center()
        .bg(t.sidebar)
        .border_b(HAIRLINE, t.sidebar_border)
        .drag_window()
        .child(logo())
        .child(
            col()
                .flex_1()
                .gap(1.0)
                .child(text("Velt Check").font_size(15.0).semibold().tracking(-0.01))
                .child(caption("Prüft Darstellung, Bedienung und Tempo von Velt auf diesem PC").truncate()),
        )
        .child(caption(format!("Schritt {} von {}", step.index() + 1, Step::ALL.len())).tabular().nowrap())
        .child(
            button_outline_icon(if dark { Icon::Sun } else { Icon::Moon }, if dark { "Hell" } else { "Dunkel" })
                .h(32.0)
                .test_id("theme")
                .tooltip("Zwischen hellem und dunklem Aussehen wechseln")
                .on_click(move |_| set_dark(!dark)),
        )
}

/// Marke: abgerundetes Quadrat mit Häkchen. Die Zeichenfläche merkt sich nebenbei die Skalierung.
fn logo() -> Element {
    let t = theme();
    stack()
        .size(30.0, 30.0)
        .squircle(8.0)
        .gradient(135.0, t.primary, t.info)
        .center()
        .child(icon(Icon::Check).icon_size(17.0).icon_stroke(2.4).color(t.primary_foreground))
        .child(
            canvas(|c| {
                if probe::note_scale(c.scale()) {
                    request_rebuild();
                }
            })
            .absolute()
            .size(1.0, 1.0),
        )
}

fn sidebar(s: Session, compact: bool) -> Element {
    let t = theme();
    let active = s.current();
    col()
        .w(if compact { SIDEBAR_W_COMPACT } else { SIDEBAR_W })
        .h_full()
        .py(14.0)
        .px(10.0)
        .gap(2.0)
        .bg(t.sidebar)
        .border_r(HAIRLINE, t.sidebar_border)
        .children(Step::ALL.iter().map(|&step| {
            let is_active = step == active;
            let done = s.done(step);
            let reachable = step.index() <= s.reached.get() + 1;
            let hover = t.sidebar_accent.fade(0.7);
            let (mark, mark_color) = match done {
                Some(Verdict::Ok) => (icon(Icon::Check).icon_size(12.0).icon_stroke(2.4), t.success),
                Some(Verdict::Issue) => (icon(Icon::AlertTriangle).icon_size(12.0), t.warning),
                _ => (text(format!("{}", step.index() + 1)).font_size(11.0).semibold().tabular(), t.muted_foreground),
            };
            row()
                .h(36.0)
                .px(8.0)
                .gap(10.0)
                .items_center()
                .squircle(t.radius_md().max(7.0))
                .bg(if is_active { t.sidebar_accent } else { Color::TRANSPARENT })
                .transition(Spring::SNAPPY)
                .when(!is_active && reachable, |e| e.hover(move |v| v.bg(hover)).cursor(Cursor::Pointer))
                .opacity(if reachable { 1.0 } else { 0.55 })
                .test_id(step_id(step))
                .on_click(move |_| {
                    if reachable {
                        s.go(step);
                    }
                })
                .child(
                    stack()
                        .size(22.0, 22.0)
                        .rounded_full()
                        .center()
                        .bg(if done.is_some() { mark_color.fade(0.14) } else { Color::TRANSPARENT })
                        .hairline(if done.is_some() { mark_color.fade(0.4) } else { t.border })
                        .color(mark_color)
                        .child(mark.color(mark_color)),
                )
                .child(
                    text(step.short())
                        .font_size(13.0)
                        .weight(if is_active { 600 } else { 500 })
                        .color(if is_active { t.sidebar_accent_foreground } else { t.sidebar_foreground })
                        .truncate()
                        .flex_1(),
                )
        }))
}

fn step_id(step: Step) -> &'static str {
    match step {
        Step::Start => "nav-start",
        Step::Visual => "nav-visual",
        Step::Input => "nav-input",
        Step::Scroll => "nav-scroll",
        Step::Window => "nav-window",
        Step::Timing => "nav-timing",
        Step::Performance => "nav-performance",
        Step::Report => "nav-report",
    }
}

fn main_area(cx: &Cx, s: Session, live_phase: Option<(live::Phase, f32)>) -> Element {
    let step = s.current();
    let cols = pair_columns(cx);
    let content = match step {
        Step::Start => start_page(cx),
        Step::Visual => visual_page(s, wide_columns(cx)),
        Step::Input => input_page(s, cols),
        Step::Scroll => scroll_page(s),
        Step::Window => window_page(cx, s, cols),
        Step::Timing => timing_page(s, cols),
        Step::Performance => performance_page(cx, s, live_phase),
        Step::Report => report_page(cx, s),
    };
    col()
        .flex_1()
        .min_w(0.0)
        .h_full()
        .child(
            scroll().flex_1().scroll_handle(s.page).test_id("page").child(
                col()
                    .w_full()
                    .px(page_padding(cx))
                    .pt(28.0)
                    .pb(32.0)
                    .gap(18.0)
                    .child(col().w_full().max_w(CONTENT_MAX_W).mx_auto().gap(18.0).child(content)),
            ),
        )
        .child(footer(s))
}

fn footer(s: Session) -> Element {
    let t = theme();
    let step = s.current();
    let i = step.index();
    let busy =
        s.live.with(|l| matches!(l, live::State::Running(_))) || s.bench.with(|b| matches!(b, bench::State::Running));
    let next = Step::ALL.get(i + 1).copied();
    let hint = match step {
        Step::Start => "Etwa 3 Minuten. Es wird nichts installiert und nichts gesendet.",
        Step::Report => "Der Bericht enthält keine Namen, Pfade oder Dateien von diesem PC.",
        Step::Performance if busy => "Messung läuft. Bitte nichts anklicken.",
        _ if s.check(step).is_some_and(|c| c.verdict.get() == Verdict::Open) => {
            "Bewerte den Schritt, oder klicke auf Weiter, um ihn zu überspringen."
        }
        _ => "",
    };
    row()
        .h(60.0)
        .px(24.0)
        .gap(10.0)
        .items_center()
        .bg(t.sidebar)
        .border_t(HAIRLINE, t.sidebar_border)
        .child(caption(hint).truncate().flex_1())
        .child_if(i > 0, || {
            button_outline("Zurück").disabled(busy).test_id("back").on_click(move |_| {
                if let Some(prev) = i.checked_sub(1).and_then(|p| Step::ALL.get(p)) {
                    s.go(*prev);
                }
            })
        })
        .child_opt(next.map(|next| {
            let label = if step == Step::Start { "Los geht’s" } else { "Weiter" };
            button_primary(label).disabled(busy).test_id("next").on_click(move |_| s.go(next))
        }))
}

// ---------------------------------------------------------------- Bausteine

/// Überschrift einer Seite mit kurzer Anleitung.
fn intro(step: Step, lead: &str) -> Element {
    let t = theme();
    col()
        .gap(8.0)
        .child(text(step.title()).font_size(24.0).semibold().tracking(-0.02))
        .child(text(lead).font_size(14.0).line_height(1.5).color(t.muted_foreground).max_w(640.0))
}

/// Karte mit Titel.
fn card(title_text: &str) -> Element {
    let t = theme();
    col()
        .w_full()
        .p(18.0)
        .gap(12.0)
        .squircle(t.radius_lg())
        .bg(t.card)
        .hairline(t.border)
        .shadows(t.shadow_2xs())
        .child(text(title_text).font_size(13.5).semibold())
}

/// Hinweis unter einem Prüfmuster: worauf achten.
fn look_for(hint: &str) -> Element {
    let t = theme();
    row()
        .gap(6.0)
        .items_center()
        .child(icon(Icon::Search).icon_size(12.0).color(t.muted_foreground))
        .child(caption(hint).flex_1())
}

/// Punkt einer Checkliste: grünes Häkchen, wenn erledigt, sonst ein leerer Kreis.
fn status_line(ok: bool, label: &str) -> Element {
    let t = theme();
    let mark = if ok { icon(Icon::CheckCircle).icon_size(15.0).color(t.success) } else { open_mark() };
    row().gap(7.0).items_center().child(mark).child(text(label).font_size(13.0).color(if ok {
        t.foreground
    } else {
        t.muted_foreground
    }))
}

/// Leerer Kreis: noch offen.
fn open_mark() -> Element {
    let t = theme();
    stack()
        .size(15.0, 15.0)
        .center()
        .child(div().size(12.0, 12.0).rounded_full().border(1.25, t.muted_foreground.fade(0.7)))
}

/// Zeilen untereinander mit feiner Trennlinie dazwischen (nicht unter der letzten).
fn divided(rows: impl IntoIterator<Item = Element>) -> Element {
    let t = theme();
    let rows: Vec<Element> = rows.into_iter().collect();
    let last = rows.len().saturating_sub(1);
    col()
        .w_full()
        .children(rows.into_iter().enumerate().map(|(i, r)| if i < last { r.border_b(HAIRLINE, t.border) } else { r }))
}

/// Urteil des Nutzers: zwei große Knöpfe, bei „Problem“ ein Feld für eine Notiz.
fn verdict(s: Session, step: Step, question: &str, placeholder: &str) -> Element {
    let t = theme();
    let Some(check) = s.check(step) else { return div() };
    let current = check.verdict.get();
    let choice = |v: Verdict, ic: Icon, label: &str, color: Color, id: &'static str| {
        let selected = current == v;
        let hover = t.accent;
        row()
            .h(40.0)
            .px(16.0)
            .gap(8.0)
            .items_center()
            .squircle(t.radius_md().max(7.0))
            .bg(if selected { color.fade(0.14) } else { t.surface_control() })
            .hairline(if selected { color.fade(0.55) } else { t.input })
            .shadows(t.shadow_2xs())
            .transition(Spring::SNAPPY)
            .cursor(Cursor::Pointer)
            .when(!selected, |e| e.hover(move |vv| vv.bg(hover)))
            .active(|vv| vv.scale(0.98))
            .test_id(id)
            .on_click(move |_| {
                check.verdict.set(v);
                if v == Verdict::Ok {
                    advance_later(s, step);
                } else {
                    focus("verdict-note");
                }
            })
            .child(icon(ic).icon_size(15.0).color(if selected { color } else { t.muted_foreground }))
            .child(text(label).font_size(13.5).medium().nowrap())
    };
    col()
        .w_full()
        .p(18.0)
        .gap(12.0)
        .squircle(t.radius_lg())
        .bg(t.muted.fade(0.55))
        .hairline(t.border)
        .child(text(question).font_size(14.0).semibold())
        .child(
            row()
                .gap(10.0)
                .wrap()
                .child(choice(Verdict::Ok, Icon::Check, "Alles in Ordnung", t.success, "verdict-ok"))
                .child(choice(Verdict::Issue, Icon::AlertTriangle, "Etwas stimmt nicht", t.warning, "verdict-issue")),
        )
        .child_if(current == Verdict::Issue, || {
            col()
                .gap(6.0)
                .child(caption("Was ist dir aufgefallen? Ein paar Stichworte reichen."))
                .child(textarea(check.note, placeholder).aria_label("Notiz zum Problem").test_id("verdict-note"))
        })
}

// ---------------------------------------------------------------- 1 Willkommen

fn start_page(cx: &Cx) -> Element {
    let t = theme();
    let sys = platform::system();
    let gpu = gpu_info();
    let scale = probe::get().scale;
    let monitor = platform::monitors().into_iter().find(|m| m.current);
    let display = match (&monitor, scale > 0.0) {
        (Some(m), _) => format!(
            "{} × {} · {} Hz · Skalierung {} %",
            m.width,
            m.height,
            m.refresh_hz,
            m.scale_pct.unwrap_or((scale * 100.0).round() as u32)
        ),
        (None, true) => format!("{} Hz · Skalierung {:.0} %", cx.window().refresh_rate_hz, scale * 100.0),
        (None, false) => format!("{} Hz", cx.window().refresh_rate_hz),
    };
    let startup = cx.stats().startup_ms;
    let facts: Vec<(&str, String)> = vec![
        ("System", sys.os.clone()),
        ("Prozessor", sys.cpu.clone().unwrap_or_else(|| "unbekannt".into())),
        (
            "Arbeitsspeicher",
            sys.ram_total_mib.map_or_else(|| "unbekannt".into(), |m| format!("{:.1} GB", m as f64 / 1024.0)),
        ),
        (
            "Grafik",
            gpu.as_ref()
                .map_or_else(|| "wird ermittelt …".into(), |g| format!("{} · {}", g.adapter, backend_name(&g.backend))),
        ),
        ("Bildschirm", display),
        (
            "Startzeit",
            if startup > 0.0 {
                format!("{startup:.0} ms bis zum ersten Bild (steht automatisch im Bericht)")
            } else {
                "–".into()
            },
        ),
    ];
    col()
        .gap(18.0)
        .child(intro(
            Step::Start,
            "Dieses Programm prüft, ob Velt auf diesem PC richtig aussieht, sich gut bedienen lässt und \
             schnell zeichnet. Du gehst links Schritt für Schritt durch und sagst jeweils, ob alles in \
             Ordnung ist. Am Ende kopierst du einen Bericht und schickst ihn zurück.",
        ))
        .child(
            card("So geht’s").child(
                col().gap(10.0).children(
                    [
                        ("1", "Schau dir in jedem Schritt die Beispiele an und probiere sie aus."),
                        ("2", "Klicke auf „Alles in Ordnung“ oder „Etwas stimmt nicht“ und schreib kurz, was."),
                        ("3", "Starte die Leistungsmessung und warte etwa 15 Sekunden."),
                        ("4", "Klicke auf „Bericht kopieren“ und füge den Text in deine Nachricht ein."),
                    ]
                    .into_iter()
                    .map(|(n, line)| {
                        row()
                            .gap(10.0)
                            .items_start()
                            .child(
                                stack()
                                    .size(20.0, 20.0)
                                    .rounded_full()
                                    .center()
                                    .bg(t.primary.fade(0.12))
                                    .child(text(n).font_size(11.0).semibold().color(t.primary)),
                            )
                            .child(text(line).font_size(13.5).line_height(1.45).flex_1())
                    }),
                ),
            ),
        )
        .child(card("Dieser PC").child(divided(facts.into_iter().map(|(k, v)| {
            row()
                .py(7.0)
                .gap(12.0)
                .child(text(k).font_size(13.0).color(t.muted_foreground).w(130.0))
                .child(text(v).font_size(13.0).flex_1())
        }))))
}

pub fn backend_name(backend: &str) -> &str {
    match backend {
        "Dx12" => "DirectX 12",
        "Gl" => "OpenGL",
        other => other,
    }
}

// ---------------------------------------------------------------- 2 Darstellung

fn visual_page(s: Session, cols: u16) -> Element {
    let t = theme();
    let scale = probe::get().scale;
    let lead = format!(
        "Schau dir die Muster genau an, am besten aus normalem Abstand. Wechsle oben rechts auch einmal \
         zwischen Hell und Dunkel. Dein Bildschirm ist auf {} % skaliert.",
        if scale > 0.0 { format!("{:.0}", scale * 100.0) } else { "?".into() }
    );
    col()
        .gap(18.0)
        .child(intro(Step::Visual, &lead))
        .child(
            grid(cols)
                .gap(GRID_GAP)
                .child(
                    card("Schrift")
                        .child(
                            col()
                                .gap(6.0)
                                .child(text("Größe, Übermaß, Äpfel").font_size(24.0).semibold().tracking(-0.02))
                                .child(text("Grüße aus Köln: „Fußgänger“, 12,50 €").font_size(15.0))
                                .child(text("Kleine Schrift: ÄÖÜ äöü ß 0123456789 … – ?!").font_size(12.0))
                                .child(
                                    text("Festbreite: 0O 1lI {}[] äöü ß")
                                        .mono()
                                        .font_size(12.5)
                                        .color(t.muted_foreground),
                                ),
                        )
                        .child(look_for("Scharf, gleichmäßig, keine Kästchen statt Buchstaben")),
                )
                .child(
                    card("Linien und Rahmen")
                        .child(lines_specimen())
                        .child(look_for("Gleich dick, nicht verschwommen oder doppelt")),
                )
                .child(
                    card("Runde Ecken")
                        .child(corners_specimen())
                        .child(look_for("Glatte Rundungen, keine Treppenstufen")),
                )
                .child(
                    card("Schatten").child(shadows_specimen()).child(look_for("Weich auslaufend, ohne harte Kanten")),
                )
                .child(
                    card("Farben und Verläufe")
                        .child(colors_specimen())
                        .child(look_for("Gleichmäßige Verläufe ohne Streifen")),
                )
                .child(
                    card("Symbole").child(icons_specimen()).child(look_for("Scharf und mittig, nicht abgeschnitten")),
                ),
        )
        .child(verdict(s, Step::Visual, "Sieht alles sauber aus?", "z. B. Schrift unscharf, Schatten mit Kanten"))
}

fn lines_specimen() -> Element {
    let t = theme();
    let (fg, muted) = (t.foreground, t.muted_foreground);
    col()
        .gap(10.0)
        .child(
            canvas(move |c| {
                // Oben: genau ein Bildschirmpixel; darunter 1 pt und 2 pt.
                let w = c.width();
                for (i, width) in [1.0 / c.scale(), 1.0, 2.0].into_iter().enumerate() {
                    let y = 8.0 + i as f32 * 14.0;
                    c.line(Point::new(0.0, y), Point::new(w * 0.62, y), width, fg);
                }
                // Rechts: Raster aus Pixellinien.
                let px = 1.0 / c.scale();
                let x0 = w * 0.7;
                for i in 0..6 {
                    let x = x0 + i as f32 * 8.0;
                    c.line(Point::new(x, 2.0), Point::new(x, 42.0), px, muted);
                    let y = 2.0 + i as f32 * 8.0;
                    c.line(Point::new(x0, y), Point::new(x0 + 40.0, y), px, muted);
                }
            })
            .w_full()
            .h(44.0),
        )
        .child(
            row()
                .gap(10.0)
                .child(div().size(52.0, 30.0).hairline(fg))
                .child(div().size(52.0, 30.0).border(1.0, fg))
                .child(div().size(52.0, 30.0).border(2.0, fg))
                .child(div().size(52.0, 30.0).squircle(6.0).border(1.0, t.primary).bg(t.primary.fade(0.1))),
        )
}

fn corners_specimen() -> Element {
    let t = theme();
    let tile = |e: Element| e.size(52.0, 52.0).bg(t.primary.fade(0.18)).border(1.5, t.primary);
    col().gap(10.0).child(
        row()
            .gap(10.0)
            .items_center()
            .child(tile(div()))
            .child(tile(div().radius(6.0)))
            .child(tile(div().radius(16.0)))
            .child(tile(div().squircle(18.0)))
            .child(tile(div().rounded_full())),
    )
}

fn shadows_specimen() -> Element {
    let t = theme();
    let tile = |label: &str, shadows: [Shadow; 2]| {
        stack()
            .size(78.0, 54.0)
            .squircle(10.0)
            .bg(t.card)
            .hairline(t.border)
            .shadows(shadows)
            .center()
            .child(caption(label))
    };
    row()
        .gap(18.0)
        .p(10.0)
        .squircle(t.radius_md())
        .bg(t.muted.fade(0.6))
        .child(tile("klein", t.shadow_sm()))
        .child(tile("mittel", t.shadow_md()))
        .child(tile("groß", t.shadow_xl()))
}

fn colors_specimen() -> Element {
    let t = theme();
    let swatch = |c: Color| div().size(26.0, 26.0).rounded_full().bg(c).hairline(t.border);
    col()
        .gap(10.0)
        .child(div().h(22.0).w_full().squircle(6.0).gradient(90.0, t.primary, t.info))
        .child(div().h(22.0).w_full().squircle(6.0).gradient(90.0, Color::BLACK, Color::WHITE))
        .child(
            row()
                .gap(8.0)
                .child(swatch(t.success))
                .child(swatch(t.warning))
                .child(swatch(t.destructive))
                .child(swatch(t.info))
                .children(t.chart.iter().map(|c| swatch(*c))),
        )
}

fn icons_specimen() -> Element {
    let t = theme();
    let icons = [
        Icon::Check,
        Icon::X,
        Icon::Info,
        Icon::AlertTriangle,
        Icon::Settings,
        Icon::Search,
        Icon::Bell,
        Icon::Zap,
        Icon::Copy,
    ];
    col().gap(10.0).children([14.0, 18.0, 24.0].into_iter().map(move |size| {
        row()
            .gap(10.0)
            .wrap()
            .items_center()
            .children(icons.iter().map(move |i| icon(*i).icon_size(size).color(t.foreground)))
    }))
}

// ---------------------------------------------------------------- 3 Eingabe

fn input_page(s: Session, cols: u16) -> Element {
    let t = theme();
    let typed = s.text.get();
    let matches = typed == PROBE;
    let clicks = s.clicks.get();
    let chip = |c: char| {
        let found = typed.contains(c);
        let color = if found { t.success } else { t.muted_foreground };
        row()
            .h(26.0)
            .min_w(26.0)
            .px(8.0)
            .center()
            .rounded_full()
            .bg(if found { t.success.fade(0.14) } else { t.muted })
            .hairline(if found { t.success.fade(0.4) } else { t.border })
            .child(text(c.to_string()).font_size(13.0).semibold().color(if found { t.foreground } else { color }))
    };
    col()
        .gap(18.0)
        .child(intro(
            Step::Input,
            "Tippe den Satz unten genau so ab, mit allen Umlauten, und drücke danach Enter. Klicke dann \
             fünfmal auf den Zähler und schalte den Schalter ein und wieder aus.",
        ))
        .child(
            card("Tippen")
                .child(
                    row()
                        .p(12.0)
                        .squircle(t.radius_md())
                        .bg(t.muted.fade(0.6))
                        .child(text(PROBE).font_size(16.0).medium()),
                )
                .child(
                    input(s.text, "Hier tippen …")
                        .h(40.0)
                        .font_size(15.0)
                        .aria_label("Textprobe")
                        .test_id("probe-input")
                        .on_submit(move |_| s.entered.set(true)),
                )
                .child(row().gap(6.0).wrap().children(SPECIALS.iter().map(|c| chip(*c))))
                .child(
                    row()
                        .gap(18.0)
                        .wrap()
                        .child(status_line(
                            matches,
                            if matches {
                                "Text stimmt genau"
                            } else if typed.is_empty() {
                                "Noch nichts getippt"
                            } else {
                                "Text weicht noch ab"
                            },
                        ))
                        .child(status_line(s.entered.get(), "Enter gedrückt")),
                ),
        )
        .child(
            grid(cols)
                .gap(GRID_GAP)
                .child(
                    card("Klicken")
                        .child(
                            row()
                                .gap(12.0)
                                .items_center()
                                .child(
                                    button_outline_icon(Icon::Plus, &format!("Zähler: {clicks}"))
                                        .test_id("counter")
                                        .on_click(move |_| s.clicks.update(|c| *c = c.saturating_add(1))),
                                )
                                .child(row().gap(5.0).children((0..CLICKS).map(|i| {
                                    let dot = div().size(10.0, 10.0).rounded_full();
                                    if i < clicks {
                                        dot.bg(t.success)
                                    } else {
                                        dot.border(1.25, t.muted_foreground.fade(0.6))
                                    }
                                }))),
                        )
                        .child(status_line(clicks >= CLICKS, "Fünfmal geklickt")),
                )
                .child(
                    card("Schalter")
                        .child(
                            row()
                                .gap(12.0)
                                .items_center()
                                .child(
                                    switch(s.switch_on)
                                        .test_id("switch")
                                        .on_change(move |_| s.toggles.update(|n| *n = n.saturating_add(1))),
                                )
                                .child(text(if s.switch_on.get() { "An" } else { "Aus" }).font_size(13.5)),
                        )
                        .child(status_line(s.toggles.get() >= 2, "Ein- und ausgeschaltet")),
                ),
        )
        .child(verdict(
            s,
            Step::Input,
            "Haben Tippen, Klicken und Schalten richtig reagiert?",
            "z. B. ä erscheint als ?, Klick reagiert erst beim zweiten Mal",
        ))
}

// ---------------------------------------------------------------- 4 Scrollen

fn scroll_page(s: Session) -> Element {
    let t = theme();
    let list = s.list;
    let max_row = probe::get().scroll_max_row;
    let (bar, track) = (t.primary, t.muted);
    col()
        .gap(18.0)
        .child(intro(
            Step::Scroll,
            "Scrolle in der Liste mit dem Mausrad oder dem Touchpad nach unten, schnell und langsam, bis \
             Zeile 10.000. Du kannst auch die Bildlaufleiste ziehen. Achte darauf, ob es flüssig läuft und \
             nichts flackert.",
        ))
        .child(
            card("Liste mit 10.000 Zeilen")
                .child(
                    virtual_list(bench::ROWS, LIST_ROW, bench::list_row)
                        .scroll_handle(list)
                        .test_id("list")
                        .h(300.0)
                        .squircle(t.radius_md())
                        .bg(t.background)
                        .hairline(t.border)
                        .clip(),
                )
                .child(
                    canvas(move |c| {
                        // Läuft jeden Frame: Fortschritt zeichnen und die Bewegung mitschreiben.
                        probe::note_scroll(list.offset(), list.viewport_height(), LIST_ROW, bench::ROWS);
                        let content = list.content_height().max(1.0);
                        let p = ((list.offset() + list.viewport_height()) / content).clamp(0.0, 1.0);
                        let w = c.width();
                        c.fill(Rect::new(0.0, 0.0, w, 4.0), 2.0, track);
                        c.fill(Rect::new(0.0, 0.0, (w * p).max(4.0), 4.0), 2.0, bar);
                    })
                    .w_full()
                    .h(4.0),
                )
                .child(
                    row()
                        .gap(10.0)
                        .items_center()
                        .child(status_line(max_row >= bench::ROWS, &format!("Weiteste Zeile: {}", group(max_row))))
                        .child(div().flex_1())
                        .child(button_outline("Zum Anfang").test_id("list-top").on_click(move |_| list.scroll_to_top()))
                        .child(
                            button_outline("Zum Ende").test_id("list-end").on_click(move |_| list.scroll_to_bottom()),
                        ),
                ),
        )
        .child(verdict(s, Step::Scroll, "Lief das Scrollen flüssig?", "z. B. ruckelt beim schnellen Scrollen"))
}

/// 10000 → „10.000“.
pub fn group(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

// ---------------------------------------------------------------- 5 Fenster

fn window_page(cx: &Cx, s: Session, cols: u16) -> Element {
    let t = theme();
    let size = cx.viewport();
    let p = probe::get();
    let scale = if p.scale > 0.0 { p.scale } else { 1.0 };
    let win = cx.window();
    let rows: Vec<(&str, String)> = vec![
        ("Fenstergröße", format!("{:.0} × {:.0} pt", size.w, size.h)),
        ("In Pixeln", format!("{:.0} × {:.0} px", size.w * scale, size.h * scale)),
        ("Skalierung", format!("{:.0} %", scale * 100.0)),
        ("Bildwiederholrate", format!("{} Hz", cx.window().refresh_rate_hz)),
        (
            "Maximiert",
            match (win.fullscreen, win.maximized) {
                (true, _) => "Vollbild".into(),
                (false, true) => "ja".into(),
                (false, false) => "nein".into(),
            },
        ),
        ("Verschiedene Größen", p.sizes_seen.to_string()),
        ("Beim Ziehen", crate::resize::short(&resize_stats().samples).unwrap_or_else(|| "noch nicht gezogen".into())),
    ];
    let columns = ((size.w - 300.0) / 110.0).clamp(2.0, 8.0) as usize;
    col()
        .gap(18.0)
        .child(intro(
            Step::Window,
            "Zieh das Fenster am Rand größer und kleiner. Maximiere es dann mit dem Knopf unten oder einem \
             Doppelklick auf die Titelleiste und stelle es wieder her. Schieb es, wenn du hast, auch auf \
             einen zweiten Bildschirm. Der Inhalt soll sich sauber anpassen und scharf bleiben.",
        ))
        .child(
            grid(cols)
                .gap(GRID_GAP)
                .child(card("Jetzt gerade").child(divided(rows.into_iter().map(|(k, v)| {
                    row()
                        .py(6.0)
                        .gap(12.0)
                        .child(text(k).font_size(13.0).color(t.muted_foreground).flex_1())
                        .child(text(v).font_size(13.0).tabular())
                }))))
                .child(
                    card("Fenster steuern")
                        .child(caption("Maximieren und Wiederherstellen im Wechsel."))
                        .child(
                            row().child(
                                button_outline_icon(Icon::LayoutDashboard, "Maximieren / Wiederherstellen")
                                    .test_id("maximize")
                                    .on_click(|_| window_action(WindowAction::ToggleMaximize)),
                            ),
                        )
                        .child(status_line(p.sizes_seen >= 3, "Größe mehrmals geändert"))
                        .child(status_line(p.maximized_seen, "Einmal maximiert")),
                ),
        )
        .child(card("Passt sich an").child(grid(columns as u16).gap(8.0).children((0..columns * 2).map(|i| {
            let c = t.chart[i % 5];
            stack()
                .h(40.0)
                .squircle(8.0)
                .bg(c.fade(0.22))
                .hairline(c.fade(0.5))
                .center()
                .child(text(format!("{}", i + 1)).font_size(12.0).semibold())
        }))))
        .child(verdict(s, Step::Window, "Hat sich das Fenster sauber verhalten?", "z. B. Inhalt flackert beim Ziehen"))
}

// ---------------------------------------------------------------- 6 Timer und Zwischenablage

fn timing_page(s: Session, cols: u16) -> Element {
    let t = theme();
    let timer = s.timer.get();
    let pasted = s.paste.get();
    let paste_ok = pasted.trim() == CLIP_PROBE;
    let timer_rows = match &timer {
        TimerRun::Running(done) | TimerRun::Done(done) => done.clone(),
        TimerRun::Idle => Vec::new(),
    };
    let running = matches!(timer, TimerRun::Running(_));
    col()
        .gap(18.0)
        .child(intro(
            Step::Timing,
            "Starte den Timer-Test: Velt stellt fünf Wecker und misst, wie pünktlich sie klingeln. Dann \
             kopiere den Probetext und füge ihn mit Strg+V in das Feld ein.",
        ))
        .child(
            grid(cols)
                .gap(GRID_GAP)
                .child(
                    card("Timer")
                        .child(
                            row().child(
                                button_outline_icon(Icon::Zap, if running { "Läuft …" } else { "Timer-Test starten" })
                                    .disabled(running)
                                    .test_id("timer")
                                    .on_click(move |_| start_timers(s)),
                            ),
                        )
                        .child(divided(TIMERS_MS.iter().map(|want| {
                            let got = timer_rows.iter().find(|(w, _)| w == want).map(|(_, g)| *g);
                            row()
                                .py(5.0)
                                .gap(10.0)
                                .child(text(format!("{want} ms")).font_size(13.0).color(t.muted_foreground).w(64.0))
                                .child(
                                    text(got.map_or_else(|| "–".into(), |g| format!("{g:.1} ms")))
                                        .font_size(13.0)
                                        .tabular()
                                        .flex_1(),
                                )
                                .child_opt(got.map(|g| {
                                    let late = g - *want as f64;
                                    let color = if late.abs() <= 4.0 { t.success } else { t.warning };
                                    text(format!("{late:+.1}")).font_size(12.0).tabular().color(color)
                                }))
                        }))),
                )
                .child(
                    card("Zwischenablage")
                        .child(
                            row()
                                .gap(10.0)
                                .items_center()
                                .child(
                                    button_outline_icon(Icon::Copy, "Probetext kopieren")
                                        .test_id("copy-probe")
                                        .on_click(move |_| {
                                            s.clip_copy.set(Some(report::copy(CLIP_PROBE)));
                                            focus("paste");
                                        }),
                                )
                                .child(kbd("Strg+V")),
                        )
                        .child(input(s.paste, "Hier einfügen …").aria_label("Einfügen").test_id("paste"))
                        .child(status_line(
                            s.clip_copy.get() == Some(true),
                            match s.clip_copy.get() {
                                None => "Probetext noch nicht kopiert",
                                Some(true) => "Kopiert",
                                Some(false) => "Kopieren ging nicht",
                            },
                        ))
                        .child(status_line(
                            paste_ok,
                            if paste_ok {
                                "Eingefügt, Text stimmt"
                            } else if pasted.trim().is_empty() {
                                "Noch nichts eingefügt"
                            } else {
                                "Eingefügter Text weicht ab"
                            },
                        )),
                ),
        )
        .child(verdict(s, Step::Timing, "Haben Timer und Zwischenablage funktioniert?", "z. B. Einfügen geht nicht"))
}

fn start_timers(s: Session) {
    s.timer.set(TimerRun::Running(Vec::new()));
    next_timer(s, 0);
}

fn next_timer(s: Session, i: usize) {
    let Some(&want) = TIMERS_MS.get(i) else {
        let done = s.timer.with(|t| match t {
            TimerRun::Running(d) => d.clone(),
            _ => Vec::new(),
        });
        s.timer.set(TimerRun::Done(done));
        return;
    };
    let start = Instant::now();
    set_timeout(Duration::from_millis(want), move || {
        let got = start.elapsed().as_secs_f64() * 1000.0;
        s.timer.update(|t| {
            if let TimerRun::Running(d) = t {
                d.push((want, got));
            }
        });
        next_timer(s, i + 1);
    });
}

// ---------------------------------------------------------------- 7 Leistung

fn performance_page(cx: &Cx, s: Session, live_phase: Option<(live::Phase, f32)>) -> Element {
    let t = theme();
    let live_state = s.live.get();
    let bench_state = s.bench.get();
    let busy = matches!(live_state, live::State::Running(_)) || matches!(bench_state, bench::State::Running);
    let mut page = col().gap(18.0).child(intro(
        Step::Performance,
        "Velt misst, wie schnell es auf diesem PC zeichnet: zuerst hier im Fenster, dann fünf feste Szenen \
         im Hintergrund. Zum Schluss startet Velt Check sich ein paarmal selbst neu, um die Startzeit zu \
         messen – dabei blitzt kurz ein zweites Fenster auf. Das dauert etwa 25 Sekunden. Bitte klicke in \
         der Zeit nichts an und bewege das Fenster nicht.",
    ));
    page = page.child(
        row()
            .gap(12.0)
            .items_center()
            .child(
                button_icon(Icon::Zap, if busy { "Misst …" } else { "Messung starten" })
                    .h(38.0)
                    .disabled(busy)
                    .test_id("measure")
                    .on_click(move |_| {
                        s.bench.set(bench::State::Idle);
                        live::start(s.live);
                    }),
            )
            .child_if(!busy && matches!(bench_state, bench::State::Ready(_)), || {
                caption("Fertig. Du kannst nochmal messen.")
            }),
    );
    if let Some((phase, progress)) = live_phase {
        let label = match phase {
            live::Phase::Light => "Im Fenster 1/2: leichte Animation",
            live::Phase::Heavy => "Im Fenster 2/2: volle Testszene, jedes Bild neu aufgebaut",
        };
        page = page.child(
            card(label).child(progress_bar(progress)).child(match phase {
                live::Phase::Light => light_scene(cx),
                live::Phase::Heavy => stack()
                    .w_full()
                    .h(360.0)
                    .squircle(t.radius_md())
                    .clip()
                    .hairline(t.border)
                    .child(bench::dashboard(cx.stats().frame as usize, dashboard_columns(cx))),
            }),
        );
    }
    if let live::State::Done(outcome) = &live_state {
        page = page.child(live_card(outcome));
    }
    if matches!(bench_state, bench::State::Running) {
        let (done, total) = bench::progress();
        let launches = crate::relaunch::planned();
        let scenes = total.saturating_sub(launches);
        let (title, label) = if total > 0 && done >= scenes {
            ("Startzeit: Neustarts", format!("Neustart {} von {launches}", (done - scenes + 1).min(launches)))
        } else {
            ("Im Hintergrund: feste Szenen", format!("Szene {} von {}", (done + 1).min(scenes.max(1)), scenes.max(1)))
        };
        page = page.child(
            card(title)
                .child(progress_bar(if total > 0 { done as f32 / total as f32 } else { 0.0 }))
                .child(caption(label)),
        );
    }
    match &bench_state {
        bench::State::Ready(results) => {
            page = page.child(bench_card(results)).child_if(!results.startup.is_empty(), || startup_card(cx, results))
        }
        bench::State::Failed(error) => {
            page = page.child(
                card("Messung ohne Fenster")
                    .child(status_line(false, "Messung fehlgeschlagen"))
                    .child(caption(error.clone())),
            )
        }
        _ => {}
    }
    page
}

/// Kacheln der Testszene im Fenster: etwa 150 pt je Kachel.
fn dashboard_columns(cx: &Cx) -> u16 {
    let sidebar = if compact(cx) { SIDEBAR_W_COMPACT } else { SIDEBAR_W };
    let inner = (cx.viewport().w - sidebar - 2.0 * page_padding(cx)).min(CONTENT_MAX_W) - 2.0 * 18.0 - 40.0;
    (inner / 150.0).floor().clamp(2.0, 8.0) as u16
}

fn progress_bar(p: f32) -> Element {
    let t = theme();
    div()
        .h(6.0)
        .w_full()
        .rounded_full()
        .bg(t.muted)
        .clip()
        .child(div().h_full().w_pct(p.clamp(0.0, 1.0)).rounded_full().bg(t.primary))
}

/// Leichte Animation: ein Balken, der hin und her läuft (Position aus der Zeit).
fn light_scene(cx: &Cx) -> Element {
    let t = theme();
    let x = (cx.time() * 1.3).sin() * 0.5 + 0.5;
    let frame = cx.stats().frame;
    col()
        .gap(10.0)
        .child(
            stack().w_full().h(48.0).squircle(t.radius_md()).bg(t.muted).child(
                canvas(move |c| {
                    let w = c.width();
                    c.fill(Rect::new((w - 64.0) * x, 6.0, 64.0, 36.0), 10.0, t.primary);
                })
                .full(),
            ),
        )
        .child(caption(format!("Bild {frame}")).tabular())
}

fn verdict_color(ms: f64, budget: f64) -> Color {
    let t = theme();
    if ms <= budget {
        t.success
    } else if ms <= budget * 2.0 {
        t.warning
    } else {
        t.destructive
    }
}

fn live_card(o: &live::Outcome) -> Element {
    let t = theme();
    let expected = o.expected_ms();
    let line = |name: &str, r: &Option<live::PhaseResult>| match r {
        Some(r) => row()
            .py(7.0)
            .gap(10.0)
            .items_center()
            .child(div().size(8.0, 8.0).rounded_full().bg(verdict_color(r.interval.p95, expected * 1.25)))
            .child(text(name).font_size(13.0).flex_1())
            .child(text(format!("{:.0} Bilder/s", r.fps)).font_size(13.0).tabular().w(96.0).text_right())
            .child(
                text(format!("{} Aussetzer", r.slow))
                    .font_size(13.0)
                    .tabular()
                    .w(96.0)
                    .text_right()
                    .color(if r.slow == 0 { t.muted_foreground } else { t.warning }),
            )
            .child(
                text(r.cpu.map_or_else(|| "–".into(), |c| format!("{:.2} ms CPU", c.p50)))
                    .font_size(13.0)
                    .tabular()
                    .w(104.0)
                    .text_right()
                    .color(t.muted_foreground),
            ),
        None => row().py(7.0).child(text(format!("{name}: zu wenige Bilder")).font_size(13.0)),
    };
    card(&format!("Im Fenster · Bildschirm mit {} Hz", o.refresh_hz))
        .child(divided([line("Leichte Animation", &o.light), line("Volle Testszene", &o.heavy)]))
        .child(caption("Aussetzer: Bilder, die länger als anderthalb Bildschirmtakte brauchten."))
}

fn bench_card(results: &bench::Results) -> Element {
    let t = theme();
    let runs: Vec<&bench::Run> = results.runs.iter().collect();
    let header = row()
        .pb(6.0)
        .gap(10.0)
        .border_b(HAIRLINE, t.border)
        .child(caption("Szene").flex_1())
        .children(runs.iter().map(|r| caption(backend_name(&r.backend)).w(118.0).text_right()));
    let rows = bench::Scenario::ALL.iter().map(|scenario| {
        row().py(7.0).gap(10.0).items_center().child(text(scenario.label()).font_size(13.0).flex_1()).children(
            runs.iter().map(|r| match r.scenarios.iter().find(|x| x.scenario == *scenario) {
                Some(x) => row()
                    .w(118.0)
                    .gap(6.0)
                    .items_center()
                    .justify_end()
                    .child(div().size(8.0, 8.0).rounded_full().bg(verdict_color(x.frame.p50, 8.33)))
                    .child(text(format!("{:.2} ms", x.frame.p50)).font_size(13.0).tabular()),
                None => row().w(118.0).justify_end().child(caption("–")),
            }),
        )
    });
    let errors = runs.iter().filter_map(|r| r.error.as_ref().map(|e| format!("{}: {e}", backend_name(&r.backend))));
    card("Ohne Fenster · Zeit je Bild (Median)")
        .child(col().child(header).child(divided(rows)))
        .children(errors.map(|e| caption(e).color(t.destructive)))
        .child(caption(format!(
            "Grün: unter 8,3 ms, also genug für 120 Bilder pro Sekunde. {} Szenen in {:.1} s gemessen.",
            runs.len() * bench::Scenario::ALL.len(),
            results.duration_ms / 1000.0
        )))
}

/// Startzeit aus den Neustarts (Median) neben der dieses Starts.
fn startup_card(cx: &Cx, results: &bench::Results) -> Element {
    let t = theme();
    let label = |key: &str| {
        match key {
            "standard" => "Neustart (Median)",
            "dx12" => "Neustart mit DirectX 12",
            "vulkan_dx12" => "Neustart, Vulkan + DirectX 12 zusammen",
            other => other,
        }
        .to_owned()
    };
    let mut rows: Vec<(String, String)> = Vec::new();
    let first = cx.stats().startup_ms;
    if first > 0.0 {
        rows.push(("Dieser Start".into(), format!("{first:.0} ms")));
    }
    for v in &results.startup {
        let value = match (v.median(), &v.error) {
            (Some(m), _) => format!("{:.0} ms", m.run_ms),
            (None, Some(_)) => "fehlgeschlagen".into(),
            (None, None) => "–".into(),
        };
        rows.push((label(v.key), value));
    }
    let errors = results.startup.iter().filter_map(|v| v.error.as_ref().map(|e| format!("{}: {e}", label(v.key))));
    card("Startzeit · bis zum ersten Bild")
        .child(divided(rows.into_iter().map(|(k, v)| {
            row()
                .py(7.0)
                .gap(10.0)
                .items_center()
                .child(text(k).font_size(13.0).flex_1())
                .child(text(v).font_size(13.0).tabular())
        })))
        .children(errors.map(|e| caption(e).color(t.destructive)))
        .child(caption("Die einzelnen Phasen stehen im Bericht."))
}

// ---------------------------------------------------------------- 8 Bericht

fn report_page(cx: &Cx, s: Session) -> Element {
    let t = theme();
    let window = WindowFacts::capture(cx);
    let build = move || report::render(&report::collect(s, Some(window.clone())));
    let preview_build = build.clone();
    let copied = s.copied.get();
    let preview_open = s.preview_open.get();
    let summary = [Step::Visual, Step::Input, Step::Scroll, Step::Window, Step::Timing, Step::Performance];
    col()
        .gap(18.0)
        .child(intro(
            Step::Report,
            "Fast geschafft. Schreib unten noch dazu, was dir sonst aufgefallen ist. Dann klicke auf \
             „Bericht kopieren“ und füge den Text mit Strg+V in deine Nachricht ein.",
        ))
        .child(card("Zusammenfassung").child(divided(summary.into_iter().map(|step| {
            let (mark, label) = match s.done(step) {
                Some(Verdict::Ok) => (icon(Icon::CheckCircle).icon_size(15.0).color(t.success), "in Ordnung"),
                Some(Verdict::Issue) => (icon(Icon::AlertTriangle).icon_size(15.0).color(t.warning), "Problem gemeldet"),
                _ => (open_mark(), "nicht geprüft"),
            };
            row()
                .py(7.0)
                .gap(10.0)
                .items_center()
                .child(mark)
                .child(text(step.title()).font_size(13.0).flex_1())
                .child(text(label).font_size(13.0).color(t.muted_foreground))
        }))))
        .child(
            card("Sonst noch etwas?").child(
                textarea(s.notes, "Optional, z. B. „Beim Maximieren kurz schwarz“")
                    .aria_label("Weitere Beobachtungen")
                    .test_id("notes"),
            ),
        )
        .child(
            row()
                .gap(10.0)
                .wrap()
                .items_center()
                .child(button_icon(Icon::Copy, "Bericht kopieren").h(40.0).px(18.0).test_id("copy-report").on_click(
                    move |_| {
                        let text = build();
                        let saved = report::save(&text).ok().map(|p| p.display().to_string());
                        if report::copy(&text) {
                            s.copied.set(CopyStatus::Copied(saved));
                        } else {
                            s.copied.set(CopyStatus::Failed(saved));
                            s.preview_text.set(text);
                            s.preview_open.set(true);
                            focus("report-text");
                        }
                    },
                ))
                .child(
                    button_outline(if preview_open { "Bericht ausblenden" } else { "Bericht ansehen" })
                        .h(40.0)
                        .test_id("show-report")
                        .on_click(move |_| {
                            if !preview_open {
                                s.preview_text.set(preview_build());
                            }
                            s.preview_open.set(!preview_open);
                        }),
                ),
        )
        .child_opt(match copied {
            CopyStatus::Idle => None,
            CopyStatus::Copied(path) => Some(notice(
                true,
                "Bericht kopiert. Füge ihn jetzt mit Strg+V in deine Nachricht ein.",
                path.map(|p| format!("Außerdem gespeichert unter: {p}")),
            )),
            CopyStatus::Failed(path) => Some(notice(
                false,
                "Kopieren hat nicht geklappt. Klicke in den Text unten, markiere alles mit Strg+A und kopiere es mit Strg+C.",
                path.map(|p| format!("Der Bericht liegt auch hier: {p}")),
            )),
        })
        .child_if(preview_open, || {
            // Ein Textfeld, damit man den Bericht markieren und kopieren kann.
            textarea(s.preview_text, "").mono().font_size(11.5).aria_label("Bericht").test_id("report-text")
        })
}

fn notice(ok: bool, headline: &str, detail: Option<String>) -> Element {
    let t = theme();
    let color = if ok { t.success } else { t.warning };
    row()
        .w_full()
        .p(14.0)
        .gap(12.0)
        .items_start()
        .squircle(t.radius_md())
        .bg(color.fade(0.1))
        .hairline(color.fade(0.4))
        .test_id("copy-status")
        .child(icon(if ok { Icon::CheckCircle } else { Icon::AlertTriangle }).icon_size(17.0).color(color))
        .child(
            col()
                .flex_1()
                .gap(4.0)
                .child(text(headline).font_size(13.5).medium().line_height(1.4))
                .child_opt(detail.map(|d| caption(d).line_height(1.4))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tausender_mit_punkt() {
        assert_eq!(group(0), "0");
        assert_eq!(group(999), "999");
        assert_eq!(group(10_000), "10.000");
        assert_eq!(group(1_234_567), "1.234.567");
    }

    #[test]
    fn probe_enthaelt_alle_sonderzeichen() {
        assert!(SPECIALS.iter().all(|c| PROBE.contains(*c)));
    }
}
