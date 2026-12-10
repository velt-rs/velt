//! Tailwind-Klassen (Tailwind v4 + shadcn/ui-Tokens) direkt auf jedem `Element`.
//!
//! ```ignore
//! row().tw("flex items-center justify-between gap-2 rounded-lg border bg-card px-4 py-3 shadow-sm hover:bg-accent")
//! ```
//!
//! Klassen-Strings werden **einmal** in eine kompakte Liste von Regeln geparst und danach im
//! Thread-Local-Cache gehalten: zuerst über Adresse + Länge (Literale haben eine feste Adresse;
//! ein Treffer kostet einen Vergleich des Inhalts, keine Allokation), sonst über den Inhalt.
//! Unbekannte Klassen meldet der Debug-Build einmal je Klasse im Log – mit Aufrufstelle und
//! Vorschlag.

use std::cell::RefCell;
use std::panic::Location;
use std::rc::Rc;
use velt_core::{Color, FxHashMap, Spring};
use velt_text::{FontFamily, TextAlign};

use crate::element::Element;
use crate::style::{Align, Direction, Effect, HAIRLINE, Justify, Length, TextTransform, Visual, sides};
use crate::theme::{Theme, palette, theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Base,
    Hover,
    Active,
    Focus,
    GroupHover,
    Disabled,
}

#[derive(Clone, Debug)]
enum ColorRef {
    Solid(Color),
    /// Theme-Token (Feldname in snake_case), beim Anwenden aufgelöst – folgt hell/dunkel.
    Token(&'static str, f32),
}

impl ColorRef {
    fn resolve(&self, t: &Theme) -> Option<Color> {
        match self {
            ColorRef::Solid(c) => Some(*c),
            ColorRef::Token(name, alpha) => t.token(name).map(|c| c.fade(*alpha)),
        }
    }
}

#[derive(Clone, Debug)]
enum Op {
    /// Bekannte Klasse ohne eigene Wirkung, weil Velt es ohnehin so macht (`relative`, `shrink-0`).
    Noop,
    // Layout / Flex / Grid
    Direction(Direction),
    GridCols(u16),
    ColSpan(u16),
    Wrap,
    Hidden,
    Flex1,
    Grow(f32),
    Align(Align),
    SelfAlign(Align),
    Justify(Justify),
    Absolute,
    Inset(f32),
    Top(f32),
    Right(f32),
    Bottom(f32),
    Left(f32),
    // Sizing
    Width(Length),
    Height(Length),
    Size(Length),
    MinW(f32),
    MaxW(f32),
    MinH(f32),
    MaxH(f32),
    Aspect(f32),
    // Spacing
    P(f32),
    Px(f32),
    Py(f32),
    Pt(f32),
    Pr(f32),
    Pb(f32),
    Pl(f32),
    M(f32),
    Mx(f32),
    My(f32),
    Mt(f32),
    Mr(f32),
    Mb(f32),
    Ml(f32),
    MarginAuto(u8),
    Gap(f32),
    /// `gap-x-N`, `space-x-N`: waagerechter Abstand zwischen Kindern (hängt von der Richtung ab).
    GapX(f32),
    /// `gap-y-N`, `space-y-N`: senkrechter Abstand zwischen Kindern (hängt von der Richtung ab).
    GapY(f32),
    // Visual
    Bg(ColorRef),
    TextColor(ColorRef),
    /// Breite und Seiten (`None` = alle).
    Border(f32, Option<u8>),
    BorderColor(ColorRef),
    Ring(f32),
    RingColor(ColorRef),
    Radius(RadiusKind),
    /// Radius nur an einzelnen Ecken (`rounded-t-lg`), Maske aus [`corner`].
    RadiusCorners(RadiusKind, u8),
    Shadow(ShadowKind),
    Opacity(f32),
    Scale(f32),
    OffsetY(f32),
    Clip,
    Cursor(crate::style::Cursor),
    Group,
    Transition(Spring),
    Effect(Effect),
    // Typography
    FontSize(f32, Option<f32>),
    FontWeight(u16),
    FontFamily(FontFamily),
    Tracking(f32),
    Leading(f32),
    TextAlign(TextAlign),
    Nowrap,
    Truncate,
    Tabular,
    Italic,
    Transform(TextTransform),
}

impl Op {
    /// Abstände je Achse: erst anwenden, wenn die Richtung feststeht (`space-y-4 flex-col`).
    fn is_axis(&self) -> bool {
        matches!(self, Op::GapX(_) | Op::GapY(_))
    }

    /// Kann als `hover:`/`active:`/… -Variante wirken (Zustandsstile sind rein visuell).
    fn is_visual(&self) -> bool {
        matches!(
            self,
            Op::Bg(_)
                | Op::TextColor(_)
                | Op::BorderColor(_)
                | Op::Ring(_)
                | Op::RingColor(_)
                | Op::Opacity(_)
                | Op::Scale(_)
                | Op::OffsetY(_)
                | Op::Shadow(_)
        )
    }
}

#[derive(Clone, Copy, Debug)]
enum RadiusKind {
    None,
    Sm,
    Md,
    Lg,
    Xl,
    Full,
    Px(f32),
}

/// Ecken-Masken für [`Op::RadiusCorners`].
mod corner {
    pub const TL: u8 = 1;
    pub const TR: u8 = 2;
    pub const BR: u8 = 4;
    pub const BL: u8 = 8;
}

#[derive(Clone, Copy, Debug)]
enum ShadowKind {
    None,
    Xxs,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    Xxl,
}

#[derive(Clone, Debug)]
struct Rule {
    variant: Variant,
    /// `dark:` – nur im dunklen Theme.
    dark: bool,
    op: Op,
}

type Compiled = Rc<Vec<Rule>>;
/// Adresse + Länge → (Inhalt, Regeln).
type AddrCache = FxHashMap<(usize, usize), (Box<str>, Compiled)>;

/// Ab so vielen Einträgen wird ein Cache geleert (zur Laufzeit gebaute Klassen sollen ihn nicht
/// unbegrenzt wachsen lassen).
const CACHE_LIMIT: usize = 2048;

thread_local! {
    /// Adresse + Länge → (Inhalt, Regeln). Der Inhalt wird bei jedem Treffer verglichen: ein zur
    /// Laufzeit gebauter String kann die Adresse eines früheren wiederverwenden.
    static BY_ADDR: RefCell<AddrCache> = RefCell::new(FxHashMap::default());
    /// Inhalt → Regeln.
    static BY_TEXT: RefCell<FxHashMap<Box<str>, Compiled>> = RefCell::new(FxHashMap::default());
}

/// `.tw(..)`: Klassen anwenden (`at` = Aufrufstelle, für Warnungen).
pub(crate) fn apply(el: Element, classes: &str, at: &'static Location<'static>) -> Element {
    let key = (classes.as_ptr() as usize, classes.len());
    let hit = BY_ADDR.with(|c| c.borrow().get(&key).filter(|(text, _)| &**text == classes).map(|(_, r)| r.clone()));
    let rules = match hit {
        Some(r) => r,
        None => {
            let rules = BY_TEXT.with(|c| {
                let mut map = c.borrow_mut();
                if let Some(r) = map.get(classes) {
                    return r.clone();
                }
                if map.len() > CACHE_LIMIT {
                    map.clear();
                }
                let parsed = Rc::new(parse_classes(classes, at));
                map.insert(classes.into(), parsed.clone());
                parsed
            });
            BY_ADDR.with(|c| {
                let mut map = c.borrow_mut();
                if map.len() > CACHE_LIMIT {
                    map.clear();
                }
                map.insert(key, (classes.into(), rules.clone()));
            });
            rules
        }
    };
    apply_rules(el, &rules)
}

fn apply_rules(mut el: Element, rules: &[Rule]) -> Element {
    let t = theme();
    for r in rules {
        if r.dark && !t.dark {
            continue;
        }
        if r.variant == Variant::Base {
            el = apply_base(el, &r.op, &t);
            continue;
        }
        let Some(f) = make_visual_op(&r.op, &t) else { continue };
        el = match r.variant {
            Variant::Base => el,
            Variant::Hover => el.hover(f),
            Variant::Active => el.active(f),
            Variant::Focus => el.focused(f),
            Variant::GroupHover => el.group_hover(f),
            Variant::Disabled => el.disabled_style(f),
        };
    }
    el
}

fn make_visual_op(op: &Op, t: &Theme) -> Option<Box<dyn Fn(Visual) -> Visual>> {
    match op {
        Op::Bg(c) => {
            let col = c.resolve(t)?;
            Some(Box::new(move |v| v.bg(col)))
        }
        Op::TextColor(c) => {
            let col = c.resolve(t)?;
            Some(Box::new(move |v| v.color(col)))
        }
        Op::BorderColor(c) => {
            let col = c.resolve(t)?;
            Some(Box::new(move |v| v.border_color(col)))
        }
        Op::Ring(w) => {
            let w = *w;
            let col = t.ring.fade(0.5);
            Some(Box::new(move |mut v| {
                v.ring_width = w;
                if v.ring_color.a <= 0.001 {
                    v.ring_color = col;
                }
                v
            }))
        }
        Op::RingColor(c) => {
            let col = c.resolve(t)?;
            Some(Box::new(move |mut v| {
                v.ring_color = col;
                if v.ring_width <= 0.0 {
                    v.ring_width = 2.0;
                }
                v
            }))
        }
        Op::Opacity(o) => {
            let o = *o;
            Some(Box::new(move |v| v.opacity(o)))
        }
        Op::Scale(s) => {
            let s = *s;
            Some(Box::new(move |v| v.scale(s)))
        }
        Op::OffsetY(dy) => {
            let dy = *dy;
            Some(Box::new(move |v| v.offset(v.offset.x, dy)))
        }
        Op::Shadow(sk) => {
            let sh = resolve_shadow(*sk, t);
            Some(Box::new(move |v| v.shadows(sh[0], sh[1])))
        }
        _ => None,
    }
}

fn resolve_shadow(sk: ShadowKind, t: &Theme) -> [crate::style::Shadow; 2] {
    match sk {
        ShadowKind::None => [crate::style::Shadow::NONE, crate::style::Shadow::NONE],
        ShadowKind::Xxs => t.shadow_2xs(),
        ShadowKind::Xs => t.shadow_xs(),
        ShadowKind::Sm => t.shadow_sm(),
        ShadowKind::Md => t.shadow_md(),
        ShadowKind::Lg => t.shadow_lg(),
        ShadowKind::Xl => t.shadow_xl(),
        ShadowKind::Xxl => t.shadow_2xl(),
    }
}

fn radius_px(rk: RadiusKind, t: &Theme) -> f32 {
    match rk {
        RadiusKind::None => 0.0,
        RadiusKind::Sm => t.radius_sm(),
        RadiusKind::Md => t.radius_md(),
        RadiusKind::Lg => t.radius_lg(),
        RadiusKind::Xl => t.radius_xl(),
        RadiusKind::Full => 9999.0,
        RadiusKind::Px(v) => v,
    }
}

fn apply_base(mut el: Element, op: &Op, t: &Theme) -> Element {
    match op {
        Op::Noop => el,
        Op::Direction(d) => el.direction(*d),
        Op::GridCols(n) => el.grid_cols(*n),
        Op::ColSpan(n) => el.col_span(*n),
        Op::Wrap => el.wrap(),
        Op::Hidden => el.hidden(true),
        Op::Flex1 => el.flex_1(),
        Op::Grow(g) => el.grow(*g),
        Op::Align(a) => el.align(*a),
        Op::SelfAlign(a) => el.self_align(*a),
        Op::Justify(j) => el.justify(*j),
        Op::Absolute => el.absolute(),
        Op::Inset(v) => el.inset(*v),
        Op::Top(v) => el.top(*v),
        Op::Right(v) => el.right(*v),
        Op::Bottom(v) => el.bottom(*v),
        Op::Left(v) => el.left(*v),
        Op::Width(l) => el.width(*l),
        Op::Height(l) => el.height(*l),
        Op::Size(l) => el.width(*l).height(*l),
        Op::MinW(v) => el.min_w(*v),
        Op::MaxW(v) => el.max_w(*v),
        Op::MinH(v) => el.min_h(*v),
        Op::MaxH(v) => el.max_h(*v),
        Op::Aspect(a) => el.aspect(*a),
        Op::P(v) => el.p(*v),
        Op::Px(v) => el.px(*v),
        Op::Py(v) => el.py(*v),
        Op::Pt(v) => el.pt(*v),
        Op::Pr(v) => el.pr(*v),
        Op::Pb(v) => el.pb(*v),
        Op::Pl(v) => el.pl(*v),
        Op::M(v) => el.m(*v),
        Op::Mx(v) => el.mx(*v),
        Op::My(v) => el.my(*v),
        Op::Mt(v) => el.mt(*v),
        Op::Mr(v) => el.mr(*v),
        Op::Mb(v) => el.mb(*v),
        Op::Ml(v) => el.ml(*v),
        Op::MarginAuto(mask) => {
            el.layout.rare_mut().margin_auto |= *mask;
            el
        }
        Op::Gap(v) => el.gap(*v),
        // Velt-`gap` liegt auf der Hauptachse, `row_gap` zwischen umbrochenen Zeilen/Grid-Zeilen.
        Op::GapX(v) => {
            match el.layout.direction {
                Direction::Row | Direction::Grid => {
                    if el.layout.rare().row_gap.is_none() {
                        el.layout.rare_mut().row_gap = Some(el.layout.gap);
                    }
                    el.layout.gap = *v;
                }
                // Spalten brechen nicht um – waagerecht liegt nichts nebeneinander.
                Direction::Column | Direction::Stack => {}
            }
            el
        }
        Op::GapY(v) => {
            match el.layout.direction {
                Direction::Column => el.layout.gap = *v,
                Direction::Row | Direction::Grid => el.layout.rare_mut().row_gap = Some(*v),
                Direction::Stack => {}
            }
            el
        }
        Op::Bg(c) => match c.resolve(t) {
            Some(col) => el.bg(col),
            None => el,
        },
        Op::TextColor(c) => match c.resolve(t) {
            Some(col) => el.color(col),
            None => el,
        },
        Op::Border(w, which) => {
            let color = if el.visual.border_color.a > 0.001 { el.visual.border_color } else { t.border };
            let has = el.visual.border_width != 0.0;
            match which {
                None => el.border_sides(*w, color, sides::ALL),
                // `border border-t-0`: eine Seite abschalten.
                Some(s) if *w == 0.0 => {
                    if has {
                        el.visual.border_sides &= !*s;
                    }
                    el
                }
                // `border-t border-b`: Seiten sammeln; die Breite gilt für alle Seiten.
                Some(s) => {
                    let s = if has && el.visual.border_sides != sides::ALL { el.visual.border_sides | *s } else { *s };
                    el.border_sides(*w, color, s)
                }
            }
        }
        Op::BorderColor(c) => match c.resolve(t) {
            Some(col) => {
                if el.visual.border_width == 0.0 {
                    el.visual.border_width = 1.0;
                }
                el.visual.border_color = col;
                el
            }
            None => el,
        },
        Op::Ring(w) => {
            let ring = el.rare().ring_color;
            let col = if ring.a > 0.001 { ring } else { t.ring.fade(0.5) };
            el.ring(*w, col)
        }
        Op::RingColor(c) => match c.resolve(t) {
            Some(col) => {
                let r = el.rare_mut();
                r.ring_color = col;
                if r.ring_width <= 0.0 {
                    r.ring_width = 2.0;
                }
                el
            }
            None => el,
        },
        Op::Radius(rk) => match rk {
            RadiusKind::None => el.radius(0.0),
            RadiusKind::Full => el.rounded_full(),
            _ => el.squircle(radius_px(*rk, t)),
        },
        Op::RadiusCorners(rk, mask) => {
            let r = radius_px(*rk, t);
            let c = &mut el.visual.radius;
            for (bit, slot) in
                [(corner::TL, &mut c.tl), (corner::TR, &mut c.tr), (corner::BR, &mut c.br), (corner::BL, &mut c.bl)]
            {
                if mask & bit != 0 {
                    *slot = r;
                }
            }
            if !matches!(rk, RadiusKind::None | RadiusKind::Full) {
                el.visual.smoothing = 1.0;
            }
            el
        }
        Op::Shadow(sk) => {
            if matches!(sk, ShadowKind::None) {
                if let Some(r) = &mut el.rare {
                    r.shadows = [None, None];
                }
                el
            } else {
                el.shadows(resolve_shadow(*sk, t))
            }
        }
        Op::Opacity(o) => el.opacity(*o),
        Op::Scale(s) => el.scale(*s),
        Op::OffsetY(dy) => {
            let x = el.rare().offset.x;
            el.offset(x, *dy)
        }
        Op::Clip => el.clip(),
        Op::Cursor(c) => el.cursor(*c),
        Op::Group => el.group(),
        Op::Transition(sp) => el.transition(*sp),
        Op::Effect(ef) => match ef {
            Effect::Pulse => el.pulse(),
            Effect::Spin => el.spin(),
        },
        Op::FontSize(sz, lh) => {
            el.text_props.size = Some(*sz);
            if let Some(px) = lh {
                el.text_props.line_height_px = Some(*px);
                el.text_props.line_height = None;
            }
            el
        }
        Op::FontWeight(w) => el.weight(*w),
        Op::FontFamily(f) => el.family(*f),
        Op::Tracking(em) => el.tracking(*em),
        Op::Leading(m) => el.line_height(*m),
        Op::TextAlign(a) => el.text_align(*a),
        Op::Nowrap => el.nowrap(),
        Op::Truncate => el.truncate(),
        Op::Tabular => el.tabular(),
        Op::Italic => el.italic(),
        Op::Transform(tr) => {
            el.text_props.transform = Some(*tr);
            el
        }
    }
}

// ------------------------------------------------------------------ Parser

/// Warum eine Klasse nicht greift.
enum Unknown {
    /// Klasse gibt es nicht.
    Class,
    /// Variante (`sm:`, `data-[…]:` …) gibt es nicht.
    Variant(String),
    /// Zustands-Variante auf einer Layout-Klasse (`hover:p-4`).
    NotVisual,
}

fn parse_classes(classes: &str, at: &'static Location<'static>) -> Vec<Rule> {
    let mut out = Vec::new();
    for raw in classes.split_whitespace() {
        match parse_class(raw) {
            Ok(Some(rule)) => out.push(rule),
            Ok(None) => {}
            Err(why) => warn_unknown(raw, why, at),
        }
    }
    // Wie in Tailwinds Stylesheet gewinnt `dark:` unabhängig von der Reihenfolge; Abstände je Achse
    // kommen zuletzt, wenn die Richtung feststeht. (Stabil: sonst bleibt die Reihenfolge.)
    out.sort_by_key(|r| (r.op.is_axis(), r.dark));
    out
}

/// Eine Klasse übersetzen; `Ok(None)`: bekannt, aber ohne eigene Wirkung.
fn parse_class(raw: &str) -> Result<Option<Rule>, Unknown> {
    let (variant, dark, tok) = split_variants(raw).map_err(Unknown::Variant)?;
    match parse_token(tok) {
        Some(Op::Noop) => Ok(None),
        Some(op) if variant != Variant::Base && !op.is_visual() => Err(Unknown::NotVisual),
        Some(op) => Ok(Some(Rule { variant, dark, op })),
        None => Err(Unknown::Class),
    }
}

/// `dark:hover:bg-accent` → (Hover, dunkel, `bg-accent`); `Err(name)` bei unbekannter Variante.
fn split_variants(raw: &str) -> Result<(Variant, bool, &str), String> {
    let mut variant = Variant::Base;
    let mut dark = false;
    let mut rest = raw;
    while let Some((prefix, tail)) = rest.split_once(':') {
        if prefix.contains('[') {
            // `data-[state=open]:`, `aria-[…]:` sind Varianten, die es nicht gibt …
            if prefix.ends_with(']') && !prefix.starts_with('[') {
                return Err(prefix.to_string());
            }
            // … in `bg-[url(a:b)]` oder `[color:red]` gehört der Doppelpunkt zum Wert.
            break;
        }
        let state = match prefix {
            "dark" => {
                dark = true;
                rest = tail;
                continue;
            }
            "hover" => Variant::Hover,
            "active" => Variant::Active,
            "focus" | "focus-visible" => Variant::Focus,
            "group-hover" => Variant::GroupHover,
            "disabled" => Variant::Disabled,
            other => return Err(other.to_string()),
        };
        if variant != Variant::Base {
            return Err(prefix.to_string());
        }
        variant = state;
        rest = tail;
    }
    Ok((variant, dark, rest))
}

/// Tailwind-Spacing-Skala: `4` → 16 pt, `2.5` → 10 pt, `px` → 1 pt, `[18px]` → 18 pt.
fn parse_space(s: &str) -> Option<f32> {
    if s == "px" {
        return Some(1.0);
    }
    if let Some(arb) = s.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
        if let Some(px) = arb.strip_suffix("px") {
            return px.parse::<f32>().ok();
        }
        if let Some(rem) = arb.strip_suffix("rem") {
            return rem.parse::<f32>().ok().map(|v| v * 16.0);
        }
        return arb.parse::<f32>().ok();
    }
    s.parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0).map(|v| v * 4.0)
}

fn parse_length(s: &str) -> Option<Length> {
    match s {
        "auto" => Some(Length::Auto),
        "full" => Some(Length::Fill),
        "1/2" => Some(Length::Percent(0.5)),
        "1/3" => Some(Length::Percent(1.0 / 3.0)),
        "2/3" => Some(Length::Percent(2.0 / 3.0)),
        "1/4" => Some(Length::Percent(0.25)),
        "3/4" => Some(Length::Percent(0.75)),
        _ => parse_space(s).map(Length::Px),
    }
}

fn parse_color(spec: &str) -> Option<ColorRef> {
    let (base, alpha) = match spec.split_once('/') {
        // `/` in `[oklch(…/50%)]` gehört zum Wert.
        Some((b, a)) if !b.starts_with('[') => {
            let pct = a.parse::<f32>().ok()?;
            (b, (pct / 100.0).clamp(0.0, 1.0))
        }
        _ => (spec, 1.0),
    };
    match base {
        "transparent" => return Some(ColorRef::Solid(Color::TRANSPARENT)),
        "white" => return Some(ColorRef::Solid(Color::WHITE.fade(alpha))),
        "black" => return Some(ColorRef::Solid(Color::BLACK.fade(alpha))),
        _ => {}
    }
    // Beliebiger Wert `[#18181b]`, `[oklch(0.7_0.1_250)]` (Leerzeichen als `_` wie in Tailwind)
    if let Some(arb) = base.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
        return crate::theme::parse_css_color(&arb.replace('_', " ")).map(|c| ColorRef::Solid(c.fade(alpha)));
    }
    // Tailwind-Palette (`zinc-900`, `blue-500`, `emerald-600`)
    if let Some((name, shade_str)) = base.rsplit_once('-')
        && let Ok(shade) = shade_str.parse::<u16>()
        && let Some(c) = palette(name, shade)
    {
        return Some(ColorRef::Solid(c.fade(alpha)));
    }
    // Jedes Farb-Token des Themes (`muted-foreground`, `sidebar-ring`, `chart-3` …)
    crate::theme::token_key(base).map(|name| ColorRef::Token(name, alpha))
}

/// `rounded-…`-Wert: `sm`, `md`, `lg`, `xl`, `2xl`, `3xl`, `full`, `none` oder Spacing.
fn parse_radius(v: &str) -> Option<RadiusKind> {
    Some(match v {
        "" | "md" => RadiusKind::Md,
        "none" => RadiusKind::None,
        "sm" => RadiusKind::Sm,
        "lg" => RadiusKind::Lg,
        "xl" => RadiusKind::Xl,
        "2xl" => RadiusKind::Px(16.0),
        "3xl" => RadiusKind::Px(24.0),
        "full" => RadiusKind::Full,
        _ => RadiusKind::Px(parse_space(v)?),
    })
}

/// `rounded`, `rounded-lg`, `rounded-t-lg`, `rounded-tl`, `rounded-[6px]`.
fn parse_rounded(t: &str) -> Option<Op> {
    let rest = t.strip_prefix("rounded")?;
    let rest = match rest.strip_prefix('-') {
        Some(r) => r,
        None if rest.is_empty() => "",
        None => return None,
    };
    let (side, value) = match rest.split_once('-') {
        Some((s, v)) => (s, v),
        None => (rest, ""),
    };
    let mask = match side {
        "t" => corner::TL | corner::TR,
        "b" => corner::BL | corner::BR,
        "l" | "s" => corner::TL | corner::BL,
        "r" | "e" => corner::TR | corner::BR,
        "tl" | "ss" => corner::TL,
        "tr" | "se" => corner::TR,
        "br" | "ee" => corner::BR,
        "bl" | "es" => corner::BL,
        _ => return parse_radius(rest).map(Op::Radius),
    };
    parse_radius(value).map(|rk| Op::RadiusCorners(rk, mask))
}

/// `border`, `border-2`, `border-t`, `border-x-4`, `border-[3px]`, `border-primary/50`.
fn parse_border(t: &str) -> Option<Op> {
    let rest = t.strip_prefix("border")?;
    if rest.is_empty() {
        return Some(Op::Border(HAIRLINE, None));
    }
    let rest = rest.strip_prefix('-')?;
    let width = |v: &str| -> Option<f32> {
        if v.starts_with('[') {
            return parse_space(v);
        }
        v.parse::<f32>().ok().filter(|w| w.is_finite() && *w >= 0.0)
    };
    let side = |s: &str| -> Option<u8> {
        Some(match s {
            "t" => sides::TOP,
            "r" | "e" => sides::RIGHT,
            "b" => sides::BOTTOM,
            "l" | "s" => sides::LEFT,
            "x" => sides::LEFT | sides::RIGHT,
            "y" => sides::TOP | sides::BOTTOM,
            _ => return None,
        })
    };
    if let Some(w) = width(rest) {
        return Some(Op::Border(w, None));
    }
    if let Some(s) = side(rest) {
        return Some(Op::Border(HAIRLINE, Some(s)));
    }
    if let Some((s, w)) = rest.split_once('-')
        && let (Some(s), Some(w)) = (side(s), width(w))
    {
        return Some(Op::Border(w, Some(s)));
    }
    parse_color(rest).map(Op::BorderColor)
}

/// Klassen ohne Wert. Auch die Kandidaten für Vorschläge bei Tippfehlern.
static EXACT: &[(&str, Op)] = &[
    ("flex", Op::Direction(Direction::Row)),
    ("flex-row", Op::Direction(Direction::Row)),
    // Velt kennt keinen Inline-Fluss: `inline-flex` = `flex`.
    ("inline-flex", Op::Direction(Direction::Row)),
    ("flex-col", Op::Direction(Direction::Column)),
    ("flex-wrap", Op::Wrap),
    ("flex-1", Op::Flex1),
    ("grow", Op::Grow(1.0)),
    ("grow-0", Op::Grow(0.0)),
    ("flex-none", Op::Grow(0.0)),
    ("hidden", Op::Hidden),
    ("grid", Op::Direction(Direction::Grid)),
    ("items-start", Op::Align(Align::Start)),
    ("items-center", Op::Align(Align::Center)),
    ("items-end", Op::Align(Align::End)),
    ("items-stretch", Op::Align(Align::Stretch)),
    ("self-start", Op::SelfAlign(Align::Start)),
    ("self-center", Op::SelfAlign(Align::Center)),
    ("self-end", Op::SelfAlign(Align::End)),
    ("self-stretch", Op::SelfAlign(Align::Stretch)),
    ("justify-start", Op::Justify(Justify::Start)),
    ("justify-center", Op::Justify(Justify::Center)),
    ("justify-end", Op::Justify(Justify::End)),
    ("justify-between", Op::Justify(Justify::SpaceBetween)),
    ("justify-around", Op::Justify(Justify::SpaceAround)),
    ("justify-evenly", Op::Justify(Justify::SpaceEvenly)),
    ("absolute", Op::Absolute),
    ("overflow-hidden", Op::Clip),
    ("overflow-clip", Op::Clip),
    ("group", Op::Group),
    ("transition", Op::Transition(Spring::SNAPPY)),
    ("transition-all", Op::Transition(Spring::SNAPPY)),
    ("transition-colors", Op::Transition(Spring::SNAPPY)),
    ("animate-pulse", Op::Effect(Effect::Pulse)),
    ("animate-spin", Op::Effect(Effect::Spin)),
    ("cursor-pointer", Op::Cursor(crate::style::Cursor::Pointer)),
    ("cursor-default", Op::Cursor(crate::style::Cursor::Default)),
    ("cursor-text", Op::Cursor(crate::style::Cursor::Text)),
    ("cursor-not-allowed", Op::Cursor(crate::style::Cursor::NotAllowed)),
    // Ohne eigene Wirkung, weil Velt es ohnehin so macht:
    // absolute Kinder liegen immer relativ zum Elternelement,
    ("relative", Op::Noop),
    // Kinder schrumpfen nie unter ihre Inhaltsgröße,
    ("shrink-0", Op::Noop),
    ("flex-shrink-0", Op::Noop),
    // es gibt keinen Browser-Fokusrahmen,
    ("outline-none", Op::Noop),
    ("outline-hidden", Op::Noop),
    // und Text ist nur in Eingabefeldern auswählbar.
    ("select-none", Op::Noop),
    // Auto-Margins
    ("ml-auto", Op::MarginAuto(sides::LEFT)),
    ("mr-auto", Op::MarginAuto(sides::RIGHT)),
    ("mt-auto", Op::MarginAuto(sides::TOP)),
    ("mb-auto", Op::MarginAuto(sides::BOTTOM)),
    ("mx-auto", Op::MarginAuto(sides::LEFT | sides::RIGHT)),
    ("my-auto", Op::MarginAuto(sides::TOP | sides::BOTTOM)),
    ("m-auto", Op::MarginAuto(sides::ALL)),
    // Ring
    ("ring", Op::Ring(1.0)),
    ("ring-1", Op::Ring(1.0)),
    ("ring-2", Op::Ring(2.0)),
    ("ring-3", Op::Ring(3.0)),
    ("ring-4", Op::Ring(4.0)),
    ("ring-[3px]", Op::Ring(3.0)),
    ("ring-0", Op::Ring(0.0)),
    // Shadows
    ("shadow-none", Op::Shadow(ShadowKind::None)),
    ("shadow-2xs", Op::Shadow(ShadowKind::Xxs)),
    ("shadow-xs", Op::Shadow(ShadowKind::Xs)),
    ("shadow", Op::Shadow(ShadowKind::Sm)),
    ("shadow-sm", Op::Shadow(ShadowKind::Sm)),
    ("shadow-md", Op::Shadow(ShadowKind::Md)),
    ("shadow-lg", Op::Shadow(ShadowKind::Lg)),
    ("shadow-xl", Op::Shadow(ShadowKind::Xl)),
    ("shadow-2xl", Op::Shadow(ShadowKind::Xxl)),
    // Typografie
    ("text-xs", Op::FontSize(12.0, Some(16.0))),
    ("text-sm", Op::FontSize(14.0, Some(20.0))),
    ("text-base", Op::FontSize(16.0, Some(24.0))),
    ("text-lg", Op::FontSize(18.0, Some(28.0))),
    ("text-xl", Op::FontSize(20.0, Some(28.0))),
    ("text-2xl", Op::FontSize(24.0, Some(32.0))),
    ("text-3xl", Op::FontSize(30.0, Some(36.0))),
    ("text-4xl", Op::FontSize(36.0, Some(40.0))),
    ("text-5xl", Op::FontSize(48.0, Some(48.0))),
    ("text-6xl", Op::FontSize(60.0, Some(60.0))),
    ("font-thin", Op::FontWeight(100)),
    ("font-extralight", Op::FontWeight(200)),
    ("font-light", Op::FontWeight(300)),
    ("font-normal", Op::FontWeight(400)),
    ("font-medium", Op::FontWeight(500)),
    ("font-semibold", Op::FontWeight(600)),
    ("font-bold", Op::FontWeight(700)),
    ("font-extrabold", Op::FontWeight(800)),
    ("font-black", Op::FontWeight(900)),
    ("font-sans", Op::FontFamily(FontFamily::Sans)),
    ("font-serif", Op::FontFamily(FontFamily::Serif)),
    ("font-mono", Op::FontFamily(FontFamily::Mono)),
    ("tracking-tighter", Op::Tracking(-0.04)),
    ("tracking-tight", Op::Tracking(-0.02)),
    ("tracking-normal", Op::Tracking(0.0)),
    ("tracking-wide", Op::Tracking(0.025)),
    ("tracking-wider", Op::Tracking(0.05)),
    ("tracking-widest", Op::Tracking(0.08)),
    ("leading-none", Op::Leading(1.0)),
    ("leading-tight", Op::Leading(1.25)),
    ("leading-snug", Op::Leading(1.375)),
    ("leading-normal", Op::Leading(1.5)),
    ("leading-relaxed", Op::Leading(1.625)),
    ("leading-loose", Op::Leading(2.0)),
    ("text-left", Op::TextAlign(TextAlign::Start)),
    ("text-center", Op::TextAlign(TextAlign::Center)),
    ("text-right", Op::TextAlign(TextAlign::End)),
    ("whitespace-nowrap", Op::Nowrap),
    ("truncate", Op::Truncate),
    ("tabular-nums", Op::Tabular),
    ("italic", Op::Italic),
    ("uppercase", Op::Transform(TextTransform::Upper)),
    ("lowercase", Op::Transform(TextTransform::Lower)),
    ("capitalize", Op::Transform(TextTransform::Capitalize)),
    ("aspect-square", Op::Aspect(1.0)),
    ("aspect-video", Op::Aspect(16.0 / 9.0)),
];

fn parse_token(t: &str) -> Option<Op> {
    // Exakte Treffer zuerst (häufigste Klassen)
    if let Some((_, op)) = EXACT.iter().find(|(name, _)| *name == t) {
        return Some(op.clone());
    }
    if t.starts_with("rounded") {
        return parse_rounded(t);
    }
    if t.starts_with("border") {
        return parse_border(t);
    }

    // Präfix-Klassen (längere Präfixe vor ihren Anfangsstücken: `gap-x-` vor `gap-`)
    if let Some(v) = t.strip_prefix("grid-cols-") {
        return v.parse::<u16>().ok().map(Op::GridCols);
    }
    if let Some(v) = t.strip_prefix("col-span-") {
        return v.parse::<u16>().ok().map(Op::ColSpan);
    }
    if let Some(v) = t.strip_prefix("p-") {
        return parse_space(v).map(Op::P);
    }
    if let Some(v) = t.strip_prefix("px-") {
        return parse_space(v).map(Op::Px);
    }
    if let Some(v) = t.strip_prefix("py-") {
        return parse_space(v).map(Op::Py);
    }
    if let Some(v) = t.strip_prefix("pt-") {
        return parse_space(v).map(Op::Pt);
    }
    if let Some(v) = t.strip_prefix("pr-") {
        return parse_space(v).map(Op::Pr);
    }
    if let Some(v) = t.strip_prefix("pb-") {
        return parse_space(v).map(Op::Pb);
    }
    if let Some(v) = t.strip_prefix("pl-") {
        return parse_space(v).map(Op::Pl);
    }
    if let Some(v) = t.strip_prefix("m-") {
        return parse_space(v).map(Op::M);
    }
    if let Some(v) = t.strip_prefix("mx-") {
        return parse_space(v).map(Op::Mx);
    }
    if let Some(v) = t.strip_prefix("my-") {
        return parse_space(v).map(Op::My);
    }
    if let Some(v) = t.strip_prefix("mt-") {
        return parse_space(v).map(Op::Mt);
    }
    if let Some(v) = t.strip_prefix("mr-") {
        return parse_space(v).map(Op::Mr);
    }
    if let Some(v) = t.strip_prefix("mb-") {
        return parse_space(v).map(Op::Mb);
    }
    if let Some(v) = t.strip_prefix("ml-") {
        return parse_space(v).map(Op::Ml);
    }
    if let Some(v) = t.strip_prefix("gap-x-").or_else(|| t.strip_prefix("space-x-")) {
        return parse_space(v).map(Op::GapX);
    }
    if let Some(v) = t.strip_prefix("gap-y-").or_else(|| t.strip_prefix("space-y-")) {
        return parse_space(v).map(Op::GapY);
    }
    if let Some(v) = t.strip_prefix("gap-") {
        return parse_space(v).map(Op::Gap);
    }
    if let Some(v) = t.strip_prefix("w-") {
        return parse_length(v).map(Op::Width);
    }
    if let Some(v) = t.strip_prefix("h-") {
        return parse_length(v).map(Op::Height);
    }
    if let Some(v) = t.strip_prefix("size-") {
        return parse_length(v).map(Op::Size);
    }
    if let Some(v) = t.strip_prefix("min-w-") {
        return parse_space(v).map(Op::MinW);
    }
    if let Some(v) = t.strip_prefix("max-w-") {
        let px = match v {
            "xs" => Some(320.0),
            "sm" => Some(384.0),
            "md" => Some(448.0),
            "lg" => Some(512.0),
            "xl" => Some(576.0),
            "2xl" => Some(672.0),
            "3xl" => Some(768.0),
            "4xl" => Some(896.0),
            "5xl" => Some(1024.0),
            "6xl" => Some(1152.0),
            "7xl" => Some(1280.0),
            "full" | "none" => Some(f32::INFINITY),
            _ => parse_space(v),
        };
        return px.map(Op::MaxW);
    }
    if let Some(v) = t.strip_prefix("min-h-") {
        return parse_space(v).map(Op::MinH);
    }
    if let Some(v) = t.strip_prefix("max-h-") {
        return parse_space(v).map(Op::MaxH);
    }
    if let Some(v) = t.strip_prefix("inset-") {
        return parse_space(v).map(Op::Inset);
    }
    if let Some(v) = t.strip_prefix("top-") {
        return parse_space(v).map(Op::Top);
    }
    if let Some(v) = t.strip_prefix("right-") {
        return parse_space(v).map(Op::Right);
    }
    if let Some(v) = t.strip_prefix("bottom-") {
        return parse_space(v).map(Op::Bottom);
    }
    if let Some(v) = t.strip_prefix("left-") {
        return parse_space(v).map(Op::Left);
    }
    if let Some(v) = t.strip_prefix("opacity-") {
        return v.parse::<f32>().ok().map(|p| Op::Opacity((p / 100.0).clamp(0.0, 1.0)));
    }
    if let Some(v) = t.strip_prefix("scale-") {
        return v.parse::<f32>().ok().map(|p| Op::Scale(p / 100.0));
    }
    if let Some(v) = t.strip_prefix("-translate-y-") {
        return parse_space(v).map(|px| Op::OffsetY(-px));
    }
    if let Some(v) = t.strip_prefix("translate-y-") {
        return parse_space(v).map(Op::OffsetY);
    }
    if let Some(v) = t.strip_prefix("bg-") {
        return parse_color(v).map(Op::Bg);
    }
    if let Some(v) = t.strip_prefix("ring-") {
        return parse_color(v).map(Op::RingColor);
    }
    if let Some(v) = t.strip_prefix("text-") {
        if let Some(px) = v.strip_prefix('[').and_then(|x| x.strip_suffix("px]")).and_then(|n| n.parse::<f32>().ok()) {
            return Some(Op::FontSize(px, None));
        }
        return parse_color(v).map(Op::TextColor);
    }
    None
}

// ------------------------------------------------------------------ Warnungen (Debug-Build)

/// Klassen mit Wert – Vorschläge setzen den Wert der unbekannten Klasse ein (`pading-4` → `p-4`).
const VALUE_PREFIXES: &[&str] = &[
    "p",
    "px",
    "py",
    "pt",
    "pr",
    "pb",
    "pl",
    "m",
    "mx",
    "my",
    "mt",
    "mr",
    "mb",
    "ml",
    "gap",
    "gap-x",
    "gap-y",
    "space-x",
    "space-y",
    "w",
    "h",
    "size",
    "min-w",
    "max-w",
    "min-h",
    "max-h",
    "inset",
    "top",
    "right",
    "bottom",
    "left",
    "rounded",
    "rounded-t",
    "rounded-b",
    "rounded-l",
    "rounded-r",
    "rounded-tl",
    "rounded-tr",
    "rounded-br",
    "rounded-bl",
    "border",
    "border-t",
    "border-r",
    "border-b",
    "border-l",
    "border-x",
    "border-y",
    "opacity",
    "scale",
    "translate-y",
    "-translate-y",
    "grid-cols",
    "col-span",
    "ring",
    "text",
];

/// Häufige Klassen aus anderen Tailwind-Projekten mit einer Erklärung, wie es in Velt geht.
fn special_hint(class: &str) -> Option<&'static str> {
    Some(match class {
        "block" | "inline" | "inline-block" | "contents" | "flow-root" | "table" => {
            "Jedes Element ist ein Flex-Container: `flex` (Zeile) oder `flex-col` (Spalte)."
        }
        "inline-grid" => "`grid` mit `grid-cols-N`.",
        "fixed" | "sticky" | "static" => {
            "`absolute` liegt relativ zum Elternelement; über allem liegen Overlays (`stack()`, Popover, Dialog)."
        }
        "w-screen" | "h-screen" | "min-h-screen" | "min-w-screen" | "w-dvw" | "h-dvh" | "h-svh" => {
            "`w-full`/`h-full` füllen das Elternelement – die Wurzel ist das Fenster."
        }
        "border-solid" | "border-dashed" | "border-dotted" => "Rahmen sind immer durchgezogen.",
        c if c.starts_with("z-") => {
            "Kein z-index: spätere Geschwister liegen oben, `stack()` legt Kinder übereinander."
        }
        c if c.starts_with("overflow-") => {
            "`overflow-hidden` schneidet ab; gescrollt wird mit `scroll()` (senkrecht) bzw. `scroll().scroll_x()`."
        }
        c if c.starts_with("translate-x-") || c.starts_with("-translate-x-") => {
            "Nur `translate-y-*`; waagerecht verschiebt `.offset(x, y)`."
        }
        c if c.starts_with("-m") || c.starts_with("-space-") => {
            "Keine negativen Abstände; `.offset(x, y)` verschiebt ohne Einfluss aufs Layout."
        }
        _ => return None,
    })
}

/// CSS-Wörter, die man statt der Tailwind-Kürzel tippt (`padding-4` → `p-4`).
const CSS_WORDS: &[(&str, &str)] = &[
    ("padding", "p"),
    ("padding-x", "px"),
    ("padding-y", "py"),
    ("padding-top", "pt"),
    ("padding-right", "pr"),
    ("padding-bottom", "pb"),
    ("padding-left", "pl"),
    ("margin", "m"),
    ("margin-x", "mx"),
    ("margin-y", "my"),
    ("margin-top", "mt"),
    ("margin-right", "mr"),
    ("margin-bottom", "mb"),
    ("margin-left", "ml"),
    ("width", "w"),
    ("height", "h"),
    ("min-width", "min-w"),
    ("max-width", "max-w"),
    ("min-height", "min-h"),
    ("max-height", "max-h"),
    ("spacing", "gap"),
    ("radius", "rounded"),
    ("border-radius", "rounded"),
    ("background", "bg"),
    ("color", "text"),
];

/// Vorschlag für eine unbekannte Klasse (ohne Varianten).
fn suggest(class: &str) -> Option<String> {
    if let Some((stem, value)) = class.rsplit_once('-') {
        for (word, short) in CSS_WORDS {
            let cand = format!("{short}-{value}");
            if crate::devtools::edit_distance(stem, word) <= 2 && parse_token(&cand).is_some() {
                return Some(cand);
            }
        }
    }
    let mut best: Option<(usize, String)> = None;
    let mut consider = |cand: &str| {
        let d = crate::devtools::edit_distance(class, cand);
        if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
            best = Some((d, cand.to_string()));
        }
    };
    for (name, _) in EXACT {
        consider(name);
    }
    // Wert übernehmen: `pading-4` → `p-4`, `gap-z-2` → `gap-2`
    if let Some((_, value)) = class.rsplit_once('-') {
        for prefix in VALUE_PREFIXES {
            let cand = format!("{prefix}-{value}");
            if parse_token(&cand).is_some() {
                consider(&cand);
            }
        }
    }
    // Farben: `bg-primary-foregroud` → `bg-primary-foreground`, `text-grey-500` → `text-gray-500`
    for prefix in ["bg-", "text-", "border-", "ring-"] {
        let Some(color) = class.strip_prefix(prefix) else { continue };
        let color = color.split_once('/').map_or(color, |(c, _)| c);
        for name in Theme::token_names() {
            consider(&format!("{prefix}{}", name.replace('_', "-")));
        }
        let shade = color.rsplit_once('-').map_or("500", |(_, s)| s);
        let mut last = "";
        for &(name, ..) in crate::tw_palette::PALETTE {
            if name != last {
                consider(&format!("{prefix}{name}-{shade}"));
                last = name;
            }
        }
    }
    let limit = (1 + class.chars().count() / 4).min(5);
    best.filter(|(d, _)| *d <= limit).map(|(_, c)| c)
}

thread_local! {
    /// Schon gemeldete Klassen (je Klasse eine Warnung).
    static WARNED: RefCell<std::collections::HashSet<String>> = RefCell::new(Default::default());
}

/// Unbekannte Klasse melden – nur im Debug-Build, je Klasse einmal.
fn warn_unknown(raw: &str, why: Unknown, at: &'static Location<'static>) {
    if !cfg!(debug_assertions) || !WARNED.with(|w| w.borrow_mut().insert(raw.to_string())) {
        return;
    }
    let base = raw.rsplit_once(':').map_or(raw, |(_, c)| c);
    let hint = match &why {
        Unknown::Variant(v) if matches!(v.as_str(), "sm" | "md" | "lg" | "xl" | "2xl") || v.starts_with("max-") => {
            "Keine Breakpoint-Varianten: die Fenstergröße in der View mit `cx.viewport()` abfragen.".to_string()
        }
        Unknown::Variant(_) => {
            "Varianten: `hover:`, `active:`, `focus:`, `focus-visible:`, `group-hover:`, `disabled:`, `dark:`."
                .to_string()
        }
        Unknown::NotVisual => "Zustands-Varianten (`hover:` …) wirken nur auf Farben, Rahmenfarbe, Ring, Deckkraft, \
                               Skalierung, `translate-y` und Schatten."
            .to_string(),
        Unknown::Class => match special_hint(base) {
            Some(h) => h.to_string(),
            None => match suggest(base) {
                Some(s) => format!("Meinten Sie `{}{s}`?", &raw[..raw.len() - base.len()]),
                None => "Alle Klassen: Guide-Kapitel „Layout and styling“ (`velt docs tailwind`).".to_string(),
            },
        },
    };
    let what = match why {
        Unknown::NotVisual => "wirkt hier nicht",
        _ => "ist unbekannt",
    };
    crate::devtools::log::log_with(
        crate::devtools::Level::Warn,
        "tw",
        &format!("Klasse `{raw}` in .tw(..) {what} und wird ignoriert ({at})"),
        vec![
            ("hint".to_string(), crate::devtools::Json::from(hint)),
            ("location".to_string(), crate::devtools::Json::from(at.to_string())),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{div, row};

    #[test]
    fn parses_shadcn_and_tailwind_classes() {
        let el = div()
            .tw("flex items-center justify-between gap-2 p-4 rounded-lg border bg-card text-sm font-medium shadow-sm");
        assert_eq!(el.layout.direction, Direction::Row);
        assert_eq!(el.layout.gap, 8.0);
        assert_eq!(el.layout.padding.left, 16.0);
        assert_eq!(el.layout.align, Align::Center);
        assert_eq!(el.layout.justify, Justify::SpaceBetween);
        assert!(el.visual.bg.is_some());
        assert_eq!(el.text_props.size, Some(14.0));
        assert_eq!(el.text_props.weight, Some(500));
    }

    fn unknown(classes: &str) -> Vec<String> {
        classes.split_whitespace().filter(|c| parse_class(c).is_err()).map(str::to_string).collect()
    }

    #[test]
    fn alle_farb_tokens_des_themes_gehen() {
        for name in Theme::token_names() {
            let kebab = name.replace('_', "-");
            for class in [format!("bg-{kebab}"), format!("text-{kebab}/50"), format!("border-{name}")] {
                assert!(
                    matches!(parse_token(&class), Some(Op::Bg(_) | Op::TextColor(_) | Op::BorderColor(_))),
                    "{class}"
                );
            }
        }
        let t = Theme::zinc(true);
        let el = div().tw("bg-sidebar-primary-foreground text-chart-3");
        assert_eq!(el.visual.bg, Some(t.sidebar_primary_foreground.into()));
        assert_eq!(el.visual.text_color, Some(t.chart[2]));
    }

    #[test]
    fn abstaende_je_achse_folgen_der_richtung() {
        // `space-y` in einer Spalte = Abstand zwischen den Kindern, egal wo `flex-col` steht.
        assert_eq!(div().tw("space-y-4 flex-col").layout.gap, 16.0);
        assert_eq!(div().tw("flex flex-col gap-y-2").layout.gap, 8.0);
        let r = row().tw("gap-x-4 gap-y-2 flex-wrap");
        assert_eq!((r.layout.gap, r.layout.rare().row_gap), (16.0, Some(8.0)));
        let r = row().tw("space-x-3");
        assert_eq!((r.layout.gap, r.layout.rare().row_gap), (12.0, Some(0.0)));
        let g = div().tw("grid grid-cols-3 gap-x-6");
        assert_eq!((g.layout.gap, g.layout.rare().row_gap), (24.0, Some(0.0)));
        // waagerechter Abstand in einer Spalte: nichts liegt nebeneinander
        assert_eq!(div().tw("flex-col space-x-4").layout.gap, 0.0);
        assert_eq!(div().tw("inline-flex").layout.direction, Direction::Row);
    }

    #[test]
    fn rahmen_und_ecken() {
        let el = div().tw("border-4");
        assert_eq!((el.visual.border_width, el.visual.border_sides), (4.0, sides::ALL));
        let el = div().tw("border-t border-b");
        assert_eq!(el.visual.border_sides, sides::TOP | sides::BOTTOM);
        let el = div().tw("border border-t-0");
        assert_eq!(el.visual.border_sides, sides::ALL & !sides::TOP);
        let el = div().tw("border-x-2");
        assert_eq!((el.visual.border_width, el.visual.border_sides), (2.0, sides::LEFT | sides::RIGHT));
        assert!(matches!(parse_token("border-primary/40"), Some(Op::BorderColor(_))));

        let t = Theme::zinc(true);
        let el = div().tw("rounded-t-lg");
        let c = el.visual.radius;
        assert_eq!((c.tl, c.tr, c.br, c.bl), (t.radius_lg(), t.radius_lg(), 0.0, 0.0));
        let el = div().tw("rounded-xl rounded-br-none");
        let c = el.visual.radius;
        assert_eq!((c.tl, c.br), (t.radius_xl(), 0.0));
        assert!(matches!(parse_token("rounded-[6px]"), Some(Op::Radius(RadiusKind::Px(6.0)))));
    }

    #[test]
    fn dark_variante_gewinnt_im_dunklen_theme() {
        let light = Theme::zinc(false);
        crate::theme::set_theme_instant(light);
        let el = div().tw("dark:bg-black bg-white");
        assert_eq!(el.visual.bg, Some(Color::WHITE.into()));
        crate::theme::set_theme_instant(Theme::zinc(true));
        let el = div().tw("dark:bg-black bg-white dark:hover:bg-primary");
        assert_eq!(el.visual.bg, Some(Color::BLACK.into()));
        crate::theme::set_theme_instant(light);
    }

    #[test]
    fn literal_und_laufzeit_string_teilen_den_cache_richtig() {
        let mut s = String::from("p-1");
        let a = div().tw(&s);
        s.clear();
        s.push_str("p-2");
        // gleiche Adresse und Länge, anderer Inhalt: darf nicht die alten Regeln liefern
        let b = div().tw(&s);
        assert_eq!((a.layout.padding.left, b.layout.padding.left), (4.0, 8.0));
        assert_eq!(div().tw(format!("gap-{}", 3)).layout.gap, 12.0);
    }

    #[test]
    fn unbekannte_klassen_und_vorschlaege() {
        assert_eq!(
            unknown("flex block sm:flex hover:p-4 data-[open]:bg-card z-10 items-center"),
            ["block", "sm:flex", "hover:p-4", "data-[open]:bg-card", "z-10"]
        );
        assert_eq!(suggest("item-center").as_deref(), Some("items-center"));
        assert_eq!(suggest("pading-4").as_deref(), Some("p-4"));
        assert_eq!(suggest("text-grey-500").as_deref(), Some("text-gray-500"));
        assert_eq!(suggest("bg-primary-foregroud").as_deref(), Some("bg-primary-foreground"));
        assert_eq!(suggest("flex-column").as_deref(), Some("flex-col"));
        assert_eq!(suggest("qqqqqqqq"), None);
        assert!(special_hint("z-50").is_some());
        assert!(special_hint("overflow-y-auto").is_some());
    }

    #[test]
    fn warnung_einmal_je_klasse_mit_aufrufstelle() {
        use crate::devtools::{Level, log};
        let (_, before, _) = log::entries_since(u64::MAX, 0, Level::Warn);
        let _ = div().tw("flex inline-grid");
        let _ = div().tw("inline-grid gap-2");
        let (entries, _, _) = log::entries_since(before, 500, Level::Warn);
        let new: Vec<_> = entries.into_iter().filter(|e| e.target == "tw" && e.msg.contains("inline-grid")).collect();
        assert_eq!(new.len(), 1, "je Klasse eine Warnung");
        assert!(new[0].msg.contains("tw.rs"), "Aufrufstelle steht drin: {}", new[0].msg);
    }

    #[test]
    fn klassen_im_repo_sind_alle_bekannt() {
        // Alle `.tw("…")`-Literale in velt-ui und velt-kit: keine stillen Tippfehler.
        let sources = [include_str!("widgets.rs"), include_str!("element.rs"), include_str!("charts.rs")];
        for src in sources {
            for (i, _) in src.match_indices(".tw(\"") {
                let rest = &src[i + 5..];
                let classes = &rest[..rest.find('"').unwrap_or(0)];
                if classes.contains('…') {
                    continue; // Platzhalter in Doku-Kommentaren
                }
                assert!(unknown(classes).is_empty(), "{classes}: {:?}", unknown(classes));
            }
        }
    }
}
