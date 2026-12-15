//! Kleinere shadcn-Bausteine: Toggle-Button, Button-Gruppe, Tastenfolge, Avatar-Gruppe,
//! senkrechter Trenner, Typografie (Zitat, Lead), Collapsible, Alert-Dialog, Datei-Ablage,
//! Eingabegruppe mit Zusätzen und Fortschrittsring.

use std::rc::Rc;
use velt_core::{Color, Corners, Point, Rect, Signal, Spring};

use super::glyphs::{Glyph, Symbol, symbol};
use super::{Action, TextAction};
use velt_ui::theme;
use velt_ui::use_state;
use velt_ui::widgets::{avatar, button_destructive, button_outline, button_primary, kbd};
use velt_ui::*;

// ------------------------------------------------------------------ Toggle

/// Umschalt-Button (shadcn Toggle) – gedrückt oder nicht, z. B. „Fett“ in einer Werkzeugleiste.
pub struct Toggle {
    on: Signal<bool>,
    label: String,
    icon: Option<Symbol>,
    icon_only: bool,
    outline: bool,
    h: f32,
}

/// Umschalt-Button mit Beschriftung (Varianten: `.icon(..)`, `.icon_only()`, `.outline()`).
pub fn toggle_button(on: Signal<bool>, label: &str) -> Toggle {
    Toggle { on, label: label.to_string(), icon: None, icon_only: false, outline: false, h: 34.0 }
}

impl Toggle {
    /// Symbol vor der Beschriftung.
    pub fn icon(mut self, s: impl Into<Symbol>) -> Self {
        self.icon = Some(s.into());
        self
    }
    /// Nur das Symbol zeigen (Beschriftung wird Tooltip und Screenreader-Name).
    pub fn icon_only(mut self) -> Self {
        self.icon_only = true;
        self
    }
    /// Mit Rahmen (shadcn `variant="outline"`).
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }
    /// Kleiner (30 pt hoch).
    pub fn small(mut self) -> Self {
        self.h = 30.0;
        self
    }
    /// Größer (40 pt hoch).
    pub fn large(mut self) -> Self {
        self.h = 40.0;
        self
    }
}

impl From<Toggle> for Element {
    fn from(tg: Toggle) -> Element {
        let t = theme();
        let on = tg.on;
        let v = on.get();
        let (bg, fg) = if v { (t.accent, t.accent_foreground) } else { (Color::TRANSPARENT, t.foreground) };
        let hover = if v { t.accent } else { t.muted };
        let icon_only = tg.icon_only && tg.icon.is_some();
        let ring = t.ring.fade(0.45);
        let mut el = row()
            .h(tg.h)
            .min_w(tg.h)
            .px(if icon_only { 0.0 } else { tg.h * 0.28 })
            .gap(7.0)
            .center()
            .squircle(t.radius_md().max(6.0))
            .bg(bg)
            .color(fg)
            .when(tg.outline, |e| e.hairline(t.input).shadows(t.shadow_2xs()))
            .transition(Spring::SNAPPY)
            .hover(move |s| s.bg(hover))
            .active(|s| s.scale(0.96))
            .on_click(move |_| on.toggle())
            .focused(move |s| s.ring(2.0, ring))
            .name("Toggle")
            .role(Role::Button)
            .aria_label(tg.label.clone())
            .aria_checked(v)
            .child_opt(tg.icon.map(|s| symbol(s, if tg.h < 32.0 { 14.0 } else { 15.0 }, fg)));
        if icon_only {
            el = el.tooltip(tg.label);
        } else {
            el = el.child(text(tg.label).font_size(13.0).medium().nowrap());
        }
        el
    }
}

// ------------------------------------------------------------------ Button-Gruppe

fn join(children: Vec<Element>, vertical: bool) -> Element {
    let t = theme();
    let r = t.radius_md().max(6.0);
    let n = children.len();
    let joined = children.into_iter().enumerate().map(|(i, c)| {
        let (first, last) = (i == 0, i + 1 == n);
        let radii = if vertical {
            Corners::new(
                if first { r } else { 0.0 },
                if first { r } else { 0.0 },
                if last { r } else { 0.0 },
                if last { r } else { 0.0 },
            )
        } else {
            Corners::new(
                if first { r } else { 0.0 },
                if last { r } else { 0.0 },
                if last { r } else { 0.0 },
                if first { r } else { 0.0 },
            )
        };
        // Aneinanderstoßende Rahmen nur einmal zeichnen.
        let c = c.radii(radii);
        let shared = if vertical { sides::TOP } else { sides::LEFT };
        if first { c } else { c.border_only(sides::ALL & !shared) }
    });
    let base = if vertical { col().items_stretch() } else { row().items_center() };
    base.role(Role::Group).name("ButtonGroup").children(joined)
}

/// Buttons zu einer Leiste verbinden (shadcn Button Group), z. B. aus `button_outline(..)`.
pub fn button_group(children: Vec<Element>) -> Element {
    join(children, false)
}

/// Buttons senkrecht verbinden.
pub fn button_group_vertical(children: Vec<Element>) -> Element {
    join(children, true)
}

// ------------------------------------------------------------------ Kleinigkeiten

/// Tastenfolge aus einzelnen Kappen, z. B. `kbd_group(&["⌘", "⇧", "P"])`.
pub fn kbd_group(keys: &[&str]) -> Element {
    row().gap(4.0).items_center().name("KbdGroup").children(keys.iter().map(|k| kbd(k)))
}

/// Überlappende Avatare (`(Initialen, Farbton)`); ab `max` steht „+N“.
pub fn avatar_group(people: &[(&str, f32)], size: f32, max: usize) -> Element {
    let t = theme();
    let max = max.max(1);
    let shown = people.len().min(max);
    let rest = people.len() - shown;
    let overlap = -(size * 0.2).round();
    let mut g = row().items_center().name("AvatarGroup").role(Role::Group);
    for (i, (initials, hue)) in people.iter().take(shown).enumerate() {
        g = g.child(
            avatar(initials, *hue, size).ring(2.0, t.background).when(i > 0, |a| a.ml(overlap)).aria_label(*initials),
        );
    }
    if rest > 0 {
        g = g.child(
            stack()
                .size(size, size)
                .ml(overlap)
                .rounded_full()
                .bg(t.muted)
                .ring(2.0, t.background)
                .center()
                .child(text(format!("+{rest}")).font_size(size * 0.34).medium().color(t.muted_foreground).nowrap()),
        );
    }
    g
}

/// Senkrechter Trenner (shadcn Separator `orientation="vertical"`); Höhe z. B. `.h(20.0)`.
pub fn separator_vertical() -> Element {
    div().w(0.5).h_full().bg(theme().border).aria_hidden()
}

/// Zitat mit Linie links (shadcn Typography Blockquote).
pub fn blockquote(s: &str) -> Element {
    let t = theme();
    row()
        .w_full()
        .pl(16.0)
        .border_l(2.0, t.border)
        .child(text(s).italic().font_size(14.0).line_height(1.6).color(t.foreground))
}

/// Einleitender Absatz in größerer, gedämpfter Schrift (shadcn Typography Lead).
pub fn lead(s: &str) -> Element {
    text(s).font_size(17.0).line_height(1.55).color(theme().muted_foreground)
}

// ------------------------------------------------------------------ Collapsible

/// Auf- und zuklappbarer Bereich (shadcn Collapsible): Klick auf `trigger` schaltet `open` um.
pub fn collapsible(open: Signal<bool>, trigger: impl Into<Element>, content: impl Into<Element>) -> Element {
    let t = theme();
    let is_open = open.get();
    let ring = t.ring.fade(0.45);
    let content = content.into();
    col()
        .w_full()
        .gap(8.0)
        .name("Collapsible")
        .child(
            row()
                .w_full()
                .items_center()
                .squircle(t.radius_sm().max(5.0))
                .cursor(Cursor::Pointer)
                .on_click(move |_| open.toggle())
                .focused(move |s| s.ring(2.0, ring))
                .role(Role::Button)
                .aria_expanded(is_open)
                .child(trigger.into()),
        )
        .child_if(is_open, || {
            col().w_full().enter(Enter { opacity: 0.0, scale: 1.0, offset: Point::new(0.0, -4.0) }).child(content)
        })
}

// ------------------------------------------------------------------ Alert-Dialog

/// Bestätigungs-Dialog (shadcn Alert Dialog): schließt nur über die Buttons oder Esc,
/// nicht per Klick daneben.
pub struct AlertDialog {
    open: Signal<bool>,
    title: String,
    description: String,
    action: Option<(String, Action)>,
    cancel: String,
    destructive: bool,
}

/// Bestätigungs-Dialog; `.action("Löschen", || ..)` setzt den Hauptbutton.
pub fn alert_dialog(open: Signal<bool>, title: &str, description: &str) -> AlertDialog {
    AlertDialog {
        open,
        title: title.to_string(),
        description: description.to_string(),
        action: None,
        cancel: crate::tr("kit.cancel"),
        destructive: false,
    }
}

impl AlertDialog {
    /// Hauptbutton (schließt den Dialog nach der Aktion).
    #[track_caller]
    pub fn action<R>(mut self, label: &str, f: impl Fn() -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.action = Some((
            label.to_string(),
            Rc::new(move || {
                f();
            }),
        ));
        self
    }
    /// Beschriftung des Abbrechen-Buttons (Standard: „Abbrechen“).
    pub fn cancel(mut self, label: &str) -> Self {
        self.cancel = label.to_string();
        self
    }
    /// Hauptbutton rot (für Löschen & Co.).
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}

impl From<AlertDialog> for Element {
    fn from(d: AlertDialog) -> Element {
        let open = d.open;
        if !open.get() {
            return div().hidden(true);
        }
        let t = theme();
        let mut buttons =
            row().gap(8.0).justify_end().child(button_outline(&d.cancel).on_click(move |_| open.set(false)));
        if let Some((label, f)) = d.action {
            let b = if d.destructive { button_destructive(&label) } else { button_primary(&label) };
            buttons = buttons.child(b.on_click(move |_| {
                f();
                open.set(false);
            }));
        }
        let panel = col()
            .w(440.0)
            .p(22.0)
            .gap(18.0)
            .bg(t.popover)
            .color(t.popover_foreground)
            .squircle(t.radius_xl() + 2.0)
            .hairline(t.elevated_border())
            .shadows(t.shadow_2xl())
            .opaque()
            .name("AlertDialog")
            .role(Role::Dialog)
            .aria_label(d.title.clone())
            .aria_description(d.description.clone())
            .enter(Enter { opacity: 0.0, scale: 0.96, offset: Point::new(0.0, 10.0) })
            .child(
                col()
                    .gap(6.0)
                    .child(text(d.title).font_size(16.0).semibold())
                    .child(text(d.description).font_size(13.0).line_height(1.5).color(t.muted_foreground)),
            )
            .child(buttons);
        viewport_portal(
            stack()
                .full()
                .glass(t.overlay)
                .center()
                .opaque()
                .on_key(move |k| {
                    if k.key == Key::Escape {
                        open.set(false);
                        return true;
                    }
                    false
                })
                .enter(Enter::FADE)
                .child(panel),
        )
    }
}

// ------------------------------------------------------------------ Datei-Ablage

/// Striche gleichmäßig auf eine Kante der Länge `len` verteilen, damit beide Enden sauber an
/// den Ecken sitzen: (Anzahl, Abstand von Strichanfang zu Strichanfang).
pub(crate) fn dash_steps(len: f32, dash: f32, gap: f32) -> (usize, f32) {
    let n = ((len + gap) / (dash + gap)).round().max(1.0);
    (n as usize, (len + gap) / n)
}

/// Gestrichelter Rahmen entlang eines abgerundeten Rechtecks (Ecken durchgezogen).
fn dashed_rect(c: &mut CanvasCx, r: Rect, radius: f32, dash: f32, gap: f32, w: f32, color: Color) {
    let rad = radius.min(r.w * 0.5).min(r.h * 0.5);
    let half = w * 0.5;
    let (x0, y0, x1, y1) = (r.x + half, r.y + half, r.x + r.w - half, r.y + r.h - half);
    let mut edge = |a: Point, b: Point| {
        let len = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
        if len <= 0.0 {
            return;
        }
        let (dx, dy) = ((b.x - a.x) / len, (b.y - a.y) / len);
        let (n, step) = dash_steps(len, dash, gap);
        for k in 0..n {
            let s = k as f32 * step;
            let e = (s + step - gap).min(len);
            c.line(Point::new(a.x + dx * s, a.y + dy * s), Point::new(a.x + dx * e, a.y + dy * e), w, color);
        }
    };
    edge(Point::new(x0 + rad, y0), Point::new(x1 - rad, y0));
    edge(Point::new(x1, y0 + rad), Point::new(x1, y1 - rad));
    edge(Point::new(x1 - rad, y1), Point::new(x0 + rad, y1));
    edge(Point::new(x0, y1 - rad), Point::new(x0, y0 + rad));
    if rad > 0.5 {
        let (o, i) = (rad + half, (rad - half).max(0.0));
        c.arc(Point::new(x0 + rad - r.x, y0 + rad - r.y), o, i, 180.0, 90.0, false, color);
        c.arc(Point::new(x1 - rad - r.x, y0 + rad - r.y), o, i, 270.0, 90.0, false, color);
        c.arc(Point::new(x1 - rad - r.x, y1 - rad - r.y), o, i, 0.0, 90.0, false, color);
        c.arc(Point::new(x0 + rad - r.x, y1 - rad - r.y), o, i, 90.0, 90.0, false, color);
    }
}

/// Fläche zum Ablegen von Dateien (gestrichelter Rahmen, Symbol, Text). Die App meldet mit
/// `.active(true)`, dass gerade eine Datei darüber schwebt, und nimmt Drops selbst entgegen
/// (`velt::os::take_dropped_files()`); `.on_browse(..)` macht die Fläche zusätzlich klickbar.
pub struct DropZone {
    title: String,
    description: String,
    active: bool,
    icon: Symbol,
    on_browse: Option<Action>,
    h: f32,
}

/// Ablagefläche mit Überschrift und Hinweis.
pub fn drop_zone(title: &str, description: &str) -> DropZone {
    DropZone {
        title: title.to_string(),
        description: description.to_string(),
        active: false,
        icon: Glyph::Upload.into(),
        on_browse: None,
        h: 168.0,
    }
}

impl DropZone {
    /// Hervorheben (Datei schwebt darüber).
    pub fn active(mut self, on: bool) -> Self {
        self.active = on;
        self
    }
    /// Anderes Symbol (Standard: Upload).
    pub fn icon(mut self, s: impl Into<Symbol>) -> Self {
        self.icon = s.into();
        self
    }
    /// Klick (oder Enter) öffnet z. B. einen Dateidialog.
    #[track_caller]
    pub fn on_browse<R>(mut self, f: impl Fn() -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.on_browse = Some(Rc::new(move || {
            f();
        }));
        self
    }
    /// Höhe (Standard 168).
    pub fn height(mut self, h: f32) -> Self {
        self.h = h.max(64.0);
        self
    }
}

impl From<DropZone> for Element {
    fn from(z: DropZone) -> Element {
        let t = theme();
        let on = z.active;
        let line = if on { t.primary } else { t.muted_foreground.fade(0.45) };
        let r = t.radius_lg();
        let border = canvas(move |c| {
            let rect = Rect::new(0.0, 0.0, c.width(), c.height());
            dashed_rect(c, rect, r, 6.0, 4.0, if on { 1.5 } else { 1.0 }, line);
        })
        .absolute()
        .inset(0.0)
        .aria_hidden();
        let bubble = stack()
            .size(40.0, 40.0)
            .rounded_full()
            .bg(if on { t.primary.fade(0.14) } else { t.muted })
            .center()
            .transition(Spring::SNAPPY)
            .child(symbol(z.icon, 18.0, if on { t.primary } else { t.muted_foreground }));
        let hover = t.accent.fade(0.45);
        let ring = t.ring.fade(0.45);
        let mut el = col()
            .w_full()
            .h(z.h)
            .p(16.0)
            .gap(10.0)
            .center()
            .squircle(r)
            .bg(if on { t.primary.fade(0.05) } else { Color::TRANSPARENT })
            .transition(Spring::SNAPPY)
            .name("DropZone")
            .role(Role::Group)
            .aria_label(z.title.clone())
            .aria_description(z.description.clone())
            .child(border)
            .child(bubble)
            .child(
                col().gap(3.0).items_center().child(text(z.title).font_size(13.5).medium().text_center()).child(
                    text(z.description).font_size(12.5).line_height(1.45).color(t.muted_foreground).text_center(),
                ),
            );
        if let Some(f) = z.on_browse {
            el = el
                .hover(move |s| s.bg(hover))
                .on_click(move |_| f())
                .focused(move |s| s.ring(2.0, ring))
                .role(Role::Button);
        }
        el
    }
}

// ------------------------------------------------------------------ Eingabegruppe

/// Eingabefeld mit Zusätzen links/rechts (shadcn Input Group): Symbol, Text wie „https://“,
/// Tastenkürzel oder ein Button. Das Feld selbst nimmt die ganze Fläche ein – ein Klick auf
/// einen Text-Zusatz setzt den Cursor ins Feld.
pub struct InputGroup {
    value: Signal<String>,
    placeholder: String,
    leading: Option<Element>,
    trailing: Option<Element>,
    secure: bool,
    on_submit: Option<TextAction>,
    widths: Signal<(f32, f32)>,
}

/// Eingabegruppe um ein Textfeld.
#[track_caller]
pub fn input_group(value: Signal<String>, placeholder: &str) -> InputGroup {
    InputGroup {
        value,
        placeholder: placeholder.to_string(),
        leading: None,
        trailing: None,
        secure: false,
        on_submit: None,
        widths: use_state(|| (0.0f32, 0.0f32)),
    }
}

impl InputGroup {
    /// Beliebiger Zusatz links.
    pub fn leading(mut self, el: impl Into<Element>) -> Self {
        self.leading = Some(el.into());
        self
    }
    /// Beliebiger Zusatz rechts (z. B. ein kleiner Button).
    pub fn trailing(mut self, el: impl Into<Element>) -> Self {
        self.trailing = Some(el.into());
        self
    }
    /// Symbol links (z. B. Lupe).
    pub fn leading_icon(self, s: impl Into<Symbol>) -> Self {
        let c = theme().muted_foreground;
        self.leading(symbol(s.into(), 15.0, c))
    }
    /// Gedämpfter Text links (z. B. „https://“).
    pub fn leading_text(self, s: &str) -> Self {
        let c = theme().muted_foreground;
        self.leading(text(s).font_size(13.0).color(c).nowrap())
    }
    /// Gedämpfter Text rechts (z. B. „.com“ oder „EUR“).
    pub fn trailing_text(self, s: &str) -> Self {
        let c = theme().muted_foreground;
        self.trailing(text(s).font_size(13.0).color(c).nowrap())
    }
    /// Passwortfeld.
    pub fn secure(mut self) -> Self {
        self.secure = true;
        self
    }
    /// Enter im Feld.
    #[track_caller]
    pub fn on_submit<R>(mut self, f: impl Fn(&str) -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.on_submit = Some(Rc::new(move |s: &str| {
            f(s);
        }));
        self
    }
}

impl From<InputGroup> for Element {
    fn from(g: InputGroup) -> Element {
        let t = theme();
        let widths = g.widths;
        let (lw, tw) = widths.get();
        const PX: f32 = 11.0;
        const GAP: f32 = 8.0;
        let measure = |el: Element, right: bool| {
            let probe = canvas(move |c| {
                let w = c.width();
                let (l, r) = widths.get();
                let cur = if right { r } else { l };
                if (cur - w).abs() > 0.5 {
                    widths.set(if right { (l, w) } else { (w, r) });
                }
            })
            .absolute()
            .inset(0.0)
            .aria_hidden();
            stack().items_center().child(el).child(probe)
        };
        let has_l = g.leading.is_some();
        let has_t = g.trailing.is_some();
        let (bg, hover_border, ring) = (t.surface_input(), t.input_hover(), t.ring);
        let mut field = raw_input(g.value, g.placeholder)
            .full()
            .pl(if has_l { PX + lw + GAP } else { PX })
            .pr(if has_t { PX + tw + GAP } else { PX })
            .squircle(t.radius_md().max(6.0))
            .bg(bg)
            .hairline(t.input)
            .shadows(t.shadow_2xs())
            .font_size(13.0)
            .transition(Spring::SNAPPY)
            .hover(move |v| v.border_color(hover_border))
            .focused(move |v| v.border_color(ring).ring(2.5, ring.fade(0.32)));
        if g.secure {
            field = field.secure();
        }
        if let Some(f) = g.on_submit {
            field = field.on_submit(move |s| f(s));
        }
        let addons = row()
            .full()
            .px(PX)
            .items_center()
            .child_opt(g.leading.map(|e| measure(e, false)))
            .child(div().grow(1.0))
            .child_opt(g.trailing.map(|e| measure(e, true)));
        stack().w_full().h(34.0).name("InputGroup").child(field).child(addons)
    }
}

// ------------------------------------------------------------------ Fortschrittsring

/// Runder Fortschritt (Fluent ProgressRing, Material „circular determinate“), `value` 0…1.
/// Ab 40 pt steht die Prozentzahl in der Mitte.
pub fn progress_circle(value: f32, size: f32) -> Element {
    let t = theme();
    let v = value.clamp(0.0, 1.0);
    let (track, fill) = (t.muted, t.primary);
    let stroke = (size * 0.11).clamp(2.5, 8.0);
    let ring = canvas(move |c| {
        let r = c.width().min(c.height()) * 0.5;
        let center = Point::new(c.width() * 0.5, c.height() * 0.5);
        c.arc(center, r, r - stroke, 0.0, 360.0, false, track);
        if v > 0.0 {
            c.arc(center, r, r - stroke, -90.0, 360.0 * v, true, fill);
        }
    })
    .absolute()
    .inset(0.0);
    let pct = format!("{:.0} %", v * 100.0);
    stack()
        .size(size, size)
        .center()
        .name("ProgressCircle")
        .role(Role::ProgressBar)
        .aria_label(crate::tr("kit.progress"))
        .aria_range(v, 0.0, 1.0)
        .aria_value(pct.clone())
        .child(ring)
        .child_if(size >= 40.0, || text(pct.replace(' ', "")).font_size(size * 0.24).semibold().tabular().nowrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashes_end_flush_at_both_corners() {
        for len in [10.0_f32, 57.0, 100.0, 333.3] {
            let (n, step) = dash_steps(len, 6.0, 4.0);
            let last_end = (n - 1) as f32 * step + (step - 4.0);
            assert!((last_end - len).abs() < 1e-3, "Länge {len}: letzter Strich endet bei {last_end}");
            assert!(step - 4.0 > 0.0);
        }
        assert_eq!(dash_steps(2.0, 6.0, 4.0).0, 1, "kurze Kante: ein Strich");
    }
}
