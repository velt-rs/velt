//! Tailwind-Klassen (Tailwind v4 + shadcn/ui-Tokens) direkt auf jedem `Element`.
//!
//! ```ignore
//! row().tw("flex items-center justify-between gap-2 rounded-lg border bg-card px-4 py-3 shadow-sm hover:bg-accent")
//! ```
//!
//! Klassen-Strings werden **einmal** in eine kompakte Liste von Regeln geparst und
//! danach im Thread-Local-Cache gehalten (für `&'static str` über die Zeigeradresse –
//! null Hashing, null Allokation im Hot Path).

use std::cell::RefCell;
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
    Token(&'static str, f32),
    DynamicToken(String, f32),
}

impl ColorRef {
    fn resolve(&self, t: &Theme) -> Option<Color> {
        match self {
            ColorRef::Solid(c) => Some(*c),
            ColorRef::Token(name, alpha) => t.token(name).map(|c| c.fade(*alpha)),
            ColorRef::DynamicToken(name, alpha) => t.token(name).map(|c| c.fade(*alpha)),
        }
    }
}

#[derive(Clone, Debug)]
enum Op {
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
    RowGap(f32),
    // Visual
    Bg(ColorRef),
    TextColor(ColorRef),
    Border(f32, Option<u8>),
    BorderColor(ColorRef),
    Ring(f32),
    RingColor(ColorRef),
    Radius(RadiusKind),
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
    op: Op,
}

type Compiled = Rc<Vec<Rule>>;

thread_local! {
    static STATIC_CACHE: RefCell<FxHashMap<(usize, usize), Compiled>> = RefCell::new(FxHashMap::default());
    static DYN_CACHE: RefCell<FxHashMap<String, Compiled>> = RefCell::new(FxHashMap::default());
}

pub(crate) fn apply_static(el: Element, classes: &'static str) -> Element {
    let key = (classes.as_ptr() as usize, classes.len());
    let rules = STATIC_CACHE.with(|c| {
        let mut map = c.borrow_mut();
        if let Some(r) = map.get(&key) {
            return r.clone();
        }
        let parsed = Rc::new(parse_classes(classes));
        map.insert(key, parsed.clone());
        parsed
    });
    apply_rules(el, &rules)
}

pub(crate) fn apply_dyn(el: Element, classes: &str) -> Element {
    let rules = DYN_CACHE.with(|c| {
        let mut map = c.borrow_mut();
        if let Some(r) = map.get(classes) {
            return r.clone();
        }
        if map.len() > 2048 {
            map.clear();
        }
        let parsed = Rc::new(parse_classes(classes));
        map.insert(classes.to_string(), parsed.clone());
        parsed
    });
    apply_rules(el, &rules)
}

fn apply_rules(mut el: Element, rules: &[Rule]) -> Element {
    let t = theme();
    for r in rules {
        match r.variant {
            Variant::Base => el = apply_base(el, &r.op, &t),
            Variant::Hover => {
                if let Some(f) = make_visual_op(&r.op, &t) {
                    el = el.hover(f);
                }
            }
            Variant::Active => {
                if let Some(f) = make_visual_op(&r.op, &t) {
                    el = el.active(f);
                }
            }
            Variant::Focus => {
                if let Some(f) = make_visual_op(&r.op, &t) {
                    el = el.focused(f);
                }
            }
            Variant::GroupHover => {
                if let Some(f) = make_visual_op(&r.op, &t) {
                    el = el.group_hover(f);
                }
            }
            Variant::Disabled => {
                if let Some(f) = make_visual_op(&r.op, &t) {
                    el = el.disabled_style(f);
                }
            }
        }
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

fn apply_base(mut el: Element, op: &Op, t: &Theme) -> Element {
    match op {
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
            el.layout.margin_auto |= *mask;
            el
        }
        Op::Gap(v) => el.gap(*v),
        Op::RowGap(v) => el.row_gap(*v),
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
            let s = which.unwrap_or(sides::ALL);
            el.border_sides(*w, color, s)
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
            let col = if el.visual.ring_color.a > 0.001 { el.visual.ring_color } else { t.ring.fade(0.5) };
            el.ring(*w, col)
        }
        Op::RingColor(c) => match c.resolve(t) {
            Some(col) => {
                el.visual.ring_color = col;
                if el.visual.ring_width <= 0.0 {
                    el.visual.ring_width = 2.0;
                }
                el
            }
            None => el,
        },
        Op::Radius(rk) => match rk {
            RadiusKind::None => el.radius(0.0),
            RadiusKind::Sm => el.squircle(t.radius_sm()),
            RadiusKind::Md => el.squircle(t.radius_md()),
            RadiusKind::Lg => el.squircle(t.radius_lg()),
            RadiusKind::Xl => el.squircle(t.radius_xl()),
            RadiusKind::Full => el.rounded_full(),
            RadiusKind::Px(v) => el.squircle(*v),
        },
        Op::Shadow(sk) => {
            if matches!(sk, ShadowKind::None) {
                el.visual.shadows = [None, None];
                el
            } else {
                el.shadows(resolve_shadow(*sk, t))
            }
        }
        Op::Opacity(o) => el.opacity(*o),
        Op::Scale(s) => el.scale(*s),
        Op::OffsetY(dy) => {
            let x = el.visual.offset.x;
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

fn parse_classes(classes: &str) -> Vec<Rule> {
    let mut out = Vec::new();
    for raw in classes.split_whitespace() {
        let (variant, tok) = if let Some(rest) = raw.strip_prefix("hover:") {
            (Variant::Hover, rest)
        } else if let Some(rest) = raw.strip_prefix("active:") {
            (Variant::Active, rest)
        } else if let Some(rest) = raw.strip_prefix("focus:") {
            (Variant::Focus, rest)
        } else if let Some(rest) = raw.strip_prefix("focus-visible:") {
            (Variant::Focus, rest)
        } else if let Some(rest) = raw.strip_prefix("group-hover:") {
            (Variant::GroupHover, rest)
        } else if let Some(rest) = raw.strip_prefix("disabled:") {
            (Variant::Disabled, rest)
        } else {
            (Variant::Base, raw)
        };
        if let Some(op) = parse_token(tok) {
            out.push(Rule { variant, op });
        }
    }
    out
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
    s.parse::<f32>().ok().map(|v| v * 4.0)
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
        Some((b, a)) => {
            let pct = a.parse::<f32>().ok()?;
            (b, (pct / 100.0).clamp(0.0, 1.0))
        }
        None => (spec, 1.0),
    };
    match base {
        "transparent" => return Some(ColorRef::Solid(Color::TRANSPARENT)),
        "white" => return Some(ColorRef::Solid(Color::WHITE.fade(alpha))),
        "black" => return Some(ColorRef::Solid(Color::BLACK.fade(alpha))),
        _ => {}
    }
    // Beliebiger Hex-Wert `[#18181b]`
    if let Some(arb) = base.strip_prefix('[').and_then(|x| x.strip_suffix(']'))
        && let Some(c) = crate::theme::parse_css_color(arb)
    {
        return Some(ColorRef::Solid(c.fade(alpha)));
    }
    // Tailwind-Palette (`zinc-900`, `blue-500`, `emerald-600`)
    if let Some((name, shade_str)) = base.rsplit_once('-')
        && let Ok(shade) = shade_str.parse::<u16>()
        && let Some(c) = palette(name, shade)
    {
        return Some(ColorRef::Solid(c.fade(alpha)));
    }
    // Semantisches shadcn-Token
    let known: Option<&'static str> = match base {
        "background" => Some("background"),
        "foreground" => Some("foreground"),
        "card" => Some("card"),
        "card-foreground" => Some("card-foreground"),
        "popover" => Some("popover"),
        "popover-foreground" => Some("popover-foreground"),
        "primary" => Some("primary"),
        "primary-foreground" => Some("primary-foreground"),
        "secondary" => Some("secondary"),
        "secondary-foreground" => Some("secondary-foreground"),
        "muted" => Some("muted"),
        "muted-foreground" => Some("muted-foreground"),
        "accent" => Some("accent"),
        "accent-foreground" => Some("accent-foreground"),
        "destructive" => Some("destructive"),
        "destructive-foreground" => Some("destructive-foreground"),
        "border" => Some("border"),
        "input" => Some("input"),
        "ring" => Some("ring"),
        "sidebar" => Some("sidebar"),
        "sidebar-foreground" => Some("sidebar-foreground"),
        "sidebar-primary" => Some("sidebar-primary"),
        "sidebar-accent" => Some("sidebar-accent"),
        "sidebar-border" => Some("sidebar-border"),
        "success" => Some("success"),
        "warning" => Some("warning"),
        "info" => Some("info"),
        _ => None,
    };
    if let Some(k) = known {
        return Some(ColorRef::Token(k, alpha));
    }
    if base.starts_with("chart-") {
        return Some(ColorRef::DynamicToken(base.to_string(), alpha));
    }
    None
}

fn parse_token(t: &str) -> Option<Op> {
    // Exakte Treffer zuerst (häufigste Klassen)
    match t {
        "flex" | "flex-row" => return Some(Op::Direction(Direction::Row)),
        "flex-col" => return Some(Op::Direction(Direction::Column)),
        "flex-wrap" => return Some(Op::Wrap),
        "flex-1" => return Some(Op::Flex1),
        "grow" => return Some(Op::Grow(1.0)),
        "hidden" => return Some(Op::Hidden),
        "grid" => return Some(Op::Direction(Direction::Grid)),
        "items-start" => return Some(Op::Align(Align::Start)),
        "items-center" => return Some(Op::Align(Align::Center)),
        "items-end" => return Some(Op::Align(Align::End)),
        "items-stretch" => return Some(Op::Align(Align::Stretch)),
        "self-start" => return Some(Op::SelfAlign(Align::Start)),
        "self-center" => return Some(Op::SelfAlign(Align::Center)),
        "self-end" => return Some(Op::SelfAlign(Align::End)),
        "self-stretch" => return Some(Op::SelfAlign(Align::Stretch)),
        "justify-start" => return Some(Op::Justify(Justify::Start)),
        "justify-center" => return Some(Op::Justify(Justify::Center)),
        "justify-end" => return Some(Op::Justify(Justify::End)),
        "justify-between" => return Some(Op::Justify(Justify::SpaceBetween)),
        "justify-around" => return Some(Op::Justify(Justify::SpaceAround)),
        "justify-evenly" => return Some(Op::Justify(Justify::SpaceEvenly)),
        "absolute" => return Some(Op::Absolute),
        "overflow-hidden" => return Some(Op::Clip),
        "group" => return Some(Op::Group),
        "transition" | "transition-all" | "transition-colors" => return Some(Op::Transition(Spring::SNAPPY)),
        "animate-pulse" => return Some(Op::Effect(Effect::Pulse)),
        "animate-spin" => return Some(Op::Effect(Effect::Spin)),
        "cursor-pointer" => return Some(Op::Cursor(crate::style::Cursor::Pointer)),
        "cursor-default" => return Some(Op::Cursor(crate::style::Cursor::Default)),
        "cursor-text" => return Some(Op::Cursor(crate::style::Cursor::Text)),
        "cursor-not-allowed" => return Some(Op::Cursor(crate::style::Cursor::NotAllowed)),
        // Auto-Margins
        "ml-auto" => return Some(Op::MarginAuto(sides::LEFT)),
        "mr-auto" => return Some(Op::MarginAuto(sides::RIGHT)),
        "mt-auto" => return Some(Op::MarginAuto(sides::TOP)),
        "mb-auto" => return Some(Op::MarginAuto(sides::BOTTOM)),
        "mx-auto" => return Some(Op::MarginAuto(sides::LEFT | sides::RIGHT)),
        "my-auto" => return Some(Op::MarginAuto(sides::TOP | sides::BOTTOM)),
        "m-auto" => return Some(Op::MarginAuto(sides::ALL)),
        // Borders
        "border" => return Some(Op::Border(HAIRLINE, None)),
        "border-0" => return Some(Op::Border(0.0, None)),
        "border-2" => return Some(Op::Border(2.0, None)),
        "border-t" => return Some(Op::Border(HAIRLINE, Some(sides::TOP))),
        "border-r" => return Some(Op::Border(HAIRLINE, Some(sides::RIGHT))),
        "border-b" => return Some(Op::Border(HAIRLINE, Some(sides::BOTTOM))),
        "border-l" => return Some(Op::Border(HAIRLINE, Some(sides::LEFT))),
        // Ring
        "ring" | "ring-1" => return Some(Op::Ring(1.0)),
        "ring-2" => return Some(Op::Ring(2.0)),
        "ring-3" | "ring-[3px]" => return Some(Op::Ring(3.0)),
        "ring-0" => return Some(Op::Ring(0.0)),
        // Radii
        "rounded-none" => return Some(Op::Radius(RadiusKind::None)),
        "rounded-sm" => return Some(Op::Radius(RadiusKind::Sm)),
        "rounded" | "rounded-md" => return Some(Op::Radius(RadiusKind::Md)),
        "rounded-lg" => return Some(Op::Radius(RadiusKind::Lg)),
        "rounded-xl" => return Some(Op::Radius(RadiusKind::Xl)),
        "rounded-2xl" => return Some(Op::Radius(RadiusKind::Px(16.0))),
        "rounded-3xl" => return Some(Op::Radius(RadiusKind::Px(24.0))),
        "rounded-full" => return Some(Op::Radius(RadiusKind::Full)),
        // Shadows
        "shadow-none" => return Some(Op::Shadow(ShadowKind::None)),
        "shadow-2xs" => return Some(Op::Shadow(ShadowKind::Xxs)),
        "shadow-xs" => return Some(Op::Shadow(ShadowKind::Xs)),
        "shadow" | "shadow-sm" => return Some(Op::Shadow(ShadowKind::Sm)),
        "shadow-md" => return Some(Op::Shadow(ShadowKind::Md)),
        "shadow-lg" => return Some(Op::Shadow(ShadowKind::Lg)),
        "shadow-xl" => return Some(Op::Shadow(ShadowKind::Xl)),
        "shadow-2xl" => return Some(Op::Shadow(ShadowKind::Xxl)),
        // Typografie
        "text-xs" => return Some(Op::FontSize(12.0, Some(16.0))),
        "text-sm" => return Some(Op::FontSize(14.0, Some(20.0))),
        "text-base" => return Some(Op::FontSize(16.0, Some(24.0))),
        "text-lg" => return Some(Op::FontSize(18.0, Some(28.0))),
        "text-xl" => return Some(Op::FontSize(20.0, Some(28.0))),
        "text-2xl" => return Some(Op::FontSize(24.0, Some(32.0))),
        "text-3xl" => return Some(Op::FontSize(30.0, Some(36.0))),
        "text-4xl" => return Some(Op::FontSize(36.0, Some(40.0))),
        "font-light" => return Some(Op::FontWeight(300)),
        "font-normal" => return Some(Op::FontWeight(400)),
        "font-medium" => return Some(Op::FontWeight(500)),
        "font-semibold" => return Some(Op::FontWeight(600)),
        "font-bold" => return Some(Op::FontWeight(700)),
        "font-extrabold" => return Some(Op::FontWeight(800)),
        "font-sans" => return Some(Op::FontFamily(FontFamily::Sans)),
        "font-serif" => return Some(Op::FontFamily(FontFamily::Serif)),
        "font-mono" => return Some(Op::FontFamily(FontFamily::Mono)),
        "tracking-tighter" => return Some(Op::Tracking(-0.04)),
        "tracking-tight" => return Some(Op::Tracking(-0.02)),
        "tracking-normal" => return Some(Op::Tracking(0.0)),
        "tracking-wide" => return Some(Op::Tracking(0.025)),
        "tracking-wider" => return Some(Op::Tracking(0.05)),
        "tracking-widest" => return Some(Op::Tracking(0.08)),
        "leading-none" => return Some(Op::Leading(1.0)),
        "leading-tight" => return Some(Op::Leading(1.25)),
        "leading-snug" => return Some(Op::Leading(1.375)),
        "leading-normal" => return Some(Op::Leading(1.5)),
        "leading-relaxed" => return Some(Op::Leading(1.625)),
        "text-left" => return Some(Op::TextAlign(TextAlign::Start)),
        "text-center" => return Some(Op::TextAlign(TextAlign::Center)),
        "text-right" => return Some(Op::TextAlign(TextAlign::End)),
        "whitespace-nowrap" => return Some(Op::Nowrap),
        "truncate" => return Some(Op::Truncate),
        "tabular-nums" => return Some(Op::Tabular),
        "italic" => return Some(Op::Italic),
        "uppercase" => return Some(Op::Transform(TextTransform::Upper)),
        "lowercase" => return Some(Op::Transform(TextTransform::Lower)),
        "capitalize" => return Some(Op::Transform(TextTransform::Capitalize)),
        "aspect-square" => return Some(Op::Aspect(1.0)),
        "aspect-video" => return Some(Op::Aspect(16.0 / 9.0)),
        _ => {}
    }

    // Präfix-Klassen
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
    if let Some(v) = t.strip_prefix("gap-y-") {
        return parse_space(v).map(Op::RowGap);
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
            "full" => Some(f32::INFINITY),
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
    if let Some(v) = t.strip_prefix("rounded-") {
        return parse_space(v).map(|px| Op::Radius(RadiusKind::Px(px)));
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
    if let Some(v) = t.strip_prefix("border-") {
        return parse_color(v).map(Op::BorderColor);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::div;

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
}
