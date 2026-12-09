//! Anzeige-Bausteine: [`empty_state`], Chips/Tags ([`chip`], [`chip_removable`], [`chip_list`])
//! und das Tag-Eingabefeld [`tag_input`].

use velt_core::{Color, Signal, Spring};

use super::focus_ring;
use crate::component::use_state;
use crate::element::*;
use crate::icons::{Icon, icon};
use crate::theme::{Theme, theme};

/// Leerer Zustand (shadcn Empty): Symbol-Kachel, Titel, Beschreibung.
/// Aktionen einfach anhängen: `empty_state(…).child(button_primary("Neu"))`.
pub fn empty_state(ic: Icon, title_text: &str, description: &str) -> Element {
    let t = theme();
    col()
        .w_full()
        .px(24.0)
        .py(28.0)
        .gap(6.0)
        .items_center()
        .squircle(t.radius_xl())
        .bg(t.muted.fade(if t.dark { 0.35 } else { 0.45 }))
        .hairline(t.border)
        .name("EmptyState")
        .child(
            stack()
                .square(44.0)
                .center()
                .mb(8.0)
                .squircle(12.0)
                .bg(t.card)
                .hairline(t.border)
                .shadows(t.shadow_sm())
                .child(icon(ic).icon_size(20.0).color(t.muted_foreground)),
        )
        .child(text(title_text).font_size(15.0).semibold().tracking(-0.01).color(t.foreground))
        .child(
            text(description)
                .font_size(13.0)
                .line_height(1.5)
                .text_center()
                .max_w(320.0)
                .color(t.muted_foreground)
                .mb(8.0),
        )
}

fn chip_base(t: Theme) -> Element {
    row()
        .h(24.0)
        .px(9.0)
        .gap(4.0)
        .items_center()
        .squircle(t.radius_sm().max(6.0))
        .bg(t.secondary)
        .color(t.secondary_foreground)
        .hairline(t.border.fade(0.6))
}

/// Statischer Chip / Tag.
pub fn chip(label_text: &str) -> Element {
    let t = theme();
    chip_base(t).name("Chip").child(text(label_text).font_size(12.0).medium().nowrap())
}

/// Chip mit ×-Knopf zum Entfernen.
pub fn chip_removable(label_text: &str, on_remove: impl Fn() + 'static) -> Element {
    let t = theme();
    let (hover, fg) = (t.foreground.fade(0.12), t.foreground);
    let x = stack()
        .square(16.0)
        .center()
        .rounded_full()
        .bg(Color::TRANSPARENT)
        .color(t.muted_foreground)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(fg))
        .active(|v| v.scale(0.88))
        .tooltip("Entfernen")
        .on_click(move |_| on_remove())
        .child(icon(Icon::X).icon_size(11.0).icon_stroke(2.2));
    chip_base(t).name("Chip").pr(4.0).child(text(label_text).font_size(12.0).medium().nowrap()).child(focus_ring(x, t))
}

/// Liste entfernbarer Chips (rutschen beim Entfernen weich nach).
pub fn chip_list(tags: Signal<Vec<String>>) -> Element {
    let list = tags.get();
    row().wrap().gap(6.0).row_gap(6.0).name("ChipList").children(list.into_iter().map(|tag| {
        let key = tag.clone();
        let rm = tag.clone();
        chip_removable(&tag, move || tags.update(|v| v.retain(|x| *x != rm)))
            .key(key)
            .animate_layout(Spring::SNAPPY)
            .enter(Enter::POP)
    }))
}

/// Tag hinzufügen: getrimmt, nicht leer, keine Dubletten (Groß/klein egal). `true` = hinzugefügt.
pub(crate) fn add_tag(tags: &mut Vec<String>, raw: &str) -> bool {
    let s = raw.trim().trim_matches(',').trim();
    if s.is_empty() || tags.iter().any(|t| t.eq_ignore_ascii_case(s)) {
        return false;
    }
    tags.push(s.to_string());
    true
}

/// Eingabefeld für Tags: Enter fügt hinzu, × entfernt (shadcn-Input-Optik).
#[track_caller]
pub fn tag_input(tags: Signal<Vec<String>>, placeholder: &str) -> Element {
    let buf = use_state(String::new);
    let t = theme();
    let list = tags.get();
    let field = raw_input(buf, placeholder.to_string()).w(120.0).h(24.0).font_size(13.0).on_submit(move |v| {
        let v = v.to_string();
        tags.update(|tg| {
            add_tag(tg, &v);
        });
        buf.set(String::new());
    });
    row()
        .w_full()
        .min_h(36.0)
        .px(6.0)
        .py(5.0)
        .wrap()
        .gap(6.0)
        .row_gap(6.0)
        .items_center()
        .squircle(t.radius_md().max(6.0))
        .bg(t.surface_input())
        .hairline(t.input)
        .shadows(t.shadow_2xs())
        .name("TagInput")
        .children(list.into_iter().map(|tag| {
            let rm = tag.clone();
            chip_removable(&tag, move || tags.update(|v| v.retain(|x| *x != rm)))
                .key(tag.clone())
                .animate_layout(Spring::SNAPPY)
                .enter(Enter::POP)
        }))
        .child(field.pl(4.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_trimmed_and_unique() {
        let mut v = vec!["Rust".to_string()];
        assert!(!add_tag(&mut v, "  "));
        assert!(!add_tag(&mut v, "rust"), "Dublette (Groß/klein egal)");
        assert!(add_tag(&mut v, "  GPU, "));
        assert_eq!(v, vec!["Rust", "GPU"]);
    }
}
