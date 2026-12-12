//! Bewegung: Dauer-Effekte (`pulse`, `spin`, `shimmer`) zeichnen nur, solange sie sichtbar sind;
//! das Glanzband wandert in festen Schritten und weckt nur zu jedem Schritt.

use std::time::Duration;
use velt_core::Signal;
use velt_core::{Color, Size};
use velt_render::{GlyphAtlas, Instance, Scene};
use velt_text::TextSystem;
use velt_ui::widgets::{collapse, tick_text};
use velt_ui::{Cx, Element, Icon, Shimmer, Ui, WindowMetrics, col, div, icon, memo, row, text, use_spring};

struct Harness {
    ui: Ui,
    scene: Scene,
    atlas: GlyphAtlas,
}

impl Harness {
    fn new() -> Harness {
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(400.0, 300.0), 2.0);
        Harness { ui, scene: Scene::new(), atlas: GlyphAtlas::new() }
    }

    fn frame(&mut self, view: &mut dyn FnMut(&mut Cx) -> Element) {
        self.ui.frame(view, &mut self.scene, &mut self.atlas);
    }

    /// Ein paar Frames, bis sich Build, Layout und Federn gesetzt haben.
    fn settle(&mut self, view: &mut dyn FnMut(&mut Cx) -> Element) {
        for _ in 0..4 {
            self.frame(view);
        }
    }
}

/// Inhalt in einem 100 pt hohen, abgeschnittenen Kasten – mit `below` 300 pt tiefer, also unsichtbar.
fn clipped(below: bool, content: Element) -> Element {
    col().child(
        div().size(200.0, 100.0).clip().child(col().child(div().h(if below { 300.0 } else { 0.0 })).child(content)),
    )
}

#[test]
fn hidden_spinner_and_pulse_do_not_keep_painting() {
    for effect in ["spin", "pulse", "loader"] {
        let content = move || match effect {
            "spin" => icon(Icon::ChevronDown).icon_size(12.0).spin(),
            "pulse" => div().size(40.0, 10.0).bg(velt_core::Color::WHITE).pulse(),
            _ => icon(Icon::Loader).icon_size(12.0),
        };
        // Sichtbar: läuft (Dauerzeichnen oder gerasterter Weckruf).
        let mut h = Harness::new();
        let mut view = |_: &mut Cx| clipped(false, content());
        h.settle(&mut view);
        assert!(h.ui.needs_frame() || h.ui.paint_wakeup().is_some(), "{effect}: sichtbarer Effekt läuft weiter");
        // Außerhalb des Clips: kein weiterer Frame nötig.
        let mut h = Harness::new();
        let mut view = |_: &mut Cx| clipped(true, content());
        h.settle(&mut view);
        assert!(!h.ui.needs_frame(), "{effect}: unsichtbarer Effekt zeichnet im Dauerlauf");
        assert!(h.ui.paint_wakeup().is_none(), "{effect}: unsichtbarer Effekt weckt");
    }
}

/// Glyphen-Instanz (Maske oder farbig) – `KIND_GLYPH`/`KIND_COLOR_GLYPH` in velt-render/scene.rs.
fn glyphs(scene: &Scene) -> Vec<&Instance> {
    scene.instances.iter().filter(|i| i.kind[0] == 2 || i.kind[0] == 3).collect()
}

/// (x-Mitte in px, Rotanteil) je Glyphe, nach x sortiert.
fn glyph_reds(scene: &Scene) -> Vec<(f32, f32)> {
    let mut v: Vec<(f32, f32)> = glyphs(scene).iter().map(|i| (i.bounds[0] + i.bounds[2] * 0.5, i.color[0])).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

#[test]
fn shimmer_profile_and_steps_follow_t3() {
    let fx = Shimmer::DEFAULT;
    assert_eq!((fx.band, fx.period, fx.steps), (72.0, 2.2, 30));
    let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
    // 0/12/55/100/55/12/0 % bei 0/10,8/25,2/36/46,8/61,2/72 pt – gemessen ab der Bandmitte (36 pt).
    for (d, want) in [(0.0, 1.0), (10.8, 0.55), (25.2, 0.12), (36.0, 0.0), (50.0, 0.0)] {
        assert!(close(fx.profile(d), want), "profile({d}) = {} statt {want}", fx.profile(d));
        assert!(close(fx.profile(-d), want), "symmetrisch");
    }
    assert!(fx.profile(5.0) < 1.0 && fx.profile(5.0) > 0.55);
    // Bandmitte: startet links außerhalb, springt in 30 Schritten, läuft bis rechts außerhalb.
    let w = 200.0;
    assert_eq!(fx.center(0.0, w), -36.0);
    assert_eq!(fx.center(fx.step_secs() * 0.99, w), -36.0, "innerhalb eines Schritts steht das Band");
    assert!(close(fx.center(fx.step_secs() * 1.01, w), -36.0 + (w + 72.0) / 30.0));
    assert!(close(fx.center(1.1, w), -36.0 + 0.5 * (w + 72.0)));
    assert_eq!(fx.center(2.2 * 3.0 + 0.001, w), -36.0, "neuer Durchlauf");
    assert!(close(fx.step_secs(), 2.2 / 30.0));
}

#[test]
fn shimmer_band_travels_in_steps_and_only_wakes_per_step() {
    velt_core::clock::freeze();
    let (base, peak) = (Color::rgb(0.2, 0.2, 0.2), Color::rgb(1.0, 1.0, 1.0));
    let label = "Liest src/main.rs und noch etwas mehr Text";
    let mut h = Harness::new();
    let mut view = move |_: &mut Cx| {
        col().p(10.0).child(text(label).font_size(13.0).color(base).shimmer_with(Shimmer::DEFAULT.peak(peak)))
    };
    // Bei t ≈ 1,1 s (Hälfte) liegt die Spitze mitten im Text.
    velt_core::clock::advance(Duration::from_millis(1110));
    h.settle(&mut view);
    let mid = glyph_reds(&h.scene);
    assert!(mid.len() > 20);
    let brightest = mid.iter().cloned().fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    assert!(brightest.1 > 0.85, "Spitze erreicht fast die Spitzenfarbe: {brightest:?}");
    assert!((mid[0].1 - 0.2).abs() < 0.02, "linker Rand in Grundfarbe: {:?}", mid[0]);
    assert!((mid[mid.len() - 1].1 - 0.2).abs() < 0.02, "rechter Rand in Grundfarbe");
    // Kein Dauerzeichnen – nur ein Weckruf zum nächsten Schritt (≤ 2,2 s / 30).
    assert!(!h.ui.needs_frame(), "Glanzband zeichnet nicht jedes Bild");
    let now = velt_core::clock::now();
    let wake = h.ui.paint_wakeup().expect("weckt zum nächsten Schritt");
    assert!(wake > now && wake - now <= Duration::from_secs_f32(2.2 / 30.0 + 0.001), "{:?}", wake - now);

    // Einige Schritte später: Band weiter rechts.
    velt_core::clock::advance(Duration::from_millis(400));
    h.frame(&mut view);
    let later = glyph_reds(&h.scene);
    let peak_x = |v: &[(f32, f32)]| v.iter().cloned().fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a }).0;
    assert!(peak_x(&later) > peak_x(&mid) + 20.0, "Band wandert nach rechts: {} → {}", peak_x(&mid), peak_x(&later));

    // reduce_motion: Grundfarbe, kein Weckruf.
    h.ui.set_window_metrics(WindowMetrics { reduce_motion: true, ..Default::default() });
    velt_ui::request_rebuild();
    h.settle(&mut view);
    assert!(glyph_reds(&h.scene).iter().all(|g| (g.1 - 0.2).abs() < 0.01), "reduce_motion: Grundfarbe");
    assert!(h.ui.paint_wakeup().is_none());
    velt_core::clock::unfreeze();
}

#[test]
fn shimmer_on_a_container_spans_all_text_and_stops_when_hidden() {
    velt_core::clock::freeze();
    let base = Color::rgb(0.2, 0.2, 0.2);
    let line = || {
        row()
            .gap(4.0)
            .color(base)
            .shimmer_with(Shimmer::DEFAULT.peak(Color::WHITE))
            .child(text("Liest").font_size(13.0))
            .child(text("src/main.rs").font_size(13.0))
            .child(text("· 120 Zeilen").font_size(13.0))
    };
    let mut h = Harness::new();
    let mut view = move |_: &mut Cx| clipped(false, line());
    // Band zu verschiedenen Zeiten über dem zweiten bzw. dritten Text: beide werden aufgehellt.
    let mut lit_any = 0;
    for step in 0..30 {
        velt_core::clock::advance(Duration::from_secs_f32(2.2 / 30.0));
        h.frame(&mut view);
        if step > 0 && glyph_reds(&h.scene).iter().any(|g| g.1 > 0.6) {
            lit_any += 1;
        }
    }
    assert!(lit_any > 8, "Band läuft über die ganze Zeile: {lit_any} Schritte mit Spitze");
    assert!(h.ui.paint_wakeup().is_some());
    // Außerhalb des Clips: kein Weckruf, kein Dauerzeichnen.
    let mut h = Harness::new();
    let mut view = move |_: &mut Cx| clipped(true, line());
    h.settle(&mut view);
    assert!(!h.ui.needs_frame() && h.ui.paint_wakeup().is_none(), "unsichtbares Glanzband schläft");
    velt_core::clock::unfreeze();
}

/// Deckkraft (Alpha) der weißen 20×20-Fläche, deren linker Rand bei `x_pt` liegt (Skalierung 2).
fn quad_alpha(scene: &Scene, x_pt: f32) -> f32 {
    scene
        .instances
        .iter()
        .filter(|i| i.kind[0] == 0 && (i.bounds[0] - x_pt * 2.0).abs() < 1.0 && i.bounds[2] > 30.0)
        .map(|i| i.color[3])
        .fold(0.0, f32::max)
}

#[test]
fn enter_delay_staggers_without_painting_while_waiting() {
    velt_core::clock::freeze();
    let frame = Duration::from_nanos(16_666_667);
    let mut h = Harness::new();
    let mut view = |_: &mut Cx| {
        row().children((0..3).map(|i| {
            div()
                .size(20.0, 20.0)
                .ml(if i == 0 { 0.0 } else { 20.0 })
                .bg(Color::WHITE)
                .key(i as u64)
                .transition(velt_core::Spring::new(0.2, 1.0))
                .enter_delay(Duration::from_millis([0, 0, 700][i]))
                .enter(velt_ui::Enter::FADE)
        }))
    };
    // Erstes und zweites erscheinen sofort, das dritte wartet 700 ms.
    let mut t = Duration::ZERO;
    while t < Duration::from_millis(500) {
        h.frame(&mut view);
        velt_core::clock::advance(frame);
        t += frame;
    }
    h.frame(&mut view);
    assert!(quad_alpha(&h.scene, 0.0) > 0.99 && quad_alpha(&h.scene, 40.0) > 0.99, "ohne Verzögerung: da");
    assert_eq!(quad_alpha(&h.scene, 80.0), 0.0, "verzögert: noch unsichtbar");
    assert!(!h.ui.needs_frame(), "Warten zeichnet nicht im Dauerlauf");
    let wake = h.ui.paint_wakeup().expect("Weckruf zum Start");
    let left = wake - velt_core::clock::now();
    assert!(left > Duration::from_millis(150) && left < Duration::from_millis(220), "{left:?}");
    // Bis zum Start: unsichtbar; danach federt es ein.
    velt_core::clock::advance(left);
    h.frame(&mut view);
    assert!(quad_alpha(&h.scene, 80.0) < 0.3, "beginnt erst jetzt");
    for _ in 0..40 {
        velt_core::clock::advance(frame);
        h.frame(&mut view);
    }
    assert!(quad_alpha(&h.scene, 80.0) > 0.99, "eingefedert");
    velt_core::clock::unfreeze();
}

/// y-Lage (pt) des Elements mit dieser `test_id`, `None` wenn nicht gezeichnet.
fn y_of(h: &Harness, id: &str) -> Option<f32> {
    h.ui.find_by_test_id(id).map(|r| r.y)
}

#[test]
fn collapse_springs_height_and_siblings_follow() {
    velt_core::clock::freeze();
    let frame = Duration::from_nanos(16_666_667);
    let open = Signal::new(false);
    let mut h = Harness::new();
    // In einem `memo`: die Feder baut es jeden Frame neu, solange sie läuft.
    let mut view = move |_: &mut Cx| {
        memo("liste", move || {
            col()
                .child(div().h(20.0))
                .child(collapse(open.get(), || {
                    col().test_id("inhalt").child(div().h(60.0)).child(div().h(40.0).test_id("unten"))
                }))
                .child(div().h(20.0).w(50.0).test_id("danach"))
        })
    };
    let mut run = |h: &mut Harness, frames: usize| -> Vec<(f32, bool)> {
        (0..frames)
            .map(|_| {
                velt_core::clock::advance(frame);
                h.frame(&mut view);
                (y_of(h, "danach").unwrap(), y_of(h, "inhalt").is_some())
            })
            .collect()
    };
    let closed = run(&mut h, 3);
    assert!(closed.iter().all(|&(y, shown)| y == 20.0 && !shown), "zu: kein Inhalt gebaut {closed:?}");
    assert!(!h.ui.needs_frame(), "zu und in Ruhe: kein Rebuild");

    open.set(true);
    let opening = run(&mut h, 60);
    let ys: Vec<f32> = opening.iter().map(|p| p.0).collect();
    assert!(ys.windows(2).all(|w| w[1] >= w[0] - 1e-3), "steigt monoton: {ys:?}");
    let steps = ys.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
    assert!(steps < 30.0, "kein Sprung (größter Schritt {steps} pt von 100)");
    assert!(ys.iter().filter(|&&y| y > 25.0 && y < 115.0).count() >= 6, "sichtbare Zwischenstufen: {ys:?}");
    assert_eq!(*ys.last().unwrap(), 120.0, "ganz offen: Geschwister 100 pt tiefer");
    assert!(!h.ui.needs_frame(), "offen und in Ruhe: kein Rebuild mehr");
    // Inhalt liegt in voller Höhe (nicht gestaucht): „unten“ bei 20 + 60.
    assert_eq!(y_of(&h, "unten"), Some(80.0));

    open.set(false);
    let closing = run(&mut h, 60);
    let ys: Vec<f32> = closing.iter().map(|p| p.0).collect();
    assert!(ys.windows(2).all(|w| w[1] <= w[0] + 1e-3), "fällt monoton: {ys:?}");
    assert!(closing[3].1, "beim Zuklappen bleibt der Inhalt gebaut");
    let gone = closing.iter().position(|p| !p.1).expect("nach der Feder: Inhalt weg");
    assert!(closing[gone - 1].0 < 21.0, "erst weg, wenn die Feder zu ist: {:?}", closing[gone - 1]);
    assert_eq!(*ys.last().unwrap(), 20.0);
    assert!(!h.ui.needs_frame());
    velt_core::clock::unfreeze();
}

#[test]
fn use_spring_counts_up_and_snaps_with_reduce_motion() {
    velt_core::clock::freeze();
    let frame = Duration::from_nanos(16_666_667);
    let target = Signal::new(0.0_f32);
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = seen.clone();
    let mut h = Harness::new();
    let mut view = move |_: &mut Cx| {
        let v = use_spring(target.get(), velt_core::Spring::new(0.3, 1.0));
        log.borrow_mut().push(v);
        text(format!("{}", v.round()))
    };
    h.frame(&mut view);
    target.set(100.0);
    for _ in 0..80 {
        velt_core::clock::advance(frame);
        h.frame(&mut view);
    }
    let v = seen.borrow().clone();
    assert_eq!(v[0], 0.0);
    assert!(v.windows(2).all(|w| w[1] >= w[0]), "zählt hoch: {v:?}");
    assert!(v.iter().filter(|&&x| x > 5.0 && x < 95.0).count() >= 5, "Zwischenwerte: {v:?}");
    assert_eq!(*v.last().unwrap(), 100.0);
    assert!(!h.ui.needs_frame());
    // reduce_motion: springt sofort.
    h.ui.set_window_metrics(WindowMetrics { reduce_motion: true, ..Default::default() });
    target.set(7.0);
    h.frame(&mut view);
    assert_eq!(*seen.borrow().last().unwrap(), 7.0);
    velt_core::clock::unfreeze();
}

/// Endpunkte (px, gerundet, je Strecke sortiert) der Linien eines eingebauten Icons.
fn icon_lines(scene: &Scene) -> Vec<[i32; 4]> {
    let mut v: Vec<[i32; 4]> = scene
        .instances
        .iter()
        .filter(|i| i.kind[0] == 5)
        .map(|i| {
            let (a, b) = ((i.shape[0], i.shape[1]), (i.shape[2], i.shape[3]));
            let (a, b) = if a <= b { (a, b) } else { (b, a) };
            [a.0, a.1, b.0, b.1].map(|x| (x * 4.0).round() as i32)
        })
        .collect();
    v.sort();
    v
}

#[test]
fn rotate_turns_icons_and_springs_with_transition() {
    velt_core::clock::freeze();
    let frame = Duration::from_nanos(16_666_667);
    let lines_of = |el: Element| {
        let mut h = Harness::new();
        let mut el = Some(el);
        let mut view = move |_: &mut Cx| col().p(10.0).child(el.take().unwrap_or_else(div));
        h.frame(&mut view);
        icon_lines(&h.scene)
    };
    let down = lines_of(icon(Icon::ChevronDown).icon_size(24.0));
    let right = lines_of(icon(Icon::ChevronRight).icon_size(24.0));
    assert_eq!(lines_of(icon(Icon::ChevronRight).icon_size(24.0).rotate(90.0)), down, "› um 90° = ⌄");
    assert_ne!(down, right);

    // Mit Feder: 0° → 90° über Zwischenstufen.
    let open = Signal::new(false);
    let mut h = Harness::new();
    let mut view = move |_: &mut Cx| {
        col().p(10.0).child(
            icon(Icon::ChevronRight)
                .icon_size(24.0)
                .rotate(if open.get() { 90.0 } else { 0.0 })
                .transition(velt_core::Spring::new(0.24, 1.0)),
        )
    };
    h.frame(&mut view);
    assert_eq!(icon_lines(&h.scene), right);
    open.set(true);
    let mut between = 0;
    for _ in 0..60 {
        velt_core::clock::advance(frame);
        h.frame(&mut view);
        let l = icon_lines(&h.scene);
        if l != right && l != down {
            between += 1;
        }
    }
    assert!(between >= 5, "dreht sich über {between} Zwischenbilder");
    assert_eq!(icon_lines(&h.scene), down, "steht am Ende auf 90°");
    assert!(!h.ui.needs_frame());
    velt_core::clock::unfreeze();
}

/// Kleinste Glyphen-Oberkante (px) im Bild.
fn glyph_top(scene: &Scene) -> f32 {
    glyphs(scene).iter().map(|i| i.bounds[1]).fold(f32::MAX, f32::min)
}

#[test]
fn tick_text_slides_in_new_values_but_not_the_first() {
    velt_core::clock::freeze();
    let frame = Duration::from_nanos(16_666_667);
    let n = Signal::new(3);
    let mut h = Harness::new();
    let mut view = move |_: &mut Cx| col().p(10.0).child(tick_text(format!("{} Dateien", n.get())));
    h.frame(&mut view);
    let rest = glyph_top(&h.scene);
    assert!(!h.ui.needs_frame(), "erster Wert: ohne Animation");
    // Neubau mit gleichem Wert: kein Tick.
    velt_ui::request_rebuild();
    h.frame(&mut view);
    assert!(!h.ui.needs_frame(), "gleicher Wert: kein Tick");

    n.set(4);
    velt_core::clock::advance(frame);
    h.frame(&mut view);
    let first = glyph_top(&h.scene);
    assert!(first > rest + 2.0, "neuer Wert startet 3 pt tiefer: {first} vs {rest}");
    let mut frames = 0;
    while h.ui.needs_frame() && frames < 120 {
        velt_core::clock::advance(frame);
        h.frame(&mut view);
        frames += 1;
    }
    assert!(frames < 40, "Tick ist kurz ({frames} Frames)");
    assert_eq!(glyph_top(&h.scene), rest, "landet auf der Grundlinie");
    velt_core::clock::unfreeze();
}

/// Frames bis zur Ruhe (kein Frame, kein Weckruf mehr); Weckrufe werden vorgespult. Rückgabe: Frames.
fn run_to_rest(h: &mut Harness, view: &mut dyn FnMut(&mut Cx) -> Element, max: usize) -> usize {
    let frame = Duration::from_nanos(16_666_667);
    for i in 0..max {
        velt_core::clock::advance(frame);
        h.frame(view);
        if h.ui.needs_frame() {
            continue;
        }
        match h.ui.paint_wakeup() {
            None => return i,
            Some(t) => velt_core::clock::advance(t.saturating_duration_since(velt_core::clock::now())),
        }
    }
    max
}

/// Alles zusammen in einem `memo`, mit Neubauten von außen und von innen: nach dem Ende jeder
/// Bewegung fordert nichts mehr Frames oder Weckrufe an.
#[test]
fn motion_pieces_come_to_rest_under_memo_and_rebuilds() {
    velt_core::clock::freeze();
    let frame = Duration::from_nanos(16_666_667);
    let open = Signal::new(false);
    let running = Signal::new(true);
    let files = Signal::new(1);
    let inner = Signal::new(0); // im memo gelesen, ändert nichts Sichtbares
    let outer = Signal::new(0); // außerhalb gelesen: baut die View, nicht das memo
    let mut h = Harness::new();
    let mut view = move |_: &mut Cx| {
        let _ = outer.get();
        col().child(memo("block", move || {
            let _ = inner.get();
            let is_open = open.get();
            col()
                .child(
                    row()
                        .gap(4.0)
                        .child(
                            icon(Icon::ChevronRight)
                                .icon_size(12.0)
                                .rotate(if is_open { 90.0 } else { 0.0 })
                                .transition(velt_core::Spring::new(0.24, 1.0)),
                        )
                        .child_if(running.get(), || text("Arbeitet …").shimmer())
                        .child(tick_text(format!("{} Dateien", files.get()))),
                )
                .child(collapse(is_open, || {
                    col().children((0..6).map(|i| {
                        text(format!("Zeile {i}"))
                            .key(i)
                            .enter(velt_ui::Enter::slide(0.0, 2.0))
                            .enter_delay(Duration::from_millis(12 * i))
                    }))
                }))
                .child(text("danach"))
        }))
    };
    h.settle(&mut view);

    // Aufklappen, Zahl ändern, dabei jeden Frame von außen und jeden dritten von innen neu bauen.
    open.set(true);
    files.set(4);
    let poke = |i: usize| {
        outer.update(|n| *n += 1);
        if i.is_multiple_of(3) {
            inner.update(|n| *n += 1);
        }
    };
    // Shimmer läuft weiter, aber nur per Weckruf je Schritt – nie Dauerzeichnen.
    for i in 0..90 {
        poke(i);
        velt_core::clock::advance(frame);
        h.frame(&mut view);
    }
    for _ in 0..5 {
        velt_core::clock::advance(frame);
        h.frame(&mut view);
        assert!(!h.ui.needs_frame(), "Shimmer allein zeichnet nicht im Dauerlauf");
        assert!(h.ui.paint_wakeup().is_some(), "Shimmer weckt je Schritt");
    }

    // Lauf endet: Shimmer weg, Zuklappen, Zahl ändern – danach Ruhe.
    running.set(false);
    open.set(false);
    files.set(5);
    let frames = run_to_rest(&mut h, &mut view, 200);
    assert!(frames < 120, "kommt zur Ruhe ({frames} Frames)");
    assert!(!h.ui.needs_frame() && h.ui.paint_wakeup().is_none(), "nach dem Ende: keine Frames, kein Weckruf");

    // Neubauten ohne sichtbare Änderung starten keine Animation neu (memo innen und View außen).
    for i in 0..6 {
        poke(i);
        velt_core::clock::advance(frame);
        h.frame(&mut view);
        h.frame(&mut view);
        assert!(!h.ui.needs_frame() && h.ui.paint_wakeup().is_none(), "Neubau {i} weckt Bewegung");
    }

    // Wieder auf: verzögerte Zeilen und Caret laufen und kommen ebenso zur Ruhe.
    open.set(true);
    let frames = run_to_rest(&mut h, &mut view, 200);
    assert!(frames > 5 && frames < 120, "Aufklappen läuft und endet ({frames} Frames)");
    for i in 0..4 {
        poke(i);
        velt_core::clock::advance(frame);
        h.frame(&mut view);
        h.frame(&mut view);
        assert!(!h.ui.needs_frame() && h.ui.paint_wakeup().is_none(), "offen, Neubau {i} weckt Bewegung");
    }
    velt_core::clock::unfreeze();
}
