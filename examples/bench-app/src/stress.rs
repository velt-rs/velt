//! Stresstest-Szene für Messungen: eine **nicht virtualisierte** Liste mit 2.000 Zeilen,
//! 300 Karten und eine textlastige Seite – mit einem Suchfeld mitten im großen Baum.
//!
//! Absichtlich ohne `memo(...)`: gemessen wird der Normalfall einer App, die nichts von Hand
//! optimiert. Jede Eingabe im Suchfeld baut den ganzen Baum neu (Tipp-Latenz), Scrollen der
//! Liste zeichnet nur neu (kein Layout). Feste Spaltenbreiten halten die Koordinaten für
//! `scripts/bench.sh` stabil (Headless 1280×820: Liste x 16–496, Mitte ≈ 256/450).
//!
//! Zwei Varianten messen Listen, die sich beim Tippen *verschieben* statt gleich zu bleiben:
//! `--scene stress-insert` setzt je Zeichen im Suchfeld eine Zeile oben in die Liste (ohne
//! Schlüssel, Rücktaste nimmt sie wieder heraus), `--scene stress-filter` blendet bei ungerader
//! Zeichenzahl jede dritte Zeile aus (Zeilen mit `.key(i)`, 667 von 2.000 verschwinden und kommen
//! beim nächsten Zeichen wieder).
//!
//! ```text
//! velt-bench-app --scene stress                       # nur die Szene (ohne App-Rahmen, ohne Timer)
//! VELT_BENCH=1 velt-bench-app --scene stress --script "wait 300" --frames 0
//! ```

use velt::prelude::*;

/// Zeilen der Liste.
pub const ROWS: usize = 2_000;
/// Karten im Raster.
pub const CARDS: usize = 300;

const NAMES: [&str; 12] = [
    "Ada Lovelace",
    "Grace Hopper",
    "Alan Turing",
    "Edsger Dijkstra",
    "Barbara Liskov",
    "Donald Knuth",
    "Margaret Hamilton",
    "Ken Thompson",
    "Frances Allen",
    "John Backus",
    "Radia Perlman",
    "Niklaus Wirth",
];

const LOREM: [&str; 6] = [
    "Velt zeichnet jede Fläche, jeden Schatten und jede Glyphe selbst auf der GPU – ohne Browser, \
     ohne DOM und ohne Skriptsprache dazwischen.",
    "Das Layout misst Text zuerst ohne Umbruch; passt er nicht, wird er mit der endgültigen Breite \
     neu gesetzt, damit Geschwister nicht überlappen.",
    "Ein Frame besteht aus Build, Layout, Paint und GPU-Submit. Ohne Ereignis und ohne Animation \
     entsteht gar kein Frame – das Fenster schläft mit null Prozent CPU.",
    "Federn sind analytisch gelöst: ein Schritt über fünfzig Millisekunden ist so genau wie fünfzig \
     Schritte zu je einer Millisekunde, auch bei 240 Hertz.",
    "Glyphen werden genau einmal gerastert und landen in einem Atlas; danach kostet ein Buchstabe \
     nur noch eine Instanz von 160 Byte im Speicher der Grafikkarte.",
    "Die Szene ist eine flache Liste von Instanzen in Zeichenreihenfolge; aufeinanderfolgende \
     Instanzen derselben Pipeline teilen sich einen einzigen Draw-Call.",
];

/// Was die Liste beim Tippen tut.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ListMode {
    /// Bleibt gleich (nur der Zähler im Kopf ändert sich).
    Fixed,
    /// Je Zeichen eine neue Zeile oben, ohne Schlüssel.
    Insert,
    /// Ungerade Zeichenzahl: jede dritte Zeile ausgeblendet; Zeilen mit Schlüssel.
    Filter,
}

impl ListMode {
    /// `--scene stress`, `stress-insert`, `stress-filter`.
    pub fn from_scene(scene: &str) -> Option<Self> {
        match scene {
            "stress" => Some(Self::Fixed),
            "stress-insert" => Some(Self::Insert),
            "stress-filter" => Some(Self::Filter),
            _ => None,
        }
    }
}

/// Die ganze Szene. `query` ist der Inhalt des Suchfelds (Test-ID `stress-search`).
pub fn stress_scene(query: Signal<String>, mode: ListMode) -> Element {
    let t = theme();
    let typed = query.with(|q| q.chars().count());
    let rows = col().w_full();
    let rows = match mode {
        ListMode::Fixed => rows.children((0..ROWS).map(|i| list_row(i, t))),
        // Neueste zuerst: die Zeile zum letzten Zeichen steht ganz oben.
        ListMode::Insert => {
            rows.children((0..typed).rev().map(|k| list_row(ROWS + k, t)).chain((0..ROWS).map(|i| list_row(i, t))))
        }
        ListMode::Filter => rows.children(
            (0..ROWS).filter(|i| typed.is_multiple_of(2) || !i.is_multiple_of(3)).map(|i| list_row(i, t).key(i)),
        ),
    };
    let header = row()
        .w_full()
        .gap(12.0)
        .items_center()
        .child(heading("Stresstest"))
        .child(muted(format!("{ROWS} Zeilen · {CARDS} Karten · Textseite")))
        .child(spacer())
        .child(badge(&format!("{typed} Zeichen"), t.info))
        .child(search_input(query, "Liste filtern …").w(280.0).test_id("stress-search"));

    let list = scroll()
        .w(480.0)
        .h_full()
        .bg(t.card)
        .squircle(t.radius_lg())
        .hairline(t.border)
        .test_id("stress-list")
        .child(rows);

    let cards = scroll()
        .grow(1.0)
        .h_full()
        .test_id("stress-cards")
        .child(grid(2).w_full().gap(10.0).children((0..CARDS).map(|i| card(i, t))));

    let page = scroll()
        .w(380.0)
        .h_full()
        .bg(t.card)
        .squircle(t.radius_lg())
        .hairline(t.border)
        .p(16.0)
        .test_id("stress-text")
        .child(text_page());

    col()
        .full()
        .p(16.0)
        .gap(12.0)
        .bg(t.background)
        .color(t.foreground)
        .child(header)
        .child(row().grow(1.0).w_full().gap(12.0).items_stretch().child(list).child(cards).child(page))
}

fn list_row(i: usize, t: Theme) -> Element {
    let hover = t.accent.fade(0.6);
    let status = match i % 4 {
        0 => badge("Bezahlt", t.success),
        1 => badge("Offen", t.warning),
        2 => badge_secondary("Versandt"),
        _ => badge_destructive("Storniert"),
    };
    row()
        .h(36.0)
        .w_full()
        .px(12.0)
        .gap(10.0)
        .items_center()
        .bg(if i.is_multiple_of(2) { Color::TRANSPARENT } else { t.muted.fade(0.25) })
        .border_b(HAIRLINE, t.border.fade(0.5))
        .hover(move |v| v.bg(hover))
        .child(text(format!("#{:05}", i + 1)).mono().font_size(11.5).color(t.muted_foreground).w(60.0))
        .child(text(NAMES[i % NAMES.len()]).font_size(13.0).medium().grow(1.0).nowrap())
        .child(status)
        .child(text(format!("{:.2} €", ((i * 7919) % 250_000) as f32 / 100.0)).font_size(12.5).tabular().w(84.0))
}

fn card(i: usize, t: Theme) -> Element {
    let load = ((i * 37) % 92 + 8) as f32 / 100.0;
    col()
        .p(12.0)
        .gap(8.0)
        .bg(t.card)
        .squircle(t.radius_md())
        .hairline(t.border)
        .shadows(t.shadow_xs())
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(div().size(8.0, 8.0).rounded_full().bg(t.chart[i % t.chart.len()]))
                .child(text(format!("Knoten #{i:03}")).font_size(12.5).semibold().nowrap())
                .child(spacer())
                .child(badge(if i.is_multiple_of(3) { "Warm" } else { "Aktiv" }, t.primary)),
        )
        .child(caption(LOREM[i % LOREM.len()]))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .child(caption(format!("CPU {:.1}%", 4.0 + (i % 19) as f32 * 0.3)))
                .child(spacer())
                .child(text(format!("{:.0}%", load * 100.0)).mono().font_size(11.0).tabular()),
        )
        .child(progress(load))
}

fn text_page() -> Element {
    let mut page = col().w_full().gap(10.0).child(title("Typografie unter Last"));
    for section in 0..8 {
        page = page.child(heading(format!("Abschnitt {}", section + 1)));
        for p in 0..5 {
            let a = LOREM[(section + p) % LOREM.len()];
            let b = LOREM[(section * 3 + p + 1) % LOREM.len()];
            page = page.child(body(format!("{a} {b}")));
        }
        page = page.child(code_inline(format!("frame_{section}: build → layout → paint → submit")));
    }
    page
}
