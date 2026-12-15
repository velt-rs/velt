//! Design-System: semantische Farb-Tokens mit **denselben Namen wie shadcn/ui**
//! (`background`, `foreground`, `primary`, `muted`, `accent`, `border`, `ring` …),
//! fertige Farbschemata (neutral, zinc, slate, stone, gray, velt) in Hell/Dunkel,
//! Import von shadcn-Themes als CSS und Live-Neuladen einer Theme-Datei.
//!
//! Theme-Wechsel werden animiert: alle Tokens mischen weich in OKLab.
//!
//! ```ignore
//! set_theme(Theme::zinc(true).with_primary("violet").with_radius(12.0));
//! set_theme(Theme::from_css(include_str!("theme.css"), true)?);   // shadcn-Theme 1:1
//! ```

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime};
use velt_core::{Animated, Color, Point, Spring};

use crate::style::Shadow;

/// Alle Farb-Tokens eines Themes – ein Makro, damit Mischen, CSS-Import und Doku
/// garantiert dieselbe Liste benutzen.
macro_rules! for_each_color {
    ($m:ident) => {
        $m! {
            background, foreground, card, card_foreground, popover, popover_foreground,
            primary, primary_foreground, secondary, secondary_foreground, muted, muted_foreground,
            accent, accent_foreground, destructive, destructive_foreground, border, input, ring,
            sidebar, sidebar_foreground, sidebar_primary, sidebar_primary_foreground, sidebar_accent,
            sidebar_accent_foreground, sidebar_border, sidebar_ring,
            success, success_foreground, warning, warning_foreground, info, info_foreground,
            shadow, overlay, glass
        }
    };
}

macro_rules! token_list {
    ($($f:ident),*) => {
        &[$(stringify!($f),)* "chart_1", "chart_2", "chart_3", "chart_4", "chart_5"]
    };
}

/// Alle Farb-Tokens (Feldnamen in snake_case).
const TOKEN_NAMES: &[&str] = for_each_color!(token_list);
const CHART_NAMES: [&str; 5] = ["chart_1", "chart_2", "chart_3", "chart_4", "chart_5"];

/// `name` (kebab- oder snake_case) bezeichnet das Token `field` (snake_case) – ohne Allokation.
fn same_token(name: &str, field: &str) -> bool {
    name.len() == field.len() && name.bytes().zip(field.bytes()).all(|(a, b)| a == b || (a == b'-' && b == b'_'))
}

/// Feldname (snake_case) des Farb-Tokens `name` (kebab- oder snake_case), z. B. für `.tw("bg-…")`.
pub(crate) fn token_key(name: &str) -> Option<&'static str> {
    if same_token(name, "sidebar_background") {
        return Some("sidebar");
    }
    TOKEN_NAMES.iter().copied().find(|n| same_token(name, n))
}

/// Ein komplettes Theme. Feldnamen = shadcn-Variablen in snake_case
/// (`--muted-foreground` → `muted_foreground`), plus ein paar Velt-Extras
/// (`success`, `warning`, `info`, `shadow`, `overlay`, `glass`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    /// Kontinuierlicher Dunkel-Faktor (`0.0` = Hell, `1.0` = Dunkel) – verhindert harte Sprünge beim Überblenden.
    pub dark_t: f32,
    /// Grundradius in pt (shadcn `--radius`, Vorgabe 10 = 0.625rem).
    pub radius: f32,
    /// Farbton der Markenfarbe (für Verläufe, Avatare, Diagramme).
    pub hue: f32,
    /// Fensterhintergrund.
    pub background: Color,
    /// Normale Schrift.
    pub foreground: Color,
    pub card: Color,
    pub card_foreground: Color,
    /// Menüs, Popover, Tooltips.
    pub popover: Color,
    pub popover_foreground: Color,
    /// Hauptaktion (Primär-Button, Schalter an, Auswahl).
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    /// Ruhige Flächen (Tabs-Leiste, Skeleton, Code).
    pub muted: Color,
    /// Zweitrangige Schrift (Beschreibungen, Platzhalter).
    pub muted_foreground: Color,
    /// Hover-/Markierungsfläche (Menüeinträge, Ghost-Buttons).
    pub accent: Color,
    pub accent_foreground: Color,
    /// Gefährliche Aktionen, Fehler.
    pub destructive: Color,
    pub destructive_foreground: Color,
    pub border: Color,
    /// Rahmen von Eingabefeldern.
    pub input: Color,
    /// Fokus-Ring.
    pub ring: Color,
    /// Diagrammfarben `chart-1` … `chart-5`.
    pub chart: [Color; 5],
    pub sidebar: Color,
    pub sidebar_foreground: Color,
    pub sidebar_primary: Color,
    pub sidebar_primary_foreground: Color,
    pub sidebar_accent: Color,
    pub sidebar_accent_foreground: Color,
    pub sidebar_border: Color,
    pub sidebar_ring: Color,
    pub success: Color,
    pub success_foreground: Color,
    pub warning: Color,
    pub warning_foreground: Color,
    pub info: Color,
    pub info_foreground: Color,
    /// Schattenfarbe (Deckkraft regelt `shadow_strength`).
    pub shadow: Color,
    /// Abdunklung hinter Dialogen.
    pub overlay: Color,
    /// Tönung für Milchglas.
    pub glass: Color,
    /// Faktor für alle Schatten (dunkle Themes brauchen kräftigere Schatten).
    pub shadow_strength: f32,
}

/// Modus für Hell/Dunkel: folgt macOS/OS automatisch (`System`) oder fest `Light`/`Dark`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::System => "System",
            ThemeMode::Light => "Hell",
            ThemeMode::Dark => "Dunkel",
        }
    }
}

/// Grundfarbe eines shadcn-Schemas (Grautöne mit leichter Tönung).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BaseColor {
    Neutral,
    Zinc,
    Slate,
    Stone,
    Gray,
}

impl BaseColor {
    pub const ALL: [BaseColor; 5] =
        [BaseColor::Neutral, BaseColor::Zinc, BaseColor::Slate, BaseColor::Stone, BaseColor::Gray];

    pub fn name(self) -> &'static str {
        match self {
            BaseColor::Neutral => "neutral",
            BaseColor::Zinc => "zinc",
            BaseColor::Slate => "slate",
            BaseColor::Stone => "stone",
            BaseColor::Gray => "gray",
        }
    }

    /// (Farbton, Chroma-Faktor)
    fn tint(self) -> (f32, f32) {
        match self {
            BaseColor::Neutral => (0.0, 0.0),
            BaseColor::Zinc => (285.9, 0.75),
            BaseColor::Slate => (259.0, 2.9),
            BaseColor::Stone => (52.0, 0.7),
            BaseColor::Gray => (263.0, 2.0),
        }
    }
}

/// Tönung je Helligkeit: an den Enden fast grau, in der Mitte am kräftigsten.
fn tinted(l: f32, base: BaseColor) -> Color {
    let (h, k) = base.tint();
    let c = k * (0.0015 + 0.0125 * (1.0 - (2.0 * l - 1.0).abs()));
    Color::oklch(l, c, h)
}

fn white_a(a: f32) -> Color {
    Color::rgba(1.0, 1.0, 1.0, a)
}

/// Farbe aus der Tailwind-Palette, z. B. `palette("blue", 500)`.
pub fn palette(name: &str, shade: u16) -> Option<Color> {
    crate::tw_palette::PALETTE
        .iter()
        .find(|(n, s, ..)| *n == name && *s == shade)
        .map(|&(_, _, l, c, h)| Color::oklch(l, c, h))
}

impl Theme {
    /// shadcn/ui-Standard („neutral“) – exakt die Werte der shadcn-Vorlage.
    pub fn neutral(dark: bool) -> Theme {
        Theme::shadcn(BaseColor::Neutral, dark)
    }
    pub fn zinc(dark: bool) -> Theme {
        Theme::shadcn(BaseColor::Zinc, dark)
    }
    pub fn slate(dark: bool) -> Theme {
        Theme::shadcn(BaseColor::Slate, dark)
    }
    pub fn stone(dark: bool) -> Theme {
        Theme::shadcn(BaseColor::Stone, dark)
    }
    pub fn gray(dark: bool) -> Theme {
        Theme::shadcn(BaseColor::Gray, dark)
    }

    /// Schema nach shadcn-Bauart mit gewählter Grundfarbe.
    pub fn shadcn(base: BaseColor, dark: bool) -> Theme {
        let g = |l: f32| tinted(l, base);
        let chart_light = [
            Color::oklch(0.646, 0.222, 41.116),
            Color::oklch(0.6, 0.118, 184.704),
            Color::oklch(0.398, 0.07, 227.392),
            Color::oklch(0.828, 0.189, 84.429),
            Color::oklch(0.769, 0.188, 70.08),
        ];
        let chart_dark = [
            Color::oklch(0.488, 0.243, 264.376),
            Color::oklch(0.696, 0.17, 162.48),
            Color::oklch(0.769, 0.188, 70.08),
            Color::oklch(0.627, 0.265, 303.9),
            Color::oklch(0.645, 0.246, 16.439),
        ];
        if dark {
            Theme {
                dark: true,
                dark_t: 1.0,
                radius: 8.0,
                hue: 240.0,
                background: g(0.142),
                foreground: g(0.985),
                card: g(0.184),
                card_foreground: g(0.985),
                popover: g(0.205),
                popover_foreground: g(0.985),
                primary: g(0.985),
                primary_foreground: g(0.142),
                secondary: g(0.245),
                secondary_foreground: g(0.985),
                muted: g(0.245),
                muted_foreground: g(0.695),
                accent: g(0.255),
                accent_foreground: g(0.985),
                destructive: Color::oklch(0.637, 0.237, 25.331),
                destructive_foreground: Color::WHITE,
                border: white_a(0.10),
                input: white_a(0.16),
                ring: g(0.556),
                chart: chart_dark,
                sidebar: g(0.162),
                sidebar_foreground: g(0.985),
                sidebar_primary: Color::oklch(0.488, 0.243, 264.376),
                sidebar_primary_foreground: g(0.985),
                sidebar_accent: g(0.238),
                sidebar_accent_foreground: g(0.985),
                sidebar_border: white_a(0.09),
                sidebar_ring: g(0.556),
                success: Color::oklch(0.723, 0.219, 149.579),
                success_foreground: Color::oklch(0.145, 0.03, 150.0),
                warning: Color::oklch(0.795, 0.184, 86.047),
                warning_foreground: Color::oklch(0.18, 0.04, 80.0),
                info: Color::oklch(0.685, 0.169, 237.323),
                info_foreground: Color::oklch(0.15, 0.03, 240.0),
                shadow: Color::BLACK,
                overlay: Color::rgba(0.0, 0.0, 0.0, 0.62),
                glass: g(0.19).fade(0.72),
                shadow_strength: 2.5,
            }
        } else {
            Theme {
                dark: false,
                dark_t: 0.0,
                radius: 8.0,
                hue: 240.0,
                background: Color::WHITE,
                foreground: g(0.145),
                card: Color::WHITE,
                card_foreground: g(0.145),
                popover: Color::WHITE,
                popover_foreground: g(0.145),
                primary: g(0.205),
                primary_foreground: g(0.985),
                secondary: g(0.962),
                secondary_foreground: g(0.205),
                muted: g(0.955),
                muted_foreground: g(0.490),
                accent: g(0.952),
                accent_foreground: g(0.185),
                destructive: Color::oklch(0.577, 0.245, 27.325),
                destructive_foreground: Color::WHITE,
                border: g(0.905),
                input: g(0.875),
                ring: g(0.62),
                chart: chart_light,
                sidebar: g(0.978),
                sidebar_foreground: g(0.145),
                sidebar_primary: g(0.205),
                sidebar_primary_foreground: g(0.985),
                sidebar_accent: g(0.935),
                sidebar_accent_foreground: g(0.185),
                sidebar_border: g(0.910),
                sidebar_ring: g(0.62),
                success: Color::oklch(0.595, 0.185, 149.214),
                success_foreground: Color::WHITE,
                warning: Color::oklch(0.640, 0.178, 58.318),
                warning_foreground: Color::WHITE,
                info: Color::oklch(0.555, 0.165, 241.966),
                info_foreground: Color::WHITE,
                shadow: Color::BLACK,
                overlay: Color::rgba(0.05, 0.06, 0.09, 0.34),
                glass: Color::rgba(1.0, 1.0, 1.0, 0.78),
                shadow_strength: 1.0,
            }
        }
    }

    /// Der Velt-Look: leicht getönte Flächen, kräftige Markenfarbe (Farbton `hue`).
    pub fn velt(dark: bool, hue: f32) -> Theme {
        let h = hue;
        let mut t = Theme::shadcn(BaseColor::Neutral, dark);
        t.hue = h;
        t.radius = 10.0;
        if dark {
            t.background = Color::oklch(0.165, 0.008, h);
            t.foreground = Color::oklch(0.965, 0.004, h);
            t.card = Color::oklch(0.215, 0.010, h);
            t.card_foreground = t.foreground;
            t.popover = Color::oklch(0.235, 0.011, h);
            t.popover_foreground = t.foreground;
            t.primary = Color::oklch(0.63, 0.20, h);
            t.primary_foreground = Color::WHITE;
            t.secondary = Color::oklch(0.255, 0.011, h);
            t.secondary_foreground = t.foreground;
            t.muted = Color::oklch(0.255, 0.011, h);
            t.muted_foreground = Color::oklch(0.72, 0.013, h);
            t.accent = Color::oklch(0.29, 0.013, h);
            t.accent_foreground = t.foreground;
            t.border = white_a(0.085);
            t.input = white_a(0.15);
            t.ring = Color::oklch(0.63, 0.20, h);
            t.sidebar = Color::oklch(0.185, 0.009, h);
            t.sidebar_foreground = t.foreground;
            t.sidebar_primary = t.primary;
            t.sidebar_accent = Color::oklch(0.255, 0.011, h);
            t.sidebar_border = white_a(0.07);
            t.sidebar_ring = t.ring;
            t.glass = Color::oklcha(0.22, 0.012, h, 0.55);
            t.overlay = Color::rgba(0.02, 0.02, 0.04, 0.42);
            t.shadow_strength = 2.6;
        } else {
            t.background = Color::oklch(0.982, 0.004, h);
            t.foreground = Color::oklch(0.21, 0.012, h);
            t.card = Color::WHITE;
            t.card_foreground = t.foreground;
            t.popover = Color::WHITE;
            t.popover_foreground = t.foreground;
            t.primary = Color::oklch(0.57, 0.21, h);
            t.primary_foreground = Color::WHITE;
            t.secondary = Color::oklch(0.965, 0.006, h);
            t.secondary_foreground = t.foreground;
            t.muted = Color::oklch(0.955, 0.007, h);
            t.muted_foreground = Color::oklch(0.5, 0.014, h);
            t.accent = Color::oklch(0.945, 0.01, h);
            t.accent_foreground = t.foreground;
            t.border = Color::rgba(0.0, 0.0, 0.0, 0.085);
            t.input = Color::rgba(0.0, 0.0, 0.0, 0.14);
            t.ring = Color::oklch(0.57, 0.21, h);
            t.sidebar = Color::oklch(0.962, 0.006, h);
            t.sidebar_foreground = t.foreground;
            t.sidebar_primary = t.primary;
            t.sidebar_accent = Color::oklch(0.93, 0.01, h);
            t.sidebar_border = Color::rgba(0.0, 0.0, 0.0, 0.07);
            t.sidebar_ring = t.ring;
            t.glass = Color::rgba(1.0, 1.0, 1.0, 0.62);
            t.overlay = Color::rgba(0.05, 0.05, 0.08, 0.22);
            t.shadow_strength = 1.4;
        }
        t
    }

    /// Kurzform für den Velt-Look (dunkel).
    pub fn dark(hue: f32) -> Theme {
        Theme::velt(true, hue)
    }

    /// Kurzform für den Velt-Look (hell).
    pub fn light(hue: f32) -> Theme {
        Theme::velt(false, hue)
    }

    /// Markenfarbe aus der Tailwind-Palette: `"blue"`, `"violet"`, `"rose"`, `"green"`,
    /// `"orange"` … (hell: Stufe 600, dunkel: Stufe 500). Unbekannte Namen ändern nichts.
    pub fn with_primary(mut self, name: &str) -> Theme {
        let shade = if self.dark { 500 } else { 600 };
        let Some(c) = palette(name, shade) else { return self };
        let light_fg = matches!(name, "yellow" | "amber" | "lime");
        self.primary = c;
        self.primary_foreground = if light_fg {
            Color::oklch(0.2, 0.03, c.to_oklch()[2])
        } else {
            Color::oklch(0.985, 0.01, c.to_oklch()[2])
        };
        self.ring = c;
        self.sidebar_primary = c;
        self.sidebar_primary_foreground = self.primary_foreground;
        self.sidebar_ring = c;
        self.hue = c.to_oklch()[2];
        self
    }

    /// Markenfarbe aus einem Farbton (OKLCH-Grad).
    pub fn with_hue(mut self, hue: f32) -> Theme {
        let c = if self.dark { Color::oklch(0.63, 0.20, hue) } else { Color::oklch(0.57, 0.21, hue) };
        self.primary = c;
        self.primary_foreground = Color::WHITE;
        self.ring = c;
        self.sidebar_primary = c;
        self.sidebar_ring = c;
        self.hue = hue;
        self
    }

    pub fn with_radius(mut self, r: f32) -> Theme {
        self.radius = r.max(0.0);
        self
    }

    /// Kompatibilität: gleiche Grundfarbe, anderer Farbton.
    pub fn with_accent(self, hue: f32) -> Theme {
        self.with_hue(hue)
    }

    // --- Radien wie shadcn (`rounded-sm` … `rounded-xl`) ---------------------------

    pub fn radius_sm(&self) -> f32 {
        (self.radius - 4.0).max(0.0)
    }
    pub fn radius_md(&self) -> f32 {
        (self.radius - 2.0).max(0.0)
    }
    pub fn radius_lg(&self) -> f32 {
        self.radius
    }
    pub fn radius_xl(&self) -> f32 {
        self.radius + 4.0
    }

    // --- Stufenlose Hilfs-Tokens (kein Sprung bei Hell ↔ Dunkel) ------------------

    /// Hintergrund für Outline-Buttons & Selects (fließend zwischen `background` und `card`).
    pub fn surface_control(&self) -> Color {
        self.background.mix(self.card, self.dark_t)
    }

    /// Hintergrund für Textfelder (leicht abgesetzt im Dunkeln, reinweiß im Hellen).
    pub fn surface_input(&self) -> Color {
        self.background.mix(self.card.darken(0.015), self.dark_t)
    }

    /// Aktive Pille in Tabs / Segmented-Controls (fließend ohne Sprung).
    pub fn surface_pill(&self) -> Color {
        self.background.mix(self.card.lighten(0.045), self.dark_t)
    }

    /// Spur eines ausgeschalteten Switch-Toggles.
    pub fn switch_track(&self) -> Color {
        self.border.darken(0.075).mix(white_a(0.18), self.dark_t)
    }

    /// Kante für schwebende Flächen (Modals, Popovers, Command-Palette, Toasts).
    pub fn elevated_border(&self) -> Color {
        self.border.darken(0.03).mix(white_a(0.145), self.dark_t)
    }

    /// Hover-Hintergrund für Secondary-Buttons (dunkler im Hellen, heller im Dunkeln).
    pub fn secondary_hover(&self) -> Color {
        self.secondary.darken(0.045).mix(self.secondary.lighten(0.055), self.dark_t)
    }

    /// Hover-Rahmen für Eingabefelder.
    pub fn input_hover(&self) -> Color {
        self.input.darken(0.10).mix(self.input.lighten(0.12), self.dark_t)
    }

    // --- Schatten (Tailwind-Werte, im Dunkeln kräftiger, fließend überblendet) ----

    fn sh(&self, alpha: f32, y: f32, blur: f32, spread: f32) -> Shadow {
        Shadow::new(self.shadow.fade((alpha * self.shadow_strength).min(1.0)), 0.0, y, blur, spread)
    }

    pub fn shadow_2xs(&self) -> [Shadow; 2] {
        let light_k = (1.0 - self.dark_t).clamp(0.0, 1.0);
        if light_k < 0.01 {
            [Shadow::NONE, Shadow::NONE]
        } else {
            [self.sh(0.05 * light_k, 1.0, 0.0, 0.0), Shadow::NONE]
        }
    }
    pub fn shadow_xs(&self) -> [Shadow; 2] {
        let light_k = (1.0 - self.dark_t).clamp(0.0, 1.0);
        if light_k < 0.01 {
            [Shadow::NONE, Shadow::NONE]
        } else {
            [self.sh(0.055 * light_k, 1.0, 2.5, 0.0), Shadow::NONE]
        }
    }
    pub fn shadow_sm(&self) -> [Shadow; 2] {
        [self.sh(0.085, 1.0, 3.0, 0.0), self.sh(0.06, 1.0, 2.0, -1.0)]
    }
    pub fn shadow_md(&self) -> [Shadow; 2] {
        [self.sh(0.095, 4.0, 8.0, -1.0), self.sh(0.065, 2.0, 4.0, -2.0)]
    }
    pub fn shadow_lg(&self) -> [Shadow; 2] {
        [self.sh(0.12, 10.0, 22.0, -4.0), self.sh(0.07, 4.0, 8.0, -3.0)]
    }
    pub fn shadow_xl(&self) -> [Shadow; 2] {
        [self.sh(0.14, 18.0, 32.0, -6.0), self.sh(0.08, 6.0, 12.0, -4.0)]
    }
    pub fn shadow_2xl(&self) -> [Shadow; 2] {
        [self.sh(0.18, 22.0, 48.0, -10.0), self.sh(0.09, 6.0, 16.0, -4.0)]
    }

    /// Fokus-Ring wie shadcn (`ring-[3px] ring-ring/50`).
    pub fn focus_ring(&self) -> Shadow {
        Shadow { color: self.ring.fade(0.5), offset: Point::ZERO, blur: 0.0, spread: 3.0 }
    }

    /// Weich zwischen zwei Themes mischen (OKLab, vormultipliziert – ohne harte Sprünge).
    pub fn lerp(&self, o: &Theme, t: f32) -> Theme {
        let mut out = if t < 0.5 { *self } else { *o };
        macro_rules! mix_all {
            ($($f:ident),*) => { $( out.$f = self.$f.mix(o.$f, t); )* };
        }
        for_each_color!(mix_all);
        for i in 0..5 {
            out.chart[i] = self.chart[i].mix(o.chart[i], t);
        }
        out.dark_t = self.dark_t + (o.dark_t - self.dark_t) * t;
        out.radius = self.radius + (o.radius - self.radius) * t;
        out.hue = self.hue + (o.hue - self.hue) * t;
        out.shadow_strength = self.shadow_strength + (o.shadow_strength - self.shadow_strength) * t;
        out
    }

    /// Farb-Token per Name: shadcn-Schreibweise (`"muted-foreground"`, `"chart-2"`) oder Feldname
    /// (`"muted_foreground"`, wie [`Theme::token_names`] sie liefert) – beides geht.
    pub fn token(&self, name: &str) -> Option<Color> {
        macro_rules! find {
            ($($f:ident),*) => { $( if same_token(name, stringify!($f)) { return Some(self.$f); } )* };
        }
        for_each_color!(find);
        if same_token(name, "sidebar_background") {
            return Some(self.sidebar);
        }
        CHART_NAMES.iter().position(|c| same_token(name, c)).map(|i| self.chart[i])
    }

    fn set_token(&mut self, name: &str, c: Color) -> bool {
        macro_rules! set {
            ($($f:ident),*) => { $( if same_token(name, stringify!($f)) { self.$f = c; return true; } )* };
        }
        for_each_color!(set);
        if same_token(name, "sidebar_background") {
            self.sidebar = c;
            return true;
        }
        match CHART_NAMES.iter().position(|n| same_token(name, n)) {
            Some(i) => {
                self.chart[i] = c;
                true
            }
            None => false,
        }
    }

    /// Namen aller Farb-Tokens als Feldnamen in snake_case (`muted_foreground`, `chart_1` …) –
    /// für Doku, Inspector, KI. [`Theme::token`] und die Tailwind-Farbklassen (`bg-muted-foreground`)
    /// nehmen jeden davon, auch in shadcn-Schreibweise mit Bindestrich.
    pub fn token_names() -> Vec<&'static str> {
        TOKEN_NAMES.to_vec()
    }

    /// shadcn-Theme aus CSS übernehmen – so wie es ui.shadcn.com/themes, tweakcn & Co.
    /// ausgeben: `:root { --primary: oklch(…); … } .dark { … }`. Versteht `oklch()`,
    /// `hsl()`, nackte HSL-Tripel (shadcn v3: `222.2 84% 4.9%`), `#hex`, `rgb()` und
    /// `--radius` in rem/px. Fehlende Variablen kommen aus dem neutralen Schema.
    pub fn from_css(css: &str, dark: bool) -> Result<Theme, String> {
        let blocks = css_blocks(css);
        if blocks.is_empty() {
            return Err("keine CSS-Variablen gefunden (erwartet :root { --background: … })".into());
        }
        let has_dark = blocks.iter().any(|(sel, _)| sel.contains("dark"));
        let mut t = Theme::neutral(dark);
        let mut seen = 0;
        let mut errors = Vec::new();
        for (sel, vars) in &blocks {
            let is_dark = sel.contains("dark");
            let applies = if is_dark { dark } else { !dark || !has_dark || sel.contains(":root") };
            if !applies {
                continue;
            }
            for (name, value) in vars {
                if name == "radius" {
                    if let Some(px) = parse_length(value) {
                        t.radius = px;
                    }
                    continue;
                }
                if t.token(name).is_none() {
                    continue;
                }
                match parse_css_color(value) {
                    Some(c) => {
                        t.set_token(name, c);
                        seen += 1;
                    }
                    None => errors.push(format!("--{name}: {value}")),
                }
            }
        }
        if seen == 0 {
            return Err(if errors.is_empty() {
                "keine bekannten Farb-Variablen gefunden".into()
            } else {
                format!("Farben nicht lesbar: {}", errors.join(", "))
            });
        }
        t.dark = dark;
        t.dark_t = if dark { 1.0 } else { 0.0 };
        t.shadow_strength = if dark { 2.5 } else { 1.0 };
        t.hue = t.primary.to_oklch()[2];
        Ok(t)
    }
}

// ------------------------------------------------------------------ CSS-Parser

fn css_blocks(css: &str) -> Vec<(String, Vec<(String, String)>)> {
    css_blocks_depth(css, 0)
}

fn css_blocks_depth(css: &str, recursion: usize) -> Vec<(String, Vec<(String, String)>)> {
    let mut out = Vec::new();
    if recursion > 16 {
        return out;
    }
    // Kommentare entfernen.
    let mut src = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        src.push_str(&rest[..i]);
        match rest[i..].find("*/") {
            Some(j) => rest = &rest[i + j + 2..],
            None => {
                rest = "";
                break;
            }
        }
    }
    src.push_str(rest);

    let mut selector_start = 0;
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let selector = src[selector_start..i].trim().to_string();
            // Innersten Block bis zur passenden Klammer lesen (verschachtelte @media o. Ä. flach).
            let mut brace_depth = 1;
            let mut j = i + 1;
            while j < bytes.len() && brace_depth > 0 {
                match bytes[j] {
                    b'{' => brace_depth += 1,
                    b'}' => brace_depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            // Nur eine wirklich vorhandene Schlussklammer abschneiden – bei abgeschnittener
            // Eingabe kann `j` sonst mitten in einem Mehrbyte-Zeichen liegen (Panic).
            let closed = j > i + 1 && bytes.get(j - 1) == Some(&b'}');
            let end = if closed { j - 1 } else { j };
            let body = &src[i + 1..end];
            if body.contains('{') {
                // z. B. @media (prefers-color-scheme: dark) { :root { … } }
                for (sel, vars) in css_blocks_depth(body, recursion + 1) {
                    let s = if selector.contains("dark") { format!("{sel} dark") } else { sel };
                    out.push((s, vars));
                }
            } else {
                let mut vars = Vec::new();
                for decl in body.split(';') {
                    let decl = decl.trim();
                    if let Some(d) = decl.strip_prefix("--")
                        && let Some((k, v)) = d.split_once(':')
                    {
                        vars.push((k.trim().to_string(), v.trim().to_string()));
                    }
                }
                if !vars.is_empty() {
                    out.push((selector, vars));
                }
            }
            i = j;
            selector_start = j;
            continue;
        }
        if bytes[i] == b'}' {
            selector_start = i + 1;
        }
        i += 1;
    }
    out
}

fn parse_length(v: &str) -> Option<f32> {
    let v = v.trim();
    if let Some(n) = v.strip_suffix("rem") {
        return n.trim().parse::<f32>().ok().map(|x| x * 16.0);
    }
    if let Some(n) = v.strip_suffix("px") {
        return n.trim().parse::<f32>().ok();
    }
    v.parse::<f32>().ok()
}

fn num(s: &str) -> Option<f32> {
    let s = s.trim();
    if s == "none" {
        return Some(0.0);
    }
    if let Some(p) = s.strip_suffix('%') {
        return p.trim().parse::<f32>().ok().map(|x| x / 100.0);
    }
    if let Some(d) = s.strip_suffix("deg") {
        return d.trim().parse::<f32>().ok();
    }
    s.parse::<f32>().ok()
}

/// Liest eine CSS-Farbe: `oklch(0.7 0.1 250 / 50%)`, `hsl(…)`, `222 47% 11%`,
/// `#7c5cff`, `rgb(…)`, `white`, `black`, `transparent`.
pub fn parse_css_color(v: &str) -> Option<Color> {
    let v = v.trim().trim_end_matches("!important").trim();
    match v {
        "white" => return Some(Color::WHITE),
        "black" => return Some(Color::BLACK),
        "transparent" => return Some(Color::TRANSPARENT),
        _ => {}
    }
    if let Some(hex) = v.strip_prefix('#') {
        let h = hex.trim();
        let expand = |s: &str| s.chars().flat_map(|c| [c, c]).collect::<String>();
        let full = match h.len() {
            3 | 4 => expand(h),
            6 | 8 => h.to_string(),
            _ => return None,
        };
        let n = u32::from_str_radix(&full, 16).ok()?;
        return Some(if full.len() == 8 { Color::hexa(n) } else { Color::hex(n) });
    }
    let (func, args) = match v.find('(') {
        Some(i) if v.ends_with(')') => (v[..i].trim().to_ascii_lowercase(), &v[i + 1..v.len() - 1]),
        _ => (String::new(), v),
    };
    let (main, alpha) = match args.split_once('/') {
        Some((m, a)) => (m, num(a)),
        None => (args, None),
    };
    let parts: Vec<&str> = main.split(|c: char| c == ',' || c.is_whitespace()).filter(|s| !s.is_empty()).collect();
    if parts.len() < 3 {
        return None;
    }
    let a = alpha.or_else(|| parts.get(3).and_then(|s| num(s))).unwrap_or(1.0);
    match func.as_str() {
        "oklch" => {
            let l = num(parts[0])?;
            let l = if l > 1.0 { l / 100.0 } else { l };
            let c = num(parts[1])?;
            let h = num(parts[2])?;
            Some(Color::oklcha(l, c, h, a))
        }
        "rgb" | "rgba" => {
            let ch = |s: &str| -> Option<f32> {
                if s.ends_with('%') { num(s) } else { s.parse::<f32>().ok().map(|x| x / 255.0) }
            };
            Some(Color::rgba(ch(parts[0])?, ch(parts[1])?, ch(parts[2])?, a))
        }
        // hsl() und nackte shadcn-v3-Tripel `222.2 84% 4.9%`
        "hsl" | "hsla" | "" => {
            let h = num(parts[0])?;
            let s = num(parts[1])?;
            let l = num(parts[2])?;
            Some(hsl(h, s, l, a))
        }
        _ => None,
    }
}

fn hsl(h: f32, s: f32, l: f32, a: f32) -> Color {
    let h = h.rem_euclid(360.0) / 360.0;
    if s <= 0.0 {
        return Color::rgba(l, l, l, a);
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f32| {
        t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    Color::rgba(f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0), a)
}

// ------------------------------------------------------------------ Globaler Zustand

type Recipe = Rc<dyn Fn(bool) -> Theme>;

struct ThemeState {
    from: Theme,
    to: Theme,
    t: Animated<f32>,
    current: Theme,
    mode: ThemeMode,
    system_dark: bool,
    base: BaseColor,
    recipe: Option<Recipe>,
    watch: Option<Watch>,
    /// Steigt bei jeder Änderung von `current` – Fenster bauen neu, wenn sich der Stand seit ihrem
    /// letzten Build geändert hat (auch wenn ein anderes Fenster die Überblendung getrieben hat).
    revision: u64,
    /// Welches Fenster die Überblendung treibt und wann zuletzt (mehrere Fenster: sonst liefe sie
    /// je Fenster einmal pro Frame, also doppelt so schnell).
    driver: Option<(u32, Instant)>,
}

/// Übernimmt ein anderes Fenster die Überblendung, wenn der Treiber so lange keinen Frame hatte
/// (geschlossen, versteckt, verdeckt).
const DRIVER_TIMEOUT: Duration = Duration::from_millis(100);

struct Watch {
    path: PathBuf,
    modified: Option<SystemTime>,
    next_check: Instant,
    last_error: Option<String>,
}

thread_local! {
    static THEME: RefCell<ThemeState> = RefCell::new(ThemeState {
        from: Theme::zinc(true),
        to: Theme::zinc(true),
        // Kritisch gedämpfte Feder: seidige OKLab-Überblendung ohne Überschwinger.
        t: Animated::new(1.0, Spring::new(0.26, 1.0)),
        current: Theme::zinc(true),
        mode: ThemeMode::System,
        system_dark: true,
        base: BaseColor::Zinc,
        recipe: None,
        watch: std::env::var_os("VELT_THEME_FILE").map(|p| Watch {
            path: PathBuf::from(p),
            modified: None,
            next_check: Instant::now(),
            last_error: None,
        }),
        revision: 0,
        driver: None,
    });
}

/// Stand des aktuellen Themes (steigt bei jeder Änderung, auch während der Überblendung).
pub(crate) fn revision() -> u64 {
    THEME.with(|t| t.borrow().revision)
}

fn build_theme_for(s: &ThemeState, dark: bool) -> Theme {
    match &s.recipe {
        Some(r) => r(dark),
        None => Theme::shadcn(s.base, dark),
    }
}

fn resolve_dark(mode: ThemeMode, system_dark: bool) -> bool {
    match mode {
        ThemeMode::System => system_dark,
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
    }
}

/// Aktuelles (ggf. gerade überblendendes) Theme.
#[inline]
pub fn theme() -> Theme {
    THEME.with(|t| t.borrow().current)
}

/// Theme wechseln – weich animiert in OKLab (bei aktiviertem `reduce_motion` sofort).
pub fn set_theme(new: Theme) {
    if crate::ui::window_metrics().reduce_motion {
        set_theme_instant(new);
        return;
    }
    THEME.with(|t| {
        let mut s = t.borrow_mut();
        if s.to == new {
            return;
        }
        s.from = s.current;
        s.to = new;
        s.t.snap_to(0.0);
        s.t.set_target(1.0);
    });
    velt_core::mark_dirty();
}

/// Theme ohne Animation setzen (z. B. beim Start).
pub fn set_theme_instant(new: Theme) {
    THEME.with(|t| {
        let mut s = t.borrow_mut();
        s.from = new;
        s.to = new;
        s.current = new;
        s.revision += 1;
        s.t.snap_to(1.0);
    });
    velt_core::mark_dirty();
}

/// Ziel-Theme (nach Ende der Überblendung).
pub fn target_theme() -> Theme {
    THEME.with(|t| t.borrow().to)
}

/// Aktiver Hell/Dunkel-Modus (`System`, `Light` oder `Dark`).
pub fn theme_mode() -> ThemeMode {
    THEME.with(|t| t.borrow().mode)
}

/// Aktive Grundfarbe (`Zinc`, `Neutral`, `Slate`, `Stone`, `Gray`).
pub fn base_color() -> BaseColor {
    THEME.with(|t| t.borrow().base)
}

/// Grundfarbe wechseln (behält `ThemeMode::System/Light/Dark` bei und blendet weich über).
pub fn set_base_color(base: BaseColor) {
    let next = THEME.with(|t| {
        let mut s = t.borrow_mut();
        s.base = base;
        s.recipe = None;
        let dark = resolve_dark(s.mode, s.system_dark);
        Theme::shadcn(base, dark)
    });
    set_theme(next);
}

/// Modus auf `System` (macOS-Synchronisation), `Light` oder `Dark` setzen – seidig animiert.
pub fn set_theme_mode(mode: ThemeMode) {
    let next = THEME.with(|t| {
        let mut s = t.borrow_mut();
        s.mode = mode;
        let dark = resolve_dark(mode, s.system_dark);
        build_theme_for(&s, dark)
    });
    set_theme(next);
}

/// Vom Betriebssystem gemeldetes Erscheinungsbild aktualisieren (bei `ThemeMode::System` animiert).
pub fn set_system_dark(dark: bool) {
    let next = THEME.with(|t| {
        let mut s = t.borrow_mut();
        s.system_dark = dark;
        if s.mode == ThemeMode::System { Some(build_theme_for(&s, dark)) } else { None }
    });
    if let Some(th) = next {
        set_theme(th);
    }
}

/// Wie [`set_system_dark`], aber ohne Animation (für den App-Start vor Frame 1).
pub fn set_system_dark_instant(dark: bool) {
    let next = THEME.with(|t| {
        let mut s = t.borrow_mut();
        s.system_dark = dark;
        if s.mode == ThemeMode::System { Some(build_theme_for(&s, dark)) } else { None }
    });
    if let Some(th) = next {
        set_theme_instant(th);
    }
}

/// Rezept für Hell/Dunkel: `set_dark`, `set_theme_mode` und macOS-Systemwechsel bauen das Theme damit neu.
///
/// ```ignore
/// set_theme_recipe(|dark| Theme::zinc(dark).with_primary("blue"));
/// set_theme_mode(ThemeMode::System);
/// ```
pub fn set_theme_recipe(f: impl Fn(bool) -> Theme + 'static) {
    let recipe: Recipe = Rc::new(f);
    let next = THEME.with(|t| {
        let mut s = t.borrow_mut();
        s.recipe = Some(recipe.clone());
        let dark = resolve_dark(s.mode, s.system_dark);
        recipe(dark)
    });
    set_theme(next);
}

/// Dunkel- oder Hellmodus explizit setzen (`ThemeMode::Dark` / `ThemeMode::Light`).
pub fn set_dark(dark: bool) {
    set_theme_mode(if dark { ThemeMode::Dark } else { ThemeMode::Light });
}

pub fn is_dark() -> bool {
    target_theme().dark
}

/// Theme-Datei (shadcn-CSS) beobachten und bei jeder Änderung neu laden.
/// Automatisch aktiv mit der Umgebungsvariable `VELT_THEME_FILE=theme.css`.
pub fn watch_theme_file(path: impl Into<PathBuf>) {
    THEME.with(|t| {
        t.borrow_mut().watch =
            Some(Watch { path: path.into(), modified: None, next_check: Instant::now(), last_error: None });
    });
    crate::ui::request_frame();
}

/// Letzter Fehler beim Laden der Theme-Datei (für Inspector/Konsole).
pub fn theme_file_error() -> Option<String> {
    THEME.with(|t| t.borrow().watch.as_ref().and_then(|w| w.last_error.clone()))
}

/// Prüft die beobachtete Theme-Datei. Rückgabe: nächster Prüfzeitpunkt.
pub(crate) fn poll_theme_file(now: Instant) -> Option<Instant> {
    let (path, due, known) = THEME.with(|t| {
        let s = t.borrow();
        s.watch.as_ref().map(|w| (w.path.clone(), w.next_check <= now, w.modified))
    })?;
    if !due {
        return THEME.with(|t| t.borrow().watch.as_ref().map(|w| w.next_check));
    }
    let next = now + Duration::from_millis(400);
    let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let changed = modified.is_some() && modified != known;
    let mut result: Option<Result<String, String>> = None;
    if changed {
        result = Some(std::fs::read_to_string(&path).map_err(|e| e.to_string()));
    }
    THEME.with(|t| {
        let mut s = t.borrow_mut();
        if let Some(w) = &mut s.watch {
            w.next_check = next;
            if changed {
                w.modified = modified;
            }
        }
    });
    if let Some(r) = result {
        match r {
            Ok(css) => {
                let css: Rc<str> = Rc::from(css.as_str());
                match Theme::from_css(&css, is_dark()) {
                    Ok(th) => {
                        let recipe_css = css.clone();
                        THEME.with(|t| {
                            let mut s = t.borrow_mut();
                            s.recipe = Some(Rc::new(move |d| {
                                Theme::from_css(&recipe_css, d).unwrap_or_else(|_| Theme::neutral(d))
                            }));
                            if let Some(w) = &mut s.watch {
                                w.last_error = None;
                            }
                        });
                        set_theme(th);
                        eprintln!("velt: Theme neu geladen ({})", path.display());
                    }
                    Err(e) => {
                        eprintln!("velt: Theme-Datei {}: {e}", path.display());
                        THEME.with(|t| {
                            if let Some(w) = &mut t.borrow_mut().watch {
                                w.last_error = Some(e);
                            }
                        });
                    }
                }
            }
            Err(e) => eprintln!("velt: Theme-Datei {} nicht lesbar: {e}", path.display()),
        }
    }
    Some(next)
}

/// Ein Frame Theme-Animation im Fenster `window`. `true` = läuft noch.
///
/// Mehrere Fenster: nur eines (der Treiber) rechnet die Feder weiter, die anderen zeichnen den
/// jeweils aktuellen Stand. Hat der Treiber [`DRIVER_TIMEOUT`] lang keinen Frame, übernimmt das
/// nächste Fenster.
pub(crate) fn step_theme(dt: f32, window: u32, now: Instant) -> bool {
    THEME.with(|t| {
        let mut s = t.borrow_mut();
        if !s.t.is_animating() {
            s.driver = None;
            return false;
        }
        if let Some((w, at)) = s.driver
            && w != window
            && now.saturating_duration_since(at) < DRIVER_TIMEOUT
        {
            return true;
        }
        s.driver = Some((window, now));
        let moving = s.t.step(dt);
        let k = s.t.value().clamp(0.0, 1.0);
        s.current = s.from.lerp(&s.to, k);
        if !moving {
            s.current = s.to;
        }
        s.revision += 1;
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_import_shadcn_v4_and_v3() {
        let css = r#"
            :root { --radius: 0.5rem; --primary: oklch(0.205 0 0); --background: oklch(1 0 0); }
            .dark { --primary: oklch(0.922 0 0); --background: oklch(0.145 0 0); }
        "#;
        let light = Theme::from_css(css, false).unwrap();
        let dark = Theme::from_css(css, true).unwrap();
        assert_eq!(light.radius, 8.0);
        assert!(light.background.lightness() > 0.99);
        assert!(dark.background.lightness() < 0.2);
        assert!(dark.primary.lightness() > 0.9);
        // shadcn v3: nackte HSL-Tripel
        let v3 = ":root { --primary: 222.2 47.4% 11.2%; --destructive: 0 84.2% 60.2%; }";
        let t = Theme::from_css(v3, false).unwrap();
        assert!(t.primary.lightness() < 0.3);
        assert!(t.destructive.r > 0.8);
    }

    #[test]
    fn css_parser_survives_truncated_utf8_and_deep_nesting() {
        assert!(Theme::from_css("a{ü", false).is_err());
        let deep = format!("{}a{{x:1}}{}", "{".repeat(200_000), "}".repeat(200_000));
        let _ = Theme::from_css(&deep, false);
        let ok = ":root { --primary: oklch(0.5 0.1 200); }";
        assert!(Theme::from_css(ok, false).is_ok());
    }

    #[test]
    fn palette_and_tokens() {
        let blue = palette("blue", 500).unwrap();
        assert!(blue.b > blue.r);
        let t = Theme::zinc(true).with_primary("violet");
        assert_eq!(t.token("primary"), Some(t.primary));
        assert_eq!(t.token("muted-foreground"), Some(t.muted_foreground));
        assert!(Theme::token_names().contains(&"popover_foreground"));
    }

    #[test]
    fn token_namen_in_beiden_schreibweisen() {
        let t = Theme::zinc(false);
        for name in Theme::token_names() {
            let kebab = name.replace('_', "-");
            assert!(t.token(name).is_some(), "{name}");
            assert_eq!(t.token(&kebab), t.token(name), "{kebab}");
            assert_eq!(token_key(&kebab), Some(name));
        }
        assert_eq!(t.token("chart-3"), Some(t.chart[2]));
        assert_eq!(t.token("sidebar-background"), Some(t.sidebar));
        assert_eq!(t.token("primary-"), None);
        assert_eq!(t.token("nope"), None);
    }
}
