//! Lucide 1.89.0 – 2181 Icons (ISC-Lizenz, Teile MIT/Feather; siehe `LICENSE`).
//!
//! Erzeugt von `scripts/gen-lucide.py` aus dem npm-Paket `lucide-static` – nicht von Hand ändern.
//! Namen wie auf <https://lucide.dev/icons> mit `_` statt `-` (`arrow-up-right` →
//! `arrow_up_right()`); Rust-Schlüsselwörter mit `_` am Ende (`box_()`, `move_()`, `type_()`).
//! Alte Namen (z. B. `home` für `house`) funktionieren weiter.
//!
//! ```ignore
//! icon(lucide::house()).icon_size(20.0)
//! button_icon(lucide::share_2(), "Teilen")
//! ```
//! Gezeichnet mit `currentColor` als Strich (Breite aus `.icon_stroke`, Vorgabe wie die
//! eingebauten Icons) – folgt Textfarbe, Hover und Theme ohne neues Rastern.

use crate::icons::{Icon, SvgIcon};

/// `a-arrow-down` – alphabet, character, text, font, typography, direction, movement, vertical
#[inline]
pub const fn a_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "a-arrow-down",
        r#"<path d="m14 12 4 4 4-4"/><path d="M18 16V7"/><path d="m2 16 4.039-9.69a.5.5 0 0 1 .923 0L11 16"/><path d="M3.304 13h6.392"/>"#,
    ))
}

/// `a-arrow-up` – alphabet, character, text, font, typography, direction, movement, vertical
#[inline]
pub const fn a_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "a-arrow-up",
        r#"<path d="m14 11 4-4 4 4"/><path d="M18 16V7"/><path d="m2 16 4.039-9.69a.5.5 0 0 1 .923 0L11 16"/><path d="M3.304 13h6.392"/>"#,
    ))
}

/// `a-large-small` – alphabet, character, text, font, typography, letter, font size, formatting
#[inline]
pub const fn a_large_small() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "a-large-small",
        r#"<path d="m15 16 2.536-7.328a1.02 1.02 1 0 1 1.928 0L22 16"/><path d="M15.697 14h5.606"/><path d="m2 16 4.039-9.69a.5.5 0 0 1 .923 0L11 16"/><path d="M3.304 13h6.392"/>"#,
    ))
}

/// `activity` – pulse, action, motion, movement, exercise, fitness, healthcare, heart rate monitor
#[inline]
pub const fn activity() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "activity",
        r#"<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/>"#,
    ))
}

/// `ad` – alphabet, character, text, font, typography, advert, affiliate, brand
#[inline]
pub const fn ad() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ad",
        r#"<path d="M10 13H6"/><path d="M10 15v-4a2 2 0 0 0-4 0v4"/><path d="M14 14.5a.5.5 0 0 0 .5.5h1a2.5 2.5 0 0 0 2.5-2.5v-1A2.5 2.5 0 0 0 15.5 9h-1a.5.5 0 0 0-.5.5z"/><rect x="2" y="5" width="20" height="14" rx="2"/>"#,
    ))
}

/// `air-vent` – air conditioner, ac, central air, cooling, climate-control
#[inline]
pub const fn air_vent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "air-vent",
        r#"<path d="M18 17.5a2.5 2.5 0 1 1-4 2.03V12"/><path d="M6 12H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><path d="M6 8h12"/><path d="M6.6 15.572A2 2 0 1 0 10 17v-5"/>"#,
    ))
}

/// `airplay` – stream, cast, mirroring, screen, monitor, macos, osx
#[inline]
pub const fn airplay() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "airplay",
        r#"<path d="M5 17H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-1"/><path d="m12 15 5 6H7Z"/>"#,
    ))
}

/// `alarm-clock` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn alarm_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "alarm-clock",
        r#"<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2 2"/><path d="M5 3 2 6"/><path d="m22 6-3-3"/><path d="M6.38 18.7 4 21"/><path d="M17.64 18.67 20 21"/>"#,
    ))
}

/// `alarm-clock-check` – clock, time, hour, minute, second, timestamp, timer, duration
#[doc(alias = "alarm_check")]
#[inline]
pub const fn alarm_clock_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "alarm-clock-check",
        r#"<circle cx="12" cy="13" r="8"/><path d="M5 3 2 6"/><path d="m22 6-3-3"/><path d="M6.38 18.7 4 21"/><path d="M17.64 18.67 20 21"/><path d="m9 13 2 2 4-4"/>"#,
    ))
}

/// `alarm-clock-minus` – clock, time, hour, minute, second, timestamp, timer, duration
#[doc(alias = "alarm_minus")]
#[inline]
pub const fn alarm_clock_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "alarm-clock-minus",
        r#"<circle cx="12" cy="13" r="8"/><path d="M5 3 2 6"/><path d="m22 6-3-3"/><path d="M6.38 18.7 4 21"/><path d="M17.64 18.67 20 21"/><path d="M9 13h6"/>"#,
    ))
}

/// `alarm-clock-off` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn alarm_clock_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "alarm-clock-off",
        r#"<path d="M6.87 6.87a8 8 0 1 0 11.26 11.26"/><path d="M19.9 14.25a8 8 0 0 0-9.15-9.15"/><path d="m22 6-3-3"/><path d="M6.26 18.67 4 21"/><path d="m2 2 20 20"/><path d="M4 4 2 6"/>"#,
    ))
}

/// `alarm-clock-plus` – clock, time, hour, minute, second, timestamp, timer, duration
#[doc(alias = "alarm_plus")]
#[inline]
pub const fn alarm_clock_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "alarm-clock-plus",
        r#"<circle cx="12" cy="13" r="8"/><path d="M5 3 2 6"/><path d="m22 6-3-3"/><path d="M6.38 18.7 4 21"/><path d="M17.64 18.67 20 21"/><path d="M12 10v6"/><path d="M9 13h6"/>"#,
    ))
}

/// `alarm-smoke` – fire, alert, warning, detector, carbon monoxide, safety, equipment, amenities
#[inline]
pub const fn alarm_smoke() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "alarm-smoke",
        r#"<path d="M11 21c0-2.5 2-2.5 2-5"/><path d="M16 21c0-2.5 2-2.5 2-5"/><path d="m19 8-.8 3a1.25 1.25 0 0 1-1.2 1H7a1.25 1.25 0 0 1-1.2-1L5 8"/><path d="M21 3a1 1 0 0 1 1 1v2a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V4a1 1 0 0 1 1-1z"/><path d="M6 21c0-2.5 2-2.5 2-5"/>"#,
    ))
}

/// `align-center-horizontal` – center, centre, middle, items, flex, justify
#[inline]
pub const fn align_center_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-center-horizontal",
        r#"<path d="M2 12h20"/><path d="M10 16v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-4"/><path d="M10 8V4a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v4"/><path d="M20 16v1a2 2 0 0 1-2 2h-2a2 2 0 0 1-2-2v-1"/><path d="M14 8V7c0-1.1.9-2 2-2h2a2 2 0 0 1 2 2v1"/>"#,
    ))
}

/// `align-center-vertical` – center, centre, middle, items, flex, justify
#[inline]
pub const fn align_center_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-center-vertical",
        r#"<path d="M12 2v20"/><path d="M8 10H4a2 2 0 0 1-2-2V6c0-1.1.9-2 2-2h4"/><path d="M16 10h4a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2h-4"/><path d="M8 20H7a2 2 0 0 1-2-2v-2c0-1.1.9-2 2-2h1"/><path d="M16 14h1a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2h-1"/>"#,
    ))
}

/// `align-end-horizontal` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn align_end_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-end-horizontal",
        r#"<rect width="6" height="16" x="4" y="2" rx="2"/><rect width="6" height="9" x="14" y="9" rx="2"/><path d="M22 22H2"/>"#,
    ))
}

/// `align-end-vertical` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[inline]
pub const fn align_end_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-end-vertical",
        r#"<rect width="16" height="6" x="2" y="4" rx="2"/><rect width="9" height="6" x="9" y="14" rx="2"/><path d="M22 22V2"/>"#,
    ))
}

/// `align-horizontal-distribute-center` – center, centre, middle, items, flex, justify, space, evenly
#[inline]
pub const fn align_horizontal_distribute_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-horizontal-distribute-center",
        r#"<rect width="6" height="14" x="4" y="5" rx="2"/><rect width="6" height="10" x="14" y="7" rx="2"/><path d="M17 22v-5"/><path d="M17 7V2"/><path d="M7 22v-3"/><path d="M7 5V2"/>"#,
    ))
}

/// `align-horizontal-distribute-end` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[inline]
pub const fn align_horizontal_distribute_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-horizontal-distribute-end",
        r#"<rect width="6" height="14" x="4" y="5" rx="2"/><rect width="6" height="10" x="14" y="7" rx="2"/><path d="M10 2v20"/><path d="M20 2v20"/>"#,
    ))
}

/// `align-horizontal-distribute-start` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[inline]
pub const fn align_horizontal_distribute_start() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-horizontal-distribute-start",
        r#"<rect width="6" height="14" x="4" y="5" rx="2"/><rect width="6" height="10" x="14" y="7" rx="2"/><path d="M4 2v20"/><path d="M14 2v20"/>"#,
    ))
}

/// `align-horizontal-justify-center` – center, centre, middle, items, flex, justify
#[inline]
pub const fn align_horizontal_justify_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-horizontal-justify-center",
        r#"<rect width="6" height="14" x="2" y="5" rx="2"/><rect width="6" height="10" x="16" y="7" rx="2"/><path d="M12 2v20"/>"#,
    ))
}

/// `align-horizontal-justify-end` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[inline]
pub const fn align_horizontal_justify_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-horizontal-justify-end",
        r#"<rect width="6" height="14" x="2" y="5" rx="2"/><rect width="6" height="10" x="12" y="7" rx="2"/><path d="M22 2v20"/>"#,
    ))
}

/// `align-horizontal-justify-start` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[inline]
pub const fn align_horizontal_justify_start() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-horizontal-justify-start",
        r#"<rect width="6" height="14" x="6" y="5" rx="2"/><rect width="6" height="10" x="16" y="7" rx="2"/><path d="M2 2v20"/>"#,
    ))
}

/// `align-horizontal-space-around` – center, items, flex, justify, distribute, between
#[inline]
pub const fn align_horizontal_space_around() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-horizontal-space-around",
        r#"<rect width="6" height="10" x="9" y="7" rx="2"/><path d="M4 22V2"/><path d="M20 22V2"/>"#,
    ))
}

/// `align-horizontal-space-between` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[inline]
pub const fn align_horizontal_space_between() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-horizontal-space-between",
        r#"<rect width="6" height="14" x="3" y="5" rx="2"/><rect width="6" height="10" x="15" y="7" rx="2"/><path d="M3 2v20"/><path d="M21 2v20"/>"#,
    ))
}

/// `align-start-horizontal` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn align_start_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-start-horizontal",
        r#"<rect width="6" height="16" x="4" y="6" rx="2"/><rect width="6" height="9" x="14" y="6" rx="2"/><path d="M22 2H2"/>"#,
    ))
}

/// `align-start-vertical` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[inline]
pub const fn align_start_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-start-vertical",
        r#"<rect width="9" height="6" x="6" y="14" rx="2"/><rect width="16" height="6" x="6" y="4" rx="2"/><path d="M2 2v20"/>"#,
    ))
}

/// `align-vertical-distribute-center` – center, centre, middle, items, flex, justify, space, evenly
#[inline]
pub const fn align_vertical_distribute_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-vertical-distribute-center",
        r#"<path d="M22 17h-3"/><path d="M22 7h-5"/><path d="M5 17H2"/><path d="M7 7H2"/><rect x="5" y="14" width="14" height="6" rx="2"/><rect x="7" y="4" width="10" height="6" rx="2"/>"#,
    ))
}

/// `align-vertical-distribute-end` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn align_vertical_distribute_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-vertical-distribute-end",
        r#"<rect width="14" height="6" x="5" y="14" rx="2"/><rect width="10" height="6" x="7" y="4" rx="2"/><path d="M2 20h20"/><path d="M2 10h20"/>"#,
    ))
}

/// `align-vertical-distribute-start` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn align_vertical_distribute_start() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-vertical-distribute-start",
        r#"<rect width="14" height="6" x="5" y="14" rx="2"/><rect width="10" height="6" x="7" y="4" rx="2"/><path d="M2 14h20"/><path d="M2 4h20"/>"#,
    ))
}

/// `align-vertical-justify-center` – center, centre, middle, items, flex, justify, distribute, between
#[inline]
pub const fn align_vertical_justify_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-vertical-justify-center",
        r#"<rect width="14" height="6" x="5" y="16" rx="2"/><rect width="10" height="6" x="7" y="2" rx="2"/><path d="M2 12h20"/>"#,
    ))
}

/// `align-vertical-justify-end` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn align_vertical_justify_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-vertical-justify-end",
        r#"<rect width="14" height="6" x="5" y="12" rx="2"/><rect width="10" height="6" x="7" y="2" rx="2"/><path d="M2 22h20"/>"#,
    ))
}

/// `align-vertical-justify-start` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn align_vertical_justify_start() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-vertical-justify-start",
        r#"<rect width="14" height="6" x="5" y="16" rx="2"/><rect width="10" height="6" x="7" y="6" rx="2"/><path d="M2 2h20"/>"#,
    ))
}

/// `align-vertical-space-around` – center, items, flex, justify, distribute, between
#[inline]
pub const fn align_vertical_space_around() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-vertical-space-around",
        r#"<rect width="10" height="6" x="7" y="9" rx="2"/><path d="M22 20H2"/><path d="M22 4H2"/>"#,
    ))
}

/// `align-vertical-space-between` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn align_vertical_space_between() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "align-vertical-space-between",
        r#"<rect width="14" height="6" x="5" y="15" rx="2"/><rect width="10" height="6" x="7" y="3" rx="2"/><path d="M2 21h20"/><path d="M2 3h20"/>"#,
    ))
}

/// `ambulance` – ambulance, emergency, medical, vehicle, siren, healthcare, transportation, rescue
#[inline]
pub const fn ambulance() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ambulance",
        r#"<path d="M10 10H6"/><path d="M14 18V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v11a1 1 0 0 0 1 1h2"/><path d="M19 18h2a1 1 0 0 0 1-1v-3.28a1 1 0 0 0-.684-.948l-1.923-.641a1 1 0 0 1-.578-.502l-1.539-3.076A1 1 0 0 0 16.382 8H14"/><path d="M8 8v4"/><path d="M9 18h6"/><circle cx="17" cy="18" r="2"/><circle cx="7" cy="18" r="2"/>"#,
    ))
}

/// `ampersand` – and, typography, operator, join, concatenate, code, &
#[inline]
pub const fn ampersand() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ampersand",
        r#"<path d="M16 12h3"/><path d="M17.5 12a8 8 0 0 1-8 8A4.5 4.5 0 0 1 5 15.5c0-6 8-4 8-8.5a3 3 0 1 0-6 0c0 3 2.5 8.5 12 13"/>"#,
    ))
}

/// `ampersands` – and, operator, then, code, &&
#[inline]
pub const fn ampersands() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ampersands",
        r#"<path d="M10 17c-5-3-7-7-7-9a2 2 0 0 1 4 0c0 2.5-5 2.5-5 6 0 1.7 1.3 3 3 3 2.8 0 5-2.2 5-5"/><path d="M22 17c-5-3-7-7-7-9a2 2 0 0 1 4 0c0 2.5-5 2.5-5 6 0 1.7 1.3 3 3 3 2.8 0 5-2.2 5-5"/>"#,
    ))
}

/// `amphora` – pottery, artifact, artefact, vase, ceramics, clay, archaeology, museum
#[inline]
pub const fn amphora() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "amphora",
        r#"<path d="M10 2v5.632c0 .424-.272.795-.653.982A6 6 0 0 0 6 14c.006 4 3 7 5 8"/><path d="M10 5H8a2 2 0 0 0 0 4h.68"/><path d="M14 2v5.632c0 .424.272.795.652.982A6 6 0 0 1 18 14c0 4-3 7-5 8"/><path d="M14 5h2a2 2 0 0 1 0 4h-.68"/><path d="M18 22H6"/><path d="M9 2h6"/>"#,
    ))
}

/// `anchor` – ship
#[inline]
pub const fn anchor() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "anchor",
        r#"<path d="M12 6v16"/><path d="m19 13 2-1a9 9 0 0 1-18 0l2 1"/><path d="M9 11h6"/><circle cx="12" cy="4" r="2"/>"#,
    ))
}

/// `angle` – angle, degree, corner, geometry, measure, math, rotate, vertex
#[inline]
pub const fn angle() -> Icon {
    Icon::Svg(SvgIcon::lucide("angle", r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M3 11a10 10 0 0 1 10 10"/>"#))
}

/// `antenna` – signal, connection, connectivity, tv, television, broadcast, live, frequency
#[inline]
pub const fn antenna() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "antenna",
        r#"<path d="M2 12 7 2"/><path d="m7 12 5-10"/><path d="m12 12 5-10"/><path d="m17 12 5-10"/><path d="M4.5 7h15"/><path d="M12 16v6"/>"#,
    ))
}

/// `anvil` – metal, iron, alloy, materials, heavy, weight, blacksmith, forge
#[inline]
pub const fn anvil() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "anvil",
        r#"<path d="M7 10H6a4 4 0 0 1-4-4 1 1 0 0 1 1-1h4"/><path d="M7 5a1 1 0 0 1 1-1h13a1 1 0 0 1 1 1 7 7 0 0 1-7 7H8a1 1 0 0 1-1-1z"/><path d="M9 12v5"/><path d="M15 12v5"/><path d="M5 20a3 3 0 0 1 3-3h8a3 3 0 0 1 3 3 1 1 0 0 1-1 1H6a1 1 0 0 1-1-1"/>"#,
    ))
}

/// `aperture` – camera, photo, pictures, shutter, exposure
#[inline]
pub const fn aperture() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "aperture",
        r#"<circle cx="12" cy="12" r="10"/><path d="m14.31 8 5.74 9.94"/><path d="M9.69 8h11.48"/><path d="m7.38 12 5.74-9.94"/><path d="M9.69 16 3.95 6.06"/><path d="M14.31 16H2.83"/><path d="m16.62 12-5.74 9.94"/>"#,
    ))
}

/// `app-window` – application, app, window, gui, interface, modal, popup, menu bar
#[inline]
pub const fn app_window() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "app-window",
        r#"<rect x="2" y="4" width="20" height="16" rx="2"/><path d="M14 4v4"/><path d="M18 4v4"/><path d="M2 8h20"/>"#,
    ))
}

/// `app-window-mac` – application, app, window, gui, interface, modal, popup, menu bar
#[inline]
pub const fn app_window_mac() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "app-window-mac",
        r#"<rect width="20" height="16" x="2" y="4" rx="2"/><path d="M6 8h.01"/><path d="M10 8h.01"/><path d="M14 8h.01"/>"#,
    ))
}

/// `app-window-mac-minus` – application, app, window, gui, interface, modal, popup, menu bar
#[inline]
pub const fn app_window_mac_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "app-window-mac-minus",
        r#"<path d="M10 8h.01"/><path d="M13.354 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v7"/><path d="M16 17h6"/><path d="M6 8h.01"/>"#,
    ))
}

/// `app-window-mac-plus` – application, app, window, gui, interface, modal, popup, menu bar
#[inline]
pub const fn app_window_mac_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "app-window-mac-plus",
        r#"<path d="M10 8h.01"/><path d="M16 17h6"/><path d="M19 14v6"/><path d="M22 11V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h9"/><path d="M6 8h.01"/>"#,
    ))
}

/// `app-window-mac-x` – application, app, window, gui, interface, modal, popup, menu bar
#[inline]
pub const fn app_window_mac_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "app-window-mac-x",
        r#"<path d="M10 8h.01"/><path d="M12.5 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4.5"/><path d="m16.5 14.5 5 5"/><path d="m21.5 14.5-5 5"/><path d="M6 8h.01"/>"#,
    ))
}

/// `app-window-minus` – application, app, window, gui, interface, modal, popup, menu bar
#[inline]
pub const fn app_window_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "app-window-minus",
        r#"<path d="M13.354 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v7"/><path d="M14 4v4"/><path d="M16 17h6"/><path d="M18 4v4"/><path d="M22 8H2"/>"#,
    ))
}

/// `app-window-plus` – application, app, window, gui, interface, modal, popup, menu bar
#[inline]
pub const fn app_window_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "app-window-plus",
        r#"<path d="M14 4v4"/><path d="M16 17h6"/><path d="M18 4v4"/><path d="M19 14v6"/><path d="M2 8h20"/><path d="M22 11V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h9"/>"#,
    ))
}

/// `app-window-x` – application, app, window, gui, interface, modal, popup, menu bar
#[inline]
pub const fn app_window_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "app-window-x",
        r#"<path d="M12.5 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4.5"/><path d="M14 4v4"/><path d="m16.5 14.5 5 5"/><path d="M18 4v4"/><path d="M2 8h20"/><path d="m21.5 14.5-5 5"/>"#,
    ))
}

/// `apple` – fruit, food, healthy, snack, nutrition, fresh, produce, grocery
#[inline]
pub const fn apple() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "apple",
        r#"<path d="M12 6.528V3a1 1 0 0 1 1-1"/><path d="M18.237 21A15 15 0 0 0 22 11a6 6 0 0 0-10-4.472A6 6 0 0 0 2 11a15.1 15.1 0 0 0 3.763 10 3 3 0 0 0 3.648.648 5.5 5.5 0 0 1 5.178 0A3 3 0 0 0 18.237 21"/>"#,
    ))
}

/// `archive` – index, backup, box, storage, records
#[inline]
pub const fn archive() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "archive",
        r#"<rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/>"#,
    ))
}

/// `archive-arrow-down` – index, backup, box, storage, records, unarchive, email, download
#[inline]
pub const fn archive_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "archive-arrow-down",
        r#"<path d="M12 13v8"/><path d="M20 8v11a2 2 0 0 1-2 2h-.343"/><path d="M4 8v11a2 2 0 0 0 2 2h.343"/><path d="m9 18 3 3 3-3"/><rect x="2" y="3" width="20" height="5" rx="1"/>"#,
    ))
}

/// `archive-arrow-up` – index, backup, box, storage, records, unarchive
#[doc(alias = "archive_restore")]
#[inline]
pub const fn archive_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "archive-arrow-up",
        r#"<path d="M12 13v8"/><path d="M20 8v11a2 2 0 0 1-2 2h-2"/><path d="M4 8v11a2 2 0 0 0 2 2h2"/><path d="m9 16 3-3 3 3"/><rect x="2" y="3" width="20" height="5" rx="1"/>"#,
    ))
}

/// `archive-x` – index, backup, box, storage, records, x, remove, delete
#[inline]
pub const fn archive_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "archive-x",
        r#"<rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="m9.5 17 5-5"/><path d="m9.5 12 5 5"/>"#,
    ))
}

/// `armchair` – sofa, furniture, leisure, lounge, loveseat, couch
#[inline]
pub const fn armchair() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "armchair",
        r#"<path d="M19 9V6a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v3"/><path d="M3 16a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-5a2 2 0 0 0-4 0v1.5a.5.5 0 0 1-.5.5h-9a.5.5 0 0 1-.5-.5V11a2 2 0 0 0-4 0z"/><path d="M5 18v2"/><path d="M19 18v2"/>"#,
    ))
}

/// `armenian-dram` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn armenian_dram() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "armenian-dram",
        r#"<path d="M11 10h8"/><path d="M11 14h8"/><path d="M17 20V10a6 6 0 0 0-12 0"/>"#,
    ))
}

/// `arrow-big-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn arrow_big_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-big-down",
        r#"<path d="M9 5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v6a1 1 0 0 0 1 1h3.293a.707.707 0 0 1 .5 1.207l-7.086 7.086a1 1 0 0 1-1.414 0l-7.086-7.086a.707.707 0 0 1 .5-1.207H8a1 1 0 0 0 1-1z"/>"#,
    ))
}

/// `arrow-big-down-dash` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn arrow_big_down_dash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-big-down-dash",
        r#"<path d="M14 8a1 1 0 0 1 1 1v2a1 1 0 0 0 1 1h3.293a.707.707 0 0 1 .5 1.207l-6.939 6.939a1.207 1.207 0 0 1-1.708 0l-6.94-6.94a.707.707 0 0 1 .5-1.206H8a1 1 0 0 0 1-1V9a1 1 0 0 1 1-1z"/><path d="M9 4h6"/>"#,
    ))
}

/// `arrow-big-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[inline]
pub const fn arrow_big_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-big-left",
        r#"<path d="M10.793 19.793a.707.707 0 0 0 1.207-.5V16a1 1 0 0 1 1-1h6a1 1 0 0 0 1-1v-4a1 1 0 0 0-1-1h-6a1 1 0 0 1-1-1V4.707a.707.707 0 0 0-1.207-.5l-6.94 6.94a1.207 1.207 0 0 0 0 1.707z"/>"#,
    ))
}

/// `arrow-big-left-dash` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[inline]
pub const fn arrow_big_left_dash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-big-left-dash",
        r#"<path d="M13 9a1 1 0 0 1-1-1V4.707a.707.707 0 0 0-1.207-.5l-6.94 6.94a1.207 1.207 0 0 0 0 1.707l6.94 6.94a.707.707 0 0 0 1.207-.5V16a1 1 0 0 1 1-1h2a1 1 0 0 0 1-1v-4a1 1 0 0 0-1-1z"/><path d="M20 9v6"/>"#,
    ))
}

/// `arrow-big-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[inline]
pub const fn arrow_big_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-big-right",
        r#"<path d="M13.207 19.793a.707.707 0 0 1-1.207-.5V16a1 1 0 0 0-1-1H5a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1h6a1 1 0 0 0 1-1V4.707a.707.707 0 0 1 1.207-.5l6.94 6.94a1.207 1.207 0 0 1 0 1.707z"/>"#,
    ))
}

/// `arrow-big-right-dash` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[inline]
pub const fn arrow_big_right_dash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-big-right-dash",
        r#"<path d="M11 9a1 1 0 0 0 1-1V4.707a.707.707 0 0 1 1.207-.5l6.94 6.94a1.207 1.207 0 0 1 0 1.707l-6.94 6.94a.707.707 0 0 1-1.207-.5V16a1 1 0 0 0-1-1H9a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z"/><path d="M4 9v6"/>"#,
    ))
}

/// `arrow-big-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrow_big_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-big-up",
        r#"<path d="M9 19a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1v-6a1 1 0 0 1 1-1h3.293a.707.707 0 0 0 .5-1.207l-7.086-7.086a1 1 0 0 0-1.414 0l-7.086 7.086a.707.707 0 0 0 .5 1.207H8a1 1 0 0 1 1 1z"/>"#,
    ))
}

/// `arrow-big-up-dash` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrow_big_up_dash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-big-up-dash",
        r#"<path d="M14 16a1 1 0 0 0 1-1v-2a1 1 0 0 1 1-1h3.293a.707.707 0 0 0 .5-1.207l-6.939-6.939a1.207 1.207 0 0 0-1.708 0l-6.94 6.94a.707.707 0 0 0 .5 1.206H8a1 1 0 0 1 1 1v2a1 1 0 0 0 1 1z"/><path d="M9 20h6"/>"#,
    ))
}

/// `arrow-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("arrow-down", r#"<path d="M12 5v14"/><path d="m19 12-7 7-7-7"/>"#))
}

/// `arrow-down-0-1` – digit, number, numeral, numeric, numerical, direction, movement, vertical
#[doc(alias = "arrow_down_01")]
#[inline]
pub const fn arrow_down_0_1() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-0-1",
        r#"<path d="m3 16 4 4 4-4"/><path d="M7 20V4"/><rect x="15" y="4" width="4" height="6" ry="2"/><path d="M17 20v-6h-2"/><path d="M15 20h4"/>"#,
    ))
}

/// `arrow-down-1-0` – digit, number, numeral, numeric, numerical, direction, movement, vertical
#[doc(alias = "arrow_down_10")]
#[inline]
pub const fn arrow_down_1_0() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-1-0",
        r#"<path d="m3 16 4 4 4-4"/><path d="M7 20V4"/><path d="M17 10V4h-2"/><path d="M15 10h4"/><rect x="15" y="14" width="4" height="6" ry="2"/>"#,
    ))
}

/// `arrow-down-a-z` – alphabet, character, text, font, typography, direction, movement, vertical
#[doc(alias = "arrow_down_az")]
#[inline]
pub const fn arrow_down_a_z() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-a-z",
        r#"<path d="m3 16 4 4 4-4"/><path d="M7 20V4"/><path d="M20 8h-5"/><path d="M15 10V6.5a2.5 2.5 0 0 1 5 0V10"/><path d="M15 14h5l-5 6h5"/>"#,
    ))
}

/// `arrow-down-from-line` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn arrow_down_from_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-from-line",
        r#"<path d="M19 3H5"/><path d="M12 21V7"/><path d="m6 15 6 6 6-6"/>"#,
    ))
}

/// `arrow-down-left` – direction, movement, diagonal, southwest, south-west, south west
#[inline]
pub const fn arrow_down_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("arrow-down-left", r#"<path d="M17 7 7 17"/><path d="M17 17H7V7"/>"#))
}

/// `arrow-down-narrow-wide` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn arrow_down_narrow_wide() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-narrow-wide",
        r#"<path d="m3 16 4 4 4-4"/><path d="M7 20V4"/><path d="M11 4h4"/><path d="M11 8h7"/><path d="M11 12h10"/>"#,
    ))
}

/// `arrow-down-right` – direction, movement, diagonal, southeast, south-east, south east
#[inline]
pub const fn arrow_down_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("arrow-down-right", r#"<path d="m7 7 10 10"/><path d="M17 7v10H7"/>"#))
}

/// `arrow-down-to-dot` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn arrow_down_to_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-to-dot",
        r#"<path d="M12 2v14"/><path d="m19 9-7 7-7-7"/><circle cx="12" cy="21" r="1"/>"#,
    ))
}

/// `arrow-down-to-line` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn arrow_down_to_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-to-line",
        r#"<path d="M12 17V3"/><path d="m6 11 6 6 6-6"/><path d="M19 21H5"/>"#,
    ))
}

/// `arrow-down-up` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn arrow_down_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-up",
        r#"<path d="m3 16 4 4 4-4"/><path d="M7 20V4"/><path d="m21 8-4-4-4 4"/><path d="M17 4v16"/>"#,
    ))
}

/// `arrow-down-wide-narrow` – direction, movement, vertical, downward, downwards, south, descend, page down
#[doc(alias = "sort_desc")]
#[inline]
pub const fn arrow_down_wide_narrow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-wide-narrow",
        r#"<path d="m3 16 4 4 4-4"/><path d="M7 20V4"/><path d="M11 4h10"/><path d="M11 8h7"/><path d="M11 12h4"/>"#,
    ))
}

/// `arrow-down-z-a` – alphabet, character, text, font, typography, direction, movement, vertical
#[doc(alias = "arrow_down_za")]
#[inline]
pub const fn arrow_down_z_a() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-down-z-a",
        r#"<path d="m3 16 4 4 4-4"/><path d="M7 4v16"/><path d="M15 4h5l-5 6h5"/><path d="M15 20v-3.5a2.5 2.5 0 0 1 5 0V20"/><path d="M20 18h-5"/>"#,
    ))
}

/// `arrow-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[inline]
pub const fn arrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("arrow-left", r#"<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>"#))
}

/// `arrow-left-from-line` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[inline]
pub const fn arrow_left_from_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-left-from-line",
        r#"<path d="m9 6-6 6 6 6"/><path d="M3 12h14"/><path d="M21 19V5"/>"#,
    ))
}

/// `arrow-left-right` – direction, movement, horizontal, leftward, leftwards, west, rightward, rightwards
#[inline]
pub const fn arrow_left_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-left-right",
        r#"<path d="M8 3 4 7l4 4"/><path d="M4 7h16"/><path d="m16 21 4-4-4-4"/><path d="M20 17H4"/>"#,
    ))
}

/// `arrow-left-to-line` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[inline]
pub const fn arrow_left_to_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-left-to-line",
        r#"<path d="M3 19V5"/><path d="m13 6-6 6 6 6"/><path d="M7 12h14"/>"#,
    ))
}

/// `arrow-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[inline]
pub const fn arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("arrow-right", r#"<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>"#))
}

/// `arrow-right-from-line` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[inline]
pub const fn arrow_right_from_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-right-from-line",
        r#"<path d="M3 5v14"/><path d="M21 12H7"/><path d="m15 18 6-6-6-6"/>"#,
    ))
}

/// `arrow-right-left` – direction, movement, horizontal, rightward, rightwards, east, leftward, leftwards
#[inline]
pub const fn arrow_right_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-right-left",
        r#"<path d="m16 3 4 4-4 4"/><path d="M20 7H4"/><path d="m8 21-4-4 4-4"/><path d="M4 17h16"/>"#,
    ))
}

/// `arrow-right-to-line` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[inline]
pub const fn arrow_right_to_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-right-to-line",
        r#"<path d="M17 12H3"/><path d="m11 18 6-6-6-6"/><path d="M21 5v14"/>"#,
    ))
}

/// `arrow-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("arrow-up", r#"<path d="m5 12 7-7 7 7"/><path d="M12 19V5"/>"#))
}

/// `arrow-up-0-1` – digit, number, numeral, numeric, numerical, direction, movement, vertical
#[doc(alias = "arrow_up_01")]
#[inline]
pub const fn arrow_up_0_1() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-0-1",
        r#"<path d="m3 8 4-4 4 4"/><path d="M7 4v16"/><rect x="15" y="4" width="4" height="6" ry="2"/><path d="M17 20v-6h-2"/><path d="M15 20h4"/>"#,
    ))
}

/// `arrow-up-1-0` – digit, number, numeral, numeric, numerical, direction, movement, vertical
#[doc(alias = "arrow_up_10")]
#[inline]
pub const fn arrow_up_1_0() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-1-0",
        r#"<path d="m3 8 4-4 4 4"/><path d="M7 4v16"/><path d="M17 10V4h-2"/><path d="M15 10h4"/><rect x="15" y="14" width="4" height="6" ry="2"/>"#,
    ))
}

/// `arrow-up-a-z` – alphabet, character, text, font, typography, direction, movement, vertical
#[doc(alias = "arrow_up_az")]
#[inline]
pub const fn arrow_up_a_z() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-a-z",
        r#"<path d="m3 8 4-4 4 4"/><path d="M7 4v16"/><path d="M20 8h-5"/><path d="M15 10V6.5a2.5 2.5 0 0 1 5 0V10"/><path d="M15 14h5l-5 6h5"/>"#,
    ))
}

/// `arrow-up-down` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrow_up_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-down",
        r#"<path d="m21 16-4 4-4-4"/><path d="M17 20V4"/><path d="m3 8 4-4 4 4"/><path d="M7 4v16"/>"#,
    ))
}

/// `arrow-up-from-dot` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrow_up_from_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-from-dot",
        r#"<path d="m5 9 7-7 7 7"/><path d="M12 16V2"/><circle cx="12" cy="21" r="1"/>"#,
    ))
}

/// `arrow-up-from-line` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrow_up_from_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-from-line",
        r#"<path d="m18 9-6-6-6 6"/><path d="M12 3v14"/><path d="M5 21h14"/>"#,
    ))
}

/// `arrow-up-left` – direction, movement, diagonal, northwest, north-west, north west
#[inline]
pub const fn arrow_up_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("arrow-up-left", r#"<path d="M7 17V7h10"/><path d="M17 17 7 7"/>"#))
}

/// `arrow-up-narrow-wide` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[doc(alias = "sort_asc")]
#[inline]
pub const fn arrow_up_narrow_wide() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-narrow-wide",
        r#"<path d="m3 8 4-4 4 4"/><path d="M7 4v16"/><path d="M11 12h4"/><path d="M11 16h7"/><path d="M11 20h10"/>"#,
    ))
}

/// `arrow-up-right` – direction, movement, diagonal, northeast, north-east, north east
#[inline]
pub const fn arrow_up_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("arrow-up-right", r#"<path d="M7 7h10v10"/><path d="M7 17 17 7"/>"#))
}

/// `arrow-up-to-line` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrow_up_to_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-to-line",
        r#"<path d="M5 3h14"/><path d="m18 13-6-6-6 6"/><path d="M12 7v14"/>"#,
    ))
}

/// `arrow-up-wide-narrow` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrow_up_wide_narrow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-wide-narrow",
        r#"<path d="m3 8 4-4 4 4"/><path d="M7 4v16"/><path d="M11 12h10"/><path d="M11 16h7"/><path d="M11 20h4"/>"#,
    ))
}

/// `arrow-up-z-a` – alphabet, character, text, font, typography, direction, movement, vertical
#[doc(alias = "arrow_up_za")]
#[inline]
pub const fn arrow_up_z_a() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrow-up-z-a",
        r#"<path d="m3 8 4-4 4 4"/><path d="M7 4v16"/><path d="M15 4h5l-5 6h5"/><path d="M15 20v-3.5a2.5 2.5 0 0 1 5 0V20"/><path d="M20 18h-5"/>"#,
    ))
}

/// `arrows-from-axis-dashed-horizontal` – dashed, dotted, broken line, expand, unfold
#[doc(alias = "unfold_vertical")]
#[inline]
pub const fn arrows_from_axis_dashed_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-from-axis-dashed-horizontal",
        r#"<path d="M10 12H8"/><path d="M12 16v6"/><path d="M12 2v6"/><path d="M16 12h-2"/><path d="M22 12h-2"/><path d="M4 12H2"/><path d="m9 19 3 3 3-3"/><path d="m9 5 3-3 3 3"/>"#,
    ))
}

/// `arrows-from-axis-dashed-vertical` – dashed, dotted, broken line, expand, unfold
#[doc(alias = "unfold_horizontal")]
#[inline]
pub const fn arrows_from_axis_dashed_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-from-axis-dashed-vertical",
        r#"<path d="M12 10V8"/><path d="M12 16v-2"/><path d="M12 22v-2"/><path d="M12 4V2"/><path d="m19 15 3-3-3-3"/><path d="M22 12h-6"/><path d="m5 15-3-3 3-3"/><path d="M8 12H2"/>"#,
    ))
}

/// `arrows-from-axis-horizontal` – expand, unfold
#[inline]
pub const fn arrows_from_axis_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-from-axis-horizontal",
        r#"<path d="M12 16v6"/><path d="M12 2v6"/><path d="m15 19-3 3-3-3"/><path d="m15 5-3-3-3 3"/><path d="M22 12H2"/>"#,
    ))
}

/// `arrows-from-axis-vertical` – expand, unfold
#[inline]
pub const fn arrows_from_axis_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-from-axis-vertical",
        r#"<path d="M12 22V2"/><path d="m19 15 3-3-3-3"/><path d="M22 12h-6"/><path d="m5 15-3-3 3-3"/><path d="M8 12H2"/>"#,
    ))
}

/// `arrows-to-axis-dashed-horizontal` – dashed, dotted, broken line, collapse, fold
#[doc(alias = "fold_vertical")]
#[inline]
pub const fn arrows_to_axis_dashed_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-to-axis-dashed-horizontal",
        r#"<path d="M10 12H8"/><path d="M12 22v-6"/><path d="M12 8V2"/><path d="m15 19-3-3-3 3"/><path d="m15 5-3 3-3-3"/><path d="M16 12h-2"/><path d="M22 12h-2"/><path d="M4 12H2"/>"#,
    ))
}

/// `arrows-to-axis-dashed-vertical` – dashed, dotted, broken line, collapse, fold
#[doc(alias = "fold_horizontal")]
#[inline]
pub const fn arrows_to_axis_dashed_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-to-axis-dashed-vertical",
        r#"<path d="M12 10V8"/><path d="M12 16v-2"/><path d="M12 22v-2"/><path d="M12 4V2"/><path d="M16 12h6"/><path d="m19 15-3-3 3-3"/><path d="M2 12h6"/><path d="m5 15 3-3-3-3"/>"#,
    ))
}

/// `arrows-to-axis-horizontal` – collapse, fold
#[inline]
pub const fn arrows_to_axis_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-to-axis-horizontal",
        r#"<path d="M12 22v-6"/><path d="M12 8V2"/><path d="m15 19-3-3-3 3"/><path d="m15 5-3 3-3-3"/><path d="M22 12H2"/>"#,
    ))
}

/// `arrows-to-axis-vertical` – collapse, fold
#[inline]
pub const fn arrows_to_axis_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-to-axis-vertical",
        r#"<path d="M12 22V2"/><path d="M16 12h6"/><path d="m19 15-3-3 3-3"/><path d="M2 12h6"/><path d="m5 15 3-3-3-3"/>"#,
    ))
}

/// `arrows-up-from-line` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn arrows_up_from_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "arrows-up-from-line",
        r#"<path d="m4 6 3-3 3 3"/><path d="M7 17V3"/><path d="m14 6 3-3 3 3"/><path d="M17 17V3"/><path d="M4 21h16"/>"#,
    ))
}

/// `asterisk` – symbol, mark, pointer, pencil, sign, alert, notification, indicator
#[inline]
pub const fn asterisk() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "asterisk",
        r#"<path d="M12 5v14"/><path d="m18.065 8.496-12.125 7"/><path d="m5.94 8.504 12.125 7"/>"#,
    ))
}

/// `asterism` – asterisk, fediverse, activitypub, symbol, typography, social, decentralized, federation
#[inline]
pub const fn asterism() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "asterism",
        r#"<path d="M12 2v8"/><path d="m14.5 15 7 4"/><path d="m14.5 19 7-4"/><path d="M18 13v8"/><path d="m2.5 15 7 4"/><path d="m2.5 19 7-4"/><path d="M6 13v8"/><path d="m8.5 4 7 4"/><path d="m8.5 8 7-4"/>"#,
    ))
}

/// `astroid` – star, math, shape, curve, sharp, four-pointed, hypocycloid, ai
#[inline]
pub const fn astroid() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "astroid",
        r#"<path d="M12.983 21.186a1 1 0 0 1-1.966 0 10 10 0 0 0-8.203-8.203 1 1 0 0 1 0-1.966 10 10 0 0 0 8.203-8.203 1 1 0 0 1 1.966 0 10 10 0 0 0 8.203 8.203 1 1 0 0 1 0 1.966 10 10 0 0 0-8.203 8.203"/>"#,
    ))
}

/// `at-sign` – alphabet, character, text, font, typography, mention, at, email
#[inline]
pub const fn at_sign() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "at-sign",
        r#"<circle cx="12" cy="12" r="4"/><path d="M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8"/>"#,
    ))
}

/// `atom` – atomic, nuclear, physics, particle, element, molecule, electricity, energy
#[inline]
pub const fn atom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "atom",
        r#"<circle cx="12" cy="12" r="1"/><path d="M20.2 20.2c2.04-2.03.02-7.36-4.5-11.9-4.54-4.52-9.87-6.54-11.9-4.5-2.04 2.03-.02 7.36 4.5 11.9 4.54 4.52 9.87 6.54 11.9 4.5"/><path d="M15.7 15.7c4.52-4.54 6.54-9.87 4.5-11.9-2.03-2.04-7.36-.02-11.9 4.5-4.52 4.54-6.54 9.87-4.5 11.9 2.03 2.04 7.36.02 11.9-4.5"/>"#,
    ))
}

/// `audio-lines` – graphic equaliser, sound, noise, listen, hearing, hertz, frequency, wavelength
#[inline]
pub const fn audio_lines() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "audio-lines",
        r#"<path d="M2 10v3"/><path d="M6 6v11"/><path d="M10 3v18"/><path d="M14 8v7"/><path d="M18 5v13"/><path d="M22 10v3"/>"#,
    ))
}

/// `audio-lines-off` – graphic equaliser, sound, noise, listen, hearing, hertz, frequency, wavelength
#[inline]
pub const fn audio_lines_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "audio-lines-off",
        r#"<path d="M10 10v11"/><path d="M10 3v1.35"/><path d="M14 14v1"/><path d="M14 8v.35"/><path d="M18 5v7.35"/><path d="M2 10v3"/><path d="m2 2 20 20"/><path d="M22 10v3"/><path d="M6 6v11"/>"#,
    ))
}

/// `audio-lines-x` – graphic equaliser, sound, noise, listen, hearing, hertz, frequency, wavelength
#[inline]
pub const fn audio_lines_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "audio-lines-x",
        r#"<path d="M10 3v18"/><path d="M14 8v6.35"/><path d="m17 17 5 5"/><path d="M18 5v8.1"/><path d="M2 10v3"/><path d="M22 10v3"/><path d="m22 17-5 5"/><path d="M6 6v11"/>"#,
    ))
}

/// `audio-waveform` – sound, noise, listen, hearing, hertz, frequency, wavelength, vibrate
#[inline]
pub const fn audio_waveform() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "audio-waveform",
        r#"<path d="M2 13a2 2 0 0 0 2-2V7a2 2 0 0 1 4 0v13a2 2 0 0 0 4 0V4a2 2 0 0 1 4 0v13a2 2 0 0 0 4 0v-4a2 2 0 0 1 2-2"/>"#,
    ))
}

/// `avocado` – fruit, snack, meal, lunch, ingredient, cooking, cookery, kitchen
#[inline]
pub const fn avocado() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "avocado",
        r#"<path d="M13.465 3.464a5 5 0 0 1 7.07 0 5 5 0 0 1 0 7.072c-1.204 1.203-2.38 2.89-2.614 4.577A8 8 0 1 1 8.886 6.08c1.687-.235 3.375-1.41 4.579-2.615"/><circle cx="10" cy="14" r="3"/>"#,
    ))
}

/// `award` – achievement, badge, rosette, prize, winner, skill, skills, expertise
#[inline]
pub const fn award() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "award",
        r#"<path d="m15.477 12.89 1.515 8.526a.5.5 0 0 1-.81.47l-3.58-2.687a1 1 0 0 0-1.197 0l-3.586 2.686a.5.5 0 0 1-.81-.469l1.514-8.526"/><circle cx="12" cy="8" r="6"/>"#,
    ))
}

/// `axe` – hatchet, weapon, chop, sharp, equipment, fireman, firefighter, brigade
#[inline]
pub const fn axe() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "axe",
        r#"<path d="m14 12-8.381 8.38a1 1 0 0 1-3.001-3L11 9"/><path d="M15 15.5a.5.5 0 0 0 .5.5A6.5 6.5 0 0 0 22 9.5a.5.5 0 0 0-.5-.5h-1.672a2 2 0 0 1-1.414-.586l-5.062-5.062a1.205 1.205 0 0 0-1.704 0L9.352 5.648a1.205 1.205 0 0 0 0 1.704l5.062 5.062A2 2 0 0 1 15 13.828z"/>"#,
    ))
}

/// `axis-3d` – gizmo, coordinates, model
#[doc(alias = "axis_3_d")]
#[inline]
pub const fn axis_3d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "axis-3d",
        r#"<path d="M13.5 10.5 15 9"/><path d="M4 4v15a1 1 0 0 0 1 1h15"/><path d="M4.293 19.707 6 18"/><path d="m9 15 1.5-1.5"/>"#,
    ))
}

/// `azerbaijani-manat` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn azerbaijani_manat() -> Icon {
    Icon::Svg(SvgIcon::lucide("azerbaijani-manat", r#"<path d="M12 4v16"/><path d="M18 20v-8a6 6 0 0 0-12 0v8"/>"#))
}

/// `baby` – child, childproof, children
#[inline]
pub const fn baby() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "baby",
        r#"<path d="M10 16c.5.3 1.2.5 2 .5s1.5-.2 2-.5"/><path d="M15 12h.01"/><path d="M19.38 6.813A9 9 0 0 1 20.8 10.2a2 2 0 0 1 0 3.6 9 9 0 0 1-17.6 0 2 2 0 0 1 0-3.6A9 9 0 0 1 12 3c2 0 3.5 1.1 3.5 2.5s-.9 2.5-2 2.5c-.8 0-1.5-.4-1.5-1"/><path d="M9 12h.01"/>"#,
    ))
}

/// `backpack` – bag, hiking, travel, camping, school, childhood
#[inline]
pub const fn backpack() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "backpack",
        r#"<path d="M4 10a4 4 0 0 1 4-4h8a4 4 0 0 1 4 4v10a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/><path d="M8 10h8"/><path d="M8 18h8"/><path d="M8 22v-6a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v6"/><path d="M9 6V4a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2"/>"#,
    ))
}

/// `bacon` – rashers, smoked, streaky, crispy, meat, fast food, junk food, snack
#[inline]
pub const fn bacon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bacon",
        r#"<path d="M2.795 16.804c-.789-.79-1.09-2.018-.442-2.928 1.933-2.713 4.414-1.05 6.145-5.378 1.868-4.67 4.608-2.366 6.592-6.107.218-.412.78-.53 1.11-.2l5.005 5.005c.789.79 1.09 2.018.442 2.928-1.933 2.713-4.414 1.05-6.145 5.378-1.868 4.67-4.608 2.366-6.591 6.107-.22.412-.78.53-1.11.2z"/><path d="M4.5 18.5c2-5 5-2 7-7s5-2 7-7"/>"#,
    ))
}

/// `badge` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[inline]
pub const fn badge() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/>"#,
    ))
}

/// `badge-cent` – discount, offer, sale, voucher, tag, monetization, marketing, finance
#[inline]
pub const fn badge_cent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-cent",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="M12 7v10"/><path d="M15.4 10a4 4 0 1 0 0 4"/>"#,
    ))
}

/// `badge-check` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[doc(alias = "verified")]
#[inline]
pub const fn badge_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-check",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="m16 9-5.5 5.5L8 12"/>"#,
    ))
}

/// `badge-dollar-sign` – discount, offer, sale, voucher, tag, monetization, marketing, finance
#[inline]
pub const fn badge_dollar_sign() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-dollar-sign",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="M16 8h-6a2 2 0 1 0 0 4h4a2 2 0 1 1 0 4H8"/><path d="M12 18V6"/>"#,
    ))
}

/// `badge-euro` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn badge_euro() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-euro",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="M7 12h5"/><path d="M15 9.4a4 4 0 1 0 0 5.2"/>"#,
    ))
}

/// `badge-exclamation-point` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[doc(alias = "badge_alert")]
#[inline]
pub const fn badge_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-exclamation-point",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/>"#,
    ))
}

/// `badge-indian-rupee` – discount, offer, sale, voucher, tag, monetization, marketing, finance
#[inline]
pub const fn badge_indian_rupee() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-indian-rupee",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="M8 8h8"/><path d="M8 12h8"/><path d="m13 17-5-1h1a4 4 0 0 0 0-8"/>"#,
    ))
}

/// `badge-info` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[inline]
pub const fn badge_info() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-info",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><line x1="12" x2="12" y1="16" y2="12"/><line x1="12" x2="12.01" y1="8" y2="8"/>"#,
    ))
}

/// `badge-japanese-yen` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn badge_japanese_yen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-japanese-yen",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="m9 8 3 3v7"/><path d="m12 11 3-3"/><path d="M9 12h6"/><path d="M9 16h6"/>"#,
    ))
}

/// `badge-minus` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[inline]
pub const fn badge_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-minus",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><line x1="8" x2="16" y1="12" y2="12"/>"#,
    ))
}

/// `badge-percent` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[inline]
pub const fn badge_percent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-percent",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="m15 9-6 6"/><path d="M9 9h.01"/><path d="M15 15h.01"/>"#,
    ))
}

/// `badge-plus` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[inline]
pub const fn badge_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-plus",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><line x1="12" x2="12" y1="8" y2="16"/><line x1="8" x2="16" y1="12" y2="12"/>"#,
    ))
}

/// `badge-pound-sterling` – discount, offer, sale, voucher, tag, monetization, marketing, finance
#[inline]
pub const fn badge_pound_sterling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-pound-sterling",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="M8 12h4"/><path d="M10 16V9.5a2.5 2.5 0 0 1 5 0"/><path d="M8 16h7"/>"#,
    ))
}

/// `badge-question-mark` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[doc(alias = "badge_help")]
#[inline]
pub const fn badge_question_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-question-mark",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="M9 9.5a3 2.5 0 0 1 6 0c0 2-2 2-3 3.5"/><path d="M12 17h.01"/>"#,
    ))
}

/// `badge-russian-ruble` – discount, offer, sale, voucher, tag, monetization, marketing, finance
#[inline]
pub const fn badge_russian_ruble() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-russian-ruble",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="M9 16h5"/><path d="M9 12h5a2 2 0 1 0 0-4h-3v9"/>"#,
    ))
}

/// `badge-swiss-franc` – discount, offer, sale, voucher, tag, monetization, marketing, finance
#[inline]
pub const fn badge_swiss_franc() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-swiss-franc",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><path d="M11 17V8h4"/><path d="M11 12h3"/><path d="M9 16h4"/>"#,
    ))
}

/// `badge-turkish-lira` – discount, offer, sale, voucher, tag, monetization, marketing, finance
#[inline]
pub const fn badge_turkish_lira() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-turkish-lira",
        r#"<path d="M11 7v10a5 5 0 0 0 5-5"/><path d="m15 8-6 3"/><path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/>"#,
    ))
}

/// `badge-x` – seal, emblem, rosette, insignia, sticker, stamp, label, award
#[inline]
pub const fn badge_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "badge-x",
        r#"<path d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76"/><line x1="15" x2="9" y1="9" y2="15"/><line x1="9" x2="15" y1="9" y2="15"/>"#,
    ))
}

/// `baggage-claim` – baggage, luggage, travel, cart, trolley, suitcase
#[inline]
pub const fn baggage_claim() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "baggage-claim",
        r#"<path d="M22 18H6a2 2 0 0 1-2-2V7a2 2 0 0 0-2-2"/><path d="M17 14V4a2 2 0 0 0-2-2h-1a2 2 0 0 0-2 2v10"/><rect width="13" height="8" x="8" y="6" rx="1"/><circle cx="18" cy="20" r="2"/><circle cx="9" cy="20" r="2"/>"#,
    ))
}

/// `balcony` – accommodation, architecture, balustrade, booking, building, building management, home, home design
#[inline]
pub const fn balcony() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "balcony",
        r#"<path d="M12 8v14"/><path d="M16 15v7"/><path d="M18 15V8A6 6 0 0 0 6 8h12"/><path d="M20 15v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-5"/><path d="M3 15h18"/><path d="M6 8v7"/><path d="M8 15v7"/>"#,
    ))
}

/// `ball-wave` – polo, watercraft, athlete, feature, sport, ball, aquatic, swimming
#[inline]
pub const fn ball_wave() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ball-wave",
        r#"<path d="M2 20c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M7.757 13.243a2 6 45 1 0 8.486-8.486 2 6 45 1 0-8.486 8.486"/><circle cx="12" cy="9" r="6"/>"#,
    ))
}

/// `balloon` – party, festival, congratulations, celebration, decoration, colorful, floating, fun
#[inline]
pub const fn balloon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "balloon",
        r#"<path d="M12 16v1a2 2 0 0 0 2 2h1a2 2 0 0 1 2 2v1"/><path d="M12 6a2 2 0 0 1 2 2"/><path d="M18 8c0 4-3.5 8-6 8s-6-4-6-8a6 6 0 0 1 12 0"/>"#,
    ))
}

/// `ban` – cancel, no, stop, forbidden, prohibited, error, incorrect, mistake
#[inline]
pub const fn ban() -> Icon {
    Icon::Svg(SvgIcon::lucide("ban", r#"<circle cx="12" cy="12" r="10"/><path d="M4.929 4.929 19.07 19.071"/>"#))
}

/// `banana` – fruit, food
#[inline]
pub const fn banana() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "banana",
        r#"<path d="M4 13c3.5-2 8-2 10 2a5.5 5.5 0 0 1 8 5"/><path d="M5.15 17.89c5.52-1.52 8.65-6.89 7-12C11.55 4 11.5 2 13 2c3.22 0 5 5.5 5 8 0 6.5-4.2 12-10.49 12C5.11 22 2 22 2 20c0-1.5 1.14-1.55 3.15-2.11"/>"#,
    ))
}

/// `bandage` – plaster, band-aid, first aid, medical, health, wound, injury, care
#[inline]
pub const fn bandage() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bandage",
        r#"<path d="M10 10.01h.01"/><path d="M10 14.01h.01"/><path d="M14 10.01h.01"/><path d="M14 14.01h.01"/><path d="M18 6v12"/><path d="M6 6v12"/><rect x="2" y="6" width="20" height="12" rx="2"/>"#,
    ))
}

/// `bangladeshi-taka` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn bangladeshi_taka() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bangladeshi-taka",
        r#"<path d="M6 5a2 2 0 0 1 4 0v12a4 4 0 0 0 8 0 2 2 0 0 0-4 0"/><path d="M6 9h12"/>"#,
    ))
}

/// `banknote` – currency, money, payment, bill, cash, funds, transaction, finance
#[inline]
pub const fn banknote() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "banknote",
        r#"<rect width="20" height="12" x="2" y="6" rx="2"/><circle cx="12" cy="12" r="2"/><path d="M6 12h.01M18 12h.01"/>"#,
    ))
}

/// `banknote-arrow-down` – currency, money, payment, bill, cash, funds, transaction, finance
#[inline]
pub const fn banknote_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "banknote-arrow-down",
        r#"<path d="M12 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5"/><path d="m16 19 3 3 3-3"/><path d="M18 12h.01"/><path d="M19 16v6"/><path d="M6 12h.01"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `banknote-arrow-up` – currency, money, payment, bill, cash, funds, transaction, finance
#[inline]
pub const fn banknote_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "banknote-arrow-up",
        r#"<path d="M12 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5"/><path d="M18 12h.01"/><path d="M19 22v-6"/><path d="m22 19-3-3-3 3"/><path d="M6 12h.01"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `banknote-check` – currency, money, payment, bill, cash, funds, transaction, finance
#[inline]
pub const fn banknote_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "banknote-check",
        r#"<path d="M11.748 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4.875"/><path d="m16 19 2 2 4-4"/><path d="M18 12h.01"/><path d="M6 12h.01"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `banknote-x` – currency, money, payment, bill, cash, funds, transaction, finance
#[inline]
pub const fn banknote_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "banknote-x",
        r#"<path d="M13 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5"/><path d="m17 17 5 5"/><path d="M18 12h.01"/><path d="m22 17-5 5"/><path d="M6 12h.01"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `barcode` – scan, checkout, till, cart, transaction, purchase, buy, product
#[inline]
pub const fn barcode() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "barcode",
        r#"<path d="M3 5v14"/><path d="M8 5v14"/><path d="M12 5v14"/><path d="M17 5v14"/><path d="M21 5v14"/>"#,
    ))
}

/// `barrel` – keg, drum, tank, wine, beer, oak, wood, firkin
#[inline]
pub const fn barrel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "barrel",
        r#"<path d="M10.5 2a34.5 34.5 0 0 0 0 20"/><path d="M13.5 2a34.5 34.5 0 0 1 0 20"/><path d="M4.67 17h14.67"/><path d="M4.67 7h14.67"/><path d="M6.23 3.06a19 19 0 0 0 0 17.88A2 2 0 0 0 8 22h8a2 2 0 0 0 1.77-1.06 19 19 0 0 0 0-17.88A2 2 0 0 0 16 2H8a2 2 0 0 0-1.77 1.06"/>"#,
    ))
}

/// `baseball` – home run, pitcher, bat, innings, rounders, softball, diamond, catcher
#[inline]
pub const fn baseball() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "baseball",
        r#"<circle cx="12" cy="12" r="10"/><path d="M2 12A10 10 0 0 0 12 2"/><path d="M22 12a10 10 0 0 0-10 10"/><path d="m11.5 8.5-2-2"/><path d="m14.5 17.5-2-2"/><path d="m17.5 14.5-2-2"/><path d="m8.5 11.5-2-2"/>"#,
    ))
}

/// `baseline` – alphabet, character, text, font, typography, format, color
#[inline]
pub const fn baseline() -> Icon {
    Icon::Svg(SvgIcon::lucide("baseline", r#"<path d="M4 20h16"/><path d="m6 16 6-12 6 12"/><path d="M8 12h8"/>"#))
}

/// `basketball` – bounce, hoop, netball, court, dribble, slam dunk, alley-oop, team
#[inline]
pub const fn basketball() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "basketball",
        r#"<path d="M19 4.9 5 19.1"/><path d="M2 12A10 10 0 0 0 12 2"/><path d="M22 12a10 10 0 0 0-10 10"/><path d="m5 4.9 14 14.2"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `bath` – amenities, services, bathroom, shower
#[inline]
pub const fn bath() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bath",
        r#"<path d="M10 4 8 6"/><path d="M17 19v2"/><path d="M2 12h20"/><path d="M7 19v2"/><path d="M9 5 7.621 3.621A2.121 2.121 0 0 0 4 5v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5"/>"#,
    ))
}

/// `battery` – power, electricity, energy, accumulator, charge
#[inline]
pub const fn battery() -> Icon {
    Icon::Svg(SvgIcon::lucide("battery", r#"<path d="M22 14v-4"/><rect x="2" y="6" width="16" height="12" rx="2"/>"#))
}

/// `battery-charging` – power, electricity, energy, accumulator, charge
#[inline]
pub const fn battery_charging() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "battery-charging",
        r#"<path d="m11 7-3 5h4l-3 5"/><path d="M14.856 6H16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.935"/><path d="M22 14v-4"/><path d="M5.14 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h2.936"/>"#,
    ))
}

/// `battery-exclamation-point` – power, electricity, energy, accumulator, charge, alert, warning, danger
#[doc(alias = "battery_warning")]
#[inline]
pub const fn battery_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "battery-exclamation-point",
        r#"<path d="M10 16h.01"/><path d="M10 8v4"/><path d="M14 6h2a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2"/><path d="M22 14v-4"/><path d="M6 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h2"/>"#,
    ))
}

/// `battery-full` – power, electricity, energy, accumulator, charge
#[inline]
pub const fn battery_full() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "battery-full",
        r#"<path d="M10 10v4"/><path d="M14 10v4"/><path d="M22 14v-4"/><path d="M6 10v4"/><rect x="2" y="6" width="16" height="12" rx="2"/>"#,
    ))
}

/// `battery-low` – power, electricity, energy, accumulator, charge
#[inline]
pub const fn battery_low() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "battery-low",
        r#"<path d="M22 14v-4"/><path d="M6 14v-4"/><rect x="2" y="6" width="16" height="12" rx="2"/>"#,
    ))
}

/// `battery-medium` – power, electricity, energy, accumulator, charge
#[inline]
pub const fn battery_medium() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "battery-medium",
        r#"<path d="M10 14v-4"/><path d="M22 14v-4"/><path d="M6 14v-4"/><rect x="2" y="6" width="16" height="12" rx="2"/>"#,
    ))
}

/// `battery-plus` – power, electricity, energy, accumulator, charge, plus, add, new
#[inline]
pub const fn battery_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "battery-plus",
        r#"<path d="M10 9v6"/><path d="M12.543 6H16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-3.605"/><path d="M22 14v-4"/><path d="M7 12h6"/><path d="M7.606 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h3.606"/>"#,
    ))
}

/// `beach-ball` – inflatable, summer, holiday, vacation, seaside, toys, kids, children
#[inline]
pub const fn beach_ball() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "beach-ball",
        r#"<circle cx="12" cy="12" r="10"/><path d="M19.07 4.93A10 4 135 0 0 4.93 19.07 10 4 135 0 0 19.07 4.93"/>"#,
    ))
}

/// `beaker` – cup, lab, chemistry, experiment, test
#[inline]
pub const fn beaker() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "beaker",
        r#"<path d="M4.5 3h15"/><path d="M6 3v16a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V3"/><path d="M6 14h12"/>"#,
    ))
}

/// `bean` – legume, soy, food, seed
#[inline]
pub const fn bean() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bean",
        r#"<path d="M10.165 6.598C9.954 7.478 9.64 8.36 9 9s-1.521.954-2.402 1.165A6 6 0 0 0 8 22c7.732 0 14-6.268 14-14a6 6 0 0 0-11.835-1.402"/><path d="M5.341 10.62a4 4 0 1 0 5.279-5.28"/>"#,
    ))
}

/// `bean-off` – legume, soy, food, seed, off, disable, hide, restricted
#[inline]
pub const fn bean_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bean-off",
        r#"<path d="M9 9c-.64.64-1.521.954-2.402 1.165A6 6 0 0 0 8 22a13.96 13.96 0 0 0 9.9-4.1"/><path d="M10.75 5.093A6 6 0 0 1 22 8c0 2.411-.61 4.68-1.683 6.66"/><path d="M5.341 10.62a4 4 0 0 0 6.487 1.208M10.62 5.341a4 4 0 0 1 2.039 2.04"/><line x1="2" x2="22" y1="2" y2="22"/>"#,
    ))
}

/// `bed` – sleep, hotel, furniture
#[inline]
pub const fn bed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bed",
        r#"<path d="M2 4v16"/><path d="M2 8h18a2 2 0 0 1 2 2v10"/><path d="M2 17h20"/><path d="M6 8v9"/>"#,
    ))
}

/// `bed-double` – sleep, hotel, furniture
#[inline]
pub const fn bed_double() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bed-double",
        r#"<path d="M2 20v-8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v8"/><path d="M4 10V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v4"/><path d="M12 4v6"/><path d="M2 18h20"/>"#,
    ))
}

/// `bed-single` – sleep, hotel, furniture
#[inline]
pub const fn bed_single() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bed-single",
        r#"<path d="M3 20v-8a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v8"/><path d="M5 10V6a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v4"/><path d="M3 18h18"/>"#,
    ))
}

/// `beef` – food, dish, restaurant, course, meal, meat, bbq, steak
#[inline]
pub const fn beef() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "beef",
        r#"<path d="M16.4 13.7A6.5 6.5 0 1 0 6.28 6.6c-1.1 3.13-.78 3.9-3.18 6.08A3 3 0 0 0 5 18c4 0 8.4-1.8 11.4-4.3"/><path d="m18.5 6 1.754 3.5a6.48 6.48 0 0 1-1.854 8.2C15.4 20.2 11 22 7 22a3 3 0 0 1-2.68-1.66L2.4 16.5"/><circle cx="12.5" cy="8.5" r="2.5"/>"#,
    ))
}

/// `beef-off` – food, dish, restaurant, course, meal, meat, bbq, steak
#[inline]
pub const fn beef_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "beef-off",
        r#"<path d="M11.771 6.109a2.5 2.5 0 0 1 3.12 3.12"/><path d="M17.852 12.185a6.5 6.5 0 0 0-9.035-9.04"/><path d="M18.013 18.013C15.029 20.349 10.831 22 7 22a3 3 0 0 1-2.68-1.66L2.4 16.5"/><path d="m18.5 6 2.19 4.5a6.48 6.48 0 0 1-.139 4.393"/><path d="m2 2 20 20"/><path d="M6.355 6.37a7 7 0 0 0-.075.23c-1.1 3.13-.78 3.9-3.18 6.08A3 3 0 0 0 5 18c3.356 0 6.993-1.267 9.85-3.151"/>"#,
    ))
}

/// `beer` – alcohol, bar, beverage, brewery, drink
#[inline]
pub const fn beer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "beer",
        r#"<path d="M17 11h1a3 3 0 0 1 0 6h-1"/><path d="M9 12v6"/><path d="M13 12v6"/><path d="M14 7.5c-1 0-1.44.5-3 .5s-2-.5-3-.5-1.72.5-2.5.5a2.5 2.5 0 0 1 0-5c.78 0 1.57.5 2.5.5S9.44 2 11 2s2 1.5 3 1.5 1.72-.5 2.5-.5a2.5 2.5 0 0 1 0 5c-.78 0-1.5-.5-2.5-.5"/><path d="M5 8v12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V8"/>"#,
    ))
}

/// `beer-off` – alcohol, bar, beverage, brewery, drink, off, disable, hide
#[inline]
pub const fn beer_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "beer-off",
        r#"<path d="M13 13v5"/><path d="M17 11.47V8"/><path d="M17 11h1a3 3 0 0 1 2.745 4.211"/><path d="m2 2 20 20"/><path d="M5 8v12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2v-3"/><path d="M7.536 7.535C6.766 7.649 6.154 8 5.5 8a2.5 2.5 0 0 1-1.768-4.268"/><path d="M8.727 3.204C9.306 2.767 9.885 2 11 2c1.56 0 2 1.5 3 1.5s1.72-.5 2.5-.5a1 1 0 1 1 0 5c-.78 0-1.5-.5-2.5-.5a3.2 3.2 0 0 0-.842.12"/><path d="M9 14.6V18"/>"#,
    ))
}

/// `belarusian-ruble` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn belarusian_ruble() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "belarusian-ruble",
        r#"<path d="M3 16h10"/><path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7"/>"#,
    ))
}

/// `bell` – alarm, notification, sound, reminder
#[inline]
pub const fn bell() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bell",
        r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"/>"#,
    ))
}

/// `bell-check` – alarm, notification, sound, reminder, checkmark, done, completed, finished
#[inline]
pub const fn bell_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bell-check",
        r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="m15 8 2 2 4-4"/><path d="M16.86 4.482A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"/><path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673c-.531-.548-1.075-1.109-1.537-1.873"/>"#,
    ))
}

/// `bell-dot` – alarm, notification, sound, reminder, indicator, badge, pill, bullet
#[inline]
pub const fn bell_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bell-dot",
        r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M11.68 2.009A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673c-.824-.85-1.678-1.731-2.21-3.348"/><circle cx="18" cy="5" r="3"/>"#,
    ))
}

/// `bell-electric` – fire alarm, flames, smoke, firefighter, fireman, department, brigade, station
#[inline]
pub const fn bell_electric() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bell-electric",
        r#"<path d="M18.518 17.347A7 7 0 0 1 14 19"/><path d="M18.8 4A11 11 0 0 1 20 9"/><path d="M9 9h.01"/><circle cx="20" cy="16" r="2"/><circle cx="9" cy="9" r="7"/><rect x="4" y="16" width="10" height="6" rx="2"/>"#,
    ))
}

/// `bell-minus` – alarm, notification, sound, reminder, minus, remove, delete, cancel
#[inline]
pub const fn bell_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bell-minus",
        r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M15 8h6"/><path d="M16.243 3.757A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673A9.4 9.4 0 0 1 18.667 12"/>"#,
    ))
}

/// `bell-off` – alarm, notification, sound, reminder, off, disable, hide, restricted
#[inline]
pub const fn bell_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bell-off",
        r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M17 17H4a1 1 0 0 1-.74-1.673C4.59 13.956 6 12.499 6 8a6 6 0 0 1 .258-1.742"/><path d="m2 2 20 20"/><path d="M8.668 3.01A6 6 0 0 1 18 8c0 2.687.77 4.653 1.707 6.05"/>"#,
    ))
}

/// `bell-plus` – alarm, notification, sound, reminder, plus, add, new, create
#[inline]
pub const fn bell_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bell-plus",
        r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M15 8h6"/><path d="M18 5v6"/><path d="M20.002 14.464a9 9 0 0 0 .738.863A1 1 0 0 1 20 17H4a1 1 0 0 1-.74-1.673C4.59 13.956 6 12.499 6 8a6 6 0 0 1 8.75-5.332"/>"#,
    ))
}

/// `bell-ring` – alarm, notification, sound, reminder
#[inline]
pub const fn bell_ring() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bell-ring",
        r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M22 8c0-2.3-.8-4.3-2-6"/><path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"/><path d="M4 2C2.8 3.7 2 5.7 2 8"/>"#,
    ))
}

/// `between-horizontal-end` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[doc(alias = "between_horizonal_end")]
#[inline]
pub const fn between_horizontal_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "between-horizontal-end",
        r#"<rect width="13" height="7" x="3" y="3" rx="1"/><path d="m22 15-3-3 3-3"/><rect width="13" height="7" x="3" y="14" rx="1"/>"#,
    ))
}

/// `between-horizontal-start` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[doc(alias = "between_horizonal_start")]
#[inline]
pub const fn between_horizontal_start() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "between-horizontal-start",
        r#"<rect width="13" height="7" x="8" y="3" rx="1"/><path d="m2 9 3 3-3 3"/><rect width="13" height="7" x="8" y="14" rx="1"/>"#,
    ))
}

/// `between-vertical-end` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn between_vertical_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "between-vertical-end",
        r#"<rect width="7" height="13" x="3" y="3" rx="1"/><path d="m9 22 3-3 3 3"/><rect width="7" height="13" x="14" y="3" rx="1"/>"#,
    ))
}

/// `between-vertical-start` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn between_vertical_start() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "between-vertical-start",
        r#"<rect width="7" height="13" x="3" y="8" rx="1"/><path d="m15 2-3 3-3-3"/><rect width="7" height="13" x="14" y="8" rx="1"/>"#,
    ))
}

/// `biceps-flexed` – arm, muscle, strong, working out, athletic, toned, muscular, forelimb
#[inline]
pub const fn biceps_flexed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "biceps-flexed",
        r#"<path d="M12.409 13.017A5 5 0 0 1 22 15c0 3.866-4 7-9 7-4.077 0-8.153-.82-10.371-2.462-.426-.316-.631-.832-.62-1.362C2.118 12.723 2.627 2 10 2a3 3 0 0 1 3 3 2 2 0 0 1-2 2c-1.105 0-1.64-.444-2-1"/><path d="M15 14a5 5 0 0 0-7.584 2"/><path d="M9.964 6.825C8.019 7.977 9.5 13 8 15"/>"#,
    ))
}

/// `binary` – digit, number, numeral, numeric, numerical, code, digits, computer
#[inline]
pub const fn binary() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "binary",
        r#"<rect x="14" y="14" width="4" height="6" rx="2"/><rect x="6" y="4" width="4" height="6" rx="2"/><path d="M6 20h4"/><path d="M14 10h4"/><path d="M6 14h2v6"/><path d="M14 4h2v6"/>"#,
    ))
}

/// `binoculars` – field glasses, lorgnette, pince-nez, observation, sightseeing, nature, wildlife, birdwatching
#[inline]
pub const fn binoculars() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "binoculars",
        r#"<path d="M10 10h4"/><path d="M19 7V4a1 1 0 0 0-1-1h-2a1 1 0 0 0-1 1v3"/><path d="M20 21a2 2 0 0 0 2-2v-3.851c0-1.39-2-2.962-2-4.829V8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v11a2 2 0 0 0 2 2z"/><path d="M22 16H2"/><path d="M4 21a2 2 0 0 1-2-2v-3.851c0-1.39 2-2.962 2-4.829V8a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v11a2 2 0 0 1-2 2z"/><path d="M9 7V4a1 1 0 0 0-1-1H6a1 1 0 0 0-1 1v3"/>"#,
    ))
}

/// `biohazard` – fallout, waste, biology, chemistry, chemical, element
#[inline]
pub const fn biohazard() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "biohazard",
        r#"<circle cx="12" cy="11.9" r="2"/><path d="M6.7 3.4c-.9 2.5 0 5.2 2.2 6.7C6.5 9 3.7 9.6 2 11.6"/><path d="m8.9 10.1 1.4.8"/><path d="M17.3 3.4c.9 2.5 0 5.2-2.2 6.7 2.4-1.2 5.2-.6 6.9 1.5"/><path d="m15.1 10.1-1.4.8"/><path d="M16.7 20.8c-2.6-.4-4.6-2.6-4.7-5.3-.2 2.6-2.1 4.8-4.7 5.2"/><path d="M12 13.9v1.6"/><path d="M13.5 5.4q-1.5-.3-3 0"/><path d="M17 16.4c.7-.7 1.2-1.6 1.5-2.5"/><path d="M5.5 13.9c.3.9.8 1.8 1.5 2.5"/>"#,
    ))
}

/// `bird` – peace, freedom, wing, avian, tweet
#[inline]
pub const fn bird() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bird",
        r#"<path d="M16 7h.01"/><path d="M3.4 18H12a8 8 0 0 0 8-8V7a4 4 0 0 0-7.28-2.3L2 20"/><path d="m20 7 2 .5-2 .5"/><path d="M10 18v3"/><path d="M14 17.75V21"/><path d="M7 18a6 6 0 0 0 3.84-10.61"/>"#,
    ))
}

/// `birdhouse` – birdhouse, bird, garden, home, house, woodwork
#[inline]
pub const fn birdhouse() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "birdhouse",
        r#"<path d="M12 18v4"/><path d="m17 18 1.956-11.468"/><path d="m3 8 7.82-5.615a2 2 0 0 1 2.36 0L21 8"/><path d="M4 18h16"/><path d="M7 18 5.044 6.532"/><circle cx="12" cy="10" r="2"/>"#,
    ))
}

/// `bitcoin` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn bitcoin() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bitcoin",
        r#"<path d="M11.767 19.089c4.924.868 6.14-6.025 1.216-6.894m-1.216 6.894L5.86 18.047m5.908 1.042-.347 1.97m1.563-8.864c4.924.869 6.14-6.025 1.215-6.893m-1.215 6.893-3.94-.694m5.155-6.2L8.29 4.26m5.908 1.042.348-1.97M7.48 20.364l3.126-17.727"/>"#,
    ))
}

/// `blend` – mode, overlay, multiply, screen, opacity, transparency, alpha, filters
#[inline]
pub const fn blend() -> Icon {
    Icon::Svg(SvgIcon::lucide("blend", r#"<circle cx="15" cy="9" r="7"/><circle cx="9" cy="15" r="7"/>"#))
}

/// `blender` – mixer, appliances, food, liquid, juicer, vitamizer, mix, emulsify
#[inline]
pub const fn blender() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "blender",
        r#"<path d="M8 14a2 2 0 0 0-1.963 1.615l-1.018 5.193A1 1 0 0 0 6 22h12a1 1 0 0 0 .981-1.192l-1.018-5.193A2 2 0 0 0 16 14z"/><path d="m17 2-1 12"/><path d="M8.006 14 7 2"/><path d="M7.565 8.787A5 5 0 0 0 12 8a5 5 0 0 1 4.56-.75"/><path d="M19 2H5a2 2 0 0 0-2 2v5a2 2 0 0 0 .688 1.5"/><path d="M12 18h.01"/>"#,
    ))
}

/// `blinds` – shades, screen, curtain, shutter, roller blind, window, lighting, household
#[inline]
pub const fn blinds() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "blinds",
        r#"<path d="M3 3h18"/><path d="M20 7H8"/><path d="M20 11H8"/><path d="M10 19h10"/><path d="M8 15h12"/><path d="M4 3v14"/><circle cx="4" cy="19" r="2"/>"#,
    ))
}

/// `blocks` – addon, plugin, integration, extension, package, build, stack, toys
#[inline]
pub const fn blocks() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "blocks",
        r#"<path d="M10 22V7a1 1 0 0 0-1-1H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5a1 1 0 0 0-1-1H2"/><rect x="14" y="2" width="8" height="8" rx="1"/>"#,
    ))
}

/// `bluetooth` – wireless
#[inline]
pub const fn bluetooth() -> Icon {
    Icon::Svg(SvgIcon::lucide("bluetooth", r#"<path d="m7 7 10 10-5 5V2l5 5L7 17"/>"#))
}

/// `bluetooth-connected` – wireless, paired
#[inline]
pub const fn bluetooth_connected() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bluetooth-connected",
        r#"<path d="m7 7 10 10-5 5V2l5 5L7 17"/><line x1="18" x2="21" y1="12" y2="12"/><line x1="3" x2="6" y1="12" y2="12"/>"#,
    ))
}

/// `bluetooth-off` – wireless, off, disable, hide, restricted, turn off, block, /
#[inline]
pub const fn bluetooth_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bluetooth-off",
        r#"<path d="m17 17-5 5V12l-5 5"/><path d="m2 2 20 20"/><path d="M14.5 9.5 17 7l-5-5v4.5"/>"#,
    ))
}

/// `bluetooth-searching` – wireless, pairing
#[inline]
pub const fn bluetooth_searching() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bluetooth-searching",
        r#"<path d="m7 7 10 10-5 5V2l5 5L7 17"/><path d="M20.83 14.83a4 4 0 0 0 0-5.66"/><path d="M18 12h.01"/>"#,
    ))
}

/// `bolt` – nut, screw, settings, preferences, configuration, controls, edit, diy
#[inline]
pub const fn bolt() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bolt",
        r#"<path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16"/><circle cx="12" cy="12" r="4"/>"#,
    ))
}

/// `bomb` – fatal, error, crash, blockbuster, mine, explosion, explode, explosive
#[inline]
pub const fn bomb() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bomb",
        r#"<circle cx="11" cy="13" r="9"/><path d="M14.35 4.65 16.3 2.7a2.41 2.41 0 0 1 3.4 0l1.6 1.6a2.4 2.4 0 0 1 0 3.4l-1.95 1.95"/><path d="m22 2-1.5 1.5"/>"#,
    ))
}

/// `bone` – health, skeleton, skull, death, pets, dog
#[inline]
pub const fn bone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bone",
        r#"<path d="M17 10c.7-.7 1.69 0 2.5 0a2.5 2.5 0 1 0 0-5 .5.5 0 0 1-.5-.5 2.5 2.5 0 1 0-5 0c0 .81.7 1.8 0 2.5l-7 7c-.7.7-1.69 0-2.5 0a2.5 2.5 0 0 0 0 5c.28 0 .5.22.5.5a2.5 2.5 0 1 0 5 0c0-.81-.7-1.8 0-2.5Z"/>"#,
    ))
}

/// `bone-fracture` – bone, fracture, injury, orthopedic, medical, anatomy, skeletal, broken
#[inline]
pub const fn bone_fracture() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bone-fracture",
        r#"<path d="M14 4.5a1 1 0 0 1 5 0 .5.5 0 0 0 .5.5 1 1 0 0 1 0 5c-.81 0-1.8-.7-2.5 0l-1.958 1.957a.15.15 0 0 1-.252-.072l-.493-2.07a.15.15 0 0 0-.111-.112l-2.072-.494a.15.15 0 0 1-.072-.252L14 7c.7-.7 0-1.69 0-2.5"/><path d="m16 20-1-2"/><path d="m20 16-2-1"/><path d="m4 8 2 1"/><path d="m8 4 1 2"/><path d="M9.698 14.19a.15.15 0 0 0 .112.112l2.074.489a.15.15 0 0 1 .072.252L10 17c-.7.7 0 1.69 0 2.5a1 1 0 0 1-5 0 .495.495 0 0 0-.5-.5 1 1 0 0 1 0-5c.81 0 1.8.7 2.5 0l1.956-1.957a.15.15 0 0 1 .252.072z"/>"#,
    ))
}

/// `book` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book",
        r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/>"#,
    ))
}

/// `book-a` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_a() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-a",
        r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m8 13 4-7 4 7"/><path d="M9.1 11h5.7"/>"#,
    ))
}

/// `book-audio` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_audio() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-audio",
        r#"<path d="M12 6v7"/><path d="M16 8v3"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="M8 8v3"/>"#,
    ))
}

/// `book-bookmark` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[doc(alias = "book_marked")]
#[inline]
pub const fn book_bookmark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-bookmark",
        r#"<path d="M10 2v7.751a.25.25 0 0 0 .407.195l2.28-1.834a.5.5 0 0 1 .627 0l2.28 1.834A.25.25 0 0 0 16 9.751V2"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/>"#,
    ))
}

/// `book-check` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-check",
        r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m9 9.5 2 2 4-4"/>"#,
    ))
}

/// `book-copy` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_copy() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-copy",
        r#"<path d="M5 7a2 2 0 0 0-2 2v11"/><path d="M5.803 18H5a2 2 0 0 0 0 4h9.5a.5.5 0 0 0 .5-.5V21"/><path d="M9 15V4a2 2 0 0 1 2-2h9.5a.5.5 0 0 1 .5.5v14a.5.5 0 0 1-.5.5H11a2 2 0 0 1 0-4h10"/>"#,
    ))
}

/// `book-dashed` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[doc(alias = "book_template")]
#[inline]
pub const fn book_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-dashed",
        r#"<path d="M12 17h1.5"/><path d="M12 22h1.5"/><path d="M12 2h1.5"/><path d="M17.5 22H19a1 1 0 0 0 1-1"/><path d="M17.5 2H19a1 1 0 0 1 1 1v1.5"/><path d="M20 14v3h-2.5"/><path d="M20 8.5V10"/><path d="M4 10V8.5"/><path d="M4 19.5V14"/><path d="M4 4.5A2.5 2.5 0 0 1 6.5 2H8"/><path d="M8 22H6.5a1 1 0 0 1 0-5H8"/>"#,
    ))
}

/// `book-down` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-down",
        r#"<path d="M12 13V7"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m9 10 3 3 3-3"/>"#,
    ))
}

/// `book-exclamation-point` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[doc(alias = "book_alert")]
#[inline]
pub const fn book_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-exclamation-point",
        r#"<path d="M12 13h.01"/><path d="M12 6v3"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/>"#,
    ))
}

/// `book-headphones` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_headphones() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-headphones",
        r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="M8 12v-2a4 4 0 0 1 8 0v2"/><circle cx="15" cy="12" r="1"/><circle cx="9" cy="12" r="1"/>"#,
    ))
}

/// `book-heart` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-heart",
        r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="M8.62 9.8A2.25 2.25 0 1 1 12 6.836a2.25 2.25 0 1 1 3.38 2.966l-2.626 2.856a.998.998 0 0 1-1.507 0z"/>"#,
    ))
}

/// `book-image` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_image() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-image",
        r#"<path d="m20 13.7-2.1-2.1a2 2 0 0 0-2.8 0L9.7 17"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><circle cx="10" cy="8" r="2"/>"#,
    ))
}

/// `book-key` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_key() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-key",
        r#"<path d="M13 2H6.5A2.5 2.5 0 0 0 4 4.5v15"/><path d="M17 2v6"/><path d="M17 4h2"/><path d="M20 15.2V21a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><circle cx="17" cy="10" r="2"/>"#,
    ))
}

/// `book-lock` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-lock",
        r#"<path d="M18 6V4a2 2 0 1 0-4 0v2"/><path d="M20 15v6a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H10"/><rect x="12" y="6" width="8" height="5" rx="1"/>"#,
    ))
}

/// `book-minus` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-minus",
        r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="M9 10h6"/>"#,
    ))
}

/// `book-open` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-open",
        r#"<path d="M12 5v16"/><path d="M20.001 19A2 2 0 0 0 22 17V5a2 2 0 0 0-1.999-2L16 3.002A5 5 0 0 0 12 5a5 5 0 0 0-4-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 1.999 2H8a5 5 0 0 1 4 2 5 5 0 0 1 4-2z"/>"#,
    ))
}

/// `book-open-check` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_open_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-open-check",
        r#"<path d="M12 5v16"/><path d="m16 12 2 2 4-4"/><path d="M22 6V5a2 2 0 0 0-1.999-2L16 3.002A5 5 0 0 0 12 5a5 5 0 0 0-4-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 1.999 2H8a5 5 0 0 1 4 2 5 5 0 0 1 4-2h4.001A2 2 0 0 0 22 17v-1.344"/>"#,
    ))
}

/// `book-open-text` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_open_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-open-text",
        r#"<path d="M12 5v16"/><path d="M16 13h2"/><path d="M16 9h2"/><path d="M20.001 19A2 2 0 0 0 22 17V5a2 2 0 0 0-1.999-2L16 3.002A5 5 0 0 0 12 5a5 5 0 0 0-4-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 1.999 2H8a5 5 0 0 1 4 2 5 5 0 0 1 4-2z"/><path d="M6 13h2"/><path d="M6 9h2"/>"#,
    ))
}

/// `book-plus` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-plus",
        r#"<path d="M12 7v6"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="M9 10h6"/>"#,
    ))
}

/// `book-search` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-search",
        r#"<path d="M11 22H5.5a1 1 0 0 1 0-5h4.501"/><path d="m21 22-1.879-1.878"/><path d="M3 19.5v-15A2.5 2.5 0 0 1 5.5 2H18a1 1 0 0 1 1 1v8"/><circle cx="17" cy="18" r="3"/>"#,
    ))
}

/// `book-text` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-text",
        r#"<path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="M8 11h8"/><path d="M8 7h6"/>"#,
    ))
}

/// `book-type` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_type() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-type",
        r#"<path d="M10 13h4"/><path d="M12 6v7"/><path d="M16 8V6H8v2"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/>"#,
    ))
}

/// `book-up` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-up",
        r#"<path d="M12 13V7"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m9 10 3-3 3 3"/>"#,
    ))
}

/// `book-up-2` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_up_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-up-2",
        r#"<path d="M12 13V7"/><path d="M18 2h1a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2"/><path d="m9 10 3-3 3 3"/><path d="m9 5 3-3 3 3"/>"#,
    ))
}

/// `book-user` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_user() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-user",
        r#"<path d="M15 13a3 3 0 1 0-6 0"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><circle cx="12" cy="8" r="2"/>"#,
    ))
}

/// `book-x` – reading, paperback, booklet, magazine, leaflet, pamphlet, tome, library
#[inline]
pub const fn book_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "book-x",
        r#"<path d="m14.5 7.5-5 5"/><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/><path d="m9.5 7.5 5 5"/>"#,
    ))
}

/// `bookmark` – save, favorite, favourite, mark, label, attachment, file, stick
#[inline]
pub const fn bookmark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bookmark",
        r#"<path d="M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z"/>"#,
    ))
}

/// `bookmark-check` – save, favorite, favourite, mark, label, attachment, file, stick
#[inline]
pub const fn bookmark_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bookmark-check",
        r#"<path d="M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z"/><path d="m9 10 2 2 4-4"/>"#,
    ))
}

/// `bookmark-minus` – save, favorite, favourite, mark, label, attachment, file, stick
#[inline]
pub const fn bookmark_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bookmark-minus",
        r#"<path d="M15 10H9"/><path d="M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z"/>"#,
    ))
}

/// `bookmark-off` – save, favorite, favourite, mark, label, attachment, file, stick
#[inline]
pub const fn bookmark_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bookmark-off",
        r#"<path d="M19 19v1a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5"/><path d="m2 2 20 20"/><path d="M8.656 3H17a2 2 0 0 1 2 2v8.344"/>"#,
    ))
}

/// `bookmark-plus` – save, favorite, favourite, mark, label, attachment, file, stick
#[inline]
pub const fn bookmark_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bookmark-plus",
        r#"<path d="M12 7v6"/><path d="M15 10H9"/><path d="M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z"/>"#,
    ))
}

/// `bookmark-x` – save, favorite, favourite, mark, label, attachment, file, stick
#[inline]
pub const fn bookmark_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bookmark-x",
        r#"<path d="m14.5 7.5-5 5"/><path d="M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z"/><path d="m9.5 7.5 5 5"/>"#,
    ))
}

/// `boom-box` – radio, speakers, audio, music, sound, broadcast, live, frequency
#[inline]
pub const fn boom_box() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "boom-box",
        r#"<path d="M4 9V5a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v4"/><path d="M8 8v1"/><path d="M12 8v1"/><path d="M16 8v1"/><rect width="20" height="12" x="2" y="9" rx="2"/><circle cx="8" cy="15" r="2"/><circle cx="16" cy="15" r="2"/>"#,
    ))
}

/// `bot` – robot, ai, chat, assistant, chatbot, automation, machine-learning, ai-assistant
#[inline]
pub const fn bot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bot",
        r#"<path d="M12 8V4H8"/><rect width="16" height="12" x="4" y="8" rx="2"/><path d="M2 14h2"/><path d="M20 14h2"/><path d="M15 13v2"/><path d="M9 13v2"/>"#,
    ))
}

/// `bot-check` – robot, ai, chat, assistant, chatbot, automation, machine-learning, ai-assistant
#[inline]
pub const fn bot_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bot-check",
        r#"<path d="M12 8V4H8"/><path d="M15 13v2"/><path d="m16 19 2 2 4-4"/><path d="M2 14h2"/><path d="M20 13.5V10a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h6"/><path d="M9 13v2"/>"#,
    ))
}

/// `bot-message-square` – robot, ai, chat, assistant, chatbot, automation, machine-learning, ai-assistant
#[inline]
pub const fn bot_message_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bot-message-square",
        r#"<path d="M12 6V2H8"/><path d="M15 11v2"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="M20 16a2 2 0 0 1-2 2H8.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 4 20.286V8a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2z"/><path d="M9 11v2"/>"#,
    ))
}

/// `bot-minus` – robot, ai, chat, assistant, chatbot, automation, machine-learning, ai-assistant
#[inline]
pub const fn bot_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bot-minus",
        r#"<path d="M12 8V4H8"/><path d="M15 13v2"/><path d="M2 14h2"/><path d="M20 15v-5a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h6"/><path d="M22 19h-6"/><path d="M9 13v2"/>"#,
    ))
}

/// `bot-off` – robot, ai, chat, assistant, chatbot, automation, machine-learning, ai-assistant
#[inline]
pub const fn bot_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bot-off",
        r#"<path d="M13.67 8H18a2 2 0 0 1 2 2v4.33"/><path d="M2 14h2"/><path d="M20 14h2"/><path d="M22 22 2 2"/><path d="M8 8H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h12a2 2 0 0 0 1.414-.586"/><path d="M9 13v2"/><path d="M9.67 4H12v2.33"/>"#,
    ))
}

/// `bot-plus` – robot, ai, chat, assistant, chatbot, automation, machine-learning, ai-assistant
#[inline]
pub const fn bot_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bot-plus",
        r#"<path d="M12 8V4H8"/><path d="M15 13v2"/><path d="M19 16v6"/><path d="M2 14h2"/><path d="M20 12v-2a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h6"/><path d="M22 19h-6"/><path d="M9 13v2"/>"#,
    ))
}

/// `bot-x` – robot, ai, chat, assistant, chatbot, automation, machine-learning, ai-assistant
#[inline]
pub const fn bot_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bot-x",
        r#"<path d="M12 8V4H8"/><path d="M15 13v1.5"/><path d="m18 17 4 4"/><path d="M2 14h2"/><path d="M20 13.5V10a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h8"/><path d="m22 17-4 4"/><path d="M9 13v2"/>"#,
    ))
}

/// `bottle-wine` – alcohol, drink, glass, goblet, chalice, vineyard, winery, red
#[inline]
pub const fn bottle_wine() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bottle-wine",
        r#"<path d="M10 3a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1v2a6 6 0 0 0 1.2 3.6l.6.8A6 6 0 0 1 17 13v8a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1v-8a6 6 0 0 1 1.2-3.6l.6-.8A6 6 0 0 0 10 5z"/><path d="M17 13h-4a1 1 0 0 0-1 1v3a1 1 0 0 0 1 1h4"/>"#,
    ))
}

/// `bow-arrow` – archer, archery, game, war, weapon
#[inline]
pub const fn bow_arrow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bow-arrow",
        r#"<path d="M17 3h4v4"/><path d="M18.575 11.082a13 13 0 0 1 1.048 9.027 1.17 1.17 0 0 1-1.914.597L14 17"/><path d="M7 10 3.29 6.29a1.17 1.17 0 0 1 .6-1.91 13 13 0 0 1 9.03 1.05"/><path d="M7 14a1.7 1.7 0 0 0-1.207.5l-2.646 2.646A.5.5 0 0 0 3.5 18H5a1 1 0 0 1 1 1v1.5a.5.5 0 0 0 .854.354L9.5 18.207A1.7 1.7 0 0 0 10 17v-2a1 1 0 0 0-1-1z"/><path d="M9.707 14.293 21 3"/>"#,
    ))
}

/// `bowl-chopsticks` – food, dish, restaurant, course, meal, bowl, starter, ramen
#[inline]
pub const fn bowl_chopsticks() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bowl-chopsticks",
        r#"<path d="m14 12 4-9"/><path d="m22 5-4 7"/><path d="M4 12a1 1 0 0 0-.99 1.133A9 9 0 0 0 12 21a9 9 0 0 0 8.99-7.867A1 1 0 0 0 20 12z"/><path d="M5 11.95a3.5 3.5 0 1 1 5 0"/><path d="M7 21h10"/>"#,
    ))
}

/// `bowling` – ten-pin, 10 pin, pins, ball, lane, alley, strike, spare
#[inline]
pub const fn bowling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bowling",
        r#"<path d="M10 14h.01"/><path d="M11.09 6.07a8 8 0 1 0 .32 15.81"/><path d="M15 5c0 1.5 1 2 1 4s-2 4-2 7c0 3.057 1.11 4.945 1.633 5.666a.85.85 0 0 0 .696.334h3.257a.85.85 0 0 0 .68-.315C20.812 20.98 22 19.084 22 16c0-3-2-5-2-7s1-2.5 1-4a3 3 0 0 0-6 0"/><path d="M16 9h4"/><path d="M6 13h.01"/><path d="M9 10h.01"/>"#,
    ))
}

/// `box` – cube, package, container, storage, geometry, 3d, isometric
#[inline]
pub const fn box_() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "box",
        r#"<path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/>"#,
    ))
}

/// `box-dashed` – cube, package, container, storage, geometry, 3d, isometric, dashed
#[inline]
pub const fn box_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "box-dashed",
        r#"<path d="M12 12v3"/><path d="M12 22v-3"/><path d="m18.268 18.732 1.732-1a2 2 0 0 0 1-1.733V14"/><path d="M20.7 7 18 8.552"/><path d="M21 10V8a2 2 0 0 0-1-1.73l-1.732-1"/><path d="M3 10V8a2 2 0 0 1 1-1.73l1.732-1"/><path d="M3.3 7 6 8.552"/><path d="m5.732 18.732-1.732-1A2 2 0 0 1 3 16v-2"/><path d="m9.268 20.732 1.732 1a2 2 0 0 0 2-.002l1.732-.998"/><path d="m9.268 3.27 1.732-1a2 2 0 0 1 2 0l1.732 1"/><path d="m9.468 10.54 2.533 1.462 2.533-1.463"/>"#,
    ))
}

/// `boxes` – cubes, packages, parts, group, units, collection, cluster, geometry
#[inline]
pub const fn boxes() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "boxes",
        r#"<path d="M2.97 12.92A2 2 0 0 0 2 14.63v3.24a2 2 0 0 0 .97 1.71l3 1.8a2 2 0 0 0 2.06 0L12 19v-5.5l-5-3z"/><path d="m7 16.5-4.74-2.85"/><path d="m7 16.5 5-3"/><path d="M7 16.5v5.17"/><path d="M12 13.5V19l3.97 2.38a2 2 0 0 0 2.06 0l3-1.8a2 2 0 0 0 .97-1.71v-3.24a2 2 0 0 0-.97-1.71L17 10.5z"/><path d="m17 16.5-5-3"/><path d="m17 16.5 4.74-2.85"/><path d="M17 16.5v5.17"/><path d="M7.97 4.42A2 2 0 0 0 7 6.13v4.37l5 3 5-3V6.13a2 2 0 0 0-.97-1.71l-3-1.8a2 2 0 0 0-2.06 0z"/><path d="M12 8 7.26 5.15"/><path d="m12 8 4.74-2.85"/><path d="M12 13.5V8"/>"#,
    ))
}

/// `boxes-linked` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn boxes_linked() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "boxes-linked",
        r#"<path d="M14 6h2a2 2 0 0 1 2 2v5"/><path d="M14.21 15.202 18 17.4V22"/><path d="M14.796 14.611A1.6 1.6 0 0 0 14 15.995v3.013a1.6 1.6 0 0 0 .797 1.384l2.4 1.392a1.6 1.6 0 0 0 1.606 0l2.4-1.392A1.6 1.6 0 0 0 22 19.008v-3.013a1.6 1.6 0 0 0-.796-1.384l-2.4-1.394a1.6 1.6 0 0 0-1.514-.051z"/><path d="m18 17.4 3.79-2.198"/><path d="M2.21 4.202 6 6.4V16a2 2 0 0 0 2 2h2"/><path d="M2.796 3.611A1.6 1.6 0 0 0 2 4.995v3.013a1.6 1.6 0 0 0 .797 1.384l2.4 1.392a1.6 1.6 0 0 0 1.606 0l2.4-1.392A1.6 1.6 0 0 0 10 8.008V4.995a1.6 1.6 0 0 0-.796-1.384l-2.4-1.394a1.6 1.6 0 0 0-1.514-.052z"/><path d="m6 6.4 3.79-2.198"/>"#,
    ))
}

/// `boxing-glove` – sports, mma, fight, combat, martial arts, training, equipment, athlete
#[inline]
pub const fn boxing_glove() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "boxing-glove",
        r#"<path d="M12 17h3"/><path d="M5 7a2 2 0 0 0-2 2v2.5a5.5 5.5 0 0 0 4.1 5.32c.501.132.9.554.9 1.072V20a2 2 0 0 0 2 2h7a2 2 0 0 0 2-2v-2a1 1 0 0 1 .293-.707C20.293 16.293 21 14 21 12V7a5 5 0 0 0-5-5h-4a5 5 0 0 0-5 5z"/><path d="M7 7v4"/>"#,
    ))
}

/// `braces` – json, code, token, curly brackets, curly braces, data, {, }
#[doc(alias = "curly_braces")]
#[inline]
pub const fn braces() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "braces",
        r#"<path d="M8 3H7a2 2 0 0 0-2 2v5a2 2 0 0 1-2 2 2 2 0 0 1 2 2v5c0 1.1.9 2 2 2h1"/><path d="M16 21h1a2 2 0 0 0 2-2v-5c0-1.1.9-2 2-2a2 2 0 0 1-2-2V5a2 2 0 0 0-2-2h-1"/>"#,
    ))
}

/// `braces-sigma` – alphabet, character, text, font, typography, latex, math, formula
#[inline]
pub const fn braces_sigma() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "braces-sigma",
        r#"<path d="M15 9a1 1 0 0 0-.999-1H9.499a.5.5 0 0 0-.416.777l1.774 2.67a1 1 0 0 1 0 1.107l-1.774 2.67a.5.5 0 0 0 .416.776h4.602a.9.9 0 0 0 .9-.9"/><path d="M17 21h1a2 2 0 0 0 2-2v-5a2 2 0 0 1 2-2 2 2 0 0 1-2-2V5a2 2 0 0 0-2-2h-1"/><path d="M7 3H6a2 2 0 0 0-2 2v5a2 2 0 0 1-2 2 2 2 0 0 1 2 2v5a2 2 0 0 0 2 2h1"/>"#,
    ))
}

/// `brackets` – code, token, array, list, square, [, ]
#[inline]
pub const fn brackets() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brackets",
        r#"<path d="M16 3h3a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1h-3"/><path d="M8 21H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h3"/>"#,
    ))
}

/// `brain` – medical, mind, mental, intellect, cerebral, consciousness, genius, artificial intelligence
#[inline]
pub const fn brain() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brain",
        r#"<path d="M12 18V5"/><path d="M15 13a4.17 4.17 0 0 1-3-4 4.17 4.17 0 0 1-3 4"/><path d="M17.707 6.294A3 3 0 1 0 12 5a3 3 0 1 0-5.707 1.294"/><path d="M17.996 5.125a4 4 0 0 1 2.526 5.77"/><path d="M18 18a4 4 0 0 0 2-7.465"/><path d="M19.967 17.482a4 4 0 1 1-7.967.517 4 4 0 1 1-7.967-.517"/><path d="M6 18a4 4 0 0 1-2-7.465"/><path d="M6.004 5.125a4 4 0 0 0-2.526 5.77"/>"#,
    ))
}

/// `brain-circuit` – medical, mind, mental, intellect, cerebral, consciousness, genius, artificial intelligence
#[inline]
pub const fn brain_circuit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brain-circuit",
        r#"<path d="M12 13h4"/><path d="M12 18h6a2 2 0 0 1 2 2v1"/><path d="M12 8h8"/><path d="M12 9a4.17 4.17 0 0 1-3 4"/><path d="M16 8V5a2 2 0 0 1 2-2"/><path d="M6 18a4 4 0 0 1-2-7.465"/><path d="M6.004 5.125a4 4 0 0 0-2.526 5.77"/><path d="M6.294 6.294A3 3 0 1 1 12 5v13a4 4 0 1 1-7.967-.518"/><circle cx="16" cy="13" r=".5" fill="currentColor"/><circle cx="18" cy="3" r=".5" fill="currentColor"/><circle cx="20" cy="21" r=".5" fill="currentColor"/><circle cx="20" cy="8" r=".5" fill="currentColor"/>"#,
    ))
}

/// `brain-cog` – medical, mind, mental, intellect, cerebral, consciousness, genius, artificial intelligence
#[inline]
pub const fn brain_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brain-cog",
        r#"<path d="m10.852 14.772-.383.923"/><path d="m10.852 9.228-.383-.923"/><path d="m13.148 14.772.382.924"/><path d="m13.53 8.305-.382.923"/><path d="m14.772 10.852.923-.383"/><path d="m14.772 13.148.923.383"/><path d="M17.997 5.125a4 4 0 0 1 2.526 5.77"/><path d="M18 18a4 4 0 0 0 2-7.464"/><path d="M4.033 17.483A4 4 0 0 0 11.46 20c.184-.31.896-.31 1.076 0a4 4 0 0 0 7.43-2.517"/><path d="M6 18a4 4 0 0 1-2-7.464"/><path d="M6.002 5.125a4 4 0 0 0-2.525 5.77"/><path d="M6.293 6.294a3 3 0 0 1-.287-1.098l-.004-.07a3 3 0 0 1 5.968-.543c.05.02.057.01.059 0a3 3 0 0 1 5.968.542l-.004.071a3 3 0 0 1-.287 1.098"/><path d="m9.228 10.852-.923-.383"/><path d="m9.228 13.148-.923.383"/><circle cx="12" cy="12" r="3"/>"#,
    ))
}

/// `brain-off` – medical, mind, mental, intellect, cerebral, consciousness, genius, artificial intelligence
#[inline]
pub const fn brain_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brain-off",
        r#"<path d="M12 18v-6"/><path d="M12 5v1.344"/><path d="M17.707 6.293A3 3 0 1 0 12 5a3 3 0 0 0-4.124-2.781"/><path d="M17.997 5.125a4 4 0 0 1 2.526 5.77"/><path d="M19.644 19.644A4 4 0 0 1 12 18a4 4 0 1 1-7.967-.517"/><path d="m2 2 20 20"/><path d="M20 10.536a4 4 0 0 1 1.533 5.34"/><path d="M3.477 10.895a4 4 0 0 1 1.876-5.542"/><path d="M6 18a4 4 0 0 1-2-7.464"/><path d="M9 13a4.17 4.17 0 0 0 2.166-1.5 4 4 0 0 0 .138-.196"/>"#,
    ))
}

/// `brick-wall` – bricks, mortar, cement, materials, construction, builder, labourer, quantity surveyor
#[inline]
pub const fn brick_wall() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brick-wall",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M12 9v6"/><path d="M16 15v6"/><path d="M16 3v6"/><path d="M3 15h18"/><path d="M3 9h18"/><path d="M8 15v6"/><path d="M8 3v6"/>"#,
    ))
}

/// `brick-wall-fire` – bricks, mortar, cement, materials, construction, builder, labourer, quantity surveyor
#[inline]
pub const fn brick_wall_fire() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brick-wall-fire",
        r#"<path d="M16 3v2.107"/><path d="M17 9c1 3 2.5 3.5 3.5 4.5A5 5 0 0 1 22 17a5 5 0 0 1-10 0c0-.3 0-.6.1-.9a2 2 0 1 0 3.3-2C13 11.5 16 9 17 9"/><path d="M21 8.274V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3.938"/><path d="M3 15h5.253"/><path d="M3 9h8.228"/><path d="M8 15v6"/><path d="M8 3v6"/>"#,
    ))
}

/// `brick-wall-shield` – bricks, mortar, cement, materials, construction, builder, labourer, quantity surveyor
#[inline]
pub const fn brick_wall_shield() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brick-wall-shield",
        r#"<path d="M12 9v1.258"/><path d="M16 3v5.46"/><path d="M21 9.118V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h5.75"/><path d="M22 17.5c0 2.499-1.75 3.749-3.83 4.474a.5.5 0 0 1-.335-.005c-2.085-.72-3.835-1.97-3.835-4.47V14a.5.5 0 0 1 .5-.499c1 0 2.25-.6 3.12-1.36a.6.6 0 0 1 .76-.001c.875.765 2.12 1.36 3.12 1.36a.5.5 0 0 1 .5.5z"/><path d="M3 15h7"/><path d="M3 9h12.142"/><path d="M8 15v6"/><path d="M8 3v6"/>"#,
    ))
}

/// `bridge` – overpass, cross over, traverse, viaduct, suspension, infrastructure, transportation, crossing
#[inline]
pub const fn bridge() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bridge",
        r#"<path d="M10 9.728V16"/><path d="M14 9.728V16"/><path d="M18 20V4"/><path d="m22 11-4-4A7.5 7.5 0 0 1 6 7l-4 4"/><path d="M22 16H2"/><path d="M6 20V4"/>"#,
    ))
}

/// `briefcase` – work, bag, baggage, folder, job, career, employment, hiring
#[inline]
pub const fn briefcase() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "briefcase",
        r#"<path d="M16 20V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16"/><rect width="20" height="14" x="2" y="6" rx="2"/>"#,
    ))
}

/// `briefcase-business` – work, bag, baggage, folder, job, career, employment, hiring
#[inline]
pub const fn briefcase_business() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "briefcase-business",
        r#"<path d="M12 12h.01"/><path d="M16 6V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v2"/><path d="M22 13a18.15 18.15 0 0 1-20 0"/><rect width="20" height="14" x="2" y="6" rx="2"/>"#,
    ))
}

/// `briefcase-conveyor-belt` – baggage, luggage, travel, suitcase, conveyor, carousel
#[inline]
pub const fn briefcase_conveyor_belt() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "briefcase-conveyor-belt",
        r#"<path d="M10 20v2"/><path d="M14 20v2"/><path d="M18 20v2"/><path d="M21 20H3"/><path d="M6 20v2"/><path d="M8 16V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v12"/><rect x="4" y="6" width="16" height="10" rx="2"/>"#,
    ))
}

/// `briefcase-medical` – doctor, medicine, first aid
#[inline]
pub const fn briefcase_medical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "briefcase-medical",
        r#"<path d="M12 11v4"/><path d="M14 13h-4"/><path d="M16 6V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v2"/><path d="M18 6v14"/><path d="M6 6v14"/><rect width="20" height="14" x="2" y="6" rx="2"/>"#,
    ))
}

/// `briefcase-plus` – work, bag, baggage, folder, job, career, employment, hiring
#[inline]
pub const fn briefcase_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "briefcase-plus",
        r#"<path d="M13.354 20H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v3.354"/><path d="M16 11.354V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16"/><path d="M16 17h6"/><path d="M19 14v6"/>"#,
    ))
}

/// `bring-to-front` – bring, send, move, over, forward, front, overlap, layer
#[inline]
pub const fn bring_to_front() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bring-to-front",
        r#"<rect x="8" y="8" width="8" height="8" rx="2"/><path d="M4 10a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2"/><path d="M14 20a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2v-4a2 2 0 0 0-2-2"/>"#,
    ))
}

/// `broccoli` – leafy, crisp, fresh, culinary, vegetation, vegetable, food, healthy
#[inline]
pub const fn broccoli() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "broccoli",
        r#"<path d="M10 13a3 3 0 0 1-2.121-5.121"/><path d="M15.606 14.204c-3.5 1.5-5.899 4.503-8.899 7.503A1 1 0 0 1 6 22c-2 0-4-2-4-4a1 1 0 0 1 .293-.707c1.911-1.911 3.823-3.578 5.347-5.441"/><path d="M16.573 14.737A4 4 0 0 1 14 11"/><path d="M7.14 10.907a4 4 0 1 1 2.756-7.43A4 4 0 0 1 16.7 4.48a2 2 0 0 1 2.82 2.82 4 4 0 0 1 1.002 6.805 4 4 0 1 1-7.51 1.59"/>"#,
    ))
}

/// `broom` – broomstick, brush, sweep, sweeping, floor, cleaning, housekeeping, chores
#[inline]
pub const fn broom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "broom",
        r#"<path d="M13.5 10.5 22 2"/><path d="M14.734 13.841a2 2 0 0 0-.314-2.42L12.58 9.58a2 2 0 0 0-2.421-.314l-7.657 4.461A1 1 0 0 0 2.3 15.3l6.403 6.403a1 1 0 0 0 1.571-.204z"/><path d="m5 18 2-2"/><path d="m7.699 10.7 5.602 5.601"/>"#,
    ))
}

/// `broom-sparkles` – broomstick, brush, sweep, sweeping, floor, cleaning, housekeeping, chores
#[inline]
pub const fn broom_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "broom-sparkles",
        r#"<path d="M11 2v2"/><path d="M12 3h-2"/><path d="M13.5 10.5 22 2"/><path d="M14.734 13.841a2 2 0 0 0-.314-2.42L12.58 9.58a2 2 0 0 0-2.421-.314l-7.657 4.461A1 1 0 0 0 2.3 15.3l6.403 6.403a1 1 0 0 0 1.571-.204z"/><path d="M20 15v4"/><path d="M22 17h-4"/><path d="M4 4v4"/><path d="m5 18 2-2"/><path d="M6 6H2"/><path d="m7.699 10.7 5.602 5.601"/>"#,
    ))
}

/// `brush` – clean, sweep, refactor, remove, draw, paint, color, artist
#[inline]
pub const fn brush() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brush",
        r#"<path d="m11 10 3 3"/><path d="M6.5 21A3.5 3.5 0 1 0 3 17.5a2.62 2.62 0 0 1-.708 1.792A1 1 0 0 0 3 21z"/><path d="M9.969 17.031 21.378 5.624a1 1 0 0 0-3.002-3.002L6.967 14.031"/>"#,
    ))
}

/// `brush-cleaning` – cleaning, utensil, housekeeping, tool, sweeping, scrubbing, hygiene, maintenance
#[inline]
pub const fn brush_cleaning() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "brush-cleaning",
        r#"<path d="m16 22-1-4"/><path d="M19 14a1 1 0 0 0 1-1v-1a2 2 0 0 0-2-2h-3a1 1 0 0 1-1-1V4a2 2 0 0 0-4 0v5a1 1 0 0 1-1 1H6a2 2 0 0 0-2 2v1a1 1 0 0 0 1 1"/><path d="M19 14H5l-1.973 6.767A1 1 0 0 0 4 22h16a1 1 0 0 0 .973-1.233z"/><path d="m8 22 1-4"/>"#,
    ))
}

/// `bubbles` – water, cleaning, soap, bath, hygiene, freshness, wash, foam
#[inline]
pub const fn bubbles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bubbles",
        r#"<path d="M7.001 15.085A1.5 1.5 0 0 1 9 16.5"/><circle cx="18.5" cy="8.5" r="3.5"/><circle cx="7.5" cy="16.5" r="5.5"/><circle cx="7.5" cy="4.5" r="2.5"/>"#,
    ))
}

/// `bug` – issue, error, defect, testing, troubleshoot, problem, report, debug
#[inline]
pub const fn bug() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bug",
        r#"<path d="M12 20v-9"/><path d="M14 7a4 4 0 0 1 4 4v3a6 6 0 0 1-12 0v-3a4 4 0 0 1 4-4z"/><path d="M14.12 3.88 16 2"/><path d="M21 21a4 4 0 0 0-3.81-4"/><path d="M21 5a4 4 0 0 1-3.55 3.97"/><path d="M22 13h-4"/><path d="M3 21a4 4 0 0 1 3.81-4"/><path d="M3 5a4 4 0 0 0 3.55 3.97"/><path d="M6 13H2"/><path d="m8 2 1.88 1.88"/><path d="M9 7.13V6a3 3 0 1 1 6 0v1.13"/>"#,
    ))
}

/// `bug-off` – issue, error, defect, testing, troubleshoot, problem, report, debug
#[inline]
pub const fn bug_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bug-off",
        r#"<path d="M12 20v-8"/><path d="M12.656 7H14a4 4 0 0 1 4 4v1.344"/><path d="M14.12 3.88 16 2"/><path d="M17.123 17.123A6 6 0 0 1 6 14v-3a4 4 0 0 1 1.72-3.287"/><path d="m2 2 20 20"/><path d="M21 5a4 4 0 0 1-3.55 3.97"/><path d="M22 13h-3.344"/><path d="M3 21a4 4 0 0 1 3.81-4"/><path d="M3 5a4 4 0 0 0 3.55 3.97"/><path d="M6 13H2"/><path d="m8 2 1.88 1.88"/><path d="M9.712 4.06A3 3 0 0 1 15 6v1.13"/>"#,
    ))
}

/// `bug-play` – issue, error, defect, testing, troubleshoot, problem, report, debug
#[inline]
pub const fn bug_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bug-play",
        r#"<path d="M14.12 3.88 16 2"/><path d="M18 11.204V11a4 4 0 0 0-4-4h-4a4 4 0 0 0-4 4v3a6 6 0 0 0 6 6v-9"/><path d="M21 5a4 4 0 0 1-3.55 3.97"/><path d="M21.033 17.44a.65.65 0 0 1 0 1.12l-4.065 2.352a.65.65 0 0 1-.968-.56v-4.704a.65.65 0 0 1 .967-.56z"/><path d="M3 21a4 4 0 0 1 3.81-4"/><path d="M3 5a4 4 0 0 0 3.55 3.97"/><path d="M6 13H2"/><path d="m8 2 1.88 1.88"/><path d="M9 7.13V6a3 3 0 0 1 6 0v1.13"/>"#,
    ))
}

/// `bug-stop` – issue, error, defect, testing, troubleshoot, problem, report, debug
#[inline]
pub const fn bug_stop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bug-stop",
        r#"<path d="M14.12 3.88 16 2"/><path d="M18 11a4 4 0 0 0-4-4h-4a4 4 0 0 0-4 4v3a6 6 0 0 0 6 6v-9"/><path d="M21 5a4 4 0 0 1-3.55 3.97"/><path d="M3 21a4 4 0 0 1 3.81-4"/><path d="M3 5a4 4 0 0 0 3.55 3.97"/><path d="M6 13H2"/><path d="m8 2 1.88 1.88"/><path d="M9 7.13V6a3 3 0 0 1 6 0v1.13"/><rect x="16" y="15" width="6" height="6" rx="1"/>"#,
    ))
}

/// `bug-x` – issue, error, defect, testing, troubleshoot, problem, report, debug
#[inline]
pub const fn bug_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bug-x",
        r#"<path d="M12 11v9a6 6 0 0 1-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v1.537"/><path d="M14.12 3.88 16 2"/><path d="m16 21 5-5"/><path d="m21 21-5-5"/><path d="M21 5a4 4 0 0 1-3.55 3.97"/><path d="M3 21a4 4 0 0 1 3.81-4"/><path d="M3 5a4 4 0 0 0 3.55 3.97"/><path d="M6 13H2"/><path d="m8 2 1.88 1.88"/><path d="M9 7.13V6a3 3 0 0 1 6 0v1.13"/>"#,
    ))
}

/// `building` – organisation, organization
#[inline]
pub const fn building() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "building",
        r#"<path d="M12 10h.01"/><path d="M12 14h.01"/><path d="M12 6h.01"/><path d="M16 10h.01"/><path d="M16 14h.01"/><path d="M16 6h.01"/><path d="M8 10h.01"/><path d="M8 14h.01"/><path d="M8 6h.01"/><path d="M9 22v-3a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v3"/><rect x="4" y="2" width="16" height="20" rx="2"/>"#,
    ))
}

/// `building-complex` – organisation, organization, business, company, enterprise, skyscraper, city
#[doc(alias = "building_2")]
#[inline]
pub const fn building_complex() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "building-complex",
        r#"<path d="M10 12h4"/><path d="M10 8h4"/><path d="M14 21v-3a2 2 0 0 0-4 0v3"/><path d="M6 10H4a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-2"/><path d="M6 21V5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v16"/>"#,
    ))
}

/// `building-complex-plus` – organisation, organization, business, company, enterprise, skyscraper, city, plus
#[inline]
pub const fn building_complex_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "building-complex-plus",
        r#"<path d="M10 12h4"/><path d="M10 21v-3a2 2 0 0 1 3.05-1.702"/><path d="M10 8h4"/><path d="M16 19h6"/><path d="M18 7h2a2 2 0 0 1 2 2v4.355"/><path d="M19 16v6"/><path d="M6 10H4a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h8.535"/><path d="M6 21V5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v7.126"/>"#,
    ))
}

/// `bus` – bus, vehicle, transport, trip, coach, road
#[inline]
pub const fn bus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bus",
        r#"<path d="M8 6v6"/><path d="M15 6v6"/><path d="M2 12h19.6"/><path d="M18 18h3s.5-1.7.8-2.8c.1-.4.2-.8.2-1.2s-.1-.8-.2-1.2l-1.4-5C20.1 6.8 19.1 6 18 6H4a2 2 0 0 0-2 2v10h3"/><circle cx="7" cy="18" r="2"/><path d="M9 18h5"/><circle cx="16" cy="18" r="2"/>"#,
    ))
}

/// `bus-front` – bus, vehicle, transport, trip, coach, road
#[inline]
pub const fn bus_front() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "bus-front",
        r#"<path d="M4 6 2 7"/><path d="M10 6h4"/><path d="m22 7-2-1"/><rect width="16" height="16" x="4" y="3" rx="2"/><path d="M4 11h16"/><path d="M8 15h.01"/><path d="M16 15h.01"/><path d="M6 19v2"/><path d="M18 21v-2"/>"#,
    ))
}

/// `cable` – cord, wire, connector, connection, link, signal, console, computer
#[inline]
pub const fn cable() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cable",
        r#"<path d="M17 19a1 1 0 0 1-1-1v-2a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v2a1 1 0 0 1-1 1z"/><path d="M17 21v-2"/><path d="M19 14V6.5a1 1 0 0 0-7 0v11a1 1 0 0 1-7 0V10"/><path d="M21 21v-2"/><path d="M3 5V3"/><path d="M4 10a2 2 0 0 1-2-2V6a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2a2 2 0 0 1-2 2z"/><path d="M7 5V3"/>"#,
    ))
}

/// `cable-car` – ski lift, winter holiday, alpine, resort, mountains
#[inline]
pub const fn cable_car() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cable-car",
        r#"<path d="M10 3h.01"/><path d="M14 2h.01"/><path d="m2 9 20-5"/><path d="M12 12V6.5"/><rect width="16" height="10" x="4" y="12" rx="3"/><path d="M9 12v5"/><path d="M15 12v5"/><path d="M4 17h16"/>"#,
    ))
}

/// `cake` – birthday, birthdate, celebration, party, surprise, gateaux, dessert, fondant
#[inline]
pub const fn cake() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cake",
        r#"<path d="M20 21v-8a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8"/><path d="M4 16s.5-1 2-1 2.5 2 4 2 2.5-2 4-2 2.5 2 4 2 2-1 2-1"/><path d="M2 21h20"/><path d="M7 8v3"/><path d="M12 8v3"/><path d="M17 8v3"/><path d="M7 4h.01"/><path d="M12 4h.01"/><path d="M17 4h.01"/>"#,
    ))
}

/// `cake-slice` – birthday, birthdate, celebration, party, surprise, gateaux, dessert, fondant
#[inline]
pub const fn cake_slice() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cake-slice",
        r#"<path d="M16 13H3"/><path d="M16 17H3"/><path d="m7.2 7.9-3.388 2.5A2 2 0 0 0 3 12.01V20a1 1 0 0 0 1 1h16a1 1 0 0 0 1-1v-8.654c0-2-2.44-6.026-6.44-8.026a1 1 0 0 0-1.082.057L10.4 5.6"/><circle cx="9" cy="7" r="2"/>"#,
    ))
}

/// `calculator` – count, calculating machine, budget
#[inline]
pub const fn calculator() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calculator",
        r#"<rect width="16" height="20" x="4" y="2" rx="2"/><line x1="8" x2="16" y1="6" y2="6"/><line x1="16" x2="16" y1="14" y2="18"/><path d="M16 10h.01"/><path d="M12 10h.01"/><path d="M8 10h.01"/><path d="M12 14h.01"/><path d="M8 14h.01"/><path d="M12 18h.01"/><path d="M8 18h.01"/>"#,
    ))
}

/// `calendar` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar",
        r#"<path d="M8 2v3"/><path d="M16 2v3"/><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/>"#,
    ))
}

/// `calendar-1` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_1() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-1",
        r#"<path d="M11 13h1v4"/><path d="M16 2v3"/><path d="M3 9h18"/><path d="M8 2v3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `calendar-arrow-down` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-arrow-down",
        r#"<path d="m15 18 3 3v-6"/><path d="M16 2v3"/><path d="m18 21 3-3"/><path d="M21 12.343V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h7.37"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-arrow-left` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_arrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-arrow-left",
        r#"<path d="M16 2v3"/><path d="M21 9H3"/><path d="M3 12.34V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-7.35"/><path d="M3 18h6"/><path d="m6 21-3-3 3-3"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-arrow-right` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-arrow-right",
        r#"<path d="M16 2v3"/><path d="m18 21 3-3h-6"/><path d="M21 12.34V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h7.35"/><path d="m21 18-3-3"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-arrow-up` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-arrow-up",
        r#"<path d="m15 18 3-3 3 3"/><path d="M16 2v3"/><path d="M18 21v-6"/><path d="M21 12.343V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h7"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-check` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-check",
        r#"<path d="M8 2v3"/><path d="M16 2v3"/><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="m9 15 2 2 4-4"/>"#,
    ))
}

/// `calendar-check-2` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_check_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-check-2",
        r#"<path d="M19 3H5"/><path d="M21 13V5"/><path d="M21 5a2 2 0 0 0-2-2"/><path d="M3 19a2 2 0 0 0 2 2"/><path d="M3 5v14"/><path d="M5 3a2 2 0 0 0-2 2"/><path d="m16 19 2 2 4-4"/><path d="M16 2v3"/><path d="M3 9h18"/><path d="M5 21h7.5"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-chevrons-left` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_chevrons_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-chevrons-left",
        r#"<path d="m11 21-3-3 3-3"/><path d="M16 2v3"/><path d="M21 9H3"/><path d="M3 11.5V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"/><path d="m5 21-3-3 3-3"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-chevrons-right` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_chevrons_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-chevrons-right",
        r#"<path d="m13 21 3-3-3-3"/><path d="M16 2v3"/><path d="m19 21 3-3-3-3"/><path d="M21 11.5V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h4"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-clock` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-clock",
        r#"<path d="M16 2v3"/><path d="M17 15.5v1.7l1 .625"/><path d="M21 8.936V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3.935"/><path d="M3 9h9.873"/><path d="M8 2v3"/><circle cx="17" cy="17" r="5"/>"#,
    ))
}

/// `calendar-cog` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-cog",
        r#"<path d="m15.228 16.852-.923-.383"/><path d="m15.228 19.148-.923.383"/><path d="M16 2v3"/><path d="m16.47 14.305.382.923"/><path d="m16.852 20.772-.383.924"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.696-.382-.924"/><path d="m20.773 16.852.924-.383"/><path d="m20.773 19.148.924.383"/><path d="M21 10.5V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h5.5"/><path d="M3 9h18"/><path d="M8 2v3"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `calendar-days` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_days() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-days",
        r#"<path d="M8 2v3"/><path d="M16 2v3"/><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="M8 13h.01"/><path d="M12 13h.01"/><path d="M16 13h.01"/><path d="M8 17h.01"/><path d="M12 17h.01"/><path d="M16 17h.01"/>"#,
    ))
}

/// `calendar-fold` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_fold() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-fold",
        r#"<path d="M16 2v3"/><path d="M21 15V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10v-5a1 1 0 0 1 1-1za2.4 2.4 0 0 1-.706 1.706l-3.588 3.588A2.4 2.4 0 0 1 15 21"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-heart` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-heart",
        r#"<path d="M12.127 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v5.125"/><path d="M14.62 17.8A2.25 2.25 0 1 1 18 14.836a2.25 2.25 0 1 1 3.38 2.966l-2.626 2.856a.998.998 0 0 1-1.507 0z"/><path d="M16 2v3"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-minus` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-minus",
        r#"<path d="M16 18h6"/><path d="M16 2v3"/><path d="M21 14V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8.3"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-minus-2` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_minus_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-minus-2",
        r#"<path d="M8 2v3"/><path d="M16 2v3"/><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="M10 15h4"/>"#,
    ))
}

/// `calendar-off` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-off",
        r#"<path d="M16 2v3"/><path d="m2 2 20 20"/><path d="M21 9h-5.5"/><path d="M3 9h6"/><path d="M3.586 3.586A2 2 0 0 0 3 5v14a2 2 0 0 0 2 2h14a2 2 0 0 0 1.414-.586"/><path d="M8.656 3H19a2 2 0 0 1 2 2v10.344"/>"#,
    ))
}

/// `calendar-plus` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-plus",
        r#"<path d="M16 18h6"/><path d="M16 2v3"/><path d="M19 15v6"/><path d="M21 11.5V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8.3"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-plus-2` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_plus_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-plus-2",
        r#"<path d="M8 2v3"/><path d="M16 2v3"/><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="M10 15h4"/><path d="M12 13v4"/>"#,
    ))
}

/// `calendar-range` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_range() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-range",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M16 2v3"/><path d="M3 9h18"/><path d="M8 2v3"/><path d="M17 13h-6"/><path d="M13 17H7"/><path d="M7 13h.01"/><path d="M17 17h.01"/>"#,
    ))
}

/// `calendar-rss` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_rss() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-rss",
        r#"<path d="M13 13a8 8 0 0 1 8 8"/><path d="M13 17a4 4 0 0 1 4 4"/><path d="M13 21h.01"/><path d="M16 2v3"/><path d="M21 12.05V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h4"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-search` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-search",
        r#"<path d="M16 2v3"/><path d="M21 10.69V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h7.25"/><path d="m22 21-1.875-1.875"/><path d="M3 9h18"/><path d="M8 2v3"/><circle cx="18" cy="17" r="3"/>"#,
    ))
}

/// `calendar-sync` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_sync() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-sync",
        r#"<path d="M11 10v4h4"/><path d="m11 14 1.535-1.605a5 5 0 0 1 8 1.5"/><path d="M16 2v3"/><path d="m21 18-1.535 1.605a5 5 0 0 1-8-1.5"/><path d="M21 22v-4h-4"/><path d="M21 8.517V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3.517"/><path d="M3 9h4"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendar-x` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-x",
        r#"<path d="M8 2v3"/><path d="M16 2v3"/><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="m14 13-4 4"/><path d="m10 13 4 4"/>"#,
    ))
}

/// `calendar-x-2` – day, date, month, year, timestamp, event, birthday, birthdate
#[inline]
pub const fn calendar_x_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendar-x-2",
        r#"<path d="M16 2v3"/><path d="m17 16 5 5"/><path d="m17 21 5-5"/><path d="M21 12V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8"/><path d="M3 9h18"/><path d="M8 2v3"/>"#,
    ))
}

/// `calendars` – date, month, year, event, dates, months, years, events
#[inline]
pub const fn calendars() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "calendars",
        r#"<path d="M12 2v2"/><path d="M15.726 21.01A2 2 0 0 1 14 22H4a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2"/><path d="M18 2v2"/><path d="M2 13h2"/><path d="M8 8h14"/><rect x="8" y="3" width="14" height="14" rx="2"/>"#,
    ))
}

/// `camcorder` – camera, video, recording, capture, footage, film, movie, lens
#[inline]
pub const fn camcorder() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "camcorder",
        r#"<path d="M12 14.472V18a2 2 0 0 1-2 2H5.914a2 2 0 0 1-2-2v-3.606"/><path d="M12 16h8a2 2 0 0 0 2-2v-4a2 2 0 0 0-2-2h-6.341"/><circle cx="8" cy="10" r="2"/><circle cx="8" cy="10" r="6"/>"#,
    ))
}

/// `camcorder-off` – camera, video, recording, capture, footage, film, movie, lens
#[inline]
pub const fn camcorder_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "camcorder-off",
        r#"<path d="M10 10a2 2 0 1 1-2-2"/><path d="M10.002 4.344A6 6 0 0 1 13.659 8H20a2 2 0 0 1 2 2v4a2 2 0 0 1-.767 1.575"/><path d="M12 14.472V18a2 2 0 0 1-2 2H5.914a2 2 0 0 1-2-2v-3.606"/><path d="M12 16h4"/><path d="M13.123 13.123a6 6 0 1 1-8.246-8.246"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `camera` – photography, lens, focus, capture, shot, visual, image, device
#[inline]
pub const fn camera() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "camera",
        r#"<path d="M13.997 4a2 2 0 0 1 1.76 1.05l.486.9A2 2 0 0 0 18.003 7H20a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h1.997a2 2 0 0 0 1.759-1.048l.489-.904A2 2 0 0 1 10.004 4z"/><circle cx="12" cy="13" r="3"/>"#,
    ))
}

/// `camera-off` – photography, lens, focus, capture, shot, visual, image, device
#[inline]
pub const fn camera_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "camera-off",
        r#"<path d="M14.564 14.558a3 3 0 1 1-4.122-4.121"/><path d="m2 2 20 20"/><path d="M20 20H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h1.997a2 2 0 0 0 .819-.175"/><path d="M9.695 4.024A2 2 0 0 1 10.004 4h3.993a2 2 0 0 1 1.76 1.05l.486.9A2 2 0 0 0 18.003 7H20a2 2 0 0 1 2 2v7.344"/>"#,
    ))
}

/// `can` – food, storage, groceries, tin, metal, recyclable, container, pantry
#[inline]
pub const fn can() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "can",
        r#"<path d="M21 10.5a9 2.5 0 0 1-18 0v8a9 2.5 0 0 0 18 0z"/><path d="M21 10.5A9 2.5 25.32 0 0 4.59 3.47 9 2.5 25.32 0 0 21 10.5"/><path d="M3 10.5a9 2.5 0 0 1 6.527-2.405"/><path d="M9 16.858a31 31 0 0 0 6 0"/>"#,
    ))
}

/// `can-soda` – beverage, drink, food, soda, tin, beer, alcohol, waste
#[inline]
pub const fn can_soda() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "can-soda",
        r#"<path d="m17 22 1.664-2.496a2 2 0 0 0 .336-1.11V5.606a2 2 0 0 0-.336-1.11L17 2"/><path d="M18 22H6"/><path d="M18 2H6"/><path d="M5 17h14"/><path d="M5 7h14"/><path d="m7 22-1.664-2.496A2 2 0 0 1 5 18.394V5.606a2 2 0 0 1 .336-1.11L7 2"/>"#,
    ))
}

/// `candy` – sugar, food, sweet
#[inline]
pub const fn candy() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "candy",
        r#"<path d="M10 7v10.9"/><path d="M14 6.1V17"/><path d="M16 7V3a1 1 0 0 1 1.707-.707 2.5 2.5 0 0 0 2.152.717 1 1 0 0 1 1.131 1.131 2.5 2.5 0 0 0 .717 2.152A1 1 0 0 1 21 8h-4"/><path d="M16.536 7.465a5 5 0 0 0-7.072 0l-2 2a5 5 0 0 0 0 7.07 5 5 0 0 0 7.072 0l2-2a5 5 0 0 0 0-7.07"/><path d="M8 17v4a1 1 0 0 1-1.707.707 2.5 2.5 0 0 0-2.152-.717 1 1 0 0 1-1.131-1.131 2.5 2.5 0 0 0-.717-2.152A1 1 0 0 1 3 16h4"/>"#,
    ))
}

/// `candy-cane` – sugar, food, sweet, christmas, xmas
#[inline]
pub const fn candy_cane() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "candy-cane",
        r#"<path d="m10.8 5 2.111 4.223"/><path d="M17.75 7 15 2.1"/><path d="m4.874 14.647 2.12 4.24"/><path d="M5.7 21a2 2 0 0 1-3.5-2l8.6-14a6 6 0 0 1 10.4 6 2 2 0 1 1-3.464-2 2 2 0 1 0-3.464-2z"/><path d="m7.906 9.712 2.005 4.411"/>"#,
    ))
}

/// `candy-off` – sugar, food, sweet, off, disable, hide, restricted, turn off
#[inline]
pub const fn candy_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "candy-off",
        r#"<path d="M10 10v7.9"/><path d="M11.802 6.145a5 5 0 0 1 6.053 6.053"/><path d="M14 6.1v2.243"/><path d="m15.5 15.571-.964.964a5 5 0 0 1-7.071 0 5 5 0 0 1 0-7.07l.964-.965"/><path d="M16 7V3a1 1 0 0 1 1.707-.707 2.5 2.5 0 0 0 2.152.717 1 1 0 0 1 1.131 1.131 2.5 2.5 0 0 0 .717 2.152A1 1 0 0 1 21 8h-4"/><path d="m2 2 20 20"/><path d="M8 17v4a1 1 0 0 1-1.707.707 2.5 2.5 0 0 0-2.152-.717 1 1 0 0 1-1.131-1.131 2.5 2.5 0 0 0-.717-2.152A1 1 0 0 1 3 16h4"/>"#,
    ))
}

/// `cannabis` – cannabis, weed, leaf
#[inline]
pub const fn cannabis() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cannabis",
        r#"<path d="M12 22v-4"/><path d="M7 12c-1.5 0-4.5 1.5-5 3 3.5 1.5 6 1 6 1-1.5 1.5-2 3.5-2 5 2.5 0 4.5-1.5 6-3 1.5 1.5 3.5 3 6 3 0-1.5-.5-3.5-2-5 0 0 2.5.5 6-1-.5-1.5-3.5-3-5-3 1.5-1 4-4 4-6-2.5 0-5.5 1.5-7 3 0-2.5-.5-5-2-7-1.5 2-2 4.5-2 7-1.5-1.5-4.5-3-7-3 0 2 2.5 5 4 6"/>"#,
    ))
}

/// `cannabis-off` – cannabis, weed, leaf, off, disable, hide, restricted, turn off
#[inline]
pub const fn cannabis_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cannabis-off",
        r#"<path d="M12 22v-4c1.5 1.5 3.5 3 6 3 0-1.5-.5-3.5-2-5"/><path d="M13.988 8.327C13.902 6.054 13.365 3.82 12 2a9.3 9.3 0 0 0-1.445 2.9"/><path d="M17.375 11.725C18.882 10.53 21 7.841 21 6c-2.324 0-5.08 1.296-6.662 2.684"/><path d="m2 2 20 20"/><path d="M21.024 15.378A15 15 0 0 0 22 15c-.426-1.279-2.67-2.557-4.25-2.907"/><path d="M6.995 6.992C5.714 6.4 4.29 6 3 6c0 2 2.5 5 4 6-1.5 0-4.5 1.5-5 3 3.5 1.5 6 1 6 1-1.5 1.5-2 3.5-2 5 2.5 0 4.5-1.5 6-3"/>"#,
    ))
}

/// `cap` – hat, baseball, baseball cap, snapback, trucker hat, visor, peak, brim
#[inline]
pub const fn cap() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cap",
        r#"<path d="M11.04 4.017a12 12 0 0 0-2.631 11.101"/><path d="M5 16c3.298 0 6-3 10-3a8 8 0 0 1 6.81 3.799 1.33 1.33 0 0 1 .19.701.5.5 0 0 1-.5.5c-.732.001-2.04-1.004-3.5-1-3.005.008-5.197 2.982-8 3-2.761 0-5-1.79-5-4-1.5 0-2.543-.664-2.713-1.3A8.5 8.5 0 1 1 19 12.5a8.6 8.6 0 0 1-.131 1.496"/>"#,
    ))
}

/// `captions` – text, typography, typesetting, formatting, writing, lines, paragraph, closed captions
#[doc(alias = "subtitles")]
#[inline]
pub const fn captions() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "captions",
        r#"<rect width="18" height="14" x="3" y="5" rx="2" ry="2"/><path d="M7 15h4m4 0h2M7 11h2m4 0h4"/>"#,
    ))
}

/// `captions-off` – text, typography, typesetting, formatting, writing, lines, paragraph, closed captions
#[inline]
pub const fn captions_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "captions-off",
        r#"<path d="M10.5 5H19a2 2 0 0 1 2 2v8.5"/><path d="M17 11h-.5"/><path d="M19 19H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2"/><path d="m2 2 20 20"/><path d="M7 11h4"/><path d="M7 15h2.5"/>"#,
    ))
}

/// `car` – vehicle, drive, trip, journey
#[inline]
pub const fn car() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "car",
        r#"<path d="M19 17h2c.6 0 1-.4 1-1v-3c0-.9-.7-1.7-1.5-1.9C18.7 10.6 16 10 16 10s-1.3-1.4-2.2-2.3c-.5-.4-1.1-.7-1.8-.7H5c-.6 0-1.1.4-1.4.9l-1.4 2.9A3.7 3.7 0 0 0 2 12v4c0 .6.4 1 1 1h2"/><circle cx="7" cy="17" r="2"/><path d="M9 17h6"/><circle cx="17" cy="17" r="2"/>"#,
    ))
}

/// `car-battery` – battery, automobile, power cell, electric, power, electricity, energy, accumulator
#[inline]
pub const fn car_battery() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "car-battery",
        r#"<path d="M14 13h4"/><path d="M16 15v-4"/><path d="M18 5v2"/><path d="M6 13h4"/><path d="M6 5v2"/><rect x="2" y="7" width="20" height="12" rx="2"/>"#,
    ))
}

/// `car-front` – vehicle, drive, trip, journey
#[inline]
pub const fn car_front() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "car-front",
        r#"<path d="m21 8-2 2-1.5-3.7A2 2 0 0 0 15.646 5H8.4a2 2 0 0 0-1.903 1.257L5 10 3 8"/><path d="M7 14h.01"/><path d="M17 14h.01"/><rect width="18" height="8" x="3" y="10" rx="2"/><path d="M5 18v2"/><path d="M19 18v2"/>"#,
    ))
}

/// `car-taxi-front` – vehicle, drive, trip, journey, cab
#[inline]
pub const fn car_taxi_front() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "car-taxi-front",
        r#"<path d="M10 2h4"/><path d="m21 8-2 2-1.5-3.7A2 2 0 0 0 15.646 5H8.4a2 2 0 0 0-1.903 1.257L5 10 3 8"/><path d="M7 14h.01"/><path d="M17 14h.01"/><rect width="18" height="8" x="3" y="10" rx="2"/><path d="M5 18v2"/><path d="M19 18v2"/>"#,
    ))
}

/// `caravan` – trailer, tow, camping, campsite, mobile home, holiday, nomadic, wilderness
#[inline]
pub const fn caravan() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "caravan",
        r#"<path d="M18 19V9a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v8a2 2 0 0 0 2 2h2"/><path d="M2 9h3a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H2"/><path d="M22 17v1a1 1 0 0 1-1 1H10v-9a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1v9"/><circle cx="8" cy="19" r="2"/>"#,
    ))
}

/// `card-sim` – cellphone, smartphone, mobile, network, cellular, service, provider, signal
#[inline]
pub const fn card_sim() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "card-sim",
        r#"<path d="M12 14v4"/><path d="M14.172 2a2 2 0 0 1 1.414.586l3.828 3.828A2 2 0 0 1 20 7.828V20a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z"/><path d="M8 14h8"/><rect x="8" y="10" width="8" height="8" rx="2"/>"#,
    ))
}

/// `carets-from-axis-dashed-horizontal` – dashed, dotted, broken line, triangle, expand, unfold, reflect, flip
#[inline]
pub const fn carets_from_axis_dashed_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carets-from-axis-dashed-horizontal",
        r#"<path d="M10 12H8"/><path d="M16 12h-2"/><path d="M22 12h-2"/><path d="M4 12H2"/><path d="M7.298 17.712A1 1 0 0 1 8 16h8a1 1 0 0 1 .703 1.712l-3.991 3.99a1 1 0 0 1-1.424.001z"/><path d="M7.298 6.288A1 1 0 0 0 8 8h8a1 1 0 0 0 .703-1.712l-3.991-3.99a1 1 0 0 0-1.424-.001z"/>"#,
    ))
}

/// `carets-from-axis-dashed-vertical` – dashed, dotted, broken line, triangle, expand, unfold, reflect, flip
#[inline]
pub const fn carets_from_axis_dashed_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carets-from-axis-dashed-vertical",
        r#"<path d="M12 14v2"/><path d="M12 20v2"/><path d="M12 2v2"/><path d="M12 8v2"/><path d="M17.712 16.703A1 1 0 0 1 15.999 16V8a1 1 0 0 1 1.713-.703l3.99 3.991a1 1 0 0 1 .001 1.424z"/><path d="M6.288 16.703A1 1 0 0 0 8.001 16V8a1 1 0 0 0-1.713-.703l-3.99 3.991a1 1 0 0 0-.001 1.424z"/>"#,
    ))
}

/// `carets-from-axis-horizontal` – triangle, expand, unfold, reflect, flip, mirror, alignment
#[inline]
pub const fn carets_from_axis_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carets-from-axis-horizontal",
        r#"<path d="M16.703 6.288A1 1 0 0 1 16 8H8a1 1 0 0 1-.703-1.712l3.991-3.99a1 1 0 0 1 1.425-.001z"/><path d="M22 12H2"/><path d="M7.298 17.712A1 1 0 0 1 8 16h8a1 1 0 0 1 .703 1.712l-3.991 3.99a1 1 0 0 1-1.424.001z"/>"#,
    ))
}

/// `carets-from-axis-vertical` – triangle, expand, unfold, reflect, flip, mirror, alignment
#[inline]
pub const fn carets_from_axis_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carets-from-axis-vertical",
        r#"<path d="M12 2v20"/><path d="M17.712 16.703A1 1 0 0 1 15.999 16V8a1 1 0 0 1 1.713-.703l3.99 3.991a1 1 0 0 1 .001 1.424z"/><path d="M6.288 16.703A1 1 0 0 0 8.001 16V8a1 1 0 0 0-1.713-.703l-3.99 3.991a1 1 0 0 0-.001 1.424z"/>"#,
    ))
}

/// `carets-to-axis-dashed-horizontal` – dashed, dotted, broken line, collapse, fold, reflect, flip, mirror
#[doc(alias = "flip_horizontal_2")]
#[doc(alias = "triangles_centerline_dashed_horizontal")]
#[inline]
pub const fn carets_to_axis_dashed_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carets-to-axis-dashed-horizontal",
        r#"<path d="M10 12H8"/><path d="M16 12h-2"/><path d="M22 12h-2"/><path d="M4 12H2"/><path d="M7.298 20.288A1 1 0 0 0 8 22h8a1 1 0 0 0 .703-1.712l-3.991-3.99a1 1 0 0 0-1.424-.001z"/><path d="M7.298 3.712A1 1 0 0 1 8 2h8a1 1 0 0 1 .703 1.712l-3.991 3.99a1 1 0 0 1-1.424.001z"/>"#,
    ))
}

/// `carets-to-axis-dashed-vertical` – dashed, dotted, broken line, collapse, fold, reflect, flip, mirror
#[doc(alias = "flip_vertical_2")]
#[doc(alias = "triangles_centerline_dashed_vertical")]
#[inline]
pub const fn carets_to_axis_dashed_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carets-to-axis-dashed-vertical",
        r#"<path d="M12 14v2"/><path d="M12 20v2"/><path d="M12 2v2"/><path d="M12 8v2"/><path d="M20.288 16.703A1 1 0 0 0 22 16V8a1 1 0 0 0-1.712-.703l-3.99 3.991a1 1 0 0 0-.001 1.424z"/><path d="M3.712 16.703A1 1 0 0 1 2 16V8a1 1 0 0 1 1.712-.703l3.99 3.991a1 1 0 0 1 .001 1.424z"/>"#,
    ))
}

/// `carets-to-axis-horizontal` – triangle, collapse, fold, reflect, flip, mirror, alignment
#[inline]
pub const fn carets_to_axis_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carets-to-axis-horizontal",
        r#"<path d="M22 12H2"/><path d="M7.298 20.288A1 1 0 0 0 8 22h8a1 1 0 0 0 .703-1.712l-3.991-3.99a1 1 0 0 0-1.424-.001z"/><path d="M7.298 3.712A1 1 0 0 1 8 2h8a1 1 0 0 1 .703 1.712l-3.991 3.99a1 1 0 0 1-1.424.001z"/>"#,
    ))
}

/// `carets-to-axis-vertical` – triangle, collapse, fold, reflect, flip, mirror, alignment
#[inline]
pub const fn carets_to_axis_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carets-to-axis-vertical",
        r#"<path d="M12 2v20"/><path d="M20.288 16.703A1 1 0 0 0 22 16V8a1 1 0 0 0-1.712-.703l-3.99 3.991a1 1 0 0 0-.001 1.424z"/><path d="M3.712 16.703A1 1 0 0 1 2 16V8a1 1 0 0 1 1.712-.703l3.99 3.991a1 1 0 0 1 .001 1.424z"/>"#,
    ))
}

/// `carrot` – orange, healthy, nature, fresh, root, produce, organic, nutrition
#[inline]
pub const fn carrot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carrot",
        r#"<path d="M15 16a1 1 0 0 0-7-7q-4 4-5.987 12.385a.5.5 0 0 0 .602.602Q11 20 15 16l-3-3"/><path d="M15 9q4 4 7 0-3-4-7 0 4-4 0-7-4 3 0 7"/><path d="m8 15-2.58-2.58"/>"#,
    ))
}

/// `carton` – milk, dairy, beverage, drink, diet, lactose, liquid, liter
#[inline]
pub const fn carton() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carton",
        r#"<path d="M13 22V10a2 2 0 0 1 .539-1.367L16 6H8L5.539 8.633A2 2 0 0 0 5 10v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V10a2 2 0 0 0-.539-1.367L16 6V3a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1v3"/><path d="M5 10h8"/>"#,
    ))
}

/// `carton-off` – milk, dairy, beverage, drink, diet, lactose, liquid, liter
#[inline]
pub const fn carton_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "carton-off",
        r#"<path d="M10 10H5v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-1"/><path d="M13 22v-9"/><path d="M13.902 8.245 16 6h-4.343"/><path d="M19 13.343V10a2 2 0 0 0-.539-1.367L16 6V3a1 1 0 0 0-1-1H9a1 1 0 0 0-.857.486"/><path d="m2 2 20 20"/><path d="M7.034 7.034 5.539 8.633A2 2 0 0 0 5 10"/>"#,
    ))
}

/// `case-lower` – alphabet, character, text, font, typography, letters, characters
#[inline]
pub const fn case_lower() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "case-lower",
        r#"<path d="M10 9v7"/><path d="M14 6v10"/><circle cx="17.5" cy="12.5" r="3.5"/><circle cx="6.5" cy="12.5" r="3.5"/>"#,
    ))
}

/// `case-sensitive` – alphabet, character, text, font, typography, letters, characters
#[inline]
pub const fn case_sensitive() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "case-sensitive",
        r#"<path d="m2 16 4.039-9.69a.5.5 0 0 1 .923 0L11 16"/><path d="M22 9v7"/><path d="M3.304 13h6.392"/><circle cx="18.5" cy="12.5" r="3.5"/>"#,
    ))
}

/// `case-upper` – alphabet, character, text, font, typography, letters, characters
#[inline]
pub const fn case_upper() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "case-upper",
        r#"<path d="M15 11h4.5a1 1 0 0 1 0 5h-4a.5.5 0 0 1-.5-.5v-9a.5.5 0 0 1 .5-.5h3a1 1 0 0 1 0 5"/><path d="m2 16 4.039-9.69a.5.5 0 0 1 .923 0L11 16"/><path d="M3.304 13h6.392"/>"#,
    ))
}

/// `cassette-tape` – audio, music, recording, play
#[inline]
pub const fn cassette_tape() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cassette-tape",
        r#"<rect width="20" height="16" x="2" y="4" rx="2"/><circle cx="8" cy="10" r="2"/><path d="M8 12h8"/><circle cx="16" cy="10" r="2"/><path d="m6 20 .7-2.9A1.4 1.4 0 0 1 8.1 16h7.8a1.4 1.4 0 0 1 1.4 1l.7 3"/>"#,
    ))
}

/// `cast` – stream, streaming, screen, display, wireless, broadcast, transmit, media
#[inline]
pub const fn cast() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cast",
        r#"<path d="M2 8V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-6"/><path d="M2 12a9 9 0 0 1 8 8"/><path d="M2 16a5 5 0 0 1 4 4"/><line x1="2" x2="2.01" y1="20" y2="20"/>"#,
    ))
}

/// `castle` – fortress, stronghold, palace, chateau, building
#[inline]
pub const fn castle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "castle",
        r#"<path d="M10 5V3"/><path d="M14 5V3"/><path d="M15 21v-3a3 3 0 0 0-6 0v3"/><path d="M18 3v8"/><path d="M18 5H6"/><path d="M22 11H2"/><path d="M22 9v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9"/><path d="M6 3v8"/>"#,
    ))
}

/// `cat` – animal, pet, kitten, feline
#[inline]
pub const fn cat() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cat",
        r#"<path d="M12 5c.67 0 1.35.09 2 .26 1.78-2 5.03-2.84 6.42-2.26 1.4.58-.42 7-.42 7 .57 1.07 1 2.24 1 3.44C21 17.9 16.97 21 12 21s-9-3-9-7.56c0-1.25.5-2.4 1-3.44 0 0-1.89-6.42-.5-7s4.72.23 6.5 2.23A9 9 0 0 1 12 5"/><path d="M8 14v.5"/><path d="M16 14v.5"/><path d="M11.25 16.25h1.5L12 17z"/>"#,
    ))
}

/// `cctv` – camera, surveillance, recording, film, videotape, crime, watching
#[inline]
pub const fn cctv() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cctv",
        r#"<path d="M16.75 12h3.632a1 1 0 0 1 .894 1.447l-2.034 4.069a1 1 0 0 1-1.708.134l-2.124-2.97"/><path d="M17.106 9.053a1 1 0 0 1 .447 1.341l-3.106 6.211a1 1 0 0 1-1.342.447L3.61 12.3a2.92 2.92 0 0 1-1.3-3.91L3.69 5.6a2.92 2.92 0 0 1 3.92-1.3z"/><path d="M2 19h3.76a2 2 0 0 0 1.8-1.1L9 15"/><path d="M2 21v-4"/><path d="M7 9h.01"/>"#,
    ))
}

/// `cctv-off` – camera, surveillance, recording, film, videotape, crime, watching, off
#[inline]
pub const fn cctv_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cctv-off",
        r#"<path d="m12.309 6.652 4.797 2.401a1 1 0 0 1 .447 1.341l-.501 1.001.605.605h2.725a1 1 0 0 1 .894 1.447l-.724 1.448"/><path d="m15.166 15.166-.719 1.439a1 1 0 0 1-1.342.447L3.61 12.3a2.92 2.92 0 0 1-1.3-3.91L3.69 5.6a2.9 2.9 0 0 1 .873-1.037"/><path d="M2 19h3.76a2 2 0 0 0 1.8-1.1l1.441-2.902"/><path d="m2 2 20 20"/><path d="M2 21v-4"/><path d="M7 9h.01"/>"#,
    ))
}

/// `certificate` – award, ribbon, medal, achievement, pinned, badge, recognition, laurel
#[inline]
pub const fn certificate() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "certificate",
        r#"<path d="M12 10H6"/><path d="m20.69 15.479 1.29 4.88a.5.5 0 0 1-.698.591l-1.843-.849a1 1 0 0 0-.879.001l-1.846.85a.5.5 0 0 1-.692-.593l1.29-4.88"/><path d="M22 6.675V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h8"/><path d="M6 14h4"/><circle cx="19" cy="13" r="3"/>"#,
    ))
}

/// `chart-area` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "area_chart")]
#[inline]
pub const fn chart_area() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-area",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M7 11.207a.5.5 0 0 1 .146-.353l2-2a.5.5 0 0 1 .708 0l3.292 3.292a.5.5 0 0 0 .708 0l4.292-4.292a.5.5 0 0 1 .854.353V16a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1z"/>"#,
    ))
}

/// `chart-bar` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "bar_chart_horizontal")]
#[inline]
pub const fn chart_bar() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-bar",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M7 16h8"/><path d="M7 11h12"/><path d="M7 6h3"/>"#,
    ))
}

/// `chart-bar-big` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "bar_chart_horizontal_big")]
#[inline]
pub const fn chart_bar_big() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-bar-big",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><rect x="7" y="13" width="9" height="4" rx="1"/><rect x="7" y="5" width="12" height="4" rx="1"/>"#,
    ))
}

/// `chart-bar-decreasing` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_bar_decreasing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-bar-decreasing",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M7 11h8"/><path d="M7 16h3"/><path d="M7 6h12"/>"#,
    ))
}

/// `chart-bar-increasing` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_bar_increasing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-bar-increasing",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M7 11h8"/><path d="M7 16h12"/><path d="M7 6h3"/>"#,
    ))
}

/// `chart-bar-stacked` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_bar_stacked() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-bar-stacked",
        r#"<path d="M11 13v4"/><path d="M15 5v4"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/><rect x="7" y="13" width="9" height="4" rx="1"/><rect x="7" y="5" width="12" height="4" rx="1"/>"#,
    ))
}

/// `chart-bell-curve` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_bell_curve() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-bell-curve",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M7 16c3.5 0 2.5-10 6-10s2.5 10 6 10"/>"#,
    ))
}

/// `chart-candlestick` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "candlestick_chart")]
#[inline]
pub const fn chart_candlestick() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-candlestick",
        r#"<path d="M9 5v4"/><rect width="4" height="6" x="7" y="9" rx="1"/><path d="M9 15v2"/><path d="M17 3v2"/><rect width="4" height="8" x="15" y="5" rx="1"/><path d="M17 13v3"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/>"#,
    ))
}

/// `chart-column` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "bar_chart_3")]
#[inline]
pub const fn chart_column() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-column",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M18 17V9"/><path d="M13 17V5"/><path d="M8 17v-3"/>"#,
    ))
}

/// `chart-column-big` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "bar_chart_big")]
#[inline]
pub const fn chart_column_big() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-column-big",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><rect x="15" y="5" width="4" height="12" rx="1"/><rect x="7" y="8" width="4" height="9" rx="1"/>"#,
    ))
}

/// `chart-column-decreasing` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_column_decreasing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-column-decreasing",
        r#"<path d="M13 17V9"/><path d="M18 17v-3"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M8 17V5"/>"#,
    ))
}

/// `chart-column-increasing` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "bar_chart_4")]
#[inline]
pub const fn chart_column_increasing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-column-increasing",
        r#"<path d="M13 17V9"/><path d="M18 17V5"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M8 17v-3"/>"#,
    ))
}

/// `chart-column-stacked` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_column_stacked() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-column-stacked",
        r#"<path d="M11 13H7"/><path d="M19 9h-4"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/><rect x="15" y="5" width="4" height="12" rx="1"/><rect x="7" y="8" width="4" height="9" rx="1"/>"#,
    ))
}

/// `chart-gantt` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_gantt() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-gantt",
        r#"<path d="M10 6h8"/><path d="M12 16h6"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M8 11h7"/>"#,
    ))
}

/// `chart-line` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "line_chart")]
#[inline]
pub const fn chart_line() -> Icon {
    Icon::Svg(SvgIcon::lucide("chart-line", r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="m19 9-5 5-4-4-3 3"/>"#))
}

/// `chart-network` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_network() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-network",
        r#"<path d="m13.11 7.664 1.78 2.672"/><path d="m14.162 12.788-3.324 1.424"/><path d="m20 4-6.06 1.515"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/><circle cx="12" cy="6" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="9" cy="15" r="2"/>"#,
    ))
}

/// `chart-no-axes-column` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "bar_chart_2")]
#[inline]
pub const fn chart_no_axes_column() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-no-axes-column",
        r#"<path d="M5 21v-6"/><path d="M12 21V3"/><path d="M19 21V9"/>"#,
    ))
}

/// `chart-no-axes-column-decreasing` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_no_axes_column_decreasing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-no-axes-column-decreasing",
        r#"<path d="M5 21V3"/><path d="M12 21V9"/><path d="M19 21v-6"/>"#,
    ))
}

/// `chart-no-axes-column-increasing` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "bar_chart")]
#[inline]
pub const fn chart_no_axes_column_increasing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-no-axes-column-increasing",
        r#"<path d="M5 21v-6"/><path d="M12 21V9"/><path d="M19 21V3"/>"#,
    ))
}

/// `chart-no-axes-combined` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_no_axes_combined() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-no-axes-combined",
        r#"<path d="M12 16v5"/><path d="M16 14.639V21"/><path d="M20 10.656V21"/><path d="m22 3-8.646 8.646a.5.5 0 0 1-.708 0L9.354 8.354a.5.5 0 0 0-.707 0L2 15"/><path d="M4 18.463V21"/><path d="M8 14.656V21"/>"#,
    ))
}

/// `chart-no-axes-gantt` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "gantt_chart")]
#[inline]
pub const fn chart_no_axes_gantt() -> Icon {
    Icon::Svg(SvgIcon::lucide("chart-no-axes-gantt", r#"<path d="M6 5h12"/><path d="M4 12h10"/><path d="M12 19h8"/>"#))
}

/// `chart-pie` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "pie_chart")]
#[inline]
pub const fn chart_pie() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-pie",
        r#"<path d="M21 12c.552 0 1.005-.449.95-.998a10 10 0 0 0-8.953-8.951c-.55-.055-.998.398-.998.95v8a1 1 0 0 0 1 1z"/><path d="M21.21 15.89A10 10 0 1 1 8 2.83"/>"#,
    ))
}

/// `chart-quadrant` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_quadrant() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-quadrant",
        r#"<path d="M13 3v18"/><path d="M3 12h18"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/><circle cx="17.5" cy="5.5" r=".5" fill="currentColor"/><circle cx="19.5" cy="16.5" r=".5" fill="currentColor"/><circle cx="7.5" cy="16.5" r=".5" fill="currentColor"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/>"#,
    ))
}

/// `chart-radar` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_radar() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-radar",
        r#"<path d="M12 2v10"/><path d="m16 18 3.085-8.125L12 4.103 3.473 9.442l3.196 10.554z"/><path d="m2 9 10 3 6 9"/><path d="m6 21 6-9 10-3"/>"#,
    ))
}

/// `chart-scatter` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "scatter_chart")]
#[inline]
pub const fn chart_scatter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-scatter",
        r#"<circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/><circle cx="18.5" cy="5.5" r=".5" fill="currentColor"/><circle cx="11.5" cy="11.5" r=".5" fill="currentColor"/><circle cx="7.5" cy="16.5" r=".5" fill="currentColor"/><circle cx="17.5" cy="14.5" r=".5" fill="currentColor"/><path d="M3 3v16a2 2 0 0 0 2 2h16"/>"#,
    ))
}

/// `chart-spline` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn chart_spline() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chart-spline",
        r#"<path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M7 16c.5-2 1.5-7 4-7 2 0 2 3 4 3 2.5 0 4.5-5 5-7"/>"#,
    ))
}

/// `check` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[inline]
pub const fn check() -> Icon {
    Icon::Svg(SvgIcon::lucide("check", r#"<path d="M20 6 9 17l-5-5"/>"#))
}

/// `check-check` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[inline]
pub const fn check_check() -> Icon {
    Icon::Svg(SvgIcon::lucide("check-check", r#"<path d="M18 6 7 17l-5-5"/><path d="m22 10-7.5 7.5L13 16"/>"#))
}

/// `check-line` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[inline]
pub const fn check_line() -> Icon {
    Icon::Svg(SvgIcon::lucide("check-line", r#"<path d="M20 4 9 15"/><path d="M21 19H3"/><path d="m9 15-5-5"/>"#))
}

/// `cheese` – swiss, holes, fondue, emmental, gouda, edam, cheddar, brie
#[inline]
pub const fn cheese() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cheese",
        r#"<path d="M14 11a3 3 0 0 1-6 0 5 5 0 0 1 6 0"/><path d="M14.292 2.436a1.55 1.55 0 0 1 1.463-.088l.278.13A10.33 10.33 0 0 1 22 11v8a2 2 0 0 1-2 2h-1.75a.28.28 0 0 1-.265-.25 2 2 0 0 0-3.97 0 .28.28 0 0 1-.265.25H4a2 2 0 0 1-2-2v-.75a.28.28 0 0 1 .25-.265 2 2 0 0 0-.046-3.975.21.21 0 0 1-.204-.214v-2.678a2 2 0 0 1 .952-1.703l6.062-3.732a.3.3 0 0 1 .27-.002A2.5 2.5 0 0 0 13 3.5l-.002-.104a.3.3 0 0 1 .122-.24z"/><path d="M22 11h-8"/><path d="M8 11H2"/>"#,
    ))
}

/// `chef-hat` – toque blanche, culinary cap, cooking, baking, culinary, gastronomy, food, kitchen
#[inline]
pub const fn chef_hat() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chef-hat",
        r#"<path d="M10 11v5"/><path d="M14 11v5"/><path d="M6 12.65c0-.457-.316-.844-.727-1.041A4 4 0 0 1 7.52 4.034a1.53 1.53 0 0 0 1.367-.547 4 4 0 0 1 6.225 0 1.53 1.53 0 0 0 1.367.547 4 4 0 0 1 2.248 7.575c-.411.197-.727.584-.727 1.04V19a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2z"/><path d="M6 16h12"/>"#,
    ))
}

/// `cherry` – fruit, food
#[inline]
pub const fn cherry() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cherry",
        r#"<path d="M2 17a5 5 0 0 0 10 0c0-2.76-2.5-5-5-3-2.5-2-5 .24-5 3"/><path d="M12 17a5 5 0 0 0 10 0c0-2.76-2.5-5-5-3-2.5-2-5 .24-5 3"/><path d="M7 14c3.22-2.91 4.29-8.75 5-12 1.66 2.38 4.94 9 5 12"/><path d="M22 9c-4.29 0-7.14-2.33-10-7 5.71 0 10 4.67 10 7"/>"#,
    ))
}

/// `chess-bishop` – mitre, miter, piece, board game, religion
#[inline]
pub const fn chess_bishop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chess-bishop",
        r#"<path d="M5 20a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1z"/><path d="M15 18c1.5-.615 3-2.461 3-4.923C18 8.769 14.5 4.462 12 2 9.5 4.462 6 8.77 6 13.077 6 15.539 7.5 17.385 9 18"/><path d="m16 7-2.5 2.5"/><path d="M9 2h6"/>"#,
    ))
}

/// `chess-king` – ruler, crown, piece, board game, stalemate
#[inline]
pub const fn chess_king() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chess-king",
        r#"<path d="M4 20a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1z"/><path d="m6.7 18-1-1C4.35 15.682 3 14.09 3 12a5 5 0 0 1 4.95-5c1.584 0 2.7.455 4.05 1.818C13.35 7.455 14.466 7 16.05 7A5 5 0 0 1 21 12c0 2.082-1.359 3.673-2.7 5l-1 1"/><path d="M10 4h4"/><path d="M12 2v6.818"/>"#,
    ))
}

/// `chess-knight` – piece, horse, board game
#[inline]
pub const fn chess_knight() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chess-knight",
        r#"<path d="M5 20a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1z"/><path d="M16.5 18c1-2 2.5-5 2.5-9a7 7 0 0 0-7-7H6.635a1 1 0 0 0-.768 1.64L7 5l-2.32 5.802a2 2 0 0 0 .95 2.526l2.87 1.456"/><path d="m15 5 1.425-1.425"/><path d="m17 8 1.53-1.53"/><path d="M9.713 12.185 7 18"/>"#,
    ))
}

/// `chess-pawn` – piece, board game
#[inline]
pub const fn chess_pawn() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chess-pawn",
        r#"<path d="M5 20a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1z"/><path d="m14.5 10 1.5 8"/><path d="M7 10h10"/><path d="m8 18 1.5-8"/><circle cx="12" cy="6" r="4"/>"#,
    ))
}

/// `chess-queen` – ruler, crown, piece, board game, stalemate
#[inline]
pub const fn chess_queen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chess-queen",
        r#"<path d="m10.68 5.499-.996 4.982a.65.65 0 0 1-1.131.295L5.885 7.663"/><path d="m13.32 5.5.995 4.98a.65.65 0 0 0 1.131.296l2.668-3.113"/><path d="M20.428 8.952 17.5 18"/><path d="M4 20a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1z"/><path d="M6.5 18 3.571 8.952"/><circle cx="12" cy="4" r="2"/><circle cx="20" cy="7" r="2"/><circle cx="4" cy="7" r="2"/>"#,
    ))
}

/// `chess-rook` – castle, piece, board game
#[inline]
pub const fn chess_rook() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chess-rook",
        r#"<path d="M5 20a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1z"/><path d="M10 2v2"/><path d="M14 2v2"/><path d="m17 18-1-9"/><path d="M6 2v5a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V2"/><path d="M6 4h12"/><path d="m7 18 1-9"/>"#,
    ))
}

/// `chevron-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn chevron_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevron-down", r#"<path d="m6 9 6 6 6-6"/>"#))
}

/// `chevron-first` – previous, music
#[inline]
pub const fn chevron_first() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevron-first", r#"<path d="m17 18-6-6 6-6"/><path d="M7 6v12"/>"#))
}

/// `chevron-last` – skip, next, music
#[inline]
pub const fn chevron_last() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevron-last", r#"<path d="m7 18 6-6-6-6"/><path d="M17 6v12"/>"#))
}

/// `chevron-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[inline]
pub const fn chevron_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevron-left", r#"<path d="m15 18-6-6 6-6"/>"#))
}

/// `chevron-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[inline]
pub const fn chevron_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevron-right", r#"<path d="m9 18 6-6-6-6"/>"#))
}

/// `chevron-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn chevron_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevron-up", r#"<path d="m18 15-6-6-6 6"/>"#))
}

/// `chevrons-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn chevrons_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-down", r#"<path d="m7 6 5 5 5-5"/><path d="m7 13 5 5 5-5"/>"#))
}

/// `chevrons-down-up` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn chevrons_down_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-down-up", r#"<path d="m7 20 5-5 5 5"/><path d="m7 4 5 5 5-5"/>"#))
}

/// `chevrons-down-up-offset` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn chevrons_down_up_offset() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-down-up-offset", r#"<path d="m11 17 5-5 5 5"/><path d="m3 7 5 5 5-5"/>"#))
}

/// `chevrons-from-axis-dashed-horizontal` – dashed, dotted, broken line, expand, unfold
#[inline]
pub const fn chevrons_from_axis_dashed_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-from-axis-dashed-horizontal",
        r#"<path d="M10 12H8"/><path d="M16 12h-2"/><path d="M22 12h-2"/><path d="M4 12H2"/><path d="m8 17 4 4 4-4"/><path d="m8 7 4-4 4 4"/>"#,
    ))
}

/// `chevrons-from-axis-dashed-vertical` – dashed, dotted, broken line, expand, unfold
#[inline]
pub const fn chevrons_from_axis_dashed_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-from-axis-dashed-vertical",
        r#"<path d="M12 14v2"/><path d="M12 20v2"/><path d="M12 2v2"/><path d="M12 8v2"/><path d="m17 8 4 4-4 4"/><path d="m7 8-4 4 4 4"/>"#,
    ))
}

/// `chevrons-from-axis-horizontal` – expand, unfold
#[inline]
pub const fn chevrons_from_axis_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-from-axis-horizontal",
        r#"<path d="M22 12H2"/><path d="m8 17 4 4 4-4"/><path d="m8 7 4-4 4 4"/>"#,
    ))
}

/// `chevrons-from-axis-vertical` – expand, unfold
#[inline]
pub const fn chevrons_from_axis_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-from-axis-vertical",
        r#"<path d="M12 2v20"/><path d="m17 8 4 4-4 4"/><path d="m7 8-4 4 4 4"/>"#,
    ))
}

/// `chevrons-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, initial
#[inline]
pub const fn chevrons_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-left", r#"<path d="m11 17-5-5 5-5"/><path d="m18 17-5-5 5-5"/>"#))
}

/// `chevrons-left-right` – direction, movement, horizontal, leftward, leftwards, west, rightward, rightwards
#[inline]
pub const fn chevrons_left_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-left-right", r#"<path d="m9 7-5 5 5 5"/><path d="m15 7 5 5-5 5"/>"#))
}

/// `chevrons-left-right-ellipsis` – direction, movement, horizontal, leftward, leftwards, west, rightward, rightwards
#[inline]
pub const fn chevrons_left_right_ellipsis() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-left-right-ellipsis",
        r#"<path d="M12 12h.01"/><path d="M16 12h.01"/><path d="m17 7 5 5-5 5"/><path d="m7 7-5 5 5 5"/><path d="M8 12h.01"/>"#,
    ))
}

/// `chevrons-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, final
#[inline]
pub const fn chevrons_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-right", r#"<path d="m6 17 5-5-5-5"/><path d="m13 17 5-5-5-5"/>"#))
}

/// `chevrons-right-left` – direction, movement, horizontal, rightward, rightwards, east, leftward, leftwards
#[inline]
pub const fn chevrons_right_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-right-left", r#"<path d="m20 17-5-5 5-5"/><path d="m4 17 5-5-5-5"/>"#))
}

/// `chevrons-right-left-offset` – direction, movement, horizontal, rightward, rightwards, east, leftward, leftwards
#[inline]
pub const fn chevrons_right_left_offset() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-right-left-offset", r#"<path d="m17 13-5-5 5-5"/><path d="m7 21 5-5-5-5"/>"#))
}

/// `chevrons-to-axis-dashed-horizontal` – dashed, dotted, broken line, collapse, fold
#[inline]
pub const fn chevrons_to_axis_dashed_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-to-axis-dashed-horizontal",
        r#"<path d="M10 12H8"/><path d="M16 12h-2"/><path d="m16 21-4-4-4 4"/><path d="m16 3-4 4-4-4"/><path d="M22 12h-2"/><path d="M4 12H2"/>"#,
    ))
}

/// `chevrons-to-axis-dashed-vertical` – dashed, dotted, broken line, collapse, fold
#[inline]
pub const fn chevrons_to_axis_dashed_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-to-axis-dashed-vertical",
        r#"<path d="M12 14v2"/><path d="M12 20v2"/><path d="M12 2v2"/><path d="M12 8v2"/><path d="m21 8-4 4 4 4"/><path d="m3 8 4 4-4 4"/>"#,
    ))
}

/// `chevrons-to-axis-horizontal` – collapse, fold
#[inline]
pub const fn chevrons_to_axis_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-to-axis-horizontal",
        r#"<path d="m16 21-4-4-4 4"/><path d="m16 3-4 4-4-4"/><path d="M22 12H2"/>"#,
    ))
}

/// `chevrons-to-axis-vertical` – collapse, fold
#[inline]
pub const fn chevrons_to_axis_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chevrons-to-axis-vertical",
        r#"<path d="M12 2v20"/><path d="m21 8-4 4 4 4"/><path d="m3 8 4 4-4 4"/>"#,
    ))
}

/// `chevrons-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn chevrons_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-up", r#"<path d="m17 11-5-5-5 5"/><path d="m17 18-5-5-5 5"/>"#))
}

/// `chevrons-up-down` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn chevrons_up_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("chevrons-up-down", r#"<path d="m7 15 5 5 5-5"/><path d="m7 9 5-5 5 5"/>"#))
}

/// `chocolate-bar` – candy, dessert, snack, sweet, confectionery, cocoa, treat, sugar
#[inline]
pub const fn chocolate_bar() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "chocolate-bar",
        r#"<path d="M12 2v10"/><path d="M17 12V4.4a.4.4 0 0 0-.4-.4A1.6 1.6 0 0 1 15 2.4a.4.4 0 0 0-.4-.4H9a2 2 0 0 0-2 2v8"/><path d="M5 14a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v2a1 1 0 0 1-1 1 2 2 0 0 1-.9-.203l-1.2-.594a2 2 0 0 0-1.8 0l-1.2.594a2 2 0 0 1-1.8 0l-1.2-.594a2 2 0 0 0-1.8 0l-1.2.594a2 2 0 0 1-.9.198A1 1 0 0 1 5 16z"/><path d="M7 16.748V20a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-3.252"/><path d="M7 7h10"/>"#,
    ))
}

/// `church` – temple, building
#[inline]
pub const fn church() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "church",
        r#"<path d="M10 9h4"/><path d="M12 7v5"/><path d="M14 21v-3a2 2 0 0 0-4 0v3"/><path d="m18 9 3.52 2.147a1 1 0 0 1 .48.854V19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-6.999a1 1 0 0 1 .48-.854L6 9"/><path d="M6 21V7a1 1 0 0 1 .376-.782l5-3.999a1 1 0 0 1 1.249.001l5 4A1 1 0 0 1 18 7v14"/>"#,
    ))
}

/// `cigarette` – smoking
#[inline]
pub const fn cigarette() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cigarette",
        r#"<path d="M17 12H3a1 1 0 0 0-1 1v2a1 1 0 0 0 1 1h14"/><path d="M18 8c0-2.5-2-2.5-2-5"/><path d="M21 16a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1"/><path d="M22 8c0-2.5-2-2.5-2-5"/><path d="M7 12v4"/>"#,
    ))
}

/// `cigarette-off` – smoking, off, disable, hide, restricted, turn off, block, /
#[inline]
pub const fn cigarette_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cigarette-off",
        r#"<path d="M12 12H3a1 1 0 0 0-1 1v2a1 1 0 0 0 1 1h13"/><path d="M18 8c0-2.5-2-2.5-2-5"/><path d="m2 2 20 20"/><path d="M21 12a1 1 0 0 1 1 1v2a1 1 0 0 1-.5.866"/><path d="M22 8c0-2.5-2-2.5-2-5"/><path d="M7 12v4"/>"#,
    ))
}

/// `cinema` – movie, theater, theatre, screen, projector, seats, film, watching
#[inline]
pub const fn cinema() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cinema",
        r#"<path d="M14 22a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2"/><path d="M15.03 8.44a.65.65 0 0 1 0 1.12l-4.06 2.35a.64.64 0 0 1-.97-.56v-4.7a.647.647 0 0 1 .96-.56z"/><path d="M2 22a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2"/><rect x="2" y="2" width="20" height="14" rx="2"/>"#,
    ))
}

/// `circle` – off, zero, record, shape
#[inline]
pub const fn circle() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle", r#"<circle cx="12" cy="12" r="10"/>"#))
}

/// `circle-arrow-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[doc(alias = "arrow_down_circle")]
#[inline]
pub const fn circle_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-arrow-down",
        r#"<circle cx="12" cy="12" r="10"/><path d="M12 8v8"/><path d="m8 12 4 4 4-4"/>"#,
    ))
}

/// `circle-arrow-down-left-exit` – direction, movement, diagonal, southwest, south-west, south west, out, outside
#[doc(alias = "arrow_down_left_from_circle")]
#[doc(alias = "circle_arrow_out_down_left")]
#[inline]
pub const fn circle_arrow_down_left_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-arrow-down-left-exit",
        r#"<path d="M2 12a10 10 0 1 1 10 10"/><path d="m2 22 10-10"/><path d="M8 22H2v-6"/>"#,
    ))
}

/// `circle-arrow-down-right-exit` – direction, movement, diagonal, southeast, south-east, south east, out, outside
#[doc(alias = "arrow_down_right_from_circle")]
#[doc(alias = "circle_arrow_out_down_right")]
#[inline]
pub const fn circle_arrow_down_right_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-arrow-down-right-exit",
        r#"<path d="M12 22a10 10 0 1 1 10-10"/><path d="M22 22 12 12"/><path d="M22 16v6h-6"/>"#,
    ))
}

/// `circle-arrow-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[doc(alias = "arrow_left_circle")]
#[inline]
pub const fn circle_arrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-arrow-left",
        r#"<circle cx="12" cy="12" r="10"/><path d="m12 8-4 4 4 4"/><path d="M16 12H8"/>"#,
    ))
}

/// `circle-arrow-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[doc(alias = "arrow_right_circle")]
#[inline]
pub const fn circle_arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-arrow-right",
        r#"<circle cx="12" cy="12" r="10"/><path d="m12 16 4-4-4-4"/><path d="M8 12h8"/>"#,
    ))
}

/// `circle-arrow-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[doc(alias = "arrow_up_circle")]
#[inline]
pub const fn circle_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-arrow-up",
        r#"<circle cx="12" cy="12" r="10"/><path d="m16 12-4-4-4 4"/><path d="M12 16V8"/>"#,
    ))
}

/// `circle-arrow-up-left-exit` – direction, movement, diagonal, northwest, north-west, north west, out, outside
#[doc(alias = "arrow_up_left_from_circle")]
#[doc(alias = "circle_arrow_out_up_left")]
#[inline]
pub const fn circle_arrow_up_left_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-arrow-up-left-exit",
        r#"<path d="M2 8V2h6"/><path d="m2 2 10 10"/><path d="M12 2A10 10 0 1 1 2 12"/>"#,
    ))
}

/// `circle-arrow-up-right-exit` – direction, movement, diagonal, northeast, north-east, north east, out, outside
#[doc(alias = "arrow_up_right_from_circle")]
#[doc(alias = "circle_arrow_out_up_right")]
#[inline]
pub const fn circle_arrow_up_right_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-arrow-up-right-exit",
        r#"<path d="M22 12A10 10 0 1 1 12 2"/><path d="M22 2 12 12"/><path d="M16 2h6v6"/>"#,
    ))
}

/// `circle-bounce` – ball, trajectory, rebound, motion, physics, animation, easing, analytics
#[inline]
pub const fn circle_bounce() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-bounce",
        r#"<path d="M2 13c2.5.5 5 4 5 8 0-2.16 1.813-7.536 6-11.293"/><circle cx="19" cy="6" r="3"/>"#,
    ))
}

/// `circle-check` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[doc(alias = "check_circle_2")]
#[inline]
pub const fn circle_check() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-check", r#"<circle cx="12" cy="12" r="10"/><path d="m16 9-5.5 5.5L8 12"/>"#))
}

/// `circle-check-big` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[doc(alias = "check_circle")]
#[inline]
pub const fn circle_check_big() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-check-big",
        r#"<path d="M21.801 10A10 10 0 1 1 17 3.335"/><path d="m9 11 3 3L22 4"/>"#,
    ))
}

/// `circle-chevron-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[doc(alias = "chevron_down_circle")]
#[inline]
pub const fn circle_chevron_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-chevron-down", r#"<circle cx="12" cy="12" r="10"/><path d="m16 10-4 4-4-4"/>"#))
}

/// `circle-chevron-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[doc(alias = "chevron_left_circle")]
#[inline]
pub const fn circle_chevron_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-chevron-left", r#"<circle cx="12" cy="12" r="10"/><path d="m14 16-4-4 4-4"/>"#))
}

/// `circle-chevron-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[doc(alias = "chevron_right_circle")]
#[inline]
pub const fn circle_chevron_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-chevron-right", r#"<circle cx="12" cy="12" r="10"/><path d="m10 8 4 4-4 4"/>"#))
}

/// `circle-chevron-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[doc(alias = "chevron_up_circle")]
#[inline]
pub const fn circle_chevron_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-chevron-up", r#"<circle cx="12" cy="12" r="10"/><path d="m8 14 4-4 4 4"/>"#))
}

/// `circle-chevrons-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn circle_chevrons_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-chevrons-down",
        r#"<path d="m9 14 3 3 3-3"/><path d="m9 8 3 3 3-3"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-chevrons-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, initial
#[inline]
pub const fn circle_chevrons_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-chevrons-left",
        r#"<path d="m10 9-3 3 3 3"/><path d="m16 9-3 3 3 3"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-chevrons-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, final
#[inline]
pub const fn circle_chevrons_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-chevrons-right",
        r#"<path d="m14 15 3-3-3-3"/><path d="m8 15 3-3-3-3"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-chevrons-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn circle_chevrons_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-chevrons-up",
        r#"<path d="m15 10-3-3-3 3"/><path d="m15 16-3-3-3 3"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-dashed` – dashed, dotted, broken line, pending, dot, progress, issue, draft
#[inline]
pub const fn circle_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-dashed",
        r#"<path d="M10.1 2.182a10 10 0 0 1 3.8 0"/><path d="M13.9 21.818a10 10 0 0 1-3.8 0"/><path d="M17.609 3.721a10 10 0 0 1 2.69 2.7"/><path d="M2.182 13.9a10 10 0 0 1 0-3.8"/><path d="M20.279 17.609a10 10 0 0 1-2.7 2.69"/><path d="M21.818 10.1a10 10 0 0 1 0 3.8"/><path d="M3.721 6.391a10 10 0 0 1 2.7-2.69"/><path d="M6.391 20.279a10 10 0 0 1-2.69-2.7"/>"#,
    ))
}

/// `circle-dashed-check` – dashed, dotted, broken line, pending, dot, progress, issue, draft
#[inline]
pub const fn circle_dashed_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-dashed-check",
        r#"<path d="M10.1 2.182a10 10 0 0 1 3.8 0"/><path d="M13.9 21.818a10 10 0 0 1-3.8 0"/><path d="m16 9-5.5 5.5L8 12"/><path d="M17.609 3.721a10 10 0 0 1 2.69 2.7"/><path d="M2.182 13.9a10 10 0 0 1 0-3.8"/><path d="M20.279 17.609a10 10 0 0 1-2.7 2.69"/><path d="M21.818 10.1a10 10 0 0 1 0 3.8"/><path d="M3.721 6.391a10 10 0 0 1 2.7-2.69"/><path d="M6.391 20.279a10 10 0 0 1-2.69-2.7"/>"#,
    ))
}

/// `circle-divide` – calculate, math, ÷, /
#[doc(alias = "divide_circle")]
#[inline]
pub const fn circle_divide() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-divide",
        r#"<circle cx="12" cy="12" r="10"/><line x1="8" x2="16" y1="12" y2="12"/><line x1="12" x2="12" y1="16" y2="16"/><line x1="12" x2="12" y1="8" y2="8"/>"#,
    ))
}

/// `circle-dollar-sign` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn circle_dollar_sign() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-dollar-sign",
        r#"<circle cx="12" cy="12" r="10"/><path d="M16 8h-6a2 2 0 1 0 0 4h4a2 2 0 1 1 0 4H8"/><path d="M12 18V6"/>"#,
    ))
}

/// `circle-dot` – pending, progress, issue, code, coding, version control, choices, multiple choice
#[inline]
pub const fn circle_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-dot", r#"<circle cx="12" cy="12" r="1"/><circle cx="12" cy="12" r="10"/>"#))
}

/// `circle-dot-dashed` – dashed, dotted, broken line, pending, progress, issue, draft, code
#[inline]
pub const fn circle_dot_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-dot-dashed",
        r#"<path d="M10.1 2.18a9.9 9.9 0 0 1 3.8 0"/><path d="M17.6 3.71a10 10 0 0 1 2.69 2.7"/><path d="M21.82 10.1a9.9 9.9 0 0 1 0 3.8"/><path d="M20.29 17.6a10 10 0 0 1-2.7 2.69"/><path d="M13.9 21.82a9.9 9.9 0 0 1-3.8 0"/><path d="M6.4 20.29a10 10 0 0 1-2.69-2.7"/><path d="M2.18 13.9a9.9 9.9 0 0 1 0-3.8"/><path d="M3.71 6.4a10 10 0 0 1 2.7-2.69"/><circle cx="12" cy="12" r="1"/>"#,
    ))
}

/// `circle-ellipsis` – ellipsis, et cetera, etc, loader, loading, progress, pending, throbber
#[inline]
pub const fn circle_ellipsis() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-ellipsis",
        r#"<circle cx="12" cy="12" r="10"/><path d="M17 12h.01"/><path d="M12 12h.01"/><path d="M7 12h.01"/>"#,
    ))
}

/// `circle-equal` – calculate, shape, =
#[inline]
pub const fn circle_equal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-equal",
        r#"<circle cx="12" cy="12" r="10"/><path d="M7 10h10"/><path d="M7 14h10"/>"#,
    ))
}

/// `circle-euro` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn circle_euro() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-euro",
        r#"<path d="M15 9.4a4 4 0 1 0 0 5.2"/><path d="M7 12h5"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-exclamation-point` – alert, warning, danger, caution, notice, error, risk, concern
#[doc(alias = "alert_circle")]
#[doc(alias = "circle_alert")]
#[inline]
pub const fn circle_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-exclamation-point",
        r#"<circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/>"#,
    ))
}

/// `circle-fading-arrow-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn circle_fading_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-fading-arrow-up",
        r#"<path d="M12 2a10 10 0 0 1 7.38 16.75"/><path d="m16 12-4-4-4 4"/><path d="M12 16V8"/><path d="M2.5 8.875a10 10 0 0 0-.5 3"/><path d="M2.83 16a10 10 0 0 0 2.43 3.4"/><path d="M4.636 5.235a10 10 0 0 1 .891-.857"/><path d="M8.644 21.42a10 10 0 0 0 7.631-.38"/>"#,
    ))
}

/// `circle-fading-check` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[inline]
pub const fn circle_fading_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-fading-check",
        r#"<path d="M12 2a10 10 0 0 1 7.38 16.75"/><path d="m16 9-5.5 5.5L8 12"/><path d="M2.5 8.875a10 10 0 0 0-.5 3"/><path d="M2.83 16a10 10 0 0 0 2.43 3.4"/><path d="M4.636 5.235a10 10 0 0 1 .891-.857"/><path d="M8.644 21.42a10 10 0 0 0 7.631-.38"/>"#,
    ))
}

/// `circle-fading-play` – start, run, running, execute, launch, resume, preview, begin
#[inline]
pub const fn circle_fading_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-fading-play",
        r#"<path d="M12 2a10 10 0 0 1 7.38 16.75"/><path d="M9 9.003a1 1 0 0 1 1.517-.859l4.997 2.997a1 1 0 0 1 0 1.718l-4.997 2.997A1 1 0 0 1 9 14.996z"/><path d="M2.5 8.875a10 10 0 0 0-.5 3"/><path d="M2.83 16a10 10 0 0 0 2.43 3.4"/><path d="M4.636 5.235a10 10 0 0 1 .891-.857"/><path d="M8.644 21.42a10 10 0 0 0 7.631-.38"/>"#,
    ))
}

/// `circle-fading-plus` – plus, add, new, create, +, increase, increment, extra
#[inline]
pub const fn circle_fading_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-fading-plus",
        r#"<path d="M12 2a10 10 0 0 1 7.38 16.75"/><path d="M12 8v8"/><path d="M16 12H8"/><path d="M2.5 8.875a10 10 0 0 0-.5 3"/><path d="M2.83 16a10 10 0 0 0 2.43 3.4"/><path d="M4.636 5.235a10 10 0 0 1 .891-.857"/><path d="M8.644 21.42a10 10 0 0 0 7.631-.38"/>"#,
    ))
}

/// `circle-gauge` – dashboard, dial, meter, speed, pressure, measure, level
#[doc(alias = "gauge_circle")]
#[inline]
pub const fn circle_gauge() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-gauge",
        r#"<path d="M15.6 2.7a10 10 0 1 0 5.7 5.7"/><circle cx="12" cy="12" r="2"/><path d="M13.4 10.6 19 5"/>"#,
    ))
}

/// `circle-letter-a` – alphabet, character, text, font, typography, uppercase, grade, rating
#[inline]
pub const fn circle_letter_a() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-a",
        r#"<path d="M15 14H9"/><circle cx="12" cy="12" r="10"/><path d="m8 16 3.453-7.648a.6.6 0 0 1 1.094 0L16 16"/>"#,
    ))
}

/// `circle-letter-b` – strong, emphasis, format, alphabet, character, text, font, typography
#[inline]
pub const fn circle_letter_b() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-b",
        r#"<path d="M9 12h4.846a2.24 2.24 0 0 1 1.523.586 2 2 0 0 1 .001 2.828 2.24 2.24 0 0 1-1.524.586H9.5a.5.5 0 0 1-.5-.5v-7a.5.5 0 0 1 .5-.5H13a2 2 0 0 1 0 4"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-c` – alphabet, character, text, font, typography, uppercase, licence, license
#[doc(alias = "copyright")]
#[inline]
pub const fn circle_letter_c() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-c",
        r#"<path d="M15 9.354a4 4 0 1 0 0 5.292"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-d` – alphabet, character, text, font, typography, uppercase, drive, gear
#[inline]
pub const fn circle_letter_d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-d",
        r#"<path d="M12 8a4 4 0 0 1 0 8H9.412A.41.41 0 0 1 9 15.588V8.412A.41.41 0 0 1 9.412 8z"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-e` – alphabet, character, text, font, typography, uppercase, explicit, content rating
#[inline]
pub const fn circle_letter_e() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-e",
        r#"<path d="M15 8H9.5a.5.5 0 0 0-.5.5v7a.5.5 0 0 0 .5.5H15"/><path d="M9 12h4"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-f` – alphabet, character, text, font, typography, uppercase, fahrenheit, temperature
#[inline]
pub const fn circle_letter_f() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-f",
        r#"<path d="M9 16V8.5a.5.5 0 0 1 .5-.5H15"/><path d="M9 12h4"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-g` – alphabet, character, text, font, typography, uppercase, gravity, g-force
#[inline]
pub const fn circle_letter_g() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-g",
        r#"<path d="M12.5 12H15v2.268a.88.88 0 0 1-.263.65A4 4 0 1 1 12 8h2.5"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-h` – h1, html, markup, markdown, alphabet, character, text, font
#[inline]
pub const fn circle_letter_h() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-h",
        r#"<path d="M9 16V8"/><path d="M15 16V8"/><path d="M9 12h6"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-i` – alphabet, character, text, font, typography, uppercase, information, help
#[inline]
pub const fn circle_letter_i() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-letter-i", r#"<path d="M12 16V8"/><circle cx="12" cy="12" r="10"/>"#))
}

/// `circle-letter-j` – alphabet, character, text, font, typography, uppercase, joule, energy
#[inline]
pub const fn circle_letter_j() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-j",
        r#"<path d="M14 8v5.5a1 1 0 0 1-5 0V13"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-k` – alphabet, character, text, font, typography, uppercase, thousand, kilo
#[inline]
pub const fn circle_letter_k() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-k",
        r#"<path d="M9 16V8"/><path d="m11 12 4 4"/><path d="m15 8-6 6"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-l` – alphabet, character, text, font, typography, uppercase, learner, driver
#[inline]
pub const fn circle_letter_l() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-l",
        r#"<path d="M9 8v7.5a.5.5 0 0 0 .5.5H15"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-m` – alphabet, character, text, font, typography, uppercase, million, mega
#[inline]
pub const fn circle_letter_m() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-m",
        r#"<path d="M8 16.001v-7.5a.5.5 0 0 1 .9-.3l2.7 3.599a.5.5 0 0 0 .8 0l2.7-3.6a.5.5 0 0 1 .9.3v7.501"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-n` – alphabet, character, text, font, typography, uppercase, north, neutral
#[inline]
pub const fn circle_letter_n() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-n",
        r#"<path d="M9 16V8.576a.496.496 0 0 1 .937-.243l4.126 7.43A.496.496 0 0 0 15 15.52V8"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-o` – alphabet, character, text, font, typography, uppercase, oxygen, chemistry
#[inline]
pub const fn circle_letter_o() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-letter-o", r#"<circle cx="12" cy="12" r="4"/><circle cx="12" cy="12" r="10"/>"#))
}

/// `circle-letter-p` – alphabet, character, text, font, typography, uppercase, parking, phosphorus
#[doc(alias = "circle_parking")]
#[doc(alias = "parking_circle")]
#[inline]
pub const fn circle_letter_p() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-p",
        r#"<path d="M9 12h4a2 2 0 0 0 0-4H9.5a.5.5 0 0 0-.5.5V16"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-p-off` – alphabet, character, text, font, typography, uppercase, parking, phosphorus
#[doc(alias = "circle_parking_off")]
#[doc(alias = "parking_circle_off")]
#[inline]
pub const fn circle_letter_p_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-p-off",
        r#"<path d="M12 12h1a2 2 0 0 0 0-4H9.5a.5.5 0 0 0-.5.5V9"/><path d="M15.652 21.31A10 10 0 0 1 2.691 8.348"/><path d="M22 22 2 2"/><path d="M4.929 4.929a10 10 0 0 1 16.729 4.483 10 10 0 0 1-2.588 9.658"/><path d="M9 14.657V16"/>"#,
    ))
}

/// `circle-letter-q` – alphabet, character, text, font, typography, uppercase, question, help
#[inline]
pub const fn circle_letter_q() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-q",
        r#"<circle cx="12" cy="12" r="4"/><path d="m16 16-2.5-2.5"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-r` – alphabet, character, text, font, typography, uppercase, registered trademark, trademark
#[inline]
pub const fn circle_letter_r() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-r",
        r#"<path d="m11 12 4 4"/><path d="M9 12h4a2 2 0 0 0 0-4H9.5a.5.5 0 0 0-.5.5V16"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-s` – alphabet, character, text, font, typography, uppercase, south, small
#[inline]
pub const fn circle_letter_s() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-s",
        r#"<path d="M14.5 8H11a2 2 0 1 0 0 4h2a2 2 0 1 1 0 4H9"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-t` – alphabet, character, text, font, typography, uppercase, tesla, magnetism
#[inline]
pub const fn circle_letter_t() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-t",
        r#"<path d="M12 16V8"/><path d="M9 8h6"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-u` – alphabet, character, text, font, typography, uppercase, rack unit, server
#[inline]
pub const fn circle_letter_u() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-u",
        r#"<path d="M15 8v5a3 3 0 1 1-6 0V8"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-v` – alphabet, character, text, font, typography, uppercase, voltage, volt
#[inline]
pub const fn circle_letter_v() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-v",
        r#"<path d="m9 8 2.525 7.66a.5.5 0 0 0 .95 0L15 8"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-w` – alphabet, character, text, font, typography, uppercase, watt, power
#[inline]
pub const fn circle_letter_w() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-w",
        r#"<path d="m16 8-1.591 7.598a.497.497 0 0 1-.97.038l-.96-3.276a.5.5 0 0 0-.959 0l-.96 3.276a.496.496 0 0 1-.969-.038L8 8"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-x` – alphabet, character, text, font, typography, uppercase, close, dismiss
#[inline]
pub const fn circle_letter_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-x",
        r#"<path d="m9 16 6-8"/><path d="m9 8 6 8"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-y` – alphabet, character, text, font, typography, uppercase, y-axis, axis
#[inline]
pub const fn circle_letter_y() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-y",
        r#"<path d="m9 8 3 4 3-4"/><path d="M12 12v4"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-letter-z` – alphabet, character, text, font, typography, uppercase, z-axis, axis
#[inline]
pub const fn circle_letter_z() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-letter-z",
        r#"<path d="M9 8h5.501a.5.5 0 0 1 .37.836L9.13 15.164A.5.5 0 0 0 9.5 16H15"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-list` – text, typography, typesetting, formatting, writing, lines, paragraph, options
#[inline]
pub const fn circle_list() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-list",
        r#"<circle cx="12" cy="12" r="10"/><path d="M12 12h4"/><path d="M12 16h4"/><path d="M12 8h4"/><path d="M8 12h.01"/><path d="M8 16h.01"/><path d="M8 8h.01"/>"#,
    ))
}

/// `circle-minus` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[doc(alias = "minus_circle")]
#[inline]
pub const fn circle_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-minus", r#"<circle cx="12" cy="12" r="10"/><path d="M8 12h8"/>"#))
}

/// `circle-off` – off, disable, hide, restricted, turn off, block, /, cancel
#[inline]
pub const fn circle_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-off",
        r#"<path d="m2 2 20 20"/><path d="M8.35 2.69A10 10 0 0 1 21.3 15.65"/><path d="M19.08 19.08A10 10 0 1 1 4.92 4.92"/>"#,
    ))
}

/// `circle-pause` – suspend, hold, halt, wait, freeze, stop, break, interruption
#[doc(alias = "pause_circle")]
#[inline]
pub const fn circle_pause() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-pause",
        r#"<circle cx="12" cy="12" r="10"/><line x1="10" x2="10" y1="15" y2="9"/><line x1="14" x2="14" y1="15" y2="9"/>"#,
    ))
}

/// `circle-percent` – discount, sale, offer, deal, markdown, savings, reduction, rate
#[doc(alias = "percent_circle")]
#[inline]
pub const fn circle_percent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-percent",
        r#"<circle cx="12" cy="12" r="10"/><path d="m15 9-6 6"/><path d="M9 9h.01"/><path d="M15 15h.01"/>"#,
    ))
}

/// `circle-person-arms-spread` – universal access, accessibility, disability, disabled, dda, inclusive, universal, human
#[inline]
pub const fn circle_person_arms_spread() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-person-arms-spread",
        r#"<path d="m15 17-3-3"/><path d="M8 10s2 1 4 1 4-1 4-1"/><path d="m9 17 3-3v-3"/><circle cx="12" cy="12" r="10"/><circle cx="12" cy="7" r=".5" fill="currentColor"/>"#,
    ))
}

/// `circle-pile` – off, zero, record, shape, circle-pile, circle, pile, stack
#[inline]
pub const fn circle_pile() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-pile",
        r#"<circle cx="12" cy="19" r="2"/><circle cx="12" cy="5" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="20" cy="19" r="2"/><circle cx="4" cy="19" r="2"/><circle cx="8" cy="12" r="2"/>"#,
    ))
}

/// `circle-play` – start, run, running, execute, launch, resume, preview, begin
#[doc(alias = "play_circle")]
#[inline]
pub const fn circle_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-play",
        r#"<path d="M9 9.003a1 1 0 0 1 1.517-.859l4.997 2.997a1 1 0 0 1 0 1.718l-4.997 2.997A1 1 0 0 1 9 14.996z"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-plus` – plus, add, new, create, +, increase, increment, extra
#[doc(alias = "plus_circle")]
#[inline]
pub const fn circle_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-plus",
        r#"<circle cx="12" cy="12" r="10"/><path d="M8 12h8"/><path d="M12 8v8"/>"#,
    ))
}

/// `circle-pound-sterling` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn circle_pound_sterling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-pound-sterling",
        r#"<circle cx="12" cy="12" r="10"/><path d="M10 16V9.5a1 1 0 0 1 5 0"/><path d="M8 12h4"/><path d="M8 16h7"/>"#,
    ))
}

/// `circle-power` – on, off, device, switch, toggle, binary, boolean, reboot
#[doc(alias = "power_circle")]
#[inline]
pub const fn circle_power() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-power",
        r#"<circle cx="12" cy="12" r="10"/><path d="M12 7v4"/><path d="M7.998 9.003a5 5 0 1 0 8-.005"/>"#,
    ))
}

/// `circle-question-mark` – help, assistance, support, guide, tutorial, manual, faq, hint
#[doc(alias = "circle_help")]
#[doc(alias = "help_circle")]
#[inline]
pub const fn circle_question_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-question-mark",
        r#"<circle cx="12" cy="12" r="10"/><path d="M9 9.5a3 2.5 0 0 1 6 0c0 2-2 2-3 3.5"/><path d="M12 17h.01"/>"#,
    ))
}

/// `circle-slash` – off, disable, hide, restricted, turn off, block, /, cancel
#[inline]
pub const fn circle_slash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-slash",
        r#"<circle cx="12" cy="12" r="10"/><line x1="9" x2="15" y1="15" y2="9"/>"#,
    ))
}

/// `circle-slash-2` – diameter, zero, ø, nothing, null, void, ban, math
#[doc(alias = "circle_slashed")]
#[inline]
pub const fn circle_slash_2() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-slash-2", r#"<circle cx="12" cy="12" r="10"/><path d="M22 2 2 22"/>"#))
}

/// `circle-small` – shape, bullet, gender, genderless
#[inline]
pub const fn circle_small() -> Icon {
    Icon::Svg(SvgIcon::lucide("circle-small", r#"<circle cx="12" cy="12" r="6"/>"#))
}

/// `circle-speed-lines` – fast, quick, motion, movement, moving, velocity, animation, express
#[inline]
pub const fn circle_speed_lines() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-speed-lines",
        r#"<path d="M6 12H2"/><path d="M7.338 17H4"/><path d="M7.338 7H3.5"/><circle cx="16" cy="12" r="6"/>"#,
    ))
}

/// `circle-star` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn circle_star() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-star",
        r#"<circle cx="12" cy="12" r="10"/><path d="M11.051 7.616a1 1 0 0 1 1.909.024l.737 1.452a1 1 0 0 0 .737.535l1.634.256a1 1 0 0 1 .588 1.806l-1.172 1.168a1 1 0 0 0-.282.866l.259 1.613a1 1 0 0 1-1.541 1.134l-1.465-.75a1 1 0 0 0-.912 0l-1.465.75a1 1 0 0 1-1.539-1.133l.258-1.613a1 1 0 0 0-.282-.867l-1.156-1.152a1 1 0 0 1 .572-1.822l1.633-.256a1 1 0 0 0 .737-.535z"/>"#,
    ))
}

/// `circle-stop` – halt, end, terminate, finish, cancel, abort, discontinue, interrupt
#[doc(alias = "stop_circle")]
#[inline]
pub const fn circle_stop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-stop",
        r#"<circle cx="12" cy="12" r="10"/><rect x="9" y="9" width="6" height="6" rx="1"/>"#,
    ))
}

/// `circle-user` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_circle")]
#[inline]
pub const fn circle_user() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-user",
        r#"<circle cx="12" cy="12" r="10"/><circle cx="12" cy="10" r="3"/><path d="M7 20.662V19a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v1.662"/>"#,
    ))
}

/// `circle-user-round` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_circle_2")]
#[inline]
pub const fn circle_user_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-user-round",
        r#"<path d="M17.925 20.056a6 6 0 0 0-11.851.001"/><circle cx="12" cy="11" r="4"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `circle-x` – x, remove, delete, cancel, clear, close, discard, dismiss
#[doc(alias = "x_circle")]
#[inline]
pub const fn circle_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circle-x",
        r#"<circle cx="12" cy="12" r="10"/><path d="m15 9-6 6"/><path d="m9 9 6 6"/>"#,
    ))
}

/// `circuit-board` – computing, electricity, electronics
#[inline]
pub const fn circuit_board() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "circuit-board",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M11 9h4a2 2 0 0 0 2-2V3"/><circle cx="9" cy="9" r="2"/><path d="M7 21v-4a2 2 0 0 1 2-2h4"/><circle cx="15" cy="15" r="2"/>"#,
    ))
}

/// `citrus` – lemon, orange, grapefruit, fruit
#[inline]
pub const fn citrus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "citrus",
        r#"<path d="M21.66 17.67a1.08 1.08 0 0 1-.04 1.6A12 12 0 0 1 4.73 2.38a1.1 1.1 0 0 1 1.61-.04z"/><path d="M19.65 15.66A8 8 0 0 1 8.35 4.34"/><path d="m14 10-5.5 5.5"/><path d="M14 17.85V10H6.15"/>"#,
    ))
}

/// `clapperboard` – movie, film, video, camera, cinema, cut, action, television
#[inline]
pub const fn clapperboard() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clapperboard",
        r#"<path d="m12.296 3.464 3.02 3.956"/><path d="M20.2 6 3 11l-.9-2.4c-.3-1.1.3-2.2 1.3-2.5l13.5-4c1.1-.3 2.2.3 2.5 1.3z"/><path d="M3 11h18v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="m6.18 5.276 3.1 3.899"/>"#,
    ))
}

/// `clef-alto` – do, c, music, note, key, soprano, mezzo, alto
#[inline]
pub const fn clef_alto() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clef-alto",
        r#"<path d="M10 4v16"/><path d="M14 4.764a3 3 0 1 1-.152 4.327A4 4 0 0 1 10 12a4 4 0 0 1 3.848 2.909A3 3 0 1 1 14 19.236"/><path d="M6 4v16"/>"#,
    ))
}

/// `clef-bass` – fa, f, music, note, key, baritone, staff, pitch
#[inline]
pub const fn clef_bass() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clef-bass",
        r#"<path d="M19 11h.01"/><path d="M19 6h.01"/><path d="M5 8c0-4 4-4 4-4 6 0 6 6 6 6 0 7-10 11-10 11"/><circle cx="7" cy="8" r="2"/>"#,
    ))
}

/// `clef-treble` – sol, g, music, note, key, treble, staff, pitch
#[inline]
pub const fn clef_treble() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clef-treble",
        r#"<path d="M10.586 21.414a2 2 0 0 0 3.378-1.791L11.036 4.377a2 2 0 1 1 3.378 1.037C12.414 7.414 7 8 7 13a5 5 0 0 0 5 5 5 4 0 0 0 5-4 3 3 0 0 0-3-3 3 2 0 0 0-3 2"/>"#,
    ))
}

/// `clipboard` – copy, paste
#[inline]
pub const fn clipboard() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard",
        r#"<rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/>"#,
    ))
}

/// `clipboard-check` – copy, paste, checkmark, done, completed, finished, successful, confirmed
#[inline]
pub const fn clipboard_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-check",
        r#"<rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="m9 14 2 2 4-4"/>"#,
    ))
}

/// `clipboard-clock` – copy, paste, clock, time, hour, minute, second, timestamp
#[inline]
pub const fn clipboard_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-clock",
        r#"<path d="M16 4h2a2 2 0 0 1 2 2v2.512"/><path d="M17 15.5v1.7l1 .625"/><path d="M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3.516"/><circle cx="17" cy="17" r="5"/><rect x="8" y="2" width="8" height="4" rx="1"/>"#,
    ))
}

/// `clipboard-copy` – copy, paste
#[inline]
pub const fn clipboard_copy() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-copy",
        r#"<path d="m15 11-3 3 3 3"/><path d="M16 4h2a2 2 0 0 1 2 2v4"/><path d="M20 14h-8"/><path d="M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/><rect x="8" y="2" width="8" height="4" rx="1"/>"#,
    ))
}

/// `clipboard-list` – copy, paste, text, typography, typesetting, formatting, writing, lines
#[inline]
pub const fn clipboard_list() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-list",
        r#"<rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="M12 11h4"/><path d="M12 16h4"/><path d="M8 11h.01"/><path d="M8 16h.01"/>"#,
    ))
}

/// `clipboard-minus` – copy, paste, minus, remove, delete, cancel, erase, subtract
#[inline]
pub const fn clipboard_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-minus",
        r#"<rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="M9 14h6"/>"#,
    ))
}

/// `clipboard-paste` – copy, paste
#[inline]
pub const fn clipboard_paste() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-paste",
        r#"<path d="M12 14h8"/><path d="M16 4h2a2 2 0 0 1 2 2v2.37"/><path d="m17 17 3-3-3-3"/><path d="M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-.37"/><rect x="8" y="2" width="8" height="4" rx="1"/>"#,
    ))
}

/// `clipboard-pen` – copy, paste, edit, modify, update, revise, amend, create
#[doc(alias = "clipboard_edit")]
#[inline]
pub const fn clipboard_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-pen",
        r#"<path d="M16 4h2a2 2 0 0 1 2 2v2"/><path d="M21.34 15.664a1 1 0 1 0-3.004-3.004l-5.01 5.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/><path d="M8 22H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><rect x="8" y="2" width="8" height="4" rx="1"/>"#,
    ))
}

/// `clipboard-pen-line` – copy, paste, edit, modify, update, revise, amend, create
#[doc(alias = "clipboard_signature")]
#[inline]
pub const fn clipboard_pen_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-pen-line",
        r#"<rect width="8" height="4" x="8" y="2" rx="1"/><path d="M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-.5"/><path d="M16 4h2a2 2 0 0 1 1.73 1"/><path d="M8 18h1"/><path d="M21.378 12.626a1 1 0 0 0-3.004-3.004l-4.01 4.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/>"#,
    ))
}

/// `clipboard-plus` – copy, paste, plus, add, new, create, +, increase
#[inline]
pub const fn clipboard_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-plus",
        r#"<rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="M9 14h6"/><path d="M12 17v-6"/>"#,
    ))
}

/// `clipboard-type` – copy, paste, alphabet, character, text, font, typography, format
#[inline]
pub const fn clipboard_type() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-type",
        r#"<rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="M9 12v-1h6v1"/><path d="M11 17h2"/><path d="M12 11v6"/>"#,
    ))
}

/// `clipboard-x` – copy, paste, x, remove, delete, cancel, clear, close
#[inline]
pub const fn clipboard_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clipboard-x",
        r#"<rect width="8" height="4" x="8" y="2" rx="1" ry="1"/><path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><path d="m14.5 11.5-5 5"/><path d="m9.5 11.5 5 5"/>"#,
    ))
}

/// `clock` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>"#))
}

/// `clock-1` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_1() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-1", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l2-4"/>"#))
}

/// `clock-10` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_10() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-10", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l-4-2"/>"#))
}

/// `clock-11` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_11() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-11", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l-2-4"/>"#))
}

/// `clock-12` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_12() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-12", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6"/>"#))
}

/// `clock-2` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_2() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-2", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4-2"/>"#))
}

/// `clock-3` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_3() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-3", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6h4"/>"#))
}

/// `clock-4` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_4() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-4", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>"#))
}

/// `clock-5` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_5() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-5", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l2 4"/>"#))
}

/// `clock-6` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_6() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-6", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v10"/>"#))
}

/// `clock-7` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_7() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-7", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l-2 4"/>"#))
}

/// `clock-8` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_8() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-8", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l-4 2"/>"#))
}

/// `clock-9` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_9() -> Icon {
    Icon::Svg(SvgIcon::lucide("clock-9", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6H8"/>"#))
}

/// `clock-arrow-down` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clock-arrow-down",
        r#"<path d="M12 6v6l2.422 1.211"/><path d="m18 21-3-3"/><path d="m21 18-3 3v-6"/><path d="M21.83 13.849a10 10 0 1 0-8.565 8.073"/>"#,
    ))
}

/// `clock-arrow-left` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_arrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clock-arrow-left",
        r#"<path d="M12 6v6l2.229 1.114"/><path d="M13.265 21.92a10 10 0 1 1 8.565-8.073"/><path d="M15 18h6"/><path d="m18 15-3 3 3 3"/>"#,
    ))
}

/// `clock-arrow-right` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clock-arrow-right",
        r#"<path d="M12 6v6l2.422 1.211"/><path d="M13.85 21.83a10 10 0 1 1 8.07-8.566"/><path d="m18 15 3 3-3 3"/><path d="M21 18h-6"/>"#,
    ))
}

/// `clock-arrow-up` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clock-arrow-up",
        r#"<path d="M12 6v6l2.229 1.114"/><path d="M18 15v6"/><path d="m21 18-3-3-3 3"/><path d="M21.92 13.265a10 10 0 1 0-8.073 8.565"/>"#,
    ))
}

/// `clock-check` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clock-check",
        r#"<path d="M21.95 13a10 10 0 1 0-8.685 8.92"/><path d="M12 6v6l4 2"/><path d="m16 19 2 2 4-4"/>"#,
    ))
}

/// `clock-exclamation-point` – clock, time, hour, minute, second, timestamp, timer, duration
#[doc(alias = "clock_alert")]
#[inline]
pub const fn clock_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clock-exclamation-point",
        r#"<path d="M12 6v6l4 2"/><path d="M20 12v5"/><path d="M20 21h.01"/><path d="M21.25 8.2A10 10 0 1 0 16 21.16"/>"#,
    ))
}

/// `clock-fading` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_fading() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clock-fading",
        r#"<path d="M12 2a10 10 0 0 1 7.38 16.75"/><path d="M12 6v6l4 2"/><path d="M2.5 8.875a10 10 0 0 0-.5 3"/><path d="M2.83 16a10 10 0 0 0 2.43 3.4"/><path d="M4.636 5.235a10 10 0 0 1 .891-.857"/><path d="M8.644 21.42a10 10 0 0 0 7.631-.38"/>"#,
    ))
}

/// `clock-plus` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn clock_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clock-plus",
        r#"<path d="M12 6v6l3.644 1.822"/><path d="M16 19h6"/><path d="M19 16v6"/><path d="M21.92 13.267a10 10 0 1 0-8.653 8.653"/>"#,
    ))
}

/// `closed-caption` – alphabet, character, text, font, typography, tv, movie, video
#[inline]
pub const fn closed_caption() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "closed-caption",
        r#"<path d="M10 9.17a3 3 0 1 0 0 5.66"/><path d="M17 9.17a3 3 0 1 0 0 5.66"/><rect x="2" y="5" width="20" height="14" rx="2"/>"#,
    ))
}

/// `cloud` – weather
#[inline]
pub const fn cloud() -> Icon {
    Icon::Svg(SvgIcon::lucide("cloud", r#"<path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9"/>"#))
}

/// `cloud-backup` – storage, memory, bytes, servers, backup, time machine, rotate, synchronize
#[inline]
pub const fn cloud_backup() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-backup",
        r#"<path d="M21 15.251A4.5 4.5 0 0 0 17.5 8h-1.79A7 7 0 1 0 3 13.607"/><path d="M7 11v4h4"/><path d="M8 19a5 5 0 0 0 9-3 4.5 4.5 0 0 0-4.5-4.5 4.82 4.82 0 0 0-3.41 1.41L7 15"/>"#,
    ))
}

/// `cloud-check` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[inline]
pub const fn cloud_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-check",
        r#"<path d="m17 15-5.5 5.5L9 18"/><path d="M5.516 16.07A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 3.501 7.327"/>"#,
    ))
}

/// `cloud-cog` – cog, cogwheel, gear, pinion, sprocket, settings, configuration, preferences
#[inline]
pub const fn cloud_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-cog",
        r#"<path d="m10.852 19.772-.383.924"/><path d="m13.148 14.228.383-.923"/><path d="M13.148 19.772a3 3 0 1 0-2.296-5.544l-.383-.923"/><path d="m13.53 20.696-.382-.924a3 3 0 1 1-2.296-5.544"/><path d="m14.772 15.852.923-.383"/><path d="m14.772 18.148.923.383"/><path d="M4.2 15.1a7 7 0 1 1 9.93-9.858A7 7 0 0 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.2"/><path d="m9.228 15.852-.923-.383"/><path d="m9.228 18.148-.923.383"/>"#,
    ))
}

/// `cloud-download` – import, install, installation
#[doc(alias = "download_cloud")]
#[inline]
pub const fn cloud_download() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-download",
        r#"<path d="M12 21v-8"/><path d="M5 16.748A7 7 0 1 1 15.71 9h1.79a4.5 4.5 0 0 1 1.5 8.742"/><path d="m9 18 3 3 3-3"/>"#,
    ))
}

/// `cloud-drizzle` – weather, shower
#[inline]
pub const fn cloud_drizzle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-drizzle",
        r#"<path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"/><path d="M8 19v1"/><path d="M8 14v1"/><path d="M16 19v1"/><path d="M16 14v1"/><path d="M12 21v1"/><path d="M12 16v1"/>"#,
    ))
}

/// `cloud-exclamation-point` – weather, alert, warning, danger, caution, notice, error, risk
#[doc(alias = "cloud_alert")]
#[inline]
pub const fn cloud_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-exclamation-point",
        r#"<path d="M12 12v4"/><path d="M12 20h.01"/><path d="M8.128 16.949A7 7 0 1 1 15.71 8h1.79a1 1 0 0 1 0 9h-1.642"/>"#,
    ))
}

/// `cloud-fog` – weather, mist
#[inline]
pub const fn cloud_fog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-fog",
        r#"<path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"/><path d="M16 17H7"/><path d="M17 21H9"/>"#,
    ))
}

/// `cloud-hail` – weather, rainfall
#[inline]
pub const fn cloud_hail() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-hail",
        r#"<path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"/><path d="M16 14v2"/><path d="M8 14v2"/><path d="M16 20h.01"/><path d="M8 20h.01"/><path d="M12 16v2"/><path d="M12 22h.01"/>"#,
    ))
}

/// `cloud-lightning` – weather, bolt, thunder, thunderstorm, thunderbolt
#[inline]
pub const fn cloud_lightning() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-lightning",
        r#"<path d="M6 16.326A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 .5 8.973"/><path d="m13 12-3 5h4l-3 5"/>"#,
    ))
}

/// `cloud-moon` – weather, night
#[inline]
pub const fn cloud_moon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-moon",
        r#"<path d="M13 16a3 3 0 0 1 0 6H7a5 5 0 1 1 4.9-6z"/><path d="M18.376 14.512a6 6 0 0 0 3.461-4.127c.148-.625-.659-.97-1.248-.714a4 4 0 0 1-5.259-5.26c.255-.589-.09-1.395-.716-1.248a6 6 0 0 0-4.594 5.36"/>"#,
    ))
}

/// `cloud-moon-rain` – weather, night, partly, rainfall
#[inline]
pub const fn cloud_moon_rain() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-moon-rain",
        r#"<path d="M11 20v2"/><path d="M18.376 14.512a6 6 0 0 0 3.461-4.127c.148-.625-.659-.97-1.248-.714a4 4 0 0 1-5.259-5.26c.255-.589-.09-1.395-.716-1.248a6 6 0 0 0-4.594 5.36"/><path d="M3 20a5 5 0 1 1 8.9-4H13a3 3 0 0 1 2 5.24"/><path d="M7 19v2"/>"#,
    ))
}

/// `cloud-off` – off, disable, hide, restricted, turn off, block, /, cancel
#[inline]
pub const fn cloud_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-off",
        r#"<path d="M10.94 5.274A7 7 0 0 1 15.71 10h1.79a4.5 4.5 0 0 1 4.222 6.057"/><path d="M18.796 18.81A4.5 4.5 0 0 1 17.5 19H9A7 7 0 0 1 5.79 5.78"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `cloud-rain` – weather, rainfall
#[inline]
pub const fn cloud_rain() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-rain",
        r#"<path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"/><path d="M16 14v6"/><path d="M8 14v6"/><path d="M12 16v6"/>"#,
    ))
}

/// `cloud-rain-wind` – weather, rainfall
#[inline]
pub const fn cloud_rain_wind() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-rain-wind",
        r#"<path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"/><path d="m9.2 22 3-7"/><path d="m9 13-3 7"/><path d="m17 13-3 7"/>"#,
    ))
}

/// `cloud-snow` – weather, blizzard
#[inline]
pub const fn cloud_snow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-snow",
        r#"<path d="M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"/><path d="M8 15h.01"/><path d="M8 19h.01"/><path d="M12 17h.01"/><path d="M12 21h.01"/><path d="M16 15h.01"/><path d="M16 19h.01"/>"#,
    ))
}

/// `cloud-sun` – weather, partly
#[inline]
pub const fn cloud_sun() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-sun",
        r#"<path d="M12 2v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="M20 12h2"/><path d="m19.07 4.93-1.41 1.41"/><path d="M15.947 12.65a4 4 0 0 0-5.925-4.128"/><path d="M13 22H7a5 5 0 1 1 4.9-6H13a3 3 0 0 1 0 6"/>"#,
    ))
}

/// `cloud-sun-rain` – weather, partly, rainfall
#[inline]
pub const fn cloud_sun_rain() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-sun-rain",
        r#"<path d="M12 2v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="M20 12h2"/><path d="m19.07 4.93-1.41 1.41"/><path d="M15.947 12.65a4 4 0 0 0-5.925-4.128"/><path d="M3 20a5 5 0 1 1 8.9-4H13a3 3 0 0 1 2 5.24"/><path d="M11 20v2"/><path d="M7 19v2"/>"#,
    ))
}

/// `cloud-sync` – synchronize, synchronise, refresh, reload, update, reconnect, retry, renew
#[inline]
pub const fn cloud_sync() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-sync",
        r#"<path d="m17 18-1.535 1.605a5 5 0 0 1-8-1.5"/><path d="M17 22v-4h-4"/><path d="M20.996 15.251A4.5 4.5 0 0 0 17.495 8h-1.79a7 7 0 1 0-12.709 5.607"/><path d="M7 10v4h4"/><path d="m7 14 1.535-1.605a5 5 0 0 1 8 1.5"/>"#,
    ))
}

/// `cloud-upload` – file, deploy, deployment
#[doc(alias = "upload_cloud")]
#[inline]
pub const fn cloud_upload() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloud-upload",
        r#"<path d="M12 13v8"/><path d="M5 16.75A7 7 0 1 1 15.71 9h1.79a4.5 4.5 0 0 1 1.5 8.742"/><path d="m9 16 3-3 3 3"/>"#,
    ))
}

/// `cloudy` – weather, clouds
#[inline]
pub const fn cloudy() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cloudy",
        r#"<path d="M17.5 12a1 1 0 1 1 0 9H9.006a7 7 0 1 1 6.702-9z"/><path d="M21.832 9A3 3 0 0 0 19 7h-2.207a5.5 5.5 0 0 0-10.72.61"/>"#,
    ))
}

/// `clover` – leaf, luck, plant
#[inline]
pub const fn clover() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "clover",
        r#"<path d="M16.17 7.83 2 22"/><path d="M4.02 12a2.827 2.827 0 1 1 3.81-4.17A2.827 2.827 0 1 1 12 4.02a2.827 2.827 0 1 1 4.17 3.81A2.827 2.827 0 1 1 19.98 12a2.827 2.827 0 1 1-3.81 4.17A2.827 2.827 0 1 1 12 19.98a2.827 2.827 0 1 1-4.17-3.81A1 1 0 1 1 4 12"/><path d="m7.83 7.83 8.34 8.34"/>"#,
    ))
}

/// `club` – shape, suit, playing, cards
#[inline]
pub const fn club() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "club",
        r#"<path d="M17.28 9.05a5.5 5.5 0 1 0-10.56 0A5.5 5.5 0 1 0 12 17.66a5.5 5.5 0 1 0 5.28-8.6Z"/><path d="M12 17.66V22"/>"#,
    ))
}

/// `code` – coding, programming, development, developer, dev, source, html, xml
#[inline]
pub const fn code() -> Icon {
    Icon::Svg(SvgIcon::lucide("code", r#"<path d="m16 18 6-6-6-6"/><path d="m8 6-6 6 6 6"/>"#))
}

/// `code-xml` – coding, programming, development, developer, dev, source, html, xml
#[doc(alias = "code_2")]
#[inline]
pub const fn code_xml() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "code-xml",
        r#"<path d="m18 16 4-4-4-4"/><path d="m6 8-4 4 4 4"/><path d="m14.5 4-5 16"/>"#,
    ))
}

/// `coffee` – drink, cup, mug, tea, cafe, hot, beverage
#[inline]
pub const fn coffee() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "coffee",
        r#"<path d="M10 2v2"/><path d="M14 2v2"/><path d="M16 8a1 1 0 0 1 1 1v8a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4V9a1 1 0 0 1 1-1h14a4 4 0 1 1 0 8h-1"/><path d="M6 2v2"/>"#,
    ))
}

/// `cog` – cog, cogwheel, gear, pinion, sprocket, settings, configuration, preferences
#[inline]
pub const fn cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cog",
        r#"<path d="M11 10.27 7 3.34"/><path d="m11 13.73-4 6.93"/><path d="M12 22v-2"/><path d="M12 2v2"/><path d="M14 12h8"/><path d="m17 20.66-1-1.73"/><path d="m17 3.34-1 1.73"/><path d="M2 12h2"/><path d="m20.66 17-1.73-1"/><path d="m20.66 7-1.73 1"/><path d="m3.34 17 1.73-1"/><path d="m3.34 7 1.73 1"/><circle cx="12" cy="12" r="2"/><circle cx="12" cy="12" r="8"/>"#,
    ))
}

/// `coins` – digit, number, numeral, numeric, numerical, money, cash, finance
#[inline]
pub const fn coins() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "coins",
        r#"<path d="M13.744 17.736a6 6 0 1 1-7.48-7.48"/><path d="M15 6h1v4"/><path d="m6.134 14.768.866-.5 2 3.464"/><circle cx="16" cy="8" r="6"/>"#,
    ))
}

/// `columns-2` – lines, list, queue, preview, panel, parallel, series, split
#[doc(alias = "columns")]
#[inline]
pub const fn columns_2() -> Icon {
    Icon::Svg(SvgIcon::lucide("columns-2", r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M12 3v18"/>"#))
}

/// `columns-2-plus-left` – lines, list, queue, preview, panel, parallel, series, split
#[inline]
pub const fn columns_2_plus_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "columns-2-plus-left",
        r#"<path d="M12 3v18"/><path d="M3 5.536V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-.535"/><path d="M5 15V9"/><path d="M8 12H2"/>"#,
    ))
}

/// `columns-2-plus-right` – lines, list, queue, preview, panel, parallel, series, split
#[inline]
pub const fn columns_2_plus_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "columns-2-plus-right",
        r#"<path d="M12 3v18"/><path d="M16 12h6"/><path d="M19 15V9"/><path d="M21 5.536V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-.535"/>"#,
    ))
}

/// `columns-3` – lines, list, queue, preview, parallel, series, split, vertical
#[doc(alias = "panels_left_right")]
#[inline]
pub const fn columns_3() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "columns-3",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="M15 3v18"/>"#,
    ))
}

/// `columns-3-cog` – lines, list, queue, preview, parallel, series, split, vertical
#[doc(alias = "columns_settings")]
#[doc(alias = "table_config")]
#[inline]
pub const fn columns_3_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "columns-3-cog",
        r#"<path d="M10.6 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v5.6"/><path d="m14.305 19.53.923-.382"/><path d="M15 3v7.6"/><path d="m15.229 16.852-.924-.383"/><path d="m16.852 15.228-.383-.923"/><path d="m16.852 20.772-.383.924"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.696-.382-.924"/><path d="m20.773 16.852.922-.383"/><path d="m20.773 19.148.922.383"/><path d="M9 3v18"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `columns-4` – lines, list, queue, preview, parallel, series, split, vertical
#[inline]
pub const fn columns_4() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "columns-4",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7.5 3v18"/><path d="M12 3v18"/><path d="M16.5 3v18"/>"#,
    ))
}

/// `combine` – cubes, packages, parts, units, collection, cluster, combine, gather
#[inline]
pub const fn combine() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "combine",
        r#"<path d="M14 3a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1"/><path d="M19 3a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1"/><path d="m7 15 3 3"/><path d="m7 21 3-3H5a2 2 0 0 1-2-2v-2"/><rect x="14" y="14" width="7" height="7" rx="1"/><rect x="3" y="3" width="7" height="7" rx="1"/>"#,
    ))
}

/// `command` – keyboard, key, mac, cmd, button
#[inline]
pub const fn command() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "command",
        r#"<path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"/>"#,
    ))
}

/// `compass` – direction, north, east, south, west, browser
#[inline]
pub const fn compass() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "compass",
        r#"<circle cx="12" cy="12" r="10"/><path d="m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z"/>"#,
    ))
}

/// `component` – design, element, group, module, part, symbol
#[inline]
pub const fn component() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "component",
        r#"<path d="M15.536 11.293a1 1 0 0 0 0 1.414l2.376 2.377a1 1 0 0 0 1.414 0l2.377-2.377a1 1 0 0 0 0-1.414l-2.377-2.377a1 1 0 0 0-1.414 0z"/><path d="M2.297 11.293a1 1 0 0 0 0 1.414l2.377 2.377a1 1 0 0 0 1.414 0l2.377-2.377a1 1 0 0 0 0-1.414L6.088 8.916a1 1 0 0 0-1.414 0z"/><path d="M8.916 17.912a1 1 0 0 0 0 1.415l2.377 2.376a1 1 0 0 0 1.414 0l2.377-2.376a1 1 0 0 0 0-1.415l-2.377-2.376a1 1 0 0 0-1.414 0z"/><path d="M8.916 4.674a1 1 0 0 0 0 1.414l2.377 2.376a1 1 0 0 0 1.414 0l2.377-2.376a1 1 0 0 0 0-1.414l-2.377-2.377a1 1 0 0 0-1.414 0z"/>"#,
    ))
}

/// `computer` – pc, chassis, codespaces
#[inline]
pub const fn computer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "computer",
        r#"<path d="M12 18h6"/><path d="M6 18h.01"/><path d="M8 6h1"/><rect x="2" y="14" width="20" height="8" rx="2"/><rect x="4" y="2" width="16" height="12" rx="2"/>"#,
    ))
}

/// `concierge-bell` – reception, bell, porter
#[inline]
pub const fn concierge_bell() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "concierge-bell",
        r#"<path d="M3 20a1 1 0 0 1-1-1v-1a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1Z"/><path d="M20 16a8 8 0 1 0-16 0"/><path d="M12 4v4"/><path d="M10 4h4"/>"#,
    ))
}

/// `cone` – conical, triangle, triangular, geometry, filter, funnel, hopper, spotlight
#[inline]
pub const fn cone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cone",
        r#"<path d="m20.9 18.55-8-15.98a1 1 0 0 0-1.8 0l-8 15.98"/><ellipse cx="12" cy="19" rx="9" ry="3"/>"#,
    ))
}

/// `construction` – roadwork, maintenance, blockade, barricade
#[inline]
pub const fn construction() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "construction",
        r#"<rect x="2" y="6" width="20" height="8" rx="1"/><path d="M17 14v7"/><path d="M7 14v7"/><path d="M17 3v3"/><path d="M7 3v3"/><path d="M10 14 2.3 6.3"/><path d="m14 6 7.7 7.7"/><path d="m8 6 8 8"/>"#,
    ))
}

/// `contact` – user, person, family, friend, acquaintance, listing, networking
#[inline]
pub const fn contact() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "contact",
        r#"<path d="M16 2v2"/><path d="M7 21v-2a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v2"/><path d="M8 2v2"/><circle cx="12" cy="10" r="3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `contact-round` – user, person, family, friend, acquaintance, listing, networking
#[doc(alias = "contact_2")]
#[inline]
pub const fn contact_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "contact-round",
        r#"<path d="M16 2v2"/><path d="M17.915 21a6 6 0 1 0-12 0"/><path d="M8 2v2"/><circle cx="12" cy="11" r="4"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `container` – storage, shipping, freight, supply chain, environment, devops, code, coding
#[inline]
pub const fn container() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "container",
        r#"<path d="M22 7.7c0-.6-.4-1.2-.8-1.5l-6.3-3.9a1.72 1.72 0 0 0-1.7 0l-10.3 6c-.5.2-.9.8-.9 1.4v6.6c0 .5.4 1.2.8 1.5l6.3 3.9a1.72 1.72 0 0 0 1.7 0l10.3-6c.5-.3.9-1 .9-1.5Z"/><path d="M10 21.9V14L2.1 9.1"/><path d="m10 14 11.9-6.9"/><path d="M14 19.8v-8.1"/><path d="M18 17.5V9.4"/>"#,
    ))
}

/// `contrast` – display, accessibility
#[inline]
pub const fn contrast() -> Icon {
    Icon::Svg(SvgIcon::lucide("contrast", r#"<circle cx="12" cy="12" r="10"/><path d="M12 18a6 6 0 0 0 0-12z"/>"#))
}

/// `cookie` – biscuit, snack, dessert, food, sweet, bakery, consent, privacy
#[inline]
pub const fn cookie() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cookie",
        r#"<path d="M11 17h.01"/><path d="M11.496 2c.324-.016.558.292.529.615a4 4 0 0 0 4.235 4.368.713.713 0 0 1 .758.757 4 4 0 0 0 4.366 4.237c.323-.03.63.204.614.527a10 10 0 0 1-2.915 6.566A1 1 0 1 1 4.93 4.918 10 10 0 0 1 11.496 2"/><path d="M12 12h.01"/><path d="M16 16h.01"/><path d="M16 3h.01"/><path d="M21 4h.01"/><path d="M21 8h.01"/><path d="M7 14h.01"/><path d="M9 8h.01"/>"#,
    ))
}

/// `cooking-pot` – pod, cooking, recipe, food, kitchen, chef, restaurant, dinner
#[inline]
pub const fn cooking_pot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cooking-pot",
        r#"<path d="M2 12h20"/><path d="M20 12v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-8"/><path d="m4 8 16-4"/><path d="m8.86 6.78-.45-1.81a2 2 0 0 1 1.45-2.43l1.94-.48a2 2 0 0 1 2.43 1.46l.45 1.8"/>"#,
    ))
}

/// `copy` – clone, duplicate, multiple
#[inline]
pub const fn copy() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "copy",
        r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#,
    ))
}

/// `copy-check` – clone, duplicate, multiple, checkmark, done, completed, finished, successful
#[inline]
pub const fn copy_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "copy-check",
        r#"<path d="m12 15 2 2 4-4"/><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#,
    ))
}

/// `copy-minus` – clone, duplicate, multiple, minus, remove, delete, cancel, erase
#[inline]
pub const fn copy_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "copy-minus",
        r#"<line x1="12" x2="18" y1="15" y2="15"/><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#,
    ))
}

/// `copy-plus` – clone, duplicate, multiple, plus, add, new, create, +
#[inline]
pub const fn copy_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "copy-plus",
        r#"<line x1="15" x2="15" y1="12" y2="18"/><line x1="12" x2="18" y1="15" y2="15"/><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#,
    ))
}

/// `copy-slash` – clone, duplicate, multiple, off, disable, hide, restricted, turn off
#[inline]
pub const fn copy_slash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "copy-slash",
        r#"<line x1="12" x2="18" y1="18" y2="12"/><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#,
    ))
}

/// `copy-x` – clone, duplicate, multiple, x, remove, delete, cancel, clear
#[inline]
pub const fn copy_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "copy-x",
        r#"<path d="M4 16a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2"/><rect x="8" y="8" width="14" height="14" rx="2"/><path d="m12.5 12.5 5 5"/><path d="m12.5 17.5 5-5"/>"#,
    ))
}

/// `copyleft` – alphabet, character, text, font, typography, licence
#[inline]
pub const fn copyleft() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "copyleft",
        r#"<circle cx="12" cy="12" r="10"/><path d="M9.17 14.83a4 4 0 1 0 0-5.66"/>"#,
    ))
}

/// `corner-down-left` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn corner_down_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("corner-down-left", r#"<path d="M20 4v7a4 4 0 0 1-4 4H4"/><path d="m9 10-5 5 5 5"/>"#))
}

/// `corner-down-right` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn corner_down_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("corner-down-right", r#"<path d="m15 10 5 5-5 5"/><path d="M4 4v7a4 4 0 0 0 4 4h12"/>"#))
}

/// `corner-left-down` – direction, movement, horizontal, leftward, leftwards, west, vertical, downward
#[inline]
pub const fn corner_left_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("corner-left-down", r#"<path d="m14 15-5 5-5-5"/><path d="M20 4h-7a4 4 0 0 0-4 4v12"/>"#))
}

/// `corner-left-up` – direction, movement, horizontal, leftward, leftwards, west, vertical, upward
#[inline]
pub const fn corner_left_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("corner-left-up", r#"<path d="M14 9 9 4 4 9"/><path d="M20 20h-7a4 4 0 0 1-4-4V4"/>"#))
}

/// `corner-right-down` – direction, movement, horizontal, rightward, rightwards, east, vertical, downward
#[inline]
pub const fn corner_right_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("corner-right-down", r#"<path d="m10 15 5 5 5-5"/><path d="M4 4h7a4 4 0 0 1 4 4v12"/>"#))
}

/// `corner-right-up` – direction, movement, horizontal, rightward, rightwards, east, vertical, upward
#[inline]
pub const fn corner_right_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("corner-right-up", r#"<path d="m10 9 5-5 5 5"/><path d="M4 20h7a4 4 0 0 0 4-4V4"/>"#))
}

/// `corner-up-left` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn corner_up_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("corner-up-left", r#"<path d="M20 20v-7a4 4 0 0 0-4-4H4"/><path d="M9 14 4 9l5-5"/>"#))
}

/// `corner-up-right` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn corner_up_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("corner-up-right", r#"<path d="m15 14 5-5-5-5"/><path d="M4 20v-7a4 4 0 0 1 4-4h12"/>"#))
}

/// `cpu` – processor, cores, technology, computer, chip, circuit, memory, ram
#[inline]
pub const fn cpu() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cpu",
        r#"<path d="M12 20v2"/><path d="M12 2v2"/><path d="M17 20v2"/><path d="M17 2v2"/><path d="M2 12h2"/><path d="M2 17h2"/><path d="M2 7h2"/><path d="M20 12h2"/><path d="M20 17h2"/><path d="M20 7h2"/><path d="M7 20v2"/><path d="M7 2v2"/><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="8" y="8" width="8" height="8" rx="1"/>"#,
    ))
}

/// `cpu-ai` – alphabet, character, text, font, typography, ai, artificial intelligence, machine learning
#[inline]
pub const fn cpu_ai() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cpu-ai",
        r#"<path d="M12 20v2"/><path d="M12 2v2"/><path d="M16 9v6"/><path d="M17 20v2"/><path d="M17 2v2"/><path d="M2 12h2"/><path d="M2 17h2"/><path d="M2 7h2"/><path d="M20 12h2"/><path d="M20 17h2"/><path d="M20 7h2"/><path d="M7 20v2"/><path d="M7 2v2"/><path d="M8 13h4"/><path d="M8 15v-4a2 2 0 0 1 4 0v4"/><rect x="4" y="4" width="16" height="16" rx="2"/>"#,
    ))
}

/// `creative-commons` – alphabet, character, text, font, typography, licence, license
#[inline]
pub const fn creative_commons() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "creative-commons",
        r#"<circle cx="12" cy="12" r="10"/><path d="M10 9.3a2.8 2.8 0 0 0-3.5 1 3.1 3.1 0 0 0 0 3.4 2.7 2.7 0 0 0 3.5 1"/><path d="M17 9.3a2.8 2.8 0 0 0-3.5 1 3.1 3.1 0 0 0 0 3.4 2.7 2.7 0 0 0 3.5 1"/>"#,
    ))
}

/// `credit-card` – bank, purchase, payment, cc, cashier, merchant, banking, wallet
#[inline]
pub const fn credit_card() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "credit-card",
        r#"<rect width="20" height="14" x="2" y="5" rx="2"/><line x1="2" x2="22" y1="10" y2="10"/><path d="M6 14h2"/>"#,
    ))
}

/// `credit-card-check` – bank, purchase, payment, cc, cashier, merchant, banking, wallet
#[inline]
pub const fn credit_card_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "credit-card-check",
        r#"<path d="M12.5 19H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4"/><path d="M2 10h20"/><path d="M6 14h2"/><path d="m16 17 2 2 4-4"/>"#,
    ))
}

/// `credit-card-minus` – bank, purchase, payment, cc, cashier, merchant, banking, wallet
#[inline]
pub const fn credit_card_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "credit-card-minus",
        r#"<path d="M22 13V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h8.536"/><path d="M22 10H2"/><path d="M6 14h2"/><path d="M16 17h6"/>"#,
    ))
}

/// `credit-card-plus` – bank, purchase, payment, cc, cashier, merchant, banking, wallet
#[inline]
pub const fn credit_card_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "credit-card-plus",
        r#"<path d="M22 11.354V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h8.536"/><path d="M22 10H2"/><path d="M6 14h2"/><path d="M16 17h6"/><path d="M19 14v6"/>"#,
    ))
}

/// `credit-card-reader` – bank, purchase, payment, cc, cashier, merchant, banking, wallet
#[inline]
pub const fn credit_card_reader() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "credit-card-reader",
        r#"<path d="M15 16v1"/><path d="M16.963 7.734A1 1 0 0 0 15.999 7H8.003a1 1 0 0 0-.964.734L4.073 18.467A2 2 0 0 0 6 21h12a2 2 0 0 0 1.927-2.532z"/><path d="M2.678 8.5A2 2 0 0 1 2 7V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v2a2 2 0 0 1-.676 1.499"/><path d="m9 21 2-14"/>"#,
    ))
}

/// `credit-card-x` – bank, purchase, payment, cc, cashier, merchant, banking, wallet
#[inline]
pub const fn credit_card_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "credit-card-x",
        r#"<path d="M12.5 19H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v3.5"/><path d="M2 10h20"/><path d="M6 14h2"/><path d="m16.5 14.5 5 5"/><path d="m21.5 14.5-5 5"/>"#,
    ))
}

/// `croissant` – bakery, cooking, food, pastry
#[inline]
pub const fn croissant() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "croissant",
        r#"<path d="M10.2 18H4.774a1.5 1.5 0 0 1-1.352-.97 11 11 0 0 1 .132-6.487"/><path d="M18 10.2V4.774a1.5 1.5 0 0 0-.97-1.352 11 11 0 0 0-6.486.132"/><path d="M18 5a4 3 0 0 1 4 3 2 2 0 0 1-2 2 10 10 0 0 0-5.139 1.42"/><path d="M5 18a3 4 0 0 0 3 4 2 2 0 0 0 2-2 10 10 0 0 1 1.42-5.14"/><path d="M8.709 2.554a10 10 0 0 0-6.155 6.155 1.5 1.5 0 0 0 .676 1.626l9.807 5.42a2 2 0 0 0 2.718-2.718l-5.42-9.807a1.5 1.5 0 0 0-1.626-.676"/>"#,
    ))
}

/// `crop` – photo, image
#[inline]
pub const fn crop() -> Icon {
    Icon::Svg(SvgIcon::lucide("crop", r#"<path d="M6 2v14a2 2 0 0 0 2 2h14"/><path d="M18 22V8a2 2 0 0 0-2-2H2"/>"#))
}

/// `cross` – healthcare, first aid
#[inline]
pub const fn cross() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cross",
        r#"<path d="M4 9a2 2 0 0 0-2 2v2a2 2 0 0 0 2 2h4a1 1 0 0 1 1 1v4a2 2 0 0 0 2 2h2a2 2 0 0 0 2-2v-4a1 1 0 0 1 1-1h4a2 2 0 0 0 2-2v-2a2 2 0 0 0-2-2h-4a1 1 0 0 1-1-1V4a2 2 0 0 0-2-2h-2a2 2 0 0 0-2 2v4a1 1 0 0 1-1 1z"/>"#,
    ))
}

/// `crosshair` – aim, target
#[inline]
pub const fn crosshair() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "crosshair",
        r#"<circle cx="12" cy="12" r="10"/><line x1="22" x2="18" y1="12" y2="12"/><line x1="6" x2="2" y1="12" y2="12"/><line x1="12" x2="12" y1="6" y2="2"/><line x1="12" x2="12" y1="22" y2="18"/>"#,
    ))
}

/// `crown` – diadem, tiara, circlet, corona, king, ruler, winner, favorite
#[inline]
pub const fn crown() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "crown",
        r#"<path d="M11.562 3.266a.5.5 0 0 1 .876 0L15.39 8.87a1 1 0 0 0 1.516.294L21.183 5.5a.5.5 0 0 1 .798.519l-2.834 10.246a1 1 0 0 1-.956.734H5.81a1 1 0 0 1-.957-.734L2.02 6.02a.5.5 0 0 1 .798-.519l4.276 3.664a1 1 0 0 0 1.516-.294z"/><path d="M5 21h14"/>"#,
    ))
}

/// `cuboid` – brick, block, box, 3d, solid, volume, container, storage
#[inline]
pub const fn cuboid() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cuboid",
        r#"<path d="M10 22v-8"/><path d="M2.336 8.89 10 14l11.715-7.029"/><path d="M22 14a2 2 0 0 1-.971 1.715l-10 6a2 2 0 0 1-2.138-.05l-6-4A2 2 0 0 1 2 16v-6a2 2 0 0 1 .971-1.715l10-6a2 2 0 0 1 2.138.05l6 4A2 2 0 0 1 22 8z"/>"#,
    ))
}

/// `cup-soda` – beverage, cup, drink, soda, straw, water
#[inline]
pub const fn cup_soda() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cup-soda",
        r#"<path d="m6 8 1.75 12.28a2 2 0 0 0 2 1.72h4.54a2 2 0 0 0 2-1.72L18 8"/><path d="M5 8h14"/><path d="M7 15a6.47 6.47 0 0 1 5 0 6.47 6.47 0 0 0 5 0"/><path d="m12 8 1-6h2"/>"#,
    ))
}

/// `cupcake` – cake, dessert, food, celebration, sweet, baking, cooking
#[inline]
pub const fn cupcake() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cupcake",
        r#"<path d="M12 22v-9"/><path d="M14 4h1a3 3 0 0 1 3 3l-.004.125A4 4 0 0 1 21 11v2"/><path d="m15.5 22 1.5-9"/><path d="M21 13a1 1 0 0 1 .919 1.394l-2.74 6.394A2 2 0 0 1 17.34 22H6.659a2 2 0 0 1-1.838-1.212l-2.74-6.394A1 1 0 0 1 3 13z"/><path d="M3 13v-2a4 4 0 0 1 3.003-3.875L6 7a3 3 0 0 1 3-3h1"/><path d="M8.5 22 7 13"/><circle cx="12" cy="4" r="2"/>"#,
    ))
}

/// `currency` – finance, money
#[inline]
pub const fn currency() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "currency",
        r#"<circle cx="12" cy="12" r="8"/><line x1="3" x2="6" y1="3" y2="6"/><line x1="21" x2="18" y1="3" y2="6"/><line x1="3" x2="6" y1="21" y2="18"/><line x1="21" x2="18" y1="21" y2="18"/>"#,
    ))
}

/// `cylinder` – shape, elliptical, geometry, container, storage, tin, pot
#[inline]
pub const fn cylinder() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "cylinder",
        r#"<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v14a9 3 0 0 0 18 0V5"/>"#,
    ))
}

/// `dam` – electricity, energy, water
#[inline]
pub const fn dam() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dam",
        r#"<path d="M11 11.31c1.17.56 1.54 1.69 3.5 1.69 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M11.75 18c.35.5 1.45 1 2.75 1 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M2 10h4"/><path d="M2 14h4"/><path d="M2 18h4"/><path d="M2 6h4"/><path d="M7 3a1 1 0 0 0-1 1v16a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1L10 4a1 1 0 0 0-1-1z"/>"#,
    ))
}

/// `database` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database",
        r#"<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v14a9 3 0 0 0 18 0V5"/><path d="M3 12a9 3 0 0 0 18 0"/>"#,
    ))
}

/// `database-arrow-down` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-arrow-down",
        r#"<path d="m16 19 3 3 3-3"/><path d="M19 16v6"/><path d="M21 12.536V5"/><path d="M3 12a9 3 0 0 0 12.182 2.806"/><path d="M3 5v14a9 3 0 0 0 10.318 2.968"/><ellipse cx="12" cy="5" rx="9" ry="3"/>"#,
    ))
}

/// `database-arrow-up` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-arrow-up",
        r#"<path d="M19 22v-6"/><path d="M21 12.536V5"/><path d="m22 19-3-3-3 3"/><path d="M3 12a9 3 0 0 0 11.457 2.886"/><path d="M3 5v14a9 3 0 0 0 10.318 2.968"/><ellipse cx="12" cy="5" rx="9" ry="3"/>"#,
    ))
}

/// `database-backup` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_backup() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-backup",
        r#"<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 12a9 3 0 0 0 5 2.69"/><path d="M21 9.3V5"/><path d="M3 5v14a9 3 0 0 0 6.47 2.88"/><path d="M12 12v4h4"/><path d="M13 20a5 5 0 0 0 9-3 4.5 4.5 0 0 0-4.5-4.5c-1.33 0-2.54.54-3.41 1.41L12 16"/>"#,
    ))
}

/// `database-check` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-check",
        r#"<path d="m16 19 2 2 4-4"/><path d="M21 13.127V5"/><path d="M3 12a9 3 0 0 0 18 0"/><path d="M3 5v14a9 3 0 0 0 10.318 2.968"/><ellipse cx="12" cy="5" rx="9" ry="3"/>"#,
    ))
}

/// `database-cog` – db, settings, configuration, preferences, gear, admin, sql, storage
#[inline]
pub const fn database_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-cog",
        r#"<path d="m14.305 19.53.923-.382"/><path d="m15.228 16.852-.923-.383"/><path d="m16.852 15.228-.383-.923"/><path d="m16.852 20.772-.383.924"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.696-.382-.924"/><path d="m20.772 16.852.924-.383"/><path d="m20.772 19.148.924.383"/><path d="M21 10.5V5"/><path d="M3 12a9 3 0 0 0 7.599 2.963"/><path d="M3 5v14a9 3 0 0 0 8.148 2.987"/><circle cx="18" cy="18" r="3"/><ellipse cx="12" cy="5" rx="9" ry="3"/>"#,
    ))
}

/// `database-minus` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-minus",
        r#"<path d="M21 15V5"/><path d="M22 19h-6"/><path d="M3 12a9 3 0 0 0 18 0"/><path d="M3 5v14a9 3 0 0 0 10.318 2.968"/><ellipse cx="12" cy="5" rx="9" ry="3"/>"#,
    ))
}

/// `database-plus` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-plus",
        r#"<path d="M19 16v6"/><path d="M21 12.536V5"/><path d="M22 19h-6"/><path d="M3 12a9 3 0 0 0 12.182 2.806"/><path d="M3 5v14a9 3 0 0 0 10.318 2.968"/><ellipse cx="12" cy="5" rx="9" ry="3"/>"#,
    ))
}

/// `database-search` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-search",
        r#"<path d="M21 11.693V5"/><path d="m22 22-1.875-1.875"/><path d="M3 12a9 3 0 0 0 8.697 2.998"/><path d="M3 5v14a9 3 0 0 0 9.28 2.999"/><circle cx="18" cy="18" r="3"/><ellipse cx="12" cy="5" rx="9" ry="3"/>"#,
    ))
}

/// `database-x` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-x",
        r#"<path d="m17 17 5 5"/><path d="M19.323 13.744A9 3 0 0 0 21 12"/><path d="M21 13.127V5"/><path d="m22 17-5 5"/><path d="M3 12a9 3 0 0 0 10.563 2.954"/><path d="M3 5v14a9 3 0 0 0 10 2.981"/><ellipse cx="12" cy="5" rx="9" ry="3"/>"#,
    ))
}

/// `database-zap` – storage, memory, container, tin, pot, bytes, servers, sql
#[inline]
pub const fn database_zap() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "database-zap",
        r#"<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v14a9 3 0 0 0 12 2.84"/><path d="M21 5v3"/><path d="m21 12-3 5h4l-3 5"/><path d="M3 12a9 3 0 0 0 11.59 2.87"/>"#,
    ))
}

/// `decimals-arrow-left` – digit, number, numeral, numeric, numerical, direction, movement, horizontal
#[inline]
pub const fn decimals_arrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "decimals-arrow-left",
        r#"<path d="m13 21-3-3 3-3"/><path d="M20 18H10"/><path d="M3 11h.01"/><rect x="6" y="3" width="5" height="8" rx="2.5"/>"#,
    ))
}

/// `decimals-arrow-right` – digit, number, numeral, numeric, numerical, direction, movement, horizontal
#[inline]
pub const fn decimals_arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "decimals-arrow-right",
        r#"<path d="M10 18h10"/><path d="m17 21 3-3-3-3"/><path d="M3 11h.01"/><rect x="15" y="3" width="5" height="8" rx="2.5"/><rect x="6" y="3" width="5" height="8" rx="2.5"/>"#,
    ))
}

/// `delete` – backspace, remove
#[inline]
pub const fn delete() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "delete",
        r#"<path d="M10 5a2 2 0 0 0-1.344.519l-6.328 5.74a1 1 0 0 0 0 1.481l6.328 5.741A2 2 0 0 0 10 19h10a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2z"/><path d="m12 9 6 6"/><path d="m18 9-6 6"/>"#,
    ))
}

/// `dessert` – pudding, christmas, xmas, custard, iced bun, icing, fondant, cake
#[inline]
pub const fn dessert() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dessert",
        r#"<path d="M10.162 3.167A10 10 0 0 0 2 13a2 2 0 0 0 4 0v-1a2 2 0 0 1 4 0v4a2 2 0 0 0 4 0v-4a2 2 0 0 1 4 0v1a2 2 0 0 0 4-.006 10 10 0 0 0-8.161-9.826"/><path d="M20.804 14.869a9 9 0 0 1-17.608 0"/><circle cx="12" cy="4" r="2"/>"#,
    ))
}

/// `diagram-flow-horizontal` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn diagram_flow_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "diagram-flow-horizontal",
        r#"<path d="M8 12h.5a3.5 3.5 0 0 1 3.5 3.5 3.5 3.5 0 0 0 3.5 3.5h.5"/><path d="M8.5 12A3.5 3.5 0 0 0 12 8.5 3.5 3.5 0 0 1 15.5 5h.5"/><rect x="16" y="16" width="6" height="6" rx="1"/><rect x="16" y="2" width="6" height="6" rx="1"/><rect x="2" y="9" width="6" height="6" rx="1"/>"#,
    ))
}

/// `diagram-flow-vertical` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn diagram_flow_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "diagram-flow-vertical",
        r#"<path d="M12 8.5a3.5 3.5 0 0 0 3.5 3.5 3.5 3.5 0 0 1 3.5 3.5v.5"/><path d="M12 8v.5A3.5 3.5 0 0 1 8.5 12 3.5 3.5 0 0 0 5 15.5v.5"/><rect x="16" y="16" width="6" height="6" rx="1"/><rect x="2" y="16" width="6" height="6" rx="1"/><rect x="9" y="2" width="6" height="6" rx="1"/>"#,
    ))
}

/// `diagram-sankey` – sankey, chart, diagram, flow, change, movement, intersection, road
#[inline]
pub const fn diagram_sankey() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "diagram-sankey",
        r#"<path d="M21 12c-2.534 0-4.058-.492-5.093-1.08-1.065-.606-1.823-1.425-2.736-2.52-.85-1.02-1.97-2.472-3.557-3.557C7.914 3.68 5.814 3 3 3a1 1 0 0 0-1 1v3a1 1 0 0 0 1 1c1.935 0 3.023.444 3.792.97.881.602 1.512 1.4 2.537 2.63.7.84 1.548 1.827 2.691 2.718"/><path d="M3 16a1 1 0 0 0-1 1v3a1 1 0 0 0 1 1c10 0 10-4 18-4a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1c-8 0-8 4-18 4"/><path d="M3 3h18a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-8.036"/>"#,
    ))
}

/// `diameter` – shape, circle, geometry, trigonometry, width, height, size, calculate
#[inline]
pub const fn diameter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "diameter",
        r#"<circle cx="19" cy="19" r="2"/><circle cx="5" cy="5" r="2"/><path d="M6.48 3.66a10 10 0 0 1 13.86 13.86"/><path d="m6.41 6.41 11.18 11.18"/><path d="M3.66 6.48a10 10 0 0 0 13.86 13.86"/>"#,
    ))
}

/// `diamond` – square, rectangle, oblique, rhombus, shape, suit, playing, cards
#[inline]
pub const fn diamond() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "diamond",
        r#"<path d="M2.7 10.3a2.41 2.41 0 0 0 0 3.41l7.59 7.59a2.41 2.41 0 0 0 3.41 0l7.59-7.59a2.41 2.41 0 0 0 0-3.41L13.7 2.71a2.41 2.41 0 0 0-3.41 0Z"/>"#,
    ))
}

/// `diamond-minus` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn diamond_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "diamond-minus",
        r#"<path d="M2.7 10.3a2.41 2.41 0 0 0 0 3.41l7.59 7.59a2.41 2.41 0 0 0 3.41 0l7.59-7.59a2.41 2.41 0 0 0 0-3.41L13.7 2.71a2.41 2.41 0 0 0-3.41 0z"/><path d="M8 12h8"/>"#,
    ))
}

/// `diamond-percent` – discount, sale, offer, deal, markdown, savings, reduction, rate
#[doc(alias = "percent_diamond")]
#[inline]
pub const fn diamond_percent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "diamond-percent",
        r#"<path d="M2.7 10.3a2.41 2.41 0 0 0 0 3.41l7.59 7.59a2.41 2.41 0 0 0 3.41 0l7.59-7.59a2.41 2.41 0 0 0 0-3.41L13.7 2.71a2.41 2.41 0 0 0-3.41 0Z"/><path d="M9.2 9.2h.01"/><path d="m14.5 9.5-5 5"/><path d="M14.7 14.8h.01"/>"#,
    ))
}

/// `diamond-plus` – plus, add, new, create, +, increase, increment, extra
#[inline]
pub const fn diamond_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "diamond-plus",
        r#"<path d="M12 8v8"/><path d="M2.7 10.3a2.41 2.41 0 0 0 0 3.41l7.59 7.59a2.41 2.41 0 0 0 3.41 0l7.59-7.59a2.41 2.41 0 0 0 0-3.41L13.7 2.71a2.41 2.41 0 0 0-3.41 0z"/><path d="M8 12h8"/>"#,
    ))
}

/// `dice-1` – dice, random, tabletop, 1, board, game
#[inline]
pub const fn dice_1() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dice-1",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><path d="M12 12h.01"/>"#,
    ))
}

/// `dice-2` – dice, random, tabletop, 2, board, game
#[inline]
pub const fn dice_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dice-2",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><path d="M15 9h.01"/><path d="M9 15h.01"/>"#,
    ))
}

/// `dice-3` – dice, random, tabletop, 3, board, game
#[inline]
pub const fn dice_3() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dice-3",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><path d="M16 8h.01"/><path d="M12 12h.01"/><path d="M8 16h.01"/>"#,
    ))
}

/// `dice-4` – dice, random, tabletop, 4, board, game
#[inline]
pub const fn dice_4() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dice-4",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><path d="M16 8h.01"/><path d="M8 8h.01"/><path d="M8 16h.01"/><path d="M16 16h.01"/>"#,
    ))
}

/// `dice-5` – dice, random, tabletop, 5, board, game
#[inline]
pub const fn dice_5() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dice-5",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><path d="M16 8h.01"/><path d="M8 8h.01"/><path d="M8 16h.01"/><path d="M16 16h.01"/><path d="M12 12h.01"/>"#,
    ))
}

/// `dice-6` – dice, random, tabletop, 6, board, game
#[inline]
pub const fn dice_6() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dice-6",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><path d="M16 8h.01"/><path d="M16 12h.01"/><path d="M16 16h.01"/><path d="M8 8h.01"/><path d="M8 12h.01"/><path d="M8 16h.01"/>"#,
    ))
}

/// `dices` – dice, random, tabletop, board, game
#[inline]
pub const fn dices() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dices",
        r#"<rect width="12" height="12" x="2" y="10" rx="2" ry="2"/><path d="m17.92 14 3.5-3.5a2.24 2.24 0 0 0 0-3l-5-4.92a2.24 2.24 0 0 0-3 0L10 6"/><path d="M6 18h.01"/><path d="M10 14h.01"/><path d="M15 6h.01"/><path d="M18 9h.01"/>"#,
    ))
}

/// `diff` – patch, difference, compare, plus, minus, plus-minus, math
#[inline]
pub const fn diff() -> Icon {
    Icon::Svg(SvgIcon::lucide("diff", r#"<path d="M12 3v14"/><path d="M5 10h14"/><path d="M5 21h14"/>"#))
}

/// `disc` – album, music, songs, format, cd, dvd, vinyl, sleeve
#[inline]
pub const fn disc() -> Icon {
    Icon::Svg(SvgIcon::lucide("disc", r#"<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="2"/>"#))
}

/// `disc-2` – album, music, songs, format, cd, dvd, vinyl, sleeve
#[inline]
pub const fn disc_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "disc-2",
        r#"<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="4"/><path d="M12 12h.01"/>"#,
    ))
}

/// `disc-3` – album, music, songs, format, cd, dvd, vinyl, sleeve
#[inline]
pub const fn disc_3() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "disc-3",
        r#"<circle cx="12" cy="12" r="10"/><path d="M6 12c0-1.7.7-3.2 1.8-4.2"/><circle cx="12" cy="12" r="2"/><path d="M18 12c0 1.7-.7 3.2-1.8 4.2"/>"#,
    ))
}

/// `disc-album` – album, music, songs, format, cd, dvd, vinyl, sleeve
#[inline]
pub const fn disc_album() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "disc-album",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><circle cx="12" cy="12" r="5"/><path d="M12 12h.01"/>"#,
    ))
}

/// `display-port` – socket, plug, slot, controller, connector, interface, console, signal
#[inline]
pub const fn display_port() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "display-port",
        r#"<path d="M2 12.167a2 2 0 0 0 .59 1.421"/><path d="m2.708 13.706 1.588 1.588"/><path d="M4.414 15.412a2 2 0 0 0 1.42.588"/><path d="M6 16h15a1 1 0 0 0 1-1V9a1 1 0 0 0-1-1H3a1 1 0 0 0-1 1v3"/><path d="M7 12h10"/>"#,
    ))
}

/// `divide` – calculate, math, division, operator, code, ÷, /
#[inline]
pub const fn divide() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "divide",
        r#"<circle cx="12" cy="6" r="1"/><line x1="5" x2="19" y1="12" y2="12"/><circle cx="12" cy="18" r="1"/>"#,
    ))
}

/// `dna` – gene, gmo, helix, heredity, chromosome, nucleic acid
#[inline]
pub const fn dna() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dna",
        r#"<path d="m10 16 1.5 1.5"/><path d="m14 8-1.5-1.5"/><path d="M15 2c-1.798 1.998-2.518 3.995-2.807 5.993"/><path d="m16.5 10.5 1 1"/><path d="m17 6-2.891-2.891"/><path d="M2 15c6.667-6 13.333 0 20-6"/><path d="m20 9 .891.891"/><path d="M3.109 14.109 4 15"/><path d="m6.5 12.5 1 1"/><path d="m7 18 2.891 2.891"/><path d="M9 22c1.798-1.998 2.518-3.995 2.807-5.993"/>"#,
    ))
}

/// `dna-off` – gene, gmo, helix, heredity, chromosome, nucleic acid, off, disable
#[inline]
pub const fn dna_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dna-off",
        r#"<path d="M15 2c-1.35 1.5-2.092 3-2.5 4.5L14 8"/><path d="m17 6-2.891-2.891"/><path d="M2 15c3.333-3 6.667-3 10-3"/><path d="m2 2 20 20"/><path d="m20 9 .891.891"/><path d="M22 9c-1.5 1.35-3 2.092-4.5 2.5l-1-1"/><path d="M3.109 14.109 4 15"/><path d="m6.5 12.5 1 1"/><path d="m7 18 2.891 2.891"/><path d="M9 22c1.35-1.5 2.092-3 2.5-4.5L10 16"/>"#,
    ))
}

/// `dock` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn dock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dock",
        r#"<path d="M2 8h20"/><rect width="20" height="16" x="2" y="4" rx="2"/><path d="M6 16h12"/>"#,
    ))
}

/// `dog` – animal, pet, puppy, hound, canine
#[inline]
pub const fn dog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dog",
        r#"<path d="M11.25 16.25h1.5L12 17z"/><path d="M16 14v.5"/><path d="M4.42 11.247A13.2 13.2 0 0 0 4 14.556C4 18.728 7.582 21 12 21s8-2.272 8-6.444a11.7 11.7 0 0 0-.493-3.309"/><path d="M8 14v.5"/><path d="M8.5 8.5c-.384 1.05-1.083 2.028-2.344 2.5-1.931.722-3.576-.297-3.656-1-.113-.994 1.177-6.53 4-7 1.923-.321 3.651.845 3.651 2.235A7.5 7.5 0 0 1 14 5.277c0-1.39 1.844-2.598 3.767-2.277 2.823.47 4.113 6.006 4 7-.08.703-1.725 1.722-3.656 1-1.261-.472-1.855-1.45-2.239-2.5"/>"#,
    ))
}

/// `doghouse` – kennel, pet, shelter, canine, puppy, backyard
#[inline]
pub const fn doghouse() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "doghouse",
        r#"<path d="m2 9.718 8.82-6.333a2 2 0 0 1 2.36 0L22 9.718"/><path d="m20 8.282-1.007 10.902A2 2 0 0 1 17 21H7a2 2 0 0 1-1.992-1.816L4 8.282"/><path d="M8.5 9.938a7 7 0 0 1 7 0"/><path d="M9 21v-5a3 3 0 0 1 6 0v5"/>"#,
    ))
}

/// `dollar-sign` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn dollar_sign() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dollar-sign",
        r#"<path d="M12 3v18"/><path d="M17 5H9.5a1 1 0 0 0 0 7h5a1 1 0 0 1 0 7H6"/>"#,
    ))
}

/// `dome` – roof, cupola, rotunda, shelter, building, architecture, structure, church
#[inline]
pub const fn dome() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dome",
        r#"<path d="M10 21v-3a2 2 0 0 1 4 0v3"/><path d="M12 2v2"/><path d="M18 12v9"/><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-6a1 1 0 0 1 1-1h18a1 1 0 0 1 1 1z"/><path d="M4 12a8 8 0 0 1 16 0"/><path d="M6 12v9"/>"#,
    ))
}

/// `donut` – doughnut, sprinkles, topping, fast food, junk food, snack, treat, sweet
#[inline]
pub const fn donut() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "donut",
        r#"<path d="M20.5 10a2.5 2.5 0 0 1-2.4-3H18a2.95 2.95 0 0 1-2.6-4.4 10 10 0 1 0 6.3 7.1c-.3.2-.8.3-1.2.3"/><circle cx="12" cy="12" r="3"/>"#,
    ))
}

/// `door-closed` – entrance, entry, exit, ingress, egress, gate, gateway, emergency exit
#[inline]
pub const fn door_closed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "door-closed",
        r#"<path d="M19 21V5a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v16"/><path d="M2 21h20"/><path d="M9 12h.01"/>"#,
    ))
}

/// `door-closed-cog` – entrance, entry, exit, ingress, egress, gate, gateway, emergency exit
#[inline]
pub const fn door_closed_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "door-closed-cog",
        r#"<path d="m14.305 19.53.923-.382"/><path d="m15.229 16.852-.924-.383"/><path d="m16.852 15.228-.383-.923"/><path d="m16.852 20.773-.383.924"/><path d="M19 10.35V5a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v16"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.697-.382-.924"/><path d="M2 21h8.58"/><path d="m20.773 16.852.922-.383"/><path d="m20.773 19.148.922.383"/><path d="M9 12h.01"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `door-closed-locked` – entrance, entry, exit, ingress, egress, gate, gateway, emergency exit
#[inline]
pub const fn door_closed_locked() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "door-closed-locked",
        r#"<path d="M19 8V5a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v16"/><path d="M2 21h8"/><path d="M20 16v-2a2 2 0 0 0-4 0v2"/><path d="M9 12h.01"/><rect x="14" y="16" width="8" height="5" rx="1"/>"#,
    ))
}

/// `door-closed-package` – delivery, parcel, doorstep, shipping, drop-off, courier
#[inline]
pub const fn door_closed_package() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "door-closed-package",
        r#"<path d="M18 13v3"/><path d="M19 9V5a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v16"/><path d="M2 21h8"/><path d="M9 12h.01"/><rect x="14" y="13" width="8" height="8" rx="1"/>"#,
    ))
}

/// `door-open` – entrance, entry, exit, ingress, egress, gate, gateway, emergency exit
#[inline]
pub const fn door_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "door-open",
        r#"<path d="M10 21H2"/><path d="M10 3H7a2 2 0 0 0-2 2v16"/><path d="M14 12h.01"/><path d="M19 21V5a2 2 0 0 0-1.675-1.974l-6.163-1.013A1 1 0 0 0 10 3v18a1 1 0 0 0 1.124.992z"/><path d="M22 21h-3"/>"#,
    ))
}

/// `door-stairwell` – staircase, stairway, stairs, steps, ladder, transition, access, structure
#[inline]
pub const fn door_stairwell() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "door-stairwell",
        r#"<path d="M12 17v-3a1 1 0 0 1 1-1h6"/><path d="M19 17h-9a1 1 0 0 0-1 1v3"/><path d="M19 21V5a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v16"/><path d="M19 9h-3a1 1 0 0 0-1 1v3"/><path d="M22 21H2"/>"#,
    ))
}

/// `dot` – interpunct, interpoint, middot, step, punctuation, period, full stop, end
#[inline]
pub const fn dot() -> Icon {
    Icon::Svg(SvgIcon::lucide("dot", r#"<circle cx="12" cy="12" r="1"/>"#))
}

/// `download` – import, export, save, pull, install, installation
#[inline]
pub const fn download() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "download",
        r#"<path d="M12 15V3"/><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5"/>"#,
    ))
}

/// `drafting-compass` – geometry, trigonometry, radius, diameter, circumference, calculate, measure, arc
#[inline]
pub const fn drafting_compass() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "drafting-compass",
        r#"<path d="m12.99 6.74 1.93 3.44"/><path d="M19.136 12a10 10 0 0 1-14.271 0"/><path d="m21 21-2.16-3.84"/><path d="m3 21 8.02-14.26"/><circle cx="12" cy="5" r="2"/>"#,
    ))
}

/// `drama` – drama, masks, theater, theatre, entertainment, show
#[inline]
pub const fn drama() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "drama",
        r#"<path d="M10 11h.01"/><path d="M14 6h.01"/><path d="M18 6h.01"/><path d="M6.5 13.1h.01"/><path d="M22 5c0 9-4 12-6 12s-6-3-6-12q0-3 6-3c6 0 6 1 6 3"/><path d="M17.4 9.9c-.8.8-2 .8-2.8 0"/><path d="M10.1 7.1C9 7.2 7.7 7.7 6 8.6c-3.5 2-4.7 3.9-3.7 5.6 4.5 7.8 9.5 8.4 11.2 7.4.9-.5 1.9-2.1 1.9-4.7"/><path d="M9.1 16.5c.3-1.1 1.4-1.7 2.4-1.4"/>"#,
    ))
}

/// `drill` – power, bit, head, hole, diy, toolbox, build, construction
#[inline]
pub const fn drill() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "drill",
        r#"<path d="M10 18a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H5a3 3 0 0 1-3-3 1 1 0 0 1 1-1z"/><path d="M13 10H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1l-.81 3.242a1 1 0 0 1-.97.758H8"/><path d="M14 4h3a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-3"/><path d="M18 6h4"/><path d="m5 10-2 8"/><path d="m7 18 2-8"/>"#,
    ))
}

/// `drone` – quadcopter, uav, aerial, flight, flying, technology, airborne, robotics
#[inline]
pub const fn drone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "drone",
        r#"<path d="M10 10 7 7"/><path d="m10 14-3 3"/><path d="m14 10 3-3"/><path d="m14 14 3 3"/><path d="M14.205 4.139a4 4 0 1 1 5.439 5.863"/><path d="M19.637 14a4 4 0 1 1-5.432 5.868"/><path d="M4.367 10a4 4 0 1 1 5.438-5.862"/><path d="M9.795 19.862a4 4 0 1 1-5.429-5.873"/><rect x="10" y="8" width="4" height="8" rx="1"/>"#,
    ))
}

/// `droplet` – water, weather, liquid, fluid, wet, moisture, damp, bead
#[inline]
pub const fn droplet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "droplet",
        r#"<path d="M12 22a7 7 0 0 0 7-7c0-2-1-3.9-3-5.5s-3.5-4-4-6.5c-.5 2.5-2 4.9-4 6.5S5 13 5 15a7 7 0 0 0 7 7"/>"#,
    ))
}

/// `droplet-off` – water, weather, liquid, fluid, wet, moisture, damp, bead
#[inline]
pub const fn droplet_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "droplet-off",
        r#"<path d="M18.715 13.186C18.29 11.858 17.384 10.607 16 9.5c-2-1.6-3.5-4-4-6.5a10.7 10.7 0 0 1-.884 2.586"/><path d="m2 2 20 20"/><path d="M8.795 8.797A11 11 0 0 1 8 9.5C6 11.1 5 13 5 15a7 7 0 0 0 13.222 3.208"/>"#,
    ))
}

/// `droplets` – water, weather, liquid, fluid, wet, moisture, damp, bead
#[inline]
pub const fn droplets() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "droplets",
        r#"<path d="M7 16.3c2.2 0 4-1.83 4-4.05 0-1.16-.57-2.26-1.71-3.19S7.29 6.75 7 5.3c-.29 1.45-1.14 2.84-2.29 3.76S3 11.1 3 12.25c0 2.22 1.8 4.05 4 4.05"/><path d="M12.56 6.6A11 11 0 0 0 14 3.02c.5 2.5 2 4.9 4 6.5s3 3.5 3 5.5a6.98 6.98 0 0 1-11.91 4.97"/>"#,
    ))
}

/// `drum` – drummer, kit, sticks, instrument, beat, bang, bass, backing track
#[inline]
pub const fn drum() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "drum",
        r#"<path d="m2 2 8 8"/><path d="m22 2-8 8"/><ellipse cx="12" cy="9" rx="10" ry="5"/><path d="M7 13.4v7.9"/><path d="M12 14v8"/><path d="M17 13.4v7.9"/><path d="M2 9v8a10 5 0 0 0 20 0V9"/>"#,
    ))
}

/// `drumstick` – food, chicken, meat
#[inline]
pub const fn drumstick() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "drumstick",
        r#"<path d="M15.4 15.63a7.875 6 135 1 1 6.23-6.23 4.5 3.43 135 0 0-6.23 6.23"/><path d="m8.29 12.71-2.6 2.6a2.5 2.5 0 1 0-1.65 4.65A2.5 2.5 0 1 0 8.7 18.3l2.59-2.59"/>"#,
    ))
}

/// `dumbbell` – barbell, weight, workout, gym
#[inline]
pub const fn dumbbell() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "dumbbell",
        r#"<path d="M17.596 12.768a2 2 0 1 0 2.829-2.829l-1.768-1.767a2 2 0 0 0 2.828-2.829l-2.828-2.828a2 2 0 0 0-2.829 2.828l-1.767-1.768a2 2 0 1 0-2.829 2.829z"/><path d="m2.5 21.5 1.4-1.4"/><path d="m20.1 3.9 1.4-1.4"/><path d="M5.343 21.485a2 2 0 1 0 2.829-2.828l1.767 1.768a2 2 0 1 0 2.829-2.829l-6.364-6.364a2 2 0 1 0-2.829 2.829l1.768 1.767a2 2 0 0 0-2.828 2.829z"/><path d="m9.6 14.4 4.8-4.8"/>"#,
    ))
}

/// `ear` – hearing, noise, audio, accessibility
#[inline]
pub const fn ear() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ear",
        r#"<path d="M6 8.5a6.5 6.5 0 1 1 13 0c0 6-6 6-6 10a3.5 3.5 0 1 1-7 0"/><path d="M15 8.5a2.5 2.5 0 0 0-5 0v1a2 2 0 1 1 0 4"/>"#,
    ))
}

/// `ear-off` – hearing, noise, audio, accessibility, off, disable, hide, restricted
#[inline]
pub const fn ear_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ear-off",
        r#"<path d="M6 18.5a3.5 3.5 0 1 0 7 0c0-1.57.92-2.52 2.04-3.46"/><path d="M6 8.5c0-.75.13-1.47.36-2.14"/><path d="M8.8 3.15A6.5 6.5 0 0 1 19 8.5c0 1.63-.44 2.81-1.09 3.76"/><path d="M12.5 6A2.5 2.5 0 0 1 15 8.5M10 13a2 2 0 0 0 1.82-1.18"/><line x1="2" x2="22" y1="2" y2="22"/>"#,
    ))
}

/// `earbuds` – earphones, audio, sound, bluetooth, wireless, music, noise cancelling, acoustics
#[inline]
pub const fn earbuds() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "earbuds",
        r#"<path d="M18 3a4 4 90 0 0-4 4v12a2 2 90 0 0 4 0v-8a5 5 90 0 0 3.75-1.693 1 1 90 0 0 .25-.661V5.354a1 1 90 0 0-.25-.661A5 5 90 0 0 18 3"/><path d="M6 3a4 4 0 0 1 4 4v12a2 2 0 0 1-4 0v-8a5 5 0 0 1-3.75-1.693A1 1 0 0 1 2 8.646V5.354a1 1 0 0 1 .25-.661A5 5 0 0 1 6 3"/>"#,
    ))
}

/// `earbuds-off` – earphones, audio, sound, bluetooth, wireless, music, noise cancelling, acoustics
#[inline]
pub const fn earbuds_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "earbuds-off",
        r#"<path d="M10 10v9a2 2 0 0 1-4 0v-8a5 5 0 0 1-3.75-1.693A1 1 0 0 1 2 8.646V5.354a1 1 0 0 1 .25-.661 5 5 0 0 1 1.359-1.084"/><path d="M14 14v5a2 2 90 0 0 4 0v-1"/><path d="M18 12.343V11a5 5 90 0 0 3.75-1.693 1 1 90 0 0 .25-.661V5.354a1 1 90 0 0-.25-.661A5 5 90 0 0 18 3a4 4 90 0 0-4 4v1.343"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `earth` – world, browser, language, translate, globe, www, http, https
#[doc(alias = "globe_2")]
#[inline]
pub const fn earth() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "earth",
        r#"<path d="M21.54 15H17a2 2 0 0 0-2 2v4.54"/><path d="M7 3.34V5a3 3 0 0 0 3 3 2 2 0 0 1 2 2c0 1.1.9 2 2 2a2 2 0 0 0 2-2c0-1.1.9-2 2-2h3.17"/><path d="M11 21.95V18a2 2 0 0 0-2-2 2 2 0 0 1-2-2v-1a2 2 0 0 0-2-2H2.05"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `earth-lock` – world, browser, language, translate, globe, www, http, https
#[inline]
pub const fn earth_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "earth-lock",
        r#"<path d="M7 3.34V5a3 3 0 0 0 3 3"/><path d="M11 21.95V18a2 2 0 0 0-2-2 2 2 0 0 1-2-2v-1a2 2 0 0 0-2-2H2.05"/><path d="M21.54 15H17a2 2 0 0 0-2 2v4.54"/><path d="M12 2a10 10 0 1 0 9.54 13"/><path d="M20 6V4a2 2 0 1 0-4 0v2"/><rect width="8" height="5" x="14" y="6" rx="1"/>"#,
    ))
}

/// `eclipse` – lunar, solar, crescent moon, sun, earth, day, night, planet
#[inline]
pub const fn eclipse() -> Icon {
    Icon::Svg(SvgIcon::lucide("eclipse", r#"<circle cx="12" cy="12" r="10"/><path d="M12 2a7 7 0 1 0 10 10"/>"#))
}

/// `egg` – bird, chicken, nest, hatch, shell, incubate, soft boiled, hard
#[inline]
pub const fn egg() -> Icon {
    Icon::Svg(SvgIcon::lucide("egg", r#"<path d="M12 2C8 2 4 8 4 14a8 8 0 0 0 16 0c0-6-4-12-8-12"/>"#))
}

/// `egg-fried` – food, breakfast
#[inline]
pub const fn egg_fried() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "egg-fried",
        r#"<circle cx="11.5" cy="12.5" r="3.5"/><path d="M3 8c0-3.5 2.5-6 6.5-6 5 0 4.83 3 7.5 5s5 2 5 6c0 4.5-2.5 6.5-7 6.5-2.5 0-2.5 2.5-6 2.5s-7-2-7-5.5c0-3 1.5-3 1.5-5C3.5 10 3 9 3 8"/>"#,
    ))
}

/// `egg-off` – bird, chicken, nest, hatch, shell, incubate, soft boiled, hard
#[inline]
pub const fn egg_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "egg-off",
        r#"<path d="m2 2 20 20"/><path d="M20 14.347V14c0-6-4-12-8-12-1.078 0-2.157.436-3.157 1.19"/><path d="M6.206 6.21C4.871 8.4 4 11.2 4 14a8 8 0 0 0 14.568 4.568"/>"#,
    ))
}

/// `eighth-note` – audio, music, sound, note, quaver
#[doc(alias = "music_2")]
#[inline]
pub const fn eighth_note() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "eighth-note",
        r#"<path d="m19 6-5.2-3.9a.5.5 0 0 0-.8.4V18"/><circle cx="9" cy="18" r="4"/>"#,
    ))
}

/// `eighth-notes` – audio, music, sound, notes, quavers
#[doc(alias = "music")]
#[inline]
pub const fn eighth_notes() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "eighth-notes",
        r#"<path d="M21 16V3a1 1 0 0 0-1.28-.96l-10 2.917a1 1 0 0 0-.72.96V19"/><circle cx="18" cy="16" r="3"/><circle cx="6" cy="19" r="3"/>"#,
    ))
}

/// `eject` – disc, drive, dvd, blu-ray, cd, media, optical, optical drive
#[inline]
pub const fn eject() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "eject",
        r#"<path d="M4 13a1 1 0 0 1-.72-1.695l7.257-7.668a2 2 0 0 1 2.926 0l7.256 7.668A1 1 0 0 1 20 13z"/><rect x="3" y="17" width="18" height="4" rx="1"/>"#,
    ))
}

/// `elevator` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn elevator() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "elevator",
        r#"<path d="m18 10 2-2 2 2"/><path d="m18 14 2 2 2-2"/><path d="M2 19h14"/><path d="M4 19V7a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v12"/><path d="M9 5v14"/>"#,
    ))
}

/// `ellipse` – shape, geometry, rounded, smooth, outline, form, boundary, curve
#[inline]
pub const fn ellipse() -> Icon {
    Icon::Svg(SvgIcon::lucide("ellipse", r#"<ellipse cx="12" cy="12" rx="10" ry="6"/>"#))
}

/// `ellipsis` – et cetera, etc, loader, loading, progress, pending, throbber, menu
#[doc(alias = "more_horizontal")]
#[inline]
pub const fn ellipsis() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ellipsis",
        r#"<circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/>"#,
    ))
}

/// `ellipsis-vertical` – menu, options, spread, more, further, extra, overflow, dots
#[doc(alias = "more_vertical")]
#[inline]
pub const fn ellipsis_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ellipsis-vertical",
        r#"<circle cx="12" cy="12" r="1"/><circle cx="12" cy="5" r="1"/><circle cx="12" cy="19" r="1"/>"#,
    ))
}

/// `emirati-dirham` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn emirati_dirham() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "emirati-dirham",
        r#"<path d="M11 4a8 8 0 0 1 0 16H6.406A.4.4 0 0 1 6 19.594V4.406A.4.4 0 0 1 6.406 4z"/><path d="M4 10h17"/><path d="M4 14h17"/>"#,
    ))
}

/// `engine` – vehicle, power, energy, drive, repair, car, motor, mechanical
#[inline]
pub const fn engine() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "engine",
        r#"<path d="M10 3h6"/><path d="M13 3v4"/><path d="M2 10v6"/><path d="M2 13h4"/><path d="M6 16a2 2 0 0 0 2 2h1a2 2 0 0 1 1.6.8l.3.4a2 2 0 0 0 1.6.8h2.264a2 2 0 0 0 1.789-1.106l1.67-3.341a1 1 0 0 1 .895-.553H21a1 1 0 0 0 1-1v-4a1 1 0 0 0-1-1h-3.5a1 1 0 0 1-.8-.4l-.9-1.2A1 1 0 0 0 15 7h-4a1 1 0 0 0-.8.4l-.9 1.2a1 1 0 0 1-.8.4H7a1 1 0 0 0-1 1z"/>"#,
    ))
}

/// `equal` – calculate, math, operator, assignment, code, =
#[inline]
pub const fn equal() -> Icon {
    Icon::Svg(SvgIcon::lucide("equal", r#"<line x1="5" x2="19" y1="9" y2="9"/><line x1="5" x2="19" y1="15" y2="15"/>"#))
}

/// `equal-approximately` – calculate, math, operator, assignment, code, =, about
#[inline]
pub const fn equal_approximately() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "equal-approximately",
        r#"<path d="M5 15a6.5 6.5 0 0 1 7 0 6.5 6.5 0 0 0 7 0"/><path d="M5 9a6.5 6.5 0 0 1 7 0 6.5 6.5 0 0 0 7 0"/>"#,
    ))
}

/// `equal-approximately-not` – calculate, math, operator, assignment, code, =, about, not
#[inline]
pub const fn equal_approximately_not() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "equal-approximately-not",
        r#"<path d="M5 15a6.5 6.5 0 0 1 7 0 6.5 6.5 0 0 0 7 0"/><path d="M5 9a6.5 6.5 0 0 1 7 0 6.5 6.5 0 0 0 7 0"/><line x1="19" x2="5" y1="5" y2="19"/>"#,
    ))
}

/// `equal-not` – calculate, math, operator, assignment, code, =, off, ≠
#[inline]
pub const fn equal_not() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "equal-not",
        r#"<line x1="5" x2="19" y1="9" y2="9"/><line x1="5" x2="19" y1="15" y2="15"/><line x1="19" x2="5" y1="5" y2="19"/>"#,
    ))
}

/// `eraser` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn eraser() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "eraser",
        r#"<path d="M21 21H8a2 2 0 0 1-1.42-.587l-3.994-3.999a2 2 0 0 1 0-2.828l10-10a2 2 0 0 1 2.829 0l5.999 6a2 2 0 0 1 0 2.828L12.834 21"/><path d="m5.082 11.09 8.828 8.828"/>"#,
    ))
}

/// `ethernet-port` – internet, network, connection, cable, lan, port, router, switch
#[inline]
pub const fn ethernet_port() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ethernet-port",
        r#"<path d="M10 8v1"/><path d="M14 8v1"/><path d="M18 8v1"/><path d="M19 17a2 2 0 0 0-1.765 1.059l-.47.882A2 2 0 0 1 15 20H9a2 2 0 0 1-1.765-1.059l-.47-.882A2 2 0 0 0 5 17H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2z"/><path d="M6 8v1"/>"#,
    ))
}

/// `euro` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn euro() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "euro",
        r#"<path d="M4 10h12"/><path d="M4 14h9"/><path d="M19 6a7.7 7.7 0 0 0-5.2-2A7.9 7.9 0 0 0 6 12c0 4.4 3.5 8 7.8 8 2 0 3.8-.8 5.2-2"/>"#,
    ))
}

/// `ev-charger` – electric, charger, station, vehicle, fast, plug, ev, power
#[inline]
pub const fn ev_charger() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ev-charger",
        r#"<path d="M14 13h2a2 2 0 0 1 2 2v2a2 2 0 0 0 4 0v-6.998a2 2 0 0 0-.59-1.42L18 5"/><path d="M14 21V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v16"/><path d="M2 21h13"/><path d="M3 7h11"/><path d="m9 11-2 3h3l-2 3"/>"#,
    ))
}

/// `exclamation-mark` – alert, warning, danger, caution, notice, error, risk, concern
#[inline]
pub const fn exclamation_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide("exclamation-mark", r#"<path d="M12 15V4"/><path d="M12 20h.01"/>"#))
}

/// `expand` – expand, unfold, scale, fullscreen, maximize, minimize, contract
#[inline]
pub const fn expand() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "expand",
        r#"<path d="m15 15 6 6"/><path d="m15 9 6-6"/><path d="M21 16v5h-5"/><path d="M21 8V3h-5"/><path d="M3 16v5h5"/><path d="m3 21 6-6"/><path d="M3 8V3h5"/><path d="M9 9 3 3"/>"#,
    ))
}

/// `external-link` – outbound, open, share, redirect
#[inline]
pub const fn external_link() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "external-link",
        r#"<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>"#,
    ))
}

/// `eye` – view, watch, see, show, expose, reveal, display, visible
#[inline]
pub const fn eye() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "eye",
        r#"<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/>"#,
    ))
}

/// `eye-closed` – view, watch, see, show, expose, reveal, display, visible
#[inline]
pub const fn eye_closed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "eye-closed",
        r#"<path d="m15 18-.722-3.25"/><path d="M2 8a10.645 10.645 0 0 0 20 0"/><path d="m20 15-1.726-2.05"/><path d="m4 15 1.726-2.05"/><path d="m9 18 .722-3.25"/>"#,
    ))
}

/// `eye-dashed` – view, watch, see, show, expose, reveal, display, visible
#[inline]
pub const fn eye_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "eye-dashed",
        r#"<path d="M13.054 18.946a11 11 0 0 1-2.11 0"/><path d="M13.054 5.054a11 11 0 0 0-2.11-.001"/><path d="M17.072 6.274a11 11 0 0 1 1.753 1.173"/><path d="M18.825 16.552a11 11 0 0 1-1.753 1.174"/><path d="M2.514 13.303a11 11 0 0 1-.452-.954 1 1 0 0 1 0-.697 11 11 0 0 1 .45-.955"/><path d="M21.485 10.697a11 11 0 0 1 .453.955 1 1 0 0 1 0 .697 11 11 0 0 1-.453.954"/><path d="M5.173 7.448a11 11 0 0 1 1.753-1.174"/><path d="M6.926 17.726a11 11 0 0 1-1.753-1.174"/><circle cx="12" cy="12" r="3"/>"#,
    ))
}

/// `eye-off` – view, watch, see, show, expose, reveal, display, visible
#[inline]
pub const fn eye_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "eye-off",
        r#"<path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.8 10.8 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `face-angry` – emoji, emotion, mood, feeling, expression, reaction, anger, rage
#[doc(alias = "angry")]
#[inline]
pub const fn face_angry() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "face-angry",
        r#"<path d="M15 12v-1.584"/><path d="M17 10a5 5 0 0 0-3 1"/><path d="M7 10a5 5 0 0 1 3 1"/><path d="M9 12v-1.584"/><path d="M9 17a5 5 0 0 1 6.001 0"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `face-expressionless` – emoji, emotion, mood, feeling, expression, reaction, nuisance, annoyed
#[doc(alias = "annoyed")]
#[inline]
pub const fn face_expressionless() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "face-expressionless",
        r#"<path d="M14 10h2"/><path d="M8 10h2"/><path d="M8 16h8"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `face-grinning` – emoji, emotion, mood, feeling, expression, reaction, happy, happiness
#[doc(alias = "laugh")]
#[inline]
pub const fn face_grinning() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "face-grinning",
        r#"<path d="M15 10V9"/><path d="M7.084 14.302a5.12 5.12 0 0 0 9.833 0 .24.24 0 0 0-.235-.302H7.32a.24.24 0 0 0-.235.302"/><path d="M9 10V9"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `face-neutral` – emoji, emotion, mood, feeling, expression, reaction, neutral, meh
#[doc(alias = "meh")]
#[inline]
pub const fn face_neutral() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "face-neutral",
        r#"<path d="M15 10V9"/><path d="M8 16h8"/><path d="M9 10V9"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `face-slightly-frowning` – emoji, emotion, mood, feeling, expression, reaction, bad, sadness
#[doc(alias = "frown")]
#[inline]
pub const fn face_slightly_frowning() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "face-slightly-frowning",
        r#"<path d="M15 10V9"/><path d="M9 10V9"/><path d="M9 16a5 5 0 0 1 6 0"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `face-slightly-smiling` – emoji, emotion, mood, feeling, expression, reaction, smile, happy
#[doc(alias = "smile")]
#[inline]
pub const fn face_slightly_smiling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "face-slightly-smiling",
        r#"<path d="M15 10V9"/><path d="M16.472 15a6 6 0 0 1-8.943 0"/><path d="M9 10V9"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `face-slightly-smiling-plus` – emoji, emotion, mood, feeling, expression, reaction, smile, happy
#[doc(alias = "smile_plus")]
#[inline]
pub const fn face_slightly_smiling_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "face-slightly-smiling-plus",
        r#"<path d="M13.267 2.08a10 10 0 1 0 8.653 8.653"/><path d="M15 10V9"/><path d="M16 5h6"/><path d="M16.472 15a6 6 0 0 1-8.943 0"/><path d="M19 2v6"/><path d="M9 10V9"/>"#,
    ))
}

/// `factory` – building, business, energy, industry, manufacture, sector
#[inline]
pub const fn factory() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "factory",
        r#"<path d="M12 16h.01"/><path d="M16 16h.01"/><path d="M3 19a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V8.5a.5.5 0 0 0-.769-.422l-4.462 2.844A.5.5 0 0 1 15 10.5v-2a.5.5 0 0 0-.769-.422L9.77 10.922A.5.5 0 0 1 9 10.5V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z"/><path d="M8 16h.01"/>"#,
    ))
}

/// `fan` – air, cooler, ventilation, ventilator, blower
#[inline]
pub const fn fan() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fan",
        r#"<path d="M10.827 16.379a6.082 6.082 0 0 1-8.618-7.002l5.412 1.45a6.082 6.082 0 0 1 7.002-8.618l-1.45 5.412a6.082 6.082 0 0 1 8.618 7.002l-5.412-1.45a6.082 6.082 0 0 1-7.002 8.618z"/><path d="M12 12v.01"/>"#,
    ))
}

/// `fast-forward` – music
#[inline]
pub const fn fast_forward() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fast-forward",
        r#"<path d="M12 6a2 2 0 0 1 3.414-1.414l6 6a2 2 0 0 1 0 2.828l-6 6A2 2 0 0 1 12 18z"/><path d="M2 6a2 2 0 0 1 3.414-1.414l6 6a2 2 0 0 1 0 2.828l-6 6A2 2 0 0 1 2 18z"/>"#,
    ))
}

/// `faucet` – tap, spigot, water, drinking, fresh, source, pipes, plumbing
#[inline]
pub const fn faucet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "faucet",
        r#"<path d="M10.083 5.428 5.57 4.083a2 2 0 1 0 .001 3.834l4.512-1.345"/><path d="M12 8v3"/><path d="m13.917 5.428 4.511-1.345a2 2 0 1 1 0 3.834l-4.51-1.345"/><path d="M18 17v-4.006"/><path d="M22 11v8"/><path d="M22 12h-3a1 1 0 0 0-1 .994h-2.539a4 4 0 0 0-6.915-.012L7 13a5 5 0 0 0-5 5v1a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1v-1a1 1 0 0 1 .995-1l1.552.018a4 4 0 0 0 6.907 0L18 17a1 1 0 0 0 1 1h3"/><circle cx="12" cy="6" r="2"/>"#,
    ))
}

/// `feather` – quill, plume, writing, author, literature, poetry, manuscript, bird
#[inline]
pub const fn feather() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "feather",
        r#"<path d="M14.086 18.412A2 2 0 0 1 12.67 19H5v-7.672a2 2 0 0 1 .586-1.414L11.75 3.75a6 6 0 1 1 8.49 8.49z"/><path d="M16 8 2 22"/><path d="M17.488 15H9"/>"#,
    ))
}

/// `fence` – picket, panels, woodwork, diy, materials, suburban, garden, property
#[inline]
pub const fn fence() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fence",
        r#"<path d="M4 3 2 5v15c0 .6.4 1 1 1h2c.6 0 1-.4 1-1V5Z"/><path d="M6 8h4"/><path d="M6 18h4"/><path d="m12 3-2 2v15c0 .6.4 1 1 1h2c.6 0 1-.4 1-1V5Z"/><path d="M14 8h4"/><path d="M14 18h4"/><path d="m20 3-2 2v15c0 .6.4 1 1 1h2c.6 0 1-.4 1-1V5Z"/>"#,
    ))
}

/// `ferris-wheel` – big wheel, daisy wheel, observation, attraction, entertainment, amusement park, theme park, funfair
#[inline]
pub const fn ferris_wheel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ferris-wheel",
        r#"<circle cx="12" cy="12" r="2"/><path d="M12 2v4"/><path d="m6.8 15-3.5 2"/><path d="m20.7 7-3.5 2"/><path d="M6.8 9 3.3 7"/><path d="m20.7 17-3.5-2"/><path d="m9 22 3-8 3 8"/><path d="M8 22h8"/><path d="M18 18.7a9 9 0 1 0-12 0"/>"#,
    ))
}

/// `file` – document
#[inline]
pub const fn file() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/>"#,
    ))
}

/// `file-archive` – document, zip, package, archive
#[inline]
pub const fn file_archive() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-archive",
        r#"<path d="M13.659 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v11.5"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 12v-1"/><path d="M8 18v-2"/><path d="M8 7V6"/><circle cx="8" cy="20" r="2"/>"#,
    ))
}

/// `file-axis-3d` – document, gizmo, coordinates, model, 3d, axis
#[doc(alias = "file_axis_3_d")]
#[inline]
pub const fn file_axis_3d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-axis-3d",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m8 18 4-4"/><path d="M8 10v8h8"/>"#,
    ))
}

/// `file-badge` – document, award, achievement, badge, rosette, prize, winner
#[doc(alias = "file_badge_2")]
#[inline]
pub const fn file_badge() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-badge",
        r#"<path d="M13 22h5a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v3.3"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m7.69 16.479 1.29 4.88a.5.5 0 0 1-.698.591l-1.843-.849a1 1 0 0 0-.879.001l-1.846.85a.5.5 0 0 1-.692-.593l1.29-4.88"/><circle cx="6" cy="14" r="3"/>"#,
    ))
}

/// `file-box` – document, page, sheet, cube, box, 3d, model, asset
#[inline]
pub const fn file_box() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-box",
        r#"<path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M14.692 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v3.804"/><path d="M2.264 13.752 7 16.5l4.737-2.748"/><path d="M2.995 13.014A2 2 0 0 0 2 14.744v3.516a2 2 0 0 0 .996 1.73l3 1.74a2 2 0 0 0 2.008 0l3-1.74A2 2 0 0 0 12 18.26v-3.517a2 2 0 0 0-.995-1.73l-3-1.742a2 2 0 0 0-1.892-.064z"/><path d="M7 16.5V22"/>"#,
    ))
}

/// `file-braces` – document, json, code, token, curly brackets, curly braces, data, {
#[doc(alias = "file_json")]
#[inline]
pub const fn file_braces() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-braces",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10 12a1 1 0 0 0-1 1v1a1 1 0 0 1-1 1 1 1 0 0 1 1 1v1a1 1 0 0 0 1 1"/><path d="M14 18a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1 1 1 0 0 1-1-1v-1a1 1 0 0 0-1-1"/>"#,
    ))
}

/// `file-braces-corner` – document, json, code, token, curly brackets, curly braces, data, {
#[doc(alias = "file_json_2")]
#[inline]
pub const fn file_braces_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-braces-corner",
        r#"<path d="M14 22h4a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v6"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M5 14a1 1 0 0 0-1 1v2a1 1 0 0 1-1 1 1 1 0 0 1 1 1v2a1 1 0 0 0 1 1"/><path d="M9 22a1 1 0 0 0 1-1v-2a1 1 0 0 1 1-1 1 1 0 0 1-1-1v-2a1 1 0 0 0-1-1"/>"#,
    ))
}

/// `file-chart-column` – document, diagram, graph, visualization, data, analytics, analysis, statistics
#[doc(alias = "file_bar_chart_2")]
#[inline]
pub const fn file_chart_column() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-chart-column",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 18v-1"/><path d="M12 18v-6"/><path d="M16 18v-3"/>"#,
    ))
}

/// `file-chart-column-increasing` – document, diagram, graph, visualization, data, analytics, analysis, statistics
#[doc(alias = "file_bar_chart")]
#[inline]
pub const fn file_chart_column_increasing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-chart-column-increasing",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 18v-2"/><path d="M12 18v-4"/><path d="M16 18v-6"/>"#,
    ))
}

/// `file-chart-line` – document, diagram, graph, visualization, data, analytics, analysis, statistics
#[doc(alias = "file_line_chart")]
#[inline]
pub const fn file_chart_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-chart-line",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m16 13-3.5 3.5-2-2L8 17"/>"#,
    ))
}

/// `file-chart-pie` – document, diagram, graph, visualization, data, analytics, analysis, statistics
#[doc(alias = "file_pie_chart")]
#[inline]
pub const fn file_chart_pie() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-chart-pie",
        r#"<path d="M15.941 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.704l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v3.512"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M4.017 11.512a6 6 0 1 0 8.466 8.475"/><path d="M9 16a1 1 0 0 1-1-1v-4c0-.552.45-1.008.995-.917a6 6 0 0 1 4.922 4.922c.091.544-.365.995-.917.995z"/>"#,
    ))
}

/// `file-check` – document, checkmark, done, completed, finished, successful, confirmed, verified
#[inline]
pub const fn file_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-check",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m9 15 2 2 4-4"/>"#,
    ))
}

/// `file-check-corner` – document, checkmark, done, completed, finished, successful, confirmed, verified
#[doc(alias = "file_check_2")]
#[inline]
pub const fn file_check_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-check-corner",
        r#"<path d="M10.5 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v6"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m14 20 2 2 4-4"/>"#,
    ))
}

/// `file-clock` – document, clock, time, hour, minute, second, timestamp, timer
#[inline]
pub const fn file_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-clock",
        r#"<path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M14.5 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v4.512"/><path d="M7 15.5v1.7l1 .625"/><circle cx="7" cy="17" r="5"/>"#,
    ))
}

/// `file-code` – document, coding, programming, development, developer, dev, script, gist
#[inline]
pub const fn file_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-code",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10 12.5 8 15l2 2.5"/><path d="m14 12.5 2 2.5-2 2.5"/>"#,
    ))
}

/// `file-code-corner` – document, coding, programming, development, developer, dev, script, gist
#[doc(alias = "file_code_2")]
#[inline]
pub const fn file_code_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-code-corner",
        r#"<path d="M4 12.15V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-3.35"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m5 16-3 3 3 3"/><path d="m9 22 3-3-3-3"/>"#,
    ))
}

/// `file-cog` – document, cog, cogwheel, gear, pinion, sprocket, settings, configuration
#[doc(alias = "file_cog_2")]
#[inline]
pub const fn file_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-cog",
        r#"<path d="M15 8a1 1 0 0 1-1-1V2a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8z"/><path d="M20 8v12a2 2 0 0 1-2 2h-4.182"/><path d="m3.305 19.53.923-.382"/><path d="M4 10.592V4a2 2 0 0 1 2-2h8"/><path d="m4.228 16.852-.924-.383"/><path d="m5.852 15.228-.383-.923"/><path d="m5.852 20.772-.383.924"/><path d="m8.148 15.228.383-.923"/><path d="m8.53 21.696-.382-.924"/><path d="m9.773 16.852.922-.383"/><path d="m9.773 19.148.922.383"/><circle cx="7" cy="18" r="3"/>"#,
    ))
}

/// `file-database` – document, storage, memory, container, tin, pot, bytes, servers
#[inline]
pub const fn file_database() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-database",
        r#"<path d="M12 12v8a5 2 0 0 1-10 0v-8"/><path d="M12 16a5 2 0 0 1-10 0"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M4 6.3V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-2.43"/><ellipse cx="7" cy="12" rx="5" ry="2"/>"#,
    ))
}

/// `file-diff` – document, diff, patch
#[inline]
pub const fn file_diff() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-diff",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M9 10h6"/><path d="M12 13V7"/><path d="M9 17h6"/>"#,
    ))
}

/// `file-digit` – document, digit, number, numeral, numeric, numerical
#[inline]
pub const fn file_digit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-digit",
        r#"<path d="M4 12V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10 16h2v6"/><path d="M10 22h4"/><rect x="2" y="16" width="4" height="6" rx="2"/>"#,
    ))
}

/// `file-down` – document, import, export, save, pull, install, installation, direction
#[inline]
pub const fn file_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-down",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M12 18v-6"/><path d="m9 15 3 3 3-3"/>"#,
    ))
}

/// `file-exclamation-point` – document, alert, warning, danger, caution, notice, error, risk
#[doc(alias = "file_warning")]
#[inline]
pub const fn file_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-exclamation-point",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#,
    ))
}

/// `file-headphone` – document, music, audio, sound, headphones
#[doc(alias = "file_audio_2")]
#[doc(alias = "file_audio")]
#[inline]
pub const fn file_headphone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-headphone",
        r#"<path d="M4 6.835V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-.343"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M2 19a2 2 0 0 1 4 0v1a2 2 0 0 1-4 0v-4a6 6 0 0 1 12 0v4a2 2 0 0 1-4 0v-1a2 2 0 0 1 4 0"/>"#,
    ))
}

/// `file-heart` – document, favorite, favourite, like, love, save, wishlist, reaction
#[inline]
pub const fn file_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-heart",
        r#"<path d="M13 22h5a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v7"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M3.62 18.8A2.25 2.25 0 1 1 7 15.836a2.25 2.25 0 1 1 3.38 2.966l-2.626 2.856a1 1 0 0 1-1.507 0z"/>"#,
    ))
}

/// `file-image` – document, image, graphics, photo, picture
#[inline]
pub const fn file_image() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-image",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><circle cx="10" cy="12" r="2"/><path d="m20 17-1.296-1.296a2.41 2.41 0 0 0-3.408 0L9 22"/>"#,
    ))
}

/// `file-input` – document
#[inline]
pub const fn file_input() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-input",
        r#"<path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M4 11V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-1"/><path d="M4 15h8"/><path d="m9 18 3-3-3-3"/>"#,
    ))
}

/// `file-key` – document, key, password, security, secure, keychain, key ring, access
#[doc(alias = "file_key_2")]
#[inline]
pub const fn file_key() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-key",
        r#"<path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M4 12v6"/><path d="M4 14h2"/><path d="M9.65 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v4"/><circle cx="4" cy="20" r="2"/>"#,
    ))
}

/// `file-lock` – document, lock, padlock, private, privacy, protection, password, secure
#[doc(alias = "file_lock_2")]
#[inline]
pub const fn file_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-lock",
        r#"<path d="M4 9.8V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-3"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M9 17v-2a2 2 0 0 0-4 0v2"/><rect width="8" height="5" x="3" y="17" rx="1"/>"#,
    ))
}

/// `file-minus` – document, minus, remove, delete, cancel, erase, subtract, reduce
#[inline]
pub const fn file_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-minus",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M9 15h6"/>"#,
    ))
}

/// `file-minus-corner` – document, minus, remove, delete, cancel, erase, subtract, reduce
#[doc(alias = "file_minus_2")]
#[inline]
pub const fn file_minus_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-minus-corner",
        r#"<path d="M20 14V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M14 18h6"/>"#,
    ))
}

/// `file-music` – document, audio, sound, noise, track, digital, recording, playback
#[inline]
pub const fn file_music() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-music",
        r#"<path d="M11.65 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v10.35"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 20v-7l3 1.474"/><circle cx="6" cy="20" r="2"/>"#,
    ))
}

/// `file-output` – document
#[inline]
pub const fn file_output() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-output",
        r#"<path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M4 9.344V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2H6a2 2 0 0 1-1.821-1.172"/><path d="m7 12-3 3"/><path d="m7 18-3-3h8"/>"#,
    ))
}

/// `file-pen` – document, edit, modify, update, revise, amend, create, change
#[doc(alias = "file_edit")]
#[inline]
pub const fn file_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-pen",
        r#"<path d="M12.659 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v9.34"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10.378 12.622a1 1 0 0 1 3 3.003L8.36 20.637a2 2 0 0 1-.854.506l-2.867.837a.5.5 0 0 1-.62-.62l.836-2.869a2 2 0 0 1 .506-.853z"/>"#,
    ))
}

/// `file-pen-line` – document, edit, modify, update, revise, amend, create, change
#[doc(alias = "file_signature")]
#[inline]
pub const fn file_pen_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-pen-line",
        r#"<path d="M14.364 13.634a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506l4.013-4.009a1 1 0 0 0-3.004-3.004z"/><path d="M14.487 7.858A1 1 0 0 1 14 7V2"/><path d="M20 19.645V20a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l2.516 2.516"/><path d="M8 18h1"/>"#,
    ))
}

/// `file-play` – document, start, run, running, execute, launch, resume, preview
#[doc(alias = "file_video")]
#[inline]
pub const fn file_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-play",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M15.033 13.44a.647.647 0 0 1 0 1.12l-4.065 2.352a.645.645 0 0 1-.968-.56v-4.704a.645.645 0 0 1 .967-.56z"/>"#,
    ))
}

/// `file-plus` – document, plus, add, new, create, +, increase, increment
#[inline]
pub const fn file_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-plus",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M9 15h6"/><path d="M12 18v-6"/>"#,
    ))
}

/// `file-plus-corner` – document, plus, add, new, create, +, increase, increment
#[doc(alias = "file_plus_2")]
#[inline]
pub const fn file_plus_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-plus-corner",
        r#"<path d="M11.35 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v5.35"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M14 19h6"/><path d="M17 16v6"/>"#,
    ))
}

/// `file-question-mark` – document, help, assistance, support, guide, tutorial, manual, faq
#[doc(alias = "file_question")]
#[inline]
pub const fn file_question_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-question-mark",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M9 9.5a3 2.5 0 0 1 6 0c0 2-2 2-3 3.5"/><path d="M12 17h.01"/>"#,
    ))
}

/// `file-scan` – document, qr-code, barcode, checkout, augmented reality, ar, target, surveillance
#[inline]
pub const fn file_scan() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-scan",
        r#"<path d="M20 10V8a2.4 2.4 0 0 0-.706-1.704l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h4.35"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M16 14a2 2 0 0 0-2 2"/><path d="M16 22a2 2 0 0 1-2-2"/><path d="M20 14a2 2 0 0 1 2 2"/><path d="M20 22a2 2 0 0 0 2-2"/>"#,
    ))
}

/// `file-search` – document, search, magnifier, scan, scanning, browsing, finding, find
#[inline]
pub const fn file_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-search",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><circle cx="11.5" cy="14.5" r="2.5"/><path d="M13.3 16.3 15 18"/>"#,
    ))
}

/// `file-search-corner` – document, search, magnifier, scan, scanning, browsing, finding, find
#[doc(alias = "file_search_2")]
#[inline]
pub const fn file_search_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-search-corner",
        r#"<path d="M11.1 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.589 3.588A2.4 2.4 0 0 1 20 8v3.25"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m21 22-2.88-2.88"/><circle cx="16" cy="17" r="3"/>"#,
    ))
}

/// `file-signal` – document, audio, music, volume
#[doc(alias = "file_volume_2")]
#[inline]
pub const fn file_signal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-signal",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 15h.01"/><path d="M11.5 13.5a2.5 2.5 0 0 1 0 3"/><path d="M15 12a5 5 0 0 1 0 6"/>"#,
    ))
}

/// `file-sliders` – document, settings, filters, controls, cogged, gear, mechanical, machinery
#[inline]
pub const fn file_sliders() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-sliders",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 12h8"/><path d="M10 11v2"/><path d="M8 17h8"/><path d="M14 16v2"/>"#,
    ))
}

/// `file-spreadsheet` – document, spreadsheet, sheet, table, csv, xls, xlsx, excel
#[inline]
pub const fn file_spreadsheet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-spreadsheet",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M8 13h2"/><path d="M14 13h2"/><path d="M8 17h2"/><path d="M14 17h2"/>"#,
    ))
}

/// `file-stack` – document, multiple, copy, documents, versions, revisions, version control, history
#[inline]
pub const fn file_stack() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-stack",
        r#"<path d="M11 21a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-8a1 1 0 0 1 1-1"/><path d="M16 16a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1"/><path d="M21 6a2 2 0 0 0-.586-1.414l-2-2A2 2 0 0 0 17 2h-3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1z"/>"#,
    ))
}

/// `file-symlink` – document, symlink, symbolic, link
#[inline]
pub const fn file_symlink() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-symlink",
        r#"<path d="M4 11V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h7"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m10 18 3-3-3-3"/>"#,
    ))
}

/// `file-terminal` – document, terminal, bash, script, executable
#[inline]
pub const fn file_terminal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-terminal",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m8 16 2-2-2-2"/><path d="M12 18h4"/>"#,
    ))
}

/// `file-text` – document, text, typography, typesetting, formatting, writing, lines, paragraph
#[inline]
pub const fn file_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-text",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>"#,
    ))
}

/// `file-text-sparkles` – document, text, typography, typesetting, formatting, writing, lines, paragraph
#[inline]
pub const fn file_text_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-text-sparkles",
        r#"<path d="M10 9H8"/><path d="M12.536 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8"/><path d="M13.5 17H8"/><path d="M15 8a1 1 0 0 1-1-1V2a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8z"/><path d="M16 13H8"/><path d="M18 22v-4"/><path d="M20 20h-4"/><path d="M20 8v1.127"/><path d="M21 13v2"/><path d="M22 14h-2"/>"#,
    ))
}

/// `file-type` – document, alphabet, character, text, font, typography, type
#[inline]
pub const fn file_type() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-type",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M11 18h2"/><path d="M12 12v6"/><path d="M9 13v-.5a.5.5 0 0 1 .5-.5h5a.5.5 0 0 1 .5.5v.5"/>"#,
    ))
}

/// `file-type-corner` – document, alphabet, character, text, font, typography, type
#[doc(alias = "file_type_2")]
#[inline]
pub const fn file_type_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-type-corner",
        r#"<path d="M12 22h6a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v6"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M3 16v-1.5a.5.5 0 0 1 .5-.5h7a.5.5 0 0 1 .5.5V16"/><path d="M6 22h2"/><path d="M7 14v8"/>"#,
    ))
}

/// `file-up` – document, direction, movement, vertical, upward, upwards, north, ascend
#[inline]
pub const fn file_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-up",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M12 12v6"/><path d="m15 15-3-3-3 3"/>"#,
    ))
}

/// `file-user` – document, user, people, identity, individual, personal, person, account
#[inline]
pub const fn file_user() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-user",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M16 22a4 4 0 0 0-8 0"/><circle cx="12" cy="15" r="3"/>"#,
    ))
}

/// `file-video-camera` – document, camera, movie, film, recording, motion picture, camcorder, reel
#[doc(alias = "file_video_2")]
#[inline]
pub const fn file_video_camera() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-video-camera",
        r#"<path d="M4 12V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m10 17.843 3.033-1.755a.64.64 0 0 1 .967.56v4.704a.65.65 0 0 1-.967.56L10 20.157"/><rect width="7" height="6" x="3" y="16" rx="1"/>"#,
    ))
}

/// `file-volume` – document, music, sound, mute, speaker, audio, volume
#[inline]
pub const fn file_volume() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-volume",
        r#"<path d="M4 11.55V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2h-1.95"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M12 15a5 5 0 0 1 0 6"/><path d="M8 14.502a.5.5 0 0 0-.826-.381l-1.893 1.631a1 1 0 0 1-.651.243H3.5a.5.5 0 0 0-.5.501v3.006a.5.5 0 0 0 .5.501h1.129a1 1 0 0 1 .652.243l1.893 1.633a.5.5 0 0 0 .826-.38z"/>"#,
    ))
}

/// `file-x` – document, x, remove, delete, cancel, clear, close, discard
#[inline]
pub const fn file_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-x",
        r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m14.5 12.5-5 5"/><path d="m9.5 12.5 5 5"/>"#,
    ))
}

/// `file-x-corner` – document, x, remove, delete, cancel, clear, close, discard
#[doc(alias = "file_x_2")]
#[inline]
pub const fn file_x_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "file-x-corner",
        r#"<path d="M11 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v5"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="m15 17 5 5"/><path d="m20 17-5 5"/>"#,
    ))
}

/// `files` – multiple, copy, documents
#[inline]
pub const fn files() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "files",
        r#"<path d="M15 2h-4a2 2 0 0 0-2 2v11a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V8"/><path d="M16.706 2.706A2.4 2.4 0 0 0 15 2v5a1 1 0 0 0 1 1h5a2.4 2.4 0 0 0-.706-1.706z"/><path d="M5 7a2 2 0 0 0-2 2v11a2 2 0 0 0 2 2h8a2 2 0 0 0 1.732-1"/>"#,
    ))
}

/// `film` – movie, video, reel, camera, cinema, entertainment
#[inline]
pub const fn film() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "film",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 3v18"/><path d="M3 7.5h4"/><path d="M3 12h18"/><path d="M3 16.5h4"/><path d="M17 3v18"/><path d="M17 7.5h4"/><path d="M17 16.5h4"/>"#,
    ))
}

/// `fingerprint-pattern` – 2fa, authentication, biometric, identity, security
#[doc(alias = "fingerprint")]
#[inline]
pub const fn fingerprint_pattern() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fingerprint-pattern",
        r#"<path d="M12 10a2 2 0 0 0-2 2c0 1.02-.1 2.51-.26 4"/><path d="M14 13.12c0 2.38 0 6.38-1 8.88"/><path d="M17.29 21.02c.12-.6.43-2.3.5-3.02"/><path d="M2 12a10 10 0 0 1 18-6"/><path d="M2 16h.01"/><path d="M21.8 16c.2-2 .131-5.354 0-6"/><path d="M5 19.5C5.5 18 6 15 6 12a6 6 0 0 1 .34-2"/><path d="M8.65 22c.21-.66.45-1.32.57-2"/><path d="M9 6.8a6 6 0 0 1 9 5.2v2"/>"#,
    ))
}

/// `fire-extinguisher` – flames, smoke, foam, water, spray, hose, firefighter, fireman
#[inline]
pub const fn fire_extinguisher() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fire-extinguisher",
        r#"<path d="M15 6.5V3a1 1 0 0 0-1-1h-2a1 1 0 0 0-1 1v3.5"/><path d="M9 18h8"/><path d="M18 3h-3"/><path d="M11 3a6 6 0 0 0-6 6v11"/><path d="M5 13h4"/><path d="M17 10a4 4 0 0 0-8 0v10a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2Z"/>"#,
    ))
}

/// `fish` – dish, restaurant, course, meal, seafood, pet, sea, marine
#[inline]
pub const fn fish() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fish",
        r#"<path d="M6.5 12c.94-3.46 4.94-6 8.5-6s6.06 2.54 7 6c-.94 3.47-3.44 6-7 6s-7.56-2.53-8.5-6"/><path d="M18 12v.5"/><path d="M16 17.93a9.77 9.77 0 0 1 0-11.86"/><path d="M7 10.67C7 8 5.58 5.97 2.73 5.5c-1 1.5-1 5 .23 6.5-1.24 1.5-1.24 5-.23 6.5C5.58 18.03 7 16 7 13.33"/><path d="M10.46 7.26C10.2 5.88 9.17 4.24 8 3h5.8a2 2 0 0 1 1.98 1.67l.23 1.4"/><path d="m16.01 17.93-.23 1.4A2 2 0 0 1 13.8 21H9.5a5.96 5.96 0 0 0 1.49-3.98"/>"#,
    ))
}

/// `fish-off` – dish, restaurant, course, meal, seafood, pet, sea, marine
#[inline]
pub const fn fish_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fish-off",
        r#"<path d="M18 12.47v.03m0-.5v.47m-.475 5.056A6.7 6.7 0 0 1 15 18c-3.56 0-7.56-2.53-8.5-6 .348-1.28 1.114-2.433 2.121-3.38m3.444-2.088A8.8 8.8 0 0 1 15 6c3.56 0 6.06 2.54 7 6-.309 1.14-.786 2.177-1.413 3.058"/><path d="M7 10.67C7 8 5.58 5.97 2.73 5.5c-1 1.5-1 5 .23 6.5-1.24 1.5-1.24 5-.23 6.5C5.58 18.03 7 16 7 13.33m7.48-4.372A9.8 9.8 0 0 1 16 6.07m0 11.86a9.8 9.8 0 0 1-1.728-3.618"/><path d="m16.01 17.93-.23 1.4A2 2 0 0 1 13.8 21H9.5a5.96 5.96 0 0 0 1.49-3.98M8.53 3h5.27a2 2 0 0 1 1.98 1.67l.23 1.4M2 2l20 20"/>"#,
    ))
}

/// `fish-symbol` – dish, restaurant, course, meal, seafood, pet, sea, marine
#[inline]
pub const fn fish_symbol() -> Icon {
    Icon::Svg(SvgIcon::lucide("fish-symbol", r#"<path d="M2 16s9-15 20-4C11 23 2 8 2 8"/>"#))
}

/// `fishing-hook` – sea, boating, angler, bait, reel, tackle, marine, outdoors
#[inline]
pub const fn fishing_hook() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fishing-hook",
        r#"<path d="m17.586 11.414-5.93 5.93a1 1 0 0 1-8-8l3.137-3.137a.707.707 0 0 1 1.207.5V10"/><path d="M20.414 8.586 22 7"/><circle cx="19" cy="10" r="2"/>"#,
    ))
}

/// `fishing-rod` – fishing, rod, hobby, equipment, reel
#[inline]
pub const fn fishing_rod() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fishing-rod",
        r#"<path d="M4 11h1"/><path d="M8 15a2 2 0 0 1-4 0V3a1 1 0 0 1 1-1h.5C14 2 20 9 20 18v4"/><circle cx="18" cy="18" r="2"/>"#,
    ))
}

/// `flag` – report, marker, notification, warning, milestone, goal, notice, signal
#[inline]
pub const fn flag() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flag",
        r#"<path d="M4 22V4a1 1 0 0 1 .4-.8A6 6 0 0 1 8 2c3 0 5 2 7.333 2q2 0 3.067-.8A1 1 0 0 1 20 4v10a1 1 0 0 1-.4.8A6 6 0 0 1 16 16c-3 0-5-2-8-2a6 6 0 0 0-4 1.528"/>"#,
    ))
}

/// `flag-off` – report, marker, notification, warning, milestone, goal, notice, signal
#[inline]
pub const fn flag_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flag-off",
        r#"<path d="M16 16c-3 0-5-2-8-2a6 6 0 0 0-4 1.528"/><path d="m2 2 20 20"/><path d="M4 22V4"/><path d="M7.656 2H8c3 0 5 2 7.333 2q2 0 3.067-.8A1 1 0 0 1 20 4v10.347"/>"#,
    ))
}

/// `flag-triangle-left` – direction, movement, horizontal, leftward, leftwards, west, report, timeline
#[inline]
pub const fn flag_triangle_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flag-triangle-left",
        r#"<path d="M18 22V2.8a.8.8 0 0 0-1.17-.71L5.45 7.78a.8.8 0 0 0 0 1.44L18 15.5"/>"#,
    ))
}

/// `flag-triangle-right` – direction, movement, horizontal, rightward, rightwards, east, report, timeline
#[inline]
pub const fn flag_triangle_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flag-triangle-right",
        r#"<path d="M6 22V2.8a.8.8 0 0 1 1.17-.71l11.38 5.69a.8.8 0 0 1 0 1.44L6 15.5"/>"#,
    ))
}

/// `flame` – heat, burn, light, glow, ignite, passion, ember, fire
#[inline]
pub const fn flame() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flame",
        r#"<path d="M12 3q1 4 4 6.5t3 5.5a1 1 0 0 1-14 0 5 5 0 0 1 1-3 1 1 0 0 0 5 0c0-2-1.5-3-1.5-5q0-2 2.5-4"/>"#,
    ))
}

/// `flame-kindling` – campfire, camping, wilderness, outdoors, lit, warmth, wood, twigs
#[inline]
pub const fn flame_kindling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flame-kindling",
        r#"<path d="M12 2c1 3 2.5 3.5 3.5 4.5A5 5 0 0 1 17 10a5 5 0 1 1-10 0c0-.3 0-.6.1-.9a2 2 0 1 0 3.3-2C8 4.5 11 2 12 2"/><path d="m5 22 14-4"/><path d="m5 18 14 4"/>"#,
    ))
}

/// `flashlight` – torch, light, beam, emergency, safety, tool, bright
#[inline]
pub const fn flashlight() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flashlight",
        r#"<path d="M12 13v1"/><path d="M17 2a1 1 0 0 1 1 1v4a3 3 0 0 1-.6 1.8l-.6.8A4 4 0 0 0 16 12v8a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-8a4 4 0 0 0-.8-2.4l-.6-.8A3 3 0 0 1 6 7V3a1 1 0 0 1 1-1z"/><path d="M6 6h12"/>"#,
    ))
}

/// `flashlight-off` – torch, light, beam, emergency, safety, tool, bright, off
#[inline]
pub const fn flashlight_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flashlight-off",
        r#"<path d="M11.652 6H18"/><path d="M12 13v1"/><path d="M16 16v4a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-8a4 4 0 0 0-.8-2.4l-.6-.8A3 3 0 0 1 6 7V6"/><path d="m2 2 20 20"/><path d="M7.649 2H17a1 1 0 0 1 1 1v4a3 3 0 0 1-.6 1.8l-.6.8a4 4 0 0 0-.55 1.007"/>"#,
    ))
}

/// `flask-conical` – beaker, erlenmeyer, lab, chemistry, experiment, test
#[inline]
pub const fn flask_conical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flask-conical",
        r#"<path d="M14 2v6a2 2 0 0 0 .245.96l5.51 10.08A2 2 0 0 1 18 22H6a2 2 0 0 1-1.755-2.96l5.51-10.08A2 2 0 0 0 10 8V2"/><path d="M6.453 15h11.094"/><path d="M8.5 2h7"/>"#,
    ))
}

/// `flask-conical-off` – beaker, erlenmeyer, lab, chemistry, experiment, test, off, disable
#[inline]
pub const fn flask_conical_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flask-conical-off",
        r#"<path d="M10 2v2.343"/><path d="M14 2v6.343"/><path d="m2 2 20 20"/><path d="M20 20a2 2 0 0 1-2 2H6a2 2 0 0 1-1.755-2.96l5.227-9.563"/><path d="M6.453 15H15"/><path d="M8.5 2h7"/>"#,
    ))
}

/// `flask-round` – beaker, lab, chemistry, experiment, test
#[inline]
pub const fn flask_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flask-round",
        r#"<path d="M10 2v6.292a7 7 0 1 0 4 0V2"/><path d="M5 15h14"/><path d="M8.5 2h7"/>"#,
    ))
}

/// `flower` – sustainability, nature, plant, spring
#[inline]
pub const fn flower() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flower",
        r#"<circle cx="12" cy="12" r="3"/><path d="M12 16.5A4.5 4.5 0 1 1 7.5 12 4.5 4.5 0 1 1 12 7.5a4.5 4.5 0 1 1 4.5 4.5 4.5 4.5 0 1 1-4.5 4.5"/><path d="M12 7.5V9"/><path d="M7.5 12H9"/><path d="M16.5 12H15"/><path d="M12 16.5V15"/><path d="m8 8 1.88 1.88"/><path d="M14.12 9.88 16 8"/><path d="m8 16 1.88-1.88"/><path d="M14.12 14.12 16 16"/>"#,
    ))
}

/// `flower-2` – sustainability, nature, plant, spring
#[inline]
pub const fn flower_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "flower-2",
        r#"<path d="M12 5a3 3 0 1 1 3 3m-3-3a3 3 0 1 0-3 3m3-3v1M9 8a3 3 0 1 0 3 3M9 8h1m5 0a3 3 0 1 1-3 3m3-3h-1m-2 3v-1"/><circle cx="12" cy="8" r="2"/><path d="M12 10v12"/><path d="M12 22c4.2 0 7-1.667 7-5-4.2 0-7 1.667-7 5"/><path d="M12 22c-4.2 0-7-1.667-7-5 4.2 0 7 1.667 7 5"/>"#,
    ))
}

/// `focus` – camera, lens, photo, dashed
#[inline]
pub const fn focus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "focus",
        r#"<circle cx="12" cy="12" r="3"/><path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/>"#,
    ))
}

/// `folder` – directory
#[inline]
pub const fn folder() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder",
        r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#,
    ))
}

/// `folder-archive` – directory, archive, zip, package
#[inline]
pub const fn folder_archive() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-archive",
        r#"<circle cx="15" cy="19" r="2"/><path d="M20.9 19.8A2 2 0 0 0 22 18V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h5.1"/><path d="M15 11v-1"/><path d="M15 17v-2"/>"#,
    ))
}

/// `folder-bookmark` – directory, folder, bookmark, file, mark, storage, archive, project
#[inline]
pub const fn folder_bookmark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-bookmark",
        r#"<path d="M12 6v7.751a.25.25 0 0 0 .407.195l2.28-1.834a.5.5 0 0 1 .627 0l2.28 1.834a.25.25 0 0 0 .406-.195V6"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2z"/>"#,
    ))
}

/// `folder-check` – directory, checkmark, done, completed, finished, successful, confirmed, verified
#[inline]
pub const fn folder_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-check",
        r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="m9 13 2 2 4-4"/>"#,
    ))
}

/// `folder-clock` – directory, clock, time, hour, minute, second, timestamp, timer
#[inline]
pub const fn folder_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-clock",
        r#"<path d="M17 15.5v1.7l1 .625"/><path d="M8.512 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v1.516"/><circle cx="17" cy="17" r="5"/>"#,
    ))
}

/// `folder-closed` – directory, closed
#[inline]
pub const fn folder_closed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-closed",
        r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M2 10h20"/>"#,
    ))
}

/// `folder-code` – directory, coding, programming, development, developer, dev, develop, software
#[inline]
pub const fn folder_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-code",
        r#"<path d="M10 10.5 8 13l2 2.5"/><path d="m14 10.5 2 2.5-2 2.5"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2z"/>"#,
    ))
}

/// `folder-cog` – directory, cog, cogwheel, gear, pinion, sprocket, settings, configuration
#[doc(alias = "folder_cog_2")]
#[inline]
pub const fn folder_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-cog",
        r#"<path d="M10.3 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.98a2 2 0 0 1 1.69.9l.66 1.2A2 2 0 0 0 12 6h8a2 2 0 0 1 2 2v3.3"/><path d="m14.305 19.53.923-.382"/><path d="m15.228 16.852-.923-.383"/><path d="m16.852 15.228-.383-.923"/><path d="m16.852 20.772-.383.924"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.696-.382-.924"/><path d="m20.772 16.852.924-.383"/><path d="m20.772 19.148.924.383"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `folder-dot` – directory, notification, indicator, badge, pill, bullet, spot, marker
#[inline]
pub const fn folder_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-dot",
        r#"<path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2"/><circle cx="12" cy="13" r="1"/>"#,
    ))
}

/// `folder-down` – directory, direction, movement, vertical, downward, downwards, south, descend
#[inline]
pub const fn folder_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-down",
        r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M12 10v6"/><path d="m15 13-3 3-3-3"/>"#,
    ))
}

/// `folder-git` – directory, root, project, git, repo
#[inline]
pub const fn folder_git() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-git",
        r#"<circle cx="12" cy="13" r="2"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M14 13h3"/><path d="M7 13h3"/>"#,
    ))
}

/// `folder-git-2` – directory, root, project, git, repo
#[inline]
pub const fn folder_git_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-git-2",
        r#"<path d="M18 19a5 5 0 0 1-5-5v8"/><path d="M9 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v5"/><circle cx="13" cy="12" r="2"/><circle cx="20" cy="19" r="2"/>"#,
    ))
}

/// `folder-heart` – directory, favorite, favourite, like, love, save, wishlist, reaction
#[inline]
pub const fn folder_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-heart",
        r#"<path d="M10.638 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v3.417"/><path d="M14.62 18.8A2.25 2.25 0 1 1 18 15.836a2.25 2.25 0 1 1 3.38 2.966l-2.626 2.856a.998.998 0 0 1-1.507 0z"/>"#,
    ))
}

/// `folder-input` – directory, import, export
#[inline]
pub const fn folder_input() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-input",
        r#"<path d="M2 13h8"/><path d="M2 9V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-1"/><path d="m7 16 3-3-3-3"/>"#,
    ))
}

/// `folder-kanban` – directory, projects, manage, overview, board, tickets, issues, roadmap
#[inline]
pub const fn folder_kanban() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-kanban",
        r#"<path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2"/><path d="M8 10v4"/><path d="M12 10v2"/><path d="M16 10v6"/>"#,
    ))
}

/// `folder-key` – directory, key, password, security, secure, keychain, key ring, access
#[inline]
pub const fn folder_key() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-key",
        r#"<path d="M13 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v1.36"/><path d="M19 12v6"/><path d="M19 14h2"/><circle cx="19" cy="20" r="2"/>"#,
    ))
}

/// `folder-lock` – directory, lock, padlock, private, privacy, protection, password, secure
#[inline]
pub const fn folder_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-lock",
        r#"<rect width="8" height="5" x="14" y="17" rx="1"/><path d="M10 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v2.5"/><path d="M20 17v-2a2 2 0 1 0-4 0v2"/>"#,
    ))
}

/// `folder-minus` – directory, minus, remove, delete, cancel, erase, subtract, reduce
#[inline]
pub const fn folder_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-minus",
        r#"<path d="M9 13h6"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#,
    ))
}

/// `folder-network` – directory, network, ftp, sftp, file transfer, file transfer protocol, shared folder, file sharing
#[inline]
pub const fn folder_network() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-network",
        r#"<path d="M12 14v4"/><path d="M17 4a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h2.5a1.5 1.5 0 0 1 1.2.6l.6.8a1.5 1.5 0 0 0 1.2.6z"/><path d="M21 20h-7"/><path d="M3 20h7"/><circle cx="12" cy="20" r="2"/>"#,
    ))
}

/// `folder-open` – directory
#[inline]
pub const fn folder_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-open",
        r#"<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>"#,
    ))
}

/// `folder-open-dot` – directory, notification, indicator, badge, pill, bullet, spot, marker
#[inline]
pub const fn folder_open_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-open-dot",
        r#"<path d="m6 14 1.45-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.55 6a2 2 0 0 1-1.94 1.5H4a2 2 0 0 1-2-2V5c0-1.1.9-2 2-2h3.93a2 2 0 0 1 1.66.9l.82 1.2a2 2 0 0 0 1.66.9H18a2 2 0 0 1 2 2v2"/><circle cx="14" cy="15" r="1"/>"#,
    ))
}

/// `folder-output` – directory, import, export
#[inline]
pub const fn folder_output() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-output",
        r#"<path d="M2 13h8"/><path d="M2 7.37V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-1.796-1"/><path d="m5 10-3 3 3 3"/>"#,
    ))
}

/// `folder-pen` – directory, edit, modify, update, revise, amend, create, change
#[doc(alias = "folder_edit")]
#[inline]
pub const fn folder_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-pen",
        r#"<path d="M2 11.5V5a2 2 0 0 1 2-2h3.9c.7 0 1.3.3 1.7.9l.8 1.2c.4.6 1 .9 1.7.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-9.5"/><path d="M11.378 13.626a1 1 0 1 0-3.004-3.004l-5.01 5.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/>"#,
    ))
}

/// `folder-plus` – directory, plus, add, new, create, +, increase, increment
#[inline]
pub const fn folder_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-plus",
        r#"<path d="M12 10v6"/><path d="M9 13h6"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#,
    ))
}

/// `folder-plus-corner` – directory, plus, add, new, create, +, increase, increment
#[inline]
pub const fn folder_plus_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-plus-corner",
        r#"<path d="M16 17h6"/><path d="M19 14v6"/><path d="M22 11.354V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h9.354"/>"#,
    ))
}

/// `folder-root` – directory, root, project, git, repo
#[inline]
pub const fn folder_root() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-root",
        r#"<path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2"/><circle cx="12" cy="13" r="2"/><path d="M12 15v5"/>"#,
    ))
}

/// `folder-search` – directory, search, magnifier, scan, scanning, browsing, finding, find
#[inline]
pub const fn folder_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-search",
        r#"<path d="M10.7 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v4.1"/><path d="m21 21-1.9-1.9"/><circle cx="17" cy="17" r="3"/>"#,
    ))
}

/// `folder-search-2` – directory, search, magnifier, scan, scanning, browsing, finding, find
#[inline]
pub const fn folder_search_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-search-2",
        r#"<circle cx="11.5" cy="12.5" r="2.5"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M13.3 14.3 15 16"/>"#,
    ))
}

/// `folder-symlink` – directory, symlink, symbolic, link
#[inline]
pub const fn folder_symlink() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-symlink",
        r#"<path d="M2 9.35V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h7"/><path d="m8 16 3-3-3-3"/>"#,
    ))
}

/// `folder-sync` – directory, synchronize, synchronise, refresh, reload, update, reconnect, retry
#[inline]
pub const fn folder_sync() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-sync",
        r#"<path d="M9 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v.5"/><path d="M12 10v4h4"/><path d="m12 14 1.535-1.605a5 5 0 0 1 8 1.5"/><path d="M22 22v-4h-4"/><path d="m22 18-1.535 1.605a5 5 0 0 1-8-1.5"/>"#,
    ))
}

/// `folder-tree` – directory, tree, browser
#[inline]
pub const fn folder_tree() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-tree",
        r#"<path d="M20 10a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-2.5a1 1 0 0 1-.8-.4l-.9-1.2A1 1 0 0 0 15 3h-2a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z"/><path d="M20 21a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1h-2.9a1 1 0 0 1-.88-.55l-.42-.85a1 1 0 0 0-.92-.6H13a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z"/><path d="M3 5a2 2 0 0 0 2 2h3"/><path d="M3 3v13a2 2 0 0 0 2 2h3"/>"#,
    ))
}

/// `folder-up` – directory, direction, movement, vertical, upward, upwards, north, ascend
#[inline]
pub const fn folder_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-up",
        r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M12 10v6"/><path d="m9 13 3-3 3 3"/>"#,
    ))
}

/// `folder-user` – directory, user, people, identity, individual, personal, person, account
#[inline]
pub const fn folder_user() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-user",
        r#"<path d="M10.254 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v1.255"/><path d="M22 22a4 4 0 0 0-8 0"/><circle cx="18" cy="15" r="3"/>"#,
    ))
}

/// `folder-users` – directory, user, people, identity, individual, personal, person, account
#[inline]
pub const fn folder_users() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-users",
        r#"<path d="M5.254 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v1.255"/><circle cx="13" cy="15" r="3"/><path d="M17 22a4 4 0 0 0-8 0"/><path d="M22 22a4 4 0 0 0-1.76-3.314 1 1 0 0 1-.14-1.543 3 3 0 0 0-.6-4.741"/>"#,
    ))
}

/// `folder-x` – directory, x, remove, delete, cancel, clear, close, discard
#[inline]
pub const fn folder_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folder-x",
        r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="m9.5 10.5 5 5"/><path d="m14.5 10.5-5 5"/>"#,
    ))
}

/// `folders` – multiple, copy, directories
#[inline]
pub const fn folders() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "folders",
        r#"<path d="M20 5a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h2.5a1.5 1.5 0 0 1 1.2.6l.6.8a1.5 1.5 0 0 0 1.2.6z"/><path d="M3 8.268a2 2 0 0 0-1 1.738V19a2 2 0 0 0 2 2h11a2 2 0 0 0 1.732-1"/>"#,
    ))
}

/// `football` – soccer, futbol, kick, pitch, goal, score, bounce
#[inline]
pub const fn football() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "football",
        r#"<path d="m12 7.055-4.703 3.417-2.905-.944"/><path d="m15.651 21.312 1.051-2.84-1.795-2.471 1.797-5.53L12 7.056V4"/><path d="m16.702 18.472 3.026-.122"/><path d="m16.704 10.472 2.905-.944.819-2.915"/><path d="m19.609 9.528 2.376 1.877"/><path d="m3.573 6.612.819 2.916-2.376 1.877"/><path d="M7.297 10.472 9.094 16h5.813"/><path d="m8.35 21.312-1.052-2.84-3.026-.122"/><path d="m9.094 16-1.796 2.472"/><path d="M9.48 2.32 12 4l2.52-1.68"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `football-helmet` – american, gridiron, team, protective equipment, protection, padding, headgear, safety
#[inline]
pub const fn football_helmet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "football-helmet",
        r#"<path d="M11 13a3 3 0 0 1 3-3h6.577c.632 0 1.107-.582.906-1.181A10 10 0 1 0 4.797 18.936 3.63 3.63 0 0 0 11 16.368z"/><path d="M11 14h9a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2 5 5 0 0 1-5-5v-3"/><path d="M22 18H10.7"/><path d="M7 14h.01"/>"#,
    ))
}

/// `footprints` – steps, walking, foot, feet, trail, shoe
#[inline]
pub const fn footprints() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "footprints",
        r#"<path d="M4 16v-2.38C4 11.5 2.97 10.5 3 8c.03-2.72 1.49-6 4.5-6C9.37 2 10 3.8 10 5.5c0 3.11-2 5.66-2 8.68V16a2 2 0 1 1-4 0"/><path d="M20 20v-2.38c0-2.12 1.03-3.12 1-5.62-.03-2.72-1.49-6-4.5-6C14.63 6 14 7.8 14 9.5c0 3.11 2 5.66 2 8.68V20a2 2 0 1 0 4 0"/><path d="M16 17h4"/><path d="M4 13h4"/>"#,
    ))
}

/// `forklift` – machinery, industrial, warehouse, lifting, storage, equipment, heavy-duty, moving
#[inline]
pub const fn forklift() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "forklift",
        r#"<path d="M12 12H5a2 2 0 0 0-2 2v5"/><path d="M15 19h7"/><path d="M16 19V2"/><path d="M6 12V7a2 2 0 0 1 2-2h2.172a2 2 0 0 1 1.414.586l3.828 3.828A2 2 0 0 1 16 10.828"/><path d="M7 19h4"/><circle cx="13" cy="19" r="2"/><circle cx="5" cy="19" r="2"/>"#,
    ))
}

/// `form` – document, page, file, layout, paper, stub, formality, structure
#[inline]
pub const fn form() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "form",
        r#"<path d="M4 14h6"/><path d="M4 2h10"/><rect x="4" y="18" width="16" height="4" rx="1"/><rect x="4" y="6" width="16" height="4" rx="1"/>"#,
    ))
}

/// `forward` – send, share, email, redirect
#[inline]
pub const fn forward() -> Icon {
    Icon::Svg(SvgIcon::lucide("forward", r#"<path d="m15 17 5-5-5-5"/><path d="M4 18v-2a4 4 0 0 1 4-4h12"/>"#))
}

/// `frame` – logo, design, tool
#[inline]
pub const fn frame() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "frame",
        r#"<line x1="22" x2="2" y1="6" y2="6"/><line x1="22" x2="2" y1="18" y2="18"/><line x1="6" x2="6" y1="2" y2="22"/><line x1="18" x2="18" y1="2" y2="22"/>"#,
    ))
}

/// `fuel` – filling-station, gas, petrol, tank
#[inline]
pub const fn fuel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fuel",
        r#"<path d="M14 13h2a2 2 0 0 1 2 2v2a2 2 0 0 0 4 0v-6.998a2 2 0 0 0-.59-1.42L18 5"/><path d="M14 21V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v16"/><path d="M2 21h13"/><path d="M3 9h11"/>"#,
    ))
}

/// `fullscreen` – expand, unfold, zoom, preview, focus, camera, lens, image
#[inline]
pub const fn fullscreen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "fullscreen",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><rect width="10" height="8" x="7" y="8" rx="1"/>"#,
    ))
}

/// `funnel` – filter, hopper
#[doc(alias = "filter")]
#[inline]
pub const fn funnel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "funnel",
        r#"<path d="M10 20a1 1 0 0 0 .553.895l2 1A1 1 0 0 0 14 21v-7a2 2 0 0 1 .517-1.341L21.74 4.67A1 1 0 0 0 21 3H3a1 1 0 0 0-.742 1.67l7.225 7.989A2 2 0 0 1 10 14z"/>"#,
    ))
}

/// `funnel-plus` – filter, hopper, plus, add, new, create, +, increase
#[inline]
pub const fn funnel_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "funnel-plus",
        r#"<path d="M13.354 3H3a1 1 0 0 0-.742 1.67l7.225 7.989A2 2 0 0 1 10 14v6a1 1 0 0 0 .553.895l2 1A1 1 0 0 0 14 21v-7a2 2 0 0 1 .517-1.341l1.218-1.348"/><path d="M16 6h6"/><path d="M19 3v6"/>"#,
    ))
}

/// `funnel-x` – filter, hopper, x, remove, delete, cancel, clear, close
#[doc(alias = "filter_x")]
#[inline]
pub const fn funnel_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "funnel-x",
        r#"<path d="M12.531 3H3a1 1 0 0 0-.742 1.67l7.225 7.989A2 2 0 0 1 10 14v6a1 1 0 0 0 .553.895l2 1A1 1 0 0 0 14 21v-7a2 2 0 0 1 .517-1.341l.427-.473"/><path d="m16.5 3.5 5 5"/><path d="m21.5 3.5-5 5"/>"#,
    ))
}

/// `galaxy` – astronomy, space, stars, cosmos, universe, spiral, milky way, nebula
#[inline]
pub const fn galaxy() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "galaxy",
        r#"<path d="M16.005 15.108a5.041 6.52 28.25 0 0-8.008-6.217 5.041 6.52 28.25 0 0 8.008 6.217A11.884 7.288-60.76 0 1 4.029 7.001"/><path d="M17 21h.01"/><path d="M7 3h.01"/><path d="M7.997 8.891a11.885 7.288-60.756 0 1 11.977 8.107"/><circle cx="12" cy="12" r="1" fill="currentColor"/>"#,
    ))
}

/// `gallery-horizontal` – carousel, pictures, images, scroll, swipe, album, portfolio
#[inline]
pub const fn gallery_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gallery-horizontal",
        r#"<path d="M2 3v18"/><rect width="12" height="18" x="6" y="3" rx="2"/><path d="M22 3v18"/>"#,
    ))
}

/// `gallery-horizontal-end` – carousel, pictures, images, scroll, swipe, album, portfolio, position
#[inline]
pub const fn gallery_horizontal_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gallery-horizontal-end",
        r#"<path d="M2 7v10"/><path d="M6 5v14"/><rect width="12" height="18" x="10" y="3" rx="2"/>"#,
    ))
}

/// `gallery-thumbnails` – carousel, pictures, images, album, portfolio, preview
#[inline]
pub const fn gallery_thumbnails() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gallery-thumbnails",
        r#"<rect width="18" height="14" x="3" y="3" rx="2"/><path d="M4 21h1"/><path d="M9 21h1"/><path d="M14 21h1"/><path d="M19 21h1"/>"#,
    ))
}

/// `gallery-vertical` – carousel, pictures, images, scroll, swipe, album, portfolio
#[inline]
pub const fn gallery_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gallery-vertical",
        r#"<path d="M3 2h18"/><rect width="18" height="12" x="3" y="6" rx="2"/><path d="M3 22h18"/>"#,
    ))
}

/// `gallery-vertical-end` – carousel, pictures, images, scroll, swipe, album, portfolio, position
#[inline]
pub const fn gallery_vertical_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gallery-vertical-end",
        r#"<path d="M7 2h10"/><path d="M5 6h14"/><rect width="18" height="12" x="3" y="10" rx="2"/>"#,
    ))
}

/// `gamepad` – console
#[inline]
pub const fn gamepad() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gamepad",
        r#"<line x1="6" x2="10" y1="12" y2="12"/><line x1="8" x2="8" y1="10" y2="14"/><line x1="15" x2="15.01" y1="13" y2="13"/><line x1="18" x2="18.01" y1="11" y2="11"/><rect width="20" height="12" x="2" y="6" rx="2"/>"#,
    ))
}

/// `gamepad-2` – console
#[inline]
pub const fn gamepad_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gamepad-2",
        r#"<line x1="6" x2="10" y1="11" y2="11"/><line x1="8" x2="8" y1="9" y2="13"/><line x1="15" x2="15.01" y1="12" y2="12"/><line x1="18" x2="18.01" y1="10" y2="10"/><path d="M17.32 5H6.68a4 4 0 0 0-3.978 3.59l-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258q-.01-.075-.017-.151A4 4 0 0 0 17.32 5"/>"#,
    ))
}

/// `gamepad-directional` – console, direction, arrow, controller, navigation, button, move, pointer
#[inline]
pub const fn gamepad_directional() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gamepad-directional",
        r#"<path d="M11.146 15.854a1.207 1.207 0 0 1 1.708 0l1.56 1.56A2 2 0 0 1 15 18.828V21a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-2.172a2 2 0 0 1 .586-1.414z"/><path d="M18.828 15a2 2 0 0 1-1.414-.586l-1.56-1.56a1.207 1.207 0 0 1 0-1.708l1.56-1.56A2 2 0 0 1 18.828 9H21a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1z"/><path d="M6.586 14.414A2 2 0 0 1 5.172 15H3a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1h2.172a2 2 0 0 1 1.414.586l1.56 1.56a1.207 1.207 0 0 1 0 1.708z"/><path d="M9 3a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2.172a2 2 0 0 1-.586 1.414l-1.56 1.56a1.207 1.207 0 0 1-1.708 0l-1.56-1.56A2 2 0 0 1 9 5.172z"/>"#,
    ))
}

/// `gap-horizontal` – gap, spacing, space, between, padding, margin, horizontal, auto layout
#[inline]
pub const fn gap_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gap-horizontal",
        r#"<path d="M12 2v2"/><path d="M12 8v2"/><path d="M12 14v2"/><path d="M12 20v2"/><path d="M21 3h-3a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3"/><path d="M3 3h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H3"/>"#,
    ))
}

/// `gap-vertical` – gap, spacing, space, between, padding, margin, vertical, auto layout
#[inline]
pub const fn gap_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gap-vertical",
        r#"<path d="M2 12h2"/><path d="M8 12h2"/><path d="M14 12h2"/><path d="M20 12h2"/><path d="M3 21v-3a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v3"/><path d="M3 3v3a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V3"/>"#,
    ))
}

/// `gauge` – dashboard, dial, meter, speed, pressure, measure, level
#[inline]
pub const fn gauge() -> Icon {
    Icon::Svg(SvgIcon::lucide("gauge", r#"<path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/>"#))
}

/// `gavel` – justice, law, court, judgment, legal, hands, penalty, decision
#[inline]
pub const fn gavel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gavel",
        r#"<path d="m14 13-8.381 8.38a1 1 0 0 1-3.001-3l8.384-8.381"/><path d="m16 16 6-6"/><path d="m21.5 10.5-8-8"/><path d="m8 8 6-6"/><path d="m8.5 7.5 8 8"/>"#,
    ))
}

/// `gem` – diamond, crystal, ruby, jewellery, price, special, present, gift
#[inline]
pub const fn gem() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gem",
        r#"<path d="M10.5 3 8 9l4 13 4-13-2.5-6"/><path d="M17 3a2 2 0 0 1 1.6.8l3 4a2 2 0 0 1 .013 2.382l-7.99 10.986a2 2 0 0 1-3.247 0l-7.99-10.986A2 2 0 0 1 2.4 7.8l2.998-3.997A2 2 0 0 1 7 3z"/><path d="M2 9h20"/>"#,
    ))
}

/// `georgian-lari` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn georgian_lari() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "georgian-lari",
        r#"<path d="M10 10V3"/><path d="M14 10V3"/><path d="M19 13a7 7 0 1 0-7 7"/><path d="M5 20h14"/>"#,
    ))
}

/// `germ` – virus, microbe, bacterium, bacteria, germ, organism, cilia, pathogen
#[inline]
pub const fn germ() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "germ",
        r#"<path d="m11 2 .925 1.848"/><path d="M13 15h.01"/><path d="m16 21-1-2.472"/><path d="m19 2-1 1.804"/><path d="m2 19 2.746-1.373"/><path d="m22 16-2.474-2.13"/><path d="m22 5-1.804 1"/><path d="m3 10 2 2"/><path d="M9 16h.01"/><path d="M9 20v2"/><path d="M9.33 7.035c-.51 1.478-1.786 2.93-3.09 3.794A5 5 0 0 0 9 20a12.1 12.1 0 0 0 11.902-9.916A6 6 0 0 0 9.33 7.035"/><circle cx="15" cy="9" r="2"/>"#,
    ))
}

/// `germ-off` – virus, microbe, bacterium, bacteria, germ, organism, cilia, pathogen
#[inline]
pub const fn germ_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "germ-off",
        r#"<path d="m11 2 .925 1.848"/><path d="M13 15h.01"/><path d="M13.424 7.768a2 2 0 1 1 2.808 2.808"/><path d="m16 21-1-2.472"/><path d="M16.988 16.988A12 12 0 0 1 9 20a5 5 0 0 1-2.759-9.171 8.8 8.8 0 0 0 2.307-2.28"/><path d="m19 2-1 1.804"/><path d="m2 19 2.746-1.373"/><path d="m2 2 20 20"/><path d="m22 16-2.474-2.13a12 12 0 0 0 1.376-3.786 6 6 0 0 0-10.313-5.151"/><path d="m22 5-1.804 1"/><path d="m3 10 2 2"/><path d="M9 16h.01"/><path d="M9 20v2"/>"#,
    ))
}

/// `ghost` – spirit, haunt, specter, apparition, wraith, shade, phantom, entity
#[inline]
pub const fn ghost() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ghost",
        r#"<path d="M15 10v1"/><path d="M7.528 20.472a1.6 1.6 0 0 1 2.277 0l1.057 1.056a1.6 1.6 0 0 0 2.276 0l1.057-1.056a1.6 1.6 0 0 1 2.277 0l1.114 1.114a1.4 1.4 0 0 0 2.414-1V10a8 8 0 0 0-16 0v10.586a1.4 1.4 0 0 0 2.414 1z"/><path d="M9 10v1"/>"#,
    ))
}

/// `gift` – present, box, birthday, party
#[inline]
pub const fn gift() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gift",
        r#"<path d="M12 7v14"/><path d="M20 11v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-8"/><path d="M7.5 7a1 1 0 0 1 0-5A4.8 8 0 0 1 12 7a4.8 8 0 0 1 4.5-5 1 1 0 0 1 0 5"/><rect x="3" y="7" width="18" height="4" rx="1"/>"#,
    ))
}

/// `git-branch` – code, version control, vcs, repository
#[inline]
pub const fn git_branch() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-branch",
        r#"<path d="M15 6a9 9 0 0 0-9 9V3"/><circle cx="18" cy="6" r="3"/><circle cx="6" cy="18" r="3"/>"#,
    ))
}

/// `git-branch-minus` – code, version control, vcs, repository, minus, remove, delete, cancel
#[inline]
pub const fn git_branch_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-branch-minus",
        r#"<path d="M15 6a9 9 0 0 0-9 9V3"/><path d="M21 18h-6"/><circle cx="18" cy="6" r="3"/><circle cx="6" cy="18" r="3"/>"#,
    ))
}

/// `git-branch-plus` – code, version control, vcs, repository, plus, add, new, create
#[inline]
pub const fn git_branch_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-branch-plus",
        r#"<path d="M6 3v12"/><path d="M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6"/><path d="M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6"/><path d="M15 6a9 9 0 0 0-9 9"/><path d="M18 15v6"/><path d="M21 18h-6"/>"#,
    ))
}

/// `git-commit-horizontal` – code, version control, waypoint, stop, station
#[doc(alias = "git_commit")]
#[inline]
pub const fn git_commit_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-commit-horizontal",
        r#"<circle cx="12" cy="12" r="3"/><line x1="3" x2="9" y1="12" y2="12"/><line x1="15" x2="21" y1="12" y2="12"/>"#,
    ))
}

/// `git-commit-vertical` – code, version control, waypoint, stop, station
#[inline]
pub const fn git_commit_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-commit-vertical",
        r#"<path d="M12 3v6"/><circle cx="12" cy="12" r="3"/><path d="M12 15v6"/>"#,
    ))
}

/// `git-compare` – code, version control, diff
#[inline]
pub const fn git_compare() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-compare",
        r#"<circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M13 6h3a2 2 0 0 1 2 2v7"/><path d="M11 18H8a2 2 0 0 1-2-2V9"/>"#,
    ))
}

/// `git-compare-arrows` – code, version control, diff
#[inline]
pub const fn git_compare_arrows() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-compare-arrows",
        r#"<circle cx="5" cy="6" r="3"/><path d="M12 6h5a2 2 0 0 1 2 2v7"/><path d="m15 9-3-3 3-3"/><circle cx="19" cy="18" r="3"/><path d="M12 18H7a2 2 0 0 1-2-2V9"/><path d="m9 15 3 3-3 3"/>"#,
    ))
}

/// `git-fork` – code, version control
#[inline]
pub const fn git_fork() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-fork",
        r#"<circle cx="12" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9"/><path d="M12 12v3"/>"#,
    ))
}

/// `git-graph` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn git_graph() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-graph",
        r#"<circle cx="5" cy="6" r="3"/><path d="M5 9v6"/><circle cx="5" cy="18" r="3"/><path d="M12 3v18"/><circle cx="19" cy="6" r="3"/><path d="M16 15.7A9 9 0 0 0 19 9"/>"#,
    ))
}

/// `git-merge` – code, version control, ci/cd, cicd
#[inline]
pub const fn git_merge() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-merge",
        r#"<circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M6 21V9a9 9 0 0 0 9 9"/>"#,
    ))
}

/// `git-merge-conflict` – code, version control, ci/cd, cicd, commits, diff, error, conflict
#[inline]
pub const fn git_merge_conflict() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-merge-conflict",
        r#"<path d="M12 6h4a2 2 0 0 1 2 2v7"/><path d="M6 12v9"/><path d="m8.5 3.5-5 5"/><path d="m8.5 8.5-5-5"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `git-pull-request` – code, version control, open
#[inline]
pub const fn git_pull_request() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-pull-request",
        r#"<circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M13 6h3a2 2 0 0 1 2 2v7"/><line x1="6" x2="6" y1="9" y2="21"/>"#,
    ))
}

/// `git-pull-request-arrow` – code, version control, open
#[inline]
pub const fn git_pull_request_arrow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-pull-request-arrow",
        r#"<circle cx="5" cy="6" r="3"/><path d="M5 9v12"/><circle cx="19" cy="18" r="3"/><path d="m15 9-3-3 3-3"/><path d="M12 6h5a2 2 0 0 1 2 2v7"/>"#,
    ))
}

/// `git-pull-request-closed` – code, version control, open, rejected, closed, cancelled, x
#[inline]
pub const fn git_pull_request_closed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-pull-request-closed",
        r#"<path d="m15.5 3.5 5 5"/><path d="m15.5 8.5 5-5"/><path d="M18 11.62V15"/><path d="M6 9v12"/><circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/>"#,
    ))
}

/// `git-pull-request-create` – code, version control, open, plus, add, new, create, +
#[inline]
pub const fn git_pull_request_create() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-pull-request-create",
        r#"<circle cx="6" cy="6" r="3"/><path d="M6 9v12"/><path d="M13 6h3a2 2 0 0 1 2 2v3"/><path d="M18 15v6"/><path d="M21 18h-6"/>"#,
    ))
}

/// `git-pull-request-create-arrow` – code, version control, open, plus, add, new, create, +
#[inline]
pub const fn git_pull_request_create_arrow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-pull-request-create-arrow",
        r#"<circle cx="5" cy="6" r="3"/><path d="M5 9v12"/><path d="m15 9-3-3 3-3"/><path d="M12 6h5a2 2 0 0 1 2 2v3"/><path d="M19 15v6"/><path d="M22 18h-6"/>"#,
    ))
}

/// `git-pull-request-draft` – code, version control, open, draft, dashed
#[inline]
pub const fn git_pull_request_draft() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "git-pull-request-draft",
        r#"<circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M18 6V5"/><path d="M18 11v-1"/><line x1="6" x2="6" y1="9" y2="21"/>"#,
    ))
}

/// `glass-water` – beverage, drink, glass, water
#[inline]
pub const fn glass_water() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "glass-water",
        r#"<path d="M5.116 4.104A1 1 0 0 1 6.11 3h11.78a1 1 0 0 1 .994 1.105L17.19 20.21A2 2 0 0 1 15.2 22H8.8a2 2 0 0 1-2-1.79z"/><path d="M6 12a5 5 0 0 1 6 0 5 5 0 0 0 6 0"/>"#,
    ))
}

/// `glasses` – glasses, spectacles
#[inline]
pub const fn glasses() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "glasses",
        r#"<circle cx="6" cy="15" r="4"/><circle cx="18" cy="15" r="4"/><path d="M14 15a2 2 0 0 0-2-2 2 2 0 0 0-2 2"/><path d="M2.5 13 5 7c.7-1.3 1.4-2 3-2"/><path d="M21.5 13 19 7c-.7-1.3-1.5-2-3-2"/>"#,
    ))
}

/// `globe` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe",
        r#"<circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/>"#,
    ))
}

/// `globe-ban` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe_ban() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe-ban",
        r#"<path d="M12 22a14.48 14.48 0 0 1-4.008-10C7.993 9.136 9 5.258 11 2.05A10 10 0 0 0 12 22"/><path d="m15.172 3.172 5.656 5.656"/><path d="M15.86 14a14.5 14.5 0 0 1-3.859 8 10 10 0 0 0 9.949-9"/><path d="M2 12h10.5"/><circle cx="18" cy="6" r="4"/>"#,
    ))
}

/// `globe-check` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe-check",
        r#"<path d="m15 6 2 2 4-4"/><path d="M2 12h20A10 10 0 1 1 12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 4-10"/>"#,
    ))
}

/// `globe-clock` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe-clock",
        r#"<path d="M15.5 15.758A14.5 14.5 0 0 1 12.001 22 10 10 0 0 1 9.5 2.316"/><path d="M17 5.5v1.7l1 .625"/><path d="M2 12h7.5"/><path d="M21.678 14.5a10 10 0 0 1-9.677 7.5 14.48 14.48 0 0 1-4.009-10 16 16 0 0 1 .307-3"/><circle cx="17" cy="7" r="5"/>"#,
    ))
}

/// `globe-code` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe-code",
        r#"<path d="M15.5 10 13 7.5 15.5 5"/><path d="M15.861 14A14.5 14.5 0 0 1 12 22a14.48 14.48 0 0 1 0-20 10 10 0 1 0 9.888 11.5"/><path d="M19.5 5 22 7.5 19.5 10"/><path d="M2 12h8.5"/>"#,
    ))
}

/// `globe-lock` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe-lock",
        r#"<path d="M15.686 15A14.5 14.5 0 0 1 12 22a14.5 14.5 0 0 1 0-20 10 10 0 1 0 9.542 13"/><path d="M2 12h8.5"/><path d="M20 6V4a2 2 0 1 0-4 0v2"/><rect width="8" height="5" x="14" y="6" rx="1"/>"#,
    ))
}

/// `globe-off` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe-off",
        r#"<path d="M10.114 4.462A14.5 14.5 0 0 1 12 2a10 10 0 0 1 9.313 13.643"/><path d="M15.557 15.556A14.5 14.5 0 0 1 12 22 10 10 0 0 1 4.929 4.929"/><path d="M15.892 10.234A14.5 14.5 0 0 0 12 2a10 10 0 0 0-3.643.687"/><path d="M17.656 12H22"/><path d="M19.071 19.071A10 10 0 0 1 12 22 14.5 14.5 0 0 1 8.44 8.45"/><path d="M2 12h10"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `globe-plus` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe-plus",
        r#"<path d="M15.929 10.563A14.5 14.5 0 0 1 12 22a1 1 0 0 1 0-20 15 15 0 0 1 .68.768"/><path d="M19 2v6"/><path d="M21.92 10.734A10 10 0 0 1 12 22a14.5 14.5 0 0 1 0-20 10 10 0 0 1 1.266.08"/><path d="M22 12H2"/><path d="M22 5h-6"/>"#,
    ))
}

/// `globe-x` – world, browser, language, translate, location, country, coverage, publish
#[inline]
pub const fn globe_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "globe-x",
        r#"<path d="m16 3 5 5"/><path d="M2 12h20A10 10 0 1 1 12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 4-10"/><path d="m21 3-5 5"/>"#,
    ))
}

/// `goal` – flag, bullseye, result, outcome, objective, okr
#[inline]
pub const fn goal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "goal",
        r#"<path d="M12 13V2l8 4-8 4"/><path d="M20.561 10.222a9 9 0 1 1-12.55-5.29"/><path d="M8.002 9.997a5 5 0 1 0 8.9 2.02"/>"#,
    ))
}

/// `golf-ball` – score, club, course, tee, fairway, green, putting, putt
#[inline]
pub const fn golf_ball() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "golf-ball",
        r#"<circle cx="12" cy="12" r="10"/><path d="M10 16h.01"/><path d="M13 13h.01"/><path d="M14 17h.01"/><path d="M16 10h.01"/><path d="M17 14h.01"/>"#,
    ))
}

/// `gpu` – processor, cores, technology, computer, chip, circuit, specs, graphics processing unit
#[inline]
pub const fn gpu() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "gpu",
        r#"<path d="M2 17h18a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H2"/><path d="M2 21V3"/><path d="M7 17v3a1 1 0 0 0 1 1h5a1 1 0 0 0 1-1v-3"/><circle cx="16" cy="11" r="2"/><circle cx="8" cy="11" r="2"/>"#,
    ))
}

/// `graduation-cap` – school, university, learn, study, mortarboard, education, ceremony, academic
#[inline]
pub const fn graduation_cap() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "graduation-cap",
        r#"<path d="M21.42 10.922a1 1 0 0 0-.019-1.838L12.83 5.18a2 2 0 0 0-1.66 0L2.6 9.08a1 1 0 0 0 0 1.832l8.57 3.908a2 2 0 0 0 1.66 0z"/><path d="M22 10v6"/><path d="M6 12.5V16a6 3 0 0 0 12 0v-3.5"/>"#,
    ))
}

/// `grape` – fruit, wine, food
#[inline]
pub const fn grape() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grape",
        r#"<path d="M22 5V2l-5.89 5.89"/><circle cx="16.6" cy="15.89" r="3"/><circle cx="8.11" cy="7.4" r="3"/><circle cx="12.35" cy="11.65" r="3"/><circle cx="13.91" cy="5.85" r="3"/><circle cx="18.15" cy="10.09" r="3"/><circle cx="6.56" cy="13.2" r="3"/><circle cx="10.8" cy="17.44" r="3"/><circle cx="5" cy="19" r="3"/>"#,
    ))
}

/// `graph-hub` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn graph_hub() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "graph-hub",
        r#"<circle cx="12" cy="7" r="4"/><circle cx="4" cy="19" r="2"/><circle cx="12" cy="19" r="2"/><circle cx="20" cy="19" r="2"/><path d="M8 7a4 4 0 0 0-4 4v6"/><path d="M12 11v6"/><path d="M16 7a4 4 0 0 1 4 4v6"/>"#,
    ))
}

/// `graph-path` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn graph_path() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "graph-path",
        r#"<path d="m10.628 11.163 3.744 2.674"/><path d="m16.895 13.21 2.21-4.42"/><path d="m5.163 15.372 2.674-3.744"/><circle cx="16" cy="15" r="2"/><circle cx="20" cy="7" r="2"/><circle cx="4" cy="17" r="2"/><circle cx="9" cy="10" r="2"/>"#,
    ))
}

/// `graph-ring` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn graph_ring() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "graph-ring",
        r#"<path d="M17.006 19.241a8 8 0 0 1-10.011 0"/><path d="M19.919 14.143a8 8 0 0 0-4.971-8.583"/><path d="M4.081 14.143A8 8 0 0 1 9.052 5.56"/><circle cx="12" cy="5.001" r="3"/><circle cx="19" cy="17" r="3"/><circle cx="5" cy="17" r="3"/>"#,
    ))
}

/// `graph-star` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn graph_star() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "graph-star",
        r#"<path d="m12.342 9.316 1.764-3.527"/><path d="m12.59 14.545 2.35 3.759"/><path d="m13.982 12.332 4.03.447"/><path d="M5.414 17.586 8.88 14.12"/><path d="M9.025 9.742 5.317 5.505"/><circle cx="11" cy="12" r="3"/><circle cx="15" cy="4" r="2"/><circle cx="16" cy="20" r="2"/><circle cx="20" cy="13" r="2"/><circle cx="4" cy="19" r="2"/><circle cx="4" cy="4" r="2"/>"#,
    ))
}

/// `grid-2x2` – table, rows, columns, blocks, plot, land, geometry, measure
#[doc(alias = "grid_2_x_2")]
#[inline]
pub const fn grid_2x2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grid-2x2",
        r#"<path d="M12 3v18"/><path d="M3 12h18"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `grid-2x2-check` – table, rows, columns, blocks, plot, land, geometry, measure
#[doc(alias = "grid_2_x_2_check")]
#[inline]
pub const fn grid_2x2_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grid-2x2-check",
        r#"<path d="M12 3v17a1 1 0 0 1-1 1H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v6a1 1 0 0 1-1 1H3"/><path d="m16 19 2 2 4-4"/>"#,
    ))
}

/// `grid-2x2-plus` – table, rows, columns, blocks, plot, land, geometry, measure
#[doc(alias = "grid_2_x_2_plus")]
#[inline]
pub const fn grid_2x2_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grid-2x2-plus",
        r#"<path d="M12 3v17a1 1 0 0 1-1 1H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v6a1 1 0 0 1-1 1H3"/><path d="M16 19h6"/><path d="M19 22v-6"/>"#,
    ))
}

/// `grid-2x2-x` – table, rows, columns, blocks, plot, land, geometry, measure
#[doc(alias = "grid_2_x_2_x")]
#[inline]
pub const fn grid_2x2_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grid-2x2-x",
        r#"<path d="M12 3v17a1 1 0 0 1-1 1H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v6a1 1 0 0 1-1 1H3"/><path d="m16.5 16.5 5 5"/><path d="m16.5 21.5 5-5"/>"#,
    ))
}

/// `grid-3x2` – table, rows, columns, blocks, plot, land, geometry, measure
#[doc(alias = "grid_3_x_2")]
#[inline]
pub const fn grid_3x2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grid-3x2",
        r#"<path d="M15 3v18"/><path d="M3 12h18"/><path d="M9 3v18"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `grid-3x3` – table, rows, columns
#[doc(alias = "grid_3_x_3")]
#[doc(alias = "grid")]
#[inline]
pub const fn grid_3x3() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grid-3x3",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/><path d="M3 15h18"/><path d="M9 3v18"/><path d="M15 3v18"/>"#,
    ))
}

/// `grid-3x3-off` – table, rows, columns, off, disable, hide, restricted, turn off
#[doc(alias = "grid_3_x_3_off")]
#[inline]
pub const fn grid_3x3_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grid-3x3-off",
        r#"<path d="M15 9.344V3"/><path d="m2 2 20 20"/><path d="M20.414 20.414A2 2 0 0 1 19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 .586-1.414"/><path d="M20.656 15H21"/><path d="M21 9h-6.344"/><path d="M3 15h12v6"/><path d="M3 9h6v12"/><path d="M8.656 3H19a2 2 0 0 1 2 2v10.343"/><path d="M9 3v.344"/>"#,
    ))
}

/// `grid-lines` – table, rows, columns, cells, borders, dividers, separators, spreadsheet
#[inline]
pub const fn grid_lines() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grid-lines",
        r#"<path d="M3 9h18"/><path d="M3 15h18"/><path d="M9 3v18"/><path d="M15 3v18"/>"#,
    ))
}

/// `grid-lines-horizontal` – lines, list, queue, preview, paragraphs, parallel, series, split
#[inline]
pub const fn grid_lines_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide("grid-lines-horizontal", r#"<path d="M3 9h18"/><path d="M3 15h18"/>"#))
}

/// `grid-lines-vertical` – lines, list, queue, preview, parallel, series, split, vertical
#[inline]
pub const fn grid_lines_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide("grid-lines-vertical", r#"<path d="M9 3v18"/><path d="M15 3v18"/>"#))
}

/// `grip` – grab, dots, handle, move, drag
#[inline]
pub const fn grip() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grip",
        r#"<circle cx="12" cy="5" r="1"/><circle cx="19" cy="5" r="1"/><circle cx="5" cy="5" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/><circle cx="12" cy="19" r="1"/><circle cx="19" cy="19" r="1"/><circle cx="5" cy="19" r="1"/>"#,
    ))
}

/// `grip-horizontal` – grab, dots, handle, move, drag
#[inline]
pub const fn grip_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grip-horizontal",
        r#"<circle cx="12" cy="9" r="1"/><circle cx="19" cy="9" r="1"/><circle cx="5" cy="9" r="1"/><circle cx="12" cy="15" r="1"/><circle cx="19" cy="15" r="1"/><circle cx="5" cy="15" r="1"/>"#,
    ))
}

/// `grip-vertical` – grab, dots, handle, move, drag
#[inline]
pub const fn grip_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "grip-vertical",
        r#"<circle cx="9" cy="12" r="1"/><circle cx="9" cy="5" r="1"/><circle cx="9" cy="19" r="1"/><circle cx="15" cy="12" r="1"/><circle cx="15" cy="5" r="1"/><circle cx="15" cy="19" r="1"/>"#,
    ))
}

/// `groceries` – food, vegetables, health, grocery, market, farmer, produce, pantry
#[inline]
pub const fn groceries() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "groceries",
        r#"<path d="M10 15h4"/><path d="M19.424 11.095a2.5 2.5 0 0 0 .471-2.309 2 2 0 0 0 .424-3.286 2 2 0 0 0-2.143-3.322 2 2 0 0 0-.676.502 2 2 0 0 0-3.287.424 2.5 2.5 0 0 0-3.189 2.06A3 3 0 0 0 12 11l4-4"/><path d="M4 12.006A1 1 0 0 1 4.994 11H19a1 1 0 0 1 1 1v7a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/><path d="M7 11a4 4 0 0 1-4-4V5a1 1 0 0 1 1-1h2a4 4 0 0 1 3.584 2.222"/>"#,
    ))
}

/// `group` – cubes, packages, parts, units, collection, cluster, gather, dashed
#[inline]
pub const fn group() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "group",
        r#"<path d="M3 7V5c0-1.1.9-2 2-2h2"/><path d="M17 3h2c1.1 0 2 .9 2 2v2"/><path d="M21 17v2c0 1.1-.9 2-2 2h-2"/><path d="M7 21H5c-1.1 0-2-.9-2-2v-2"/><rect width="7" height="5" x="7" y="7" rx="1"/><rect width="7" height="5" x="10" y="12" rx="1"/>"#,
    ))
}

/// `guitar` – acoustic, instrument, strings, riff, rock, band, country, concert
#[inline]
pub const fn guitar() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "guitar",
        r#"<path d="m11.9 12.1 4.514-4.514"/><path d="M20.1 2.3a1 1 0 0 0-1.4 0l-1.114 1.114A2 2 0 0 0 17 4.828v1.344a2 2 0 0 1-.586 1.414A2 2 0 0 1 17.828 7h1.344a2 2 0 0 0 1.414-.586L21.7 5.3a1 1 0 0 0 0-1.4z"/><path d="m6 16 2 2"/><path d="M8.23 9.85A3 3 0 0 1 11 8a5 5 0 0 1 5 5 3 3 0 0 1-1.85 2.77l-.92.38A2 2 0 0 0 12 18a4 4 0 0 1-4 4 6 6 0 0 1-6-6 4 4 0 0 1 4-4 2 2 0 0 0 1.85-1.23z"/>"#,
    ))
}

/// `guitar-electric` – acoustic, instrument, strings, riff, rock, band, country, concert
#[inline]
pub const fn guitar_electric() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "guitar-electric",
        r#"<path d="m12.172 11.828 4.242-4.242"/><path d="M16.414 7.586A2 2 0 0 0 17 6.172V5a2 2 0 0 1 1.177-1.823L20.59 2.09a1 1 0 0 1 1.32 1.32l-1.088 2.412A2 2 0 0 1 19 7h-1a2 2 0 0 0-1.586.586"/><path d="m6 16 2 2"/><path d="M8.23 9.85a3 3 0 0 1 1.28-1.454 1 1 0 0 1 1.496.815 4 4 0 0 0 3.783 3.783 1 1 0 0 1 .815 1.496 3 3 0 0 1-1.454 1.28l-.92.38A2 2 0 0 0 12 18a4 4 0 0 1-4 4 6 6 0 0 1-6-6 4 4 0 0 1 4-4 2 2 0 0 0 1.85-1.23z"/>"#,
    ))
}

/// `half-note` – audio, music, sound, note, crotchet, minim, quarter note
#[doc(alias = "music_3")]
#[inline]
pub const fn half_note() -> Icon {
    Icon::Svg(SvgIcon::lucide("half-note", r#"<circle cx="12" cy="18" r="4"/><path d="M16 18V2"/>"#))
}

/// `ham` – food, pork, pig, meat, bone, hock, knuckle, gammon
#[inline]
pub const fn ham() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ham",
        r#"<path d="M13.144 21.144A7.274 10.445 45 1 0 2.856 10.856"/><path d="M13.144 21.144A7.274 4.365 45 0 0 2.856 10.856a7.274 4.365 45 0 0 10.288 10.288"/><path d="M16.565 10.435 18.6 8.4a2.501 2.501 0 1 0 1.65-4.65 2.5 2.5 0 1 0-4.66 1.66l-2.024 2.025"/><path d="m8.5 16.5-1-1"/>"#,
    ))
}

/// `hamburger` – burger, cheeseburger, meat, beef, patty, bun, fast food, junk food
#[inline]
pub const fn hamburger() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hamburger",
        r#"<path d="M12 16H4a2 2 0 1 1 0-4h16a2 2 0 1 1 0 4h-4.25"/><path d="M5 12a2 2 0 0 1-2-2 9 7 0 0 1 18 0 2 2 0 0 1-2 2"/><path d="M5 16a2 2 0 0 0-2 2 3 3 0 0 0 3 3h12a3 3 0 0 0 3-3 2 2 0 0 0-2-2"/><path d="m6.67 12 6.13 4.6a2 2 0 0 0 2.8-.4l3.15-4.2"/>"#,
    ))
}

/// `hammer` – mallet, nails, diy, toolbox, build, construction
#[inline]
pub const fn hammer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hammer",
        r#"<path d="m15 12-9.373 9.373a1 1 0 0 1-3.001-3L12 9"/><path d="m18 15 4-4"/><path d="m21.5 11.5-1.914-1.914A2 2 0 0 1 19 8.172v-.344a2 2 0 0 0-.586-1.414l-1.657-1.657A6 6 0 0 0 12.516 3H9l1.243 1.243A6 6 0 0 1 12 8.485V10l2 2h1.172a2 2 0 0 1 1.414.586L18.5 14.5"/>"#,
    ))
}

/// `hand` – wave, move, mouse, grab, welcome, hello, hi, greeting
#[inline]
pub const fn hand() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand",
        r#"<path d="M18 11V6a2 2 0 0 0-2-2 2 2 0 0 0-2 2"/><path d="M14 10V4a2 2 0 0 0-2-2 2 2 0 0 0-2 2v2"/><path d="M10 10.5V6a2 2 0 0 0-2-2 2 2 0 0 0-2 2v8"/><path d="M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15"/>"#,
    ))
}

/// `hand-coins` – savings, banking, money, finance, offers, mortgage, payment, received
#[inline]
pub const fn hand_coins() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand-coins",
        r#"<path d="M11 15h2a2 2 0 1 0 0-4h-3c-.6 0-1.1.2-1.4.6L3 17"/><path d="m7 21 1.6-1.4c.3-.4.8-.6 1.4-.6h4c1.1 0 2.1-.4 2.8-1.2l4.6-4.4a2 2 0 0 0-2.75-2.91l-4.2 3.9"/><path d="m2 16 6 6"/><circle cx="16" cy="9" r="2.9"/><circle cx="6" cy="5" r="3"/>"#,
    ))
}

/// `hand-fist` – clench, strength, power, unity, solidarity, rebellion, victory, triumph
#[inline]
pub const fn hand_fist() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand-fist",
        r#"<path d="M12.035 17.012a3 3 0 0 0-3-3l-.311-.002a.72.72 0 0 1-.505-1.229l1.195-1.195A2 2 0 0 1 10.828 11H12a2 2 0 0 0 0-4H9.243a3 3 0 0 0-2.122.879l-2.707 2.707A4.83 4.83 0 0 0 3 14a8 8 0 0 0 8 8h2a8 8 0 0 0 8-8V7a2 2 0 1 0-4 0v2a2 2 0 1 0 4 0"/><path d="M13.888 9.662A2 2 0 0 0 17 8V5a2 2 0 1 0-4 0"/><path d="M9 5a2 2 0 1 0-4 0v5"/><path d="M9 7V4a2 2 0 1 1 4 0v3.268"/>"#,
    ))
}

/// `hand-grab` – hand
#[doc(alias = "grab")]
#[inline]
pub const fn hand_grab() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand-grab",
        r#"<path d="M18 11.5V9a2 2 0 0 0-2-2 2 2 0 0 0-2 2v1.4"/><path d="M14 10V8a2 2 0 0 0-2-2 2 2 0 0 0-2 2v2"/><path d="M10 9.9V9a2 2 0 0 0-2-2 2 2 0 0 0-2 2v5"/><path d="M6 14a2 2 0 0 0-2-2 2 2 0 0 0-2 2"/><path d="M18 11a2 2 0 1 1 4 0v3a8 8 0 0 1-8 8h-4a8 8 0 0 1-8-8 2 2 0 1 1 4 0"/>"#,
    ))
}

/// `hand-heart` – favorite, favourite, like, love, save, wishlist, reaction, health
#[inline]
pub const fn hand_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand-heart",
        r#"<path d="M11 14h2a2 2 0 0 0 0-4h-3c-.6 0-1.1.2-1.4.6L3 16"/><path d="m14.45 13.39 5.05-4.694C20.196 8 21 6.85 21 5.75a2.75 2.75 0 0 0-4.797-1.837.276.276 0 0 1-.406 0A2.75 2.75 0 0 0 11 5.75c0 1.2.802 2.248 1.5 2.946L16 11.95"/><path d="m2 15 6 6"/><path d="m7 20 1.6-1.4c.3-.4.8-.6 1.4-.6h4c1.1 0 2.1-.4 2.8-1.2l4.6-4.4a1 1 0 0 0-2.75-2.91"/>"#,
    ))
}

/// `hand-helping` – agreement, help, proposal, charity, begging, terms
#[doc(alias = "helping_hand")]
#[inline]
pub const fn hand_helping() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand-helping",
        r#"<path d="M11 12h2a2 2 0 1 0 0-4h-3c-.6 0-1.1.2-1.4.6L3 14"/><path d="m7 18 1.6-1.4c.3-.4.8-.6 1.4-.6h4c1.1 0 2.1-.4 2.8-1.2l4.6-4.4a2 2 0 0 0-2.75-2.91l-4.2 3.9"/><path d="m2 13 6 6"/>"#,
    ))
}

/// `hand-metal` – rock
#[inline]
pub const fn hand_metal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand-metal",
        r#"<path d="M18 12.5V10a2 2 0 0 0-2-2 2 2 0 0 0-2 2v1.4"/><path d="M14 11V9a2 2 0 1 0-4 0v2"/><path d="M10 10.5V5a2 2 0 1 0-4 0v9"/><path d="m7 15-1.76-1.76a2 2 0 0 0-2.83 2.82l3.6 3.6C7.5 21.14 9.2 22 12 22h2a8 8 0 0 0 8-8V7a2 2 0 1 0-4 0v5"/>"#,
    ))
}

/// `hand-platter` – waiter, waitress, restaurant, table service, served, dinner, dining, meal
#[inline]
pub const fn hand_platter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand-platter",
        r#"<path d="M12 3V2"/><path d="m15.4 17.4 3.2-2.8a2 2 0 1 1 2.8 2.9l-3.6 3.3c-.7.8-1.7 1.2-2.8 1.2h-4c-1.1 0-2.1-.4-2.8-1.2l-1.302-1.464A1 1 0 0 0 6.151 19H5"/><path d="M2 14h12a2 2 0 0 1 0 4h-2"/><path d="M4 10h16"/><path d="M5 10a7 7 0 0 1 14 0"/><path d="M5 14v6a1 1 0 0 1-1 1H2"/>"#,
    ))
}

/// `hand-truck` – dolly, trolley, cart, delivery, moving, warehouse, logistics, shipping
#[inline]
pub const fn hand_truck() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hand-truck",
        r#"<path d="m15.614 7.108-2.115-4.53a1 1 0 0 0-1.329-.484l-2.3 1.073a1 1 0 0 0-.484 1.33l4.783 10.247a1 1 0 0 0 1.329.483l5.925-2.765a1 1 0 0 0 .483-1.329l-2.245-4.81a1 1 0 0 0-1.329-.484l-6.831 3.188"/><path d="M2 3.268a2 2 0 0 1 2.812.886l7 15a2 2 0 0 0 2.659.967L20 17.54"/><circle cx="10" cy="20" r="2"/>"#,
    ))
}

/// `handbag` – bag, baggage, carry, clutch, fashion, luggage, purse, tote
#[inline]
pub const fn handbag() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "handbag",
        r#"<path d="M2.048 18.566A2 2 0 0 0 4 21h16a2 2 0 0 0 1.952-2.434l-2-9A2 2 0 0 0 18 8H6a2 2 0 0 0-1.952 1.566z"/><path d="M8 11V6a4 4 0 0 1 8 0v5"/>"#,
    ))
}

/// `handle-bottom-right` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn handle_bottom_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("handle-bottom-right", r#"<path d="M21 8 8 21"/><path d="m21 15-6 6"/>"#))
}

/// `hands-folded` – prayer, namaste, anjali mudra, blessing, worship, spiritual, religious, please
#[inline]
pub const fn hands_folded() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hands-folded",
        r#"<path d="M12 14V4a2 2 0 0 0-4 0v3c0 1.5-1 3-1 4v1c0 1-.667 1.667-1 2l-3.5 3.5"/><path d="M12 4a2 2 0 0 1 4 0v3c0 1.5 1 3 1 4v1c0 1 .667 1.667 1 2l3.5 3.5"/><path d="m17.5 21.5-4.328-4.328A4 4 0 0 1 12 14.343a4 4 0 0 1-1.172 2.829L6.5 21.5"/><path d="m2 17 5 5"/><path d="m22 17-5 5"/>"#,
    ))
}

/// `handshake` – agreement, partnership, deal, business, assistance, cooperation, friendship, union
#[inline]
pub const fn handshake() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "handshake",
        r#"<path d="m11 17 2 2a1 1 0 1 0 3-3"/><path d="m14 14 2.5 2.5a1 1 0 1 0 3-3l-3.88-3.88a3 3 0 0 0-4.24 0l-.88.88a1 1 0 1 1-3-3l2.81-2.81a5.79 5.79 0 0 1 7.06-.87l.47.28a2 2 0 0 0 1.42.25L21 4"/><path d="m21 3 1 11h-2"/><path d="M3 3 2 14l6.5 6.5a1 1 0 1 0 3-3"/><path d="M3 4h8"/>"#,
    ))
}

/// `hard-drive` – computer, server, memory, data, ssd, disk, hard disk, storage
#[inline]
pub const fn hard_drive() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hard-drive",
        r#"<path d="M10 16h.01"/><path d="M2.212 11.577a2 2 0 0 0-.212.896V18a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-5.527a2 2 0 0 0-.212-.896L18.55 5.11A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><path d="M21.946 12.013H2.054"/><path d="M6 16h.01"/>"#,
    ))
}

/// `hard-drive-download` – computer, server, memory, data, ssd, disk, hard disk, storage
#[inline]
pub const fn hard_drive_download() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hard-drive-download",
        r#"<path d="M10 18h.01"/><path d="M12 2v8"/><path d="m15 7-3 3-3-3"/><path d="M6 18h.01"/><rect x="2" y="14" width="20" height="8" rx="2"/>"#,
    ))
}

/// `hard-drive-upload` – computer, server, memory, data, ssd, disk, hard disk, storage
#[inline]
pub const fn hard_drive_upload() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hard-drive-upload",
        r#"<path d="M10 18h.01"/><path d="M12 2v8"/><rect x="2" y="14" width="20" height="8" rx="2"/><path d="M6 18h.01"/><path d="m15 5-3-3-3 3"/>"#,
    ))
}

/// `hard-hat` – helmet, construction, safety
#[inline]
pub const fn hard_hat() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hard-hat",
        r#"<path d="M10 10V5a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1v5"/><path d="M14 6a6 6 0 0 1 6 6v3"/><path d="M4 15v-3a6 6 0 0 1 6-6"/><rect x="2" y="15" width="20" height="4" rx="1"/>"#,
    ))
}

/// `hash` – hashtag, number, pound
#[inline]
pub const fn hash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hash",
        r#"<line x1="4" x2="20" y1="9" y2="9"/><line x1="4" x2="20" y1="15" y2="15"/><line x1="10" x2="8" y1="3" y2="21"/><line x1="16" x2="14" y1="3" y2="21"/>"#,
    ))
}

/// `hat-glasses` – incognito, disguise, costume, masked, anonymous, anonymity, privacy, private browsing
#[inline]
pub const fn hat_glasses() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hat-glasses",
        r#"<path d="M14 18a2 2 0 0 0-4 0"/><path d="m19 11-2.11-6.657a2 2 0 0 0-2.752-1.148l-1.276.61A2 2 0 0 1 12 4H8.5a2 2 0 0 0-1.925 1.456L5 11"/><path d="M2 11h20"/><circle cx="17" cy="18" r="3"/><circle cx="7" cy="18" r="3"/>"#,
    ))
}

/// `haze` – mist, fog
#[inline]
pub const fn haze() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "haze",
        r#"<path d="m5.2 6.2 1.4 1.4"/><path d="M2 13h2"/><path d="M20 13h2"/><path d="m17.4 7.6 1.4-1.4"/><path d="M22 17H2"/><path d="M22 21H2"/><path d="M16 13a4 4 0 0 0-8 0"/><path d="M12 5V2.5"/>"#,
    ))
}

/// `hd` – alphabet, character, text, font, typography, tv, resolution, video
#[inline]
pub const fn hd() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hd",
        r#"<path d="M10 12H6"/><path d="M10 15V9"/><path d="M14 14.5a.5.5 0 0 0 .5.5h1a2.5 2.5 0 0 0 2.5-2.5v-1A2.5 2.5 0 0 0 15.5 9h-1a.5.5 0 0 0-.5.5z"/><path d="M6 15V9"/><rect x="2" y="5" width="20" height="14" rx="2"/>"#,
    ))
}

/// `hdmi-port` – socket, plug, slot, controller, connector, interface, console, signal
#[inline]
pub const fn hdmi_port() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hdmi-port",
        r#"<path d="M22 9a1 1 0 0 0-1-1H3a1 1 0 0 0-1 1v4a1 1 0 0 0 1 1h.5a2 2 0 0 1 1.6.8l.3.4A2 2 0 0 0 7 16h10a2 2 0 0 0 1.6-.8l.3-.4a2 2 0 0 1 1.6-.8h.5a1 1 0 0 0 1-1z"/><path d="M8 12h8"/>"#,
    ))
}

/// `heading-1` – html, markup, markdown, alphabet, character, text, font, typography
#[inline]
pub const fn heading_1() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heading-1",
        r#"<path d="M4 12h8"/><path d="M4 18V6"/><path d="M12 18V6"/><path d="m17 12 3-2v8"/>"#,
    ))
}

/// `heading-2` – html, markup, markdown, alphabet, character, text, font, typography
#[inline]
pub const fn heading_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heading-2",
        r#"<path d="M4 12h8"/><path d="M4 18V6"/><path d="M12 18V6"/><path d="M21 18h-4c0-4 4-3 4-6 0-1.5-2-2.5-4-1"/>"#,
    ))
}

/// `heading-3` – html, markup, markdown, alphabet, character, text, font, typography
#[inline]
pub const fn heading_3() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heading-3",
        r#"<path d="M4 12h8"/><path d="M4 18V6"/><path d="M12 18V6"/><path d="M17.5 10.5c1.7-1 3.5 0 3.5 1.5a2 2 0 0 1-2 2"/><path d="M17 17.5c2 1.5 4 .3 4-1.5a2 2 0 0 0-2-2"/>"#,
    ))
}

/// `heading-4` – html, markup, markdown, alphabet, character, text, font, typography
#[inline]
pub const fn heading_4() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heading-4",
        r#"<path d="M12 18V6"/><path d="M17 10v3a1 1 0 0 0 1 1h3"/><path d="M21 10v8"/><path d="M4 12h8"/><path d="M4 18V6"/>"#,
    ))
}

/// `heading-5` – html, markup, markdown, alphabet, character, text, font, typography
#[inline]
pub const fn heading_5() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heading-5",
        r#"<path d="M4 12h8"/><path d="M4 18V6"/><path d="M12 18V6"/><path d="M17 13v-3h4"/><path d="M17 17.7c.4.2.8.3 1.3.3 1.5 0 2.7-1.1 2.7-2.5S19.8 13 18.3 13H17"/>"#,
    ))
}

/// `heading-6` – html, markup, markdown, alphabet, character, text, font, typography
#[inline]
pub const fn heading_6() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heading-6",
        r#"<path d="M4 12h8"/><path d="M4 18V6"/><path d="M12 18V6"/><circle cx="19" cy="16" r="2"/><path d="M20 10c-2 2-3 3.5-3 6"/>"#,
    ))
}

/// `headphone-off` – off, disable, hide, restricted, turn off, block, /, cancel
#[inline]
pub const fn headphone_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "headphone-off",
        r#"<path d="M21 14h-1.343"/><path d="M9.128 3.47A9 9 0 0 1 21 12v3.343"/><path d="m2 2 20 20"/><path d="M20.414 20.414A2 2 0 0 1 19 21h-1a2 2 0 0 1-2-2v-3"/><path d="M3 14h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-7a9 9 0 0 1 2.636-6.364"/>"#,
    ))
}

/// `headphones` – music, audio, sound
#[inline]
pub const fn headphones() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "headphones",
        r#"<path d="M3 14h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-7a9 9 0 0 1 18 0v7a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3"/>"#,
    ))
}

/// `headset` – music, audio, sound, gaming, headphones, headset, call, center
#[inline]
pub const fn headset() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "headset",
        r#"<path d="M3 11h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zm0 0a9 9 0 1 1 18 0m0 0v5a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2z"/><path d="M21 16v2a4 4 0 0 1-4 4h-5"/>"#,
    ))
}

/// `heart` – favorite, favourite, like, love, save, wishlist, reaction, health
#[inline]
pub const fn heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heart",
        r#"<path d="M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5"/>"#,
    ))
}

/// `heart-crack` – heartbreak, sadness, emotion
#[inline]
pub const fn heart_crack() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heart-crack",
        r#"<path d="M12.409 5.824c-.702.792-1.15 1.496-1.415 2.166l2.153 2.156a.5.5 0 0 1 0 .707l-2.293 2.293a.5.5 0 0 0 0 .707L12 15"/><path d="M13.508 20.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5a5.5 5.5 0 0 1 9.591-3.677.6.6 0 0 0 .818.001A5.5 5.5 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5z"/>"#,
    ))
}

/// `heart-handshake` – agreement, charity, help, deal, terms, emotion, together, handshake
#[inline]
pub const fn heart_handshake() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heart-handshake",
        r#"<path d="M19.414 14.414C21 12.828 22 11.5 22 9.5a5.5 5.5 0 0 0-9.591-3.676.6.6 0 0 1-.818.001A5.5 5.5 0 0 0 2 9.5c0 2.3 1.5 4 3 5.5l5.535 5.362a2 2 0 0 0 2.879.052 2.12 2.12 0 0 0-.004-3 2.124 2.124 0 1 0 3-3 2.124 2.124 0 0 0 3.004 0 2 2 0 0 0 0-2.828l-1.881-1.882a2.41 2.41 0 0 0-3.409 0l-1.71 1.71a2 2 0 0 1-2.828 0 2 2 0 0 1 0-2.828l2.823-2.762"/>"#,
    ))
}

/// `heart-minus` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn heart_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heart-minus",
        r#"<path d="m14.876 18.99-1.368 1.323a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5a5.2 5.2 0 0 1-.244 1.572"/><path d="M15 15h6"/>"#,
    ))
}

/// `heart-off` – off, disable, hide, restricted, turn off, block, /, cancel
#[inline]
pub const fn heart_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heart-off",
        r#"<path d="M10.5 4.893a5.5 5.5 0 0 1 1.091.931.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 1.872-1.002 3.356-2.187 4.655"/><path d="m16.967 16.967-3.459 3.346a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5a5.5 5.5 0 0 1 2.747-4.761"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `heart-plus` – favorite, favourite, like, love, save, wishlist, reaction, health
#[inline]
pub const fn heart_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heart-plus",
        r#"<path d="m14.479 19.374-.971.939a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5a5.2 5.2 0 0 1-.219 1.49"/><path d="M15 15h6"/><path d="M18 12v6"/>"#,
    ))
}

/// `heart-pulse` – heartbeat, pulse, health, medical, blood pressure, cardiac, systole, diastole
#[inline]
pub const fn heart_pulse() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heart-pulse",
        r#"<path d="M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5"/><path d="M3.22 13H9.5l.5-1 2 4.5 2-7 1.5 3.5h5.27"/>"#,
    ))
}

/// `heart-x` – x, remove, delete, cancel, clear, close, discard, dismiss
#[inline]
pub const fn heart_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heart-x",
        r#"<path d="m15.5 12.5 5 5"/><path d="m20.5 12.5-5 5"/><path d="M21.955 8.774a5.5 5.5 0 0 0-9.546-2.95.6.6 0 0 1-.818 0A5.5 5.5 0 0 0 2 9.5c0 2.3 1.5 4 3 5.5l5.508 5.332a2 2 0 0 0 2.57.352"/>"#,
    ))
}

/// `heater` – heating, warmth, comfort, fire, stove, electric, electronics, amenities
#[inline]
pub const fn heater() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "heater",
        r#"<path d="M11 8c2-3-2-3 0-6"/><path d="M15.5 8c2-3-2-3 0-6"/><path d="M6 10h.01"/><path d="M6 14h.01"/><path d="M10 16v-4"/><path d="M14 16v-4"/><path d="M18 16v-4"/><path d="M20 6a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h3"/><path d="M5 20v2"/><path d="M19 20v2"/>"#,
    ))
}

/// `helicopter` – transport, flying, rotor, aviation, helipad, gear, flyer, technology
#[inline]
pub const fn helicopter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "helicopter",
        r#"<path d="M11 17v4"/><path d="M14 3v8a2 2 0 0 0 2 2h5.865"/><path d="M17 17v4"/><path d="M18 17a4 4 0 0 0 4-4 8 6 0 0 0-8-6 6 5 0 0 0-6 5v3a2 2 0 0 0 2 2z"/><path d="M2 10v5"/><path d="M6 3h16"/><path d="M7 21h14"/><path d="M8 13H2"/>"#,
    ))
}

/// `hexagon` – shape, node.js, logo
#[inline]
pub const fn hexagon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hexagon",
        r#"<path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16"/>"#,
    ))
}

/// `highlighter` – mark, text
#[inline]
pub const fn highlighter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "highlighter",
        r#"<path d="m9 11-6 6v3h9l3-3"/><path d="m22 12-4.6 4.6a2 2 0 0 1-2.8 0l-5.2-5.2a2 2 0 0 1 0-2.8L14 4"/>"#,
    ))
}

/// `hiking-stick` – hiking, walking, stick, trekking, trail, pole, backpacking, outdoors
#[inline]
pub const fn hiking_stick() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hiking-stick",
        r#"<path d="M13.5 10.5 2 22"/><path d="M16.352 11.648a1.205 1.205 0 0 1-1.704 0l-2.296-2.296a1.205 1.205 0 0 1 0-1.704l.72-.72a2 2 0 0 1 1.022-.546l.599-.12a2 2 0 0 0 1.569-1.57l.12-.598a2 2 0 0 1 .546-1.022l.72-.72a1.205 1.205 0 0 1 1.704 0l2.296 2.296a1.205 1.205 0 0 1 0 1.704l-6.02 6.02a1 1 0 1 0 3 3l.201-.201A7.4 7.4 0 0 0 21 9.93V7"/><path d="m6 21-3-3"/>"#,
    ))
}

/// `hockey-stick` – sport, campus, puck, athlete, ice, player, goal, cricket
#[doc(alias = "ice_hockey")]
#[inline]
pub const fn hockey_stick() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hockey-stick",
        r#"<path d="M11 4v4c0 1.1-2.025 2-4.5 2S2 9.1 2 8V4"/><path d="M18.21 3.106a2 2 0 0 1 3.579 1.789l-6.895 13.789A6 6 0 0 1 9.529 22H4.5a1 1 0 0 1 0-5h5.528a2 2 0 0 0 1.788-1.105z"/><path d="m18.59 11.295-3.578-1.789"/><path d="m20.79 6.895-3.578-1.789"/><path d="M7 17v5"/><ellipse cx="6.5" cy="4" rx="4.5" ry="2"/>"#,
    ))
}

/// `hole` – opening, cavity, pit, void, tunnel, portal, bore, aperture
#[inline]
pub const fn hole() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hole",
        r#"<path d="M2.57 14a10 6 0 0 1 18.86 0"/><ellipse cx="12" cy="12" rx="10" ry="6"/>"#,
    ))
}

/// `hop` – beer, brewery, drink
#[inline]
pub const fn hop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hop",
        r#"<path d="M10.82 16.12c1.69.6 3.91.79 5.18.85.55.03 1-.42.97-.97-.06-1.27-.26-3.5-.85-5.18"/><path d="M11.5 6.5c1.64 0 5-.38 6.71-1.07.52-.2.55-.82.12-1.17A10 10 0 0 0 4.26 18.33c.35.43.96.4 1.17-.12.69-1.71 1.07-5.07 1.07-6.71 1.34.45 3.1.9 4.88.62a.88.88 0 0 0 .73-.74c.3-2.14-.15-3.5-.61-4.88"/><path d="M15.62 16.95c.2.85.62 2.76.5 4.28a.77.77 0 0 1-.9.7 16.6 16.6 0 0 1-4.08-1.36"/><path d="M16.13 21.05c1.65.63 3.68.84 4.87.91a.9.9 0 0 0 .96-.96 17.7 17.7 0 0 0-.9-4.87"/><path d="M16.94 15.62c.86.2 2.77.62 4.29.5a.77.77 0 0 0 .7-.9 16.6 16.6 0 0 0-1.36-4.08"/><path d="M17.99 5.52a20.8 20.8 0 0 1 3.15 4.5.8.8 0 0 1-.68 1.13c-2.33.2-5.3-.32-8.27-1.57"/><path d="M4.93 4.93 3 3a.7.7 0 0 1 0-1"/><path d="M9.58 12.18c1.24 2.98 1.77 5.95 1.57 8.28a.8.8 0 0 1-1.13.68 20.8 20.8 0 0 1-4.5-3.15"/>"#,
    ))
}

/// `hop-off` – beer, brewery, drink, off, disable, hide, restricted, turn off
#[inline]
pub const fn hop_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hop-off",
        r#"<path d="M10.82 16.12c1.69.6 3.91.79 5.18.85.28.01.53-.09.7-.27"/><path d="M11.14 20.57c.52.24 2.44 1.12 4.08 1.37.46.06.86-.25.9-.71.12-1.52-.3-3.43-.5-4.28"/><path d="M16.13 21.05c1.65.63 3.68.84 4.87.91a.9.9 0 0 0 .7-.26"/><path d="M17.99 5.52a20.8 20.8 0 0 1 3.15 4.5.8.8 0 0 1-.68 1.13c-1.17.1-2.5.02-3.9-.25"/><path d="M20.57 11.14c.24.52 1.12 2.44 1.37 4.08.04.3-.08.59-.31.75"/><path d="M4.93 4.93a10 10 0 0 0-.67 13.4c.35.43.96.4 1.17-.12.69-1.71 1.07-5.07 1.07-6.71 1.34.45 3.1.9 4.88.62a.85.85 0 0 0 .48-.24"/><path d="M5.52 17.99c1.05.95 2.91 2.42 4.5 3.15a.8.8 0 0 0 1.13-.68c.2-2.34-.33-5.3-1.57-8.28"/><path d="M8.35 2.68a10 10 0 0 1 9.98 1.58c.43.35.4.96-.12 1.17-1.5.6-4.3.98-6.07 1.05"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `hospital` – infirmary, sanatorium, healthcare, doctor, hospice, clinic, emergency room, ward
#[inline]
pub const fn hospital() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hospital",
        r#"<path d="M12 7v4"/><path d="M14 21v-3a2 2 0 0 0-4 0v3"/><path d="M14 9h-4"/><path d="M18 11h2a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-9a2 2 0 0 1 2-2h2"/><path d="M18 21V5a2 2 0 0 0-2-2H8a2 2 0 0 0-2 2v16"/>"#,
    ))
}

/// `hot-air-balloon` – aircraft, flight, adventure, travel, sky, celebration, festive
#[inline]
pub const fn hot_air_balloon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hot-air-balloon",
        r#"<path d="M11.5 18C10 15 9 12 9 9a3 7 0 0 1 6 0c0 3-1 6-2.5 9"/><path d="M15 18c3-3 5-5 5-9A8 7 0 0 0 4 9c0 4 2 6 5 9"/><path d="M15 18H9v3a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1z"/>"#,
    ))
}

/// `hotel` – building, hostel, motel, inn
#[inline]
pub const fn hotel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hotel",
        r#"<path d="M10 22v-6.57"/><path d="M12 11h.01"/><path d="M12 7h.01"/><path d="M14 15.43V22"/><path d="M15 16a5 5 0 0 0-6 0"/><path d="M16 11h.01"/><path d="M16 7h.01"/><path d="M8 11h.01"/><path d="M8 7h.01"/><rect x="4" y="2" width="16" height="20" rx="2"/>"#,
    ))
}

/// `hourglass` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn hourglass() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hourglass",
        r#"<path d="M5 22h14"/><path d="M5 2h14"/><path d="M17 22v-4.172a2 2 0 0 0-.586-1.414L12 12l-4.414 4.414A2 2 0 0 0 7 17.828V22"/><path d="M7 2v4.172a2 2 0 0 0 .586 1.414L12 12l4.414-4.414A2 2 0 0 0 17 6.172V2"/>"#,
    ))
}

/// `hourglass-cog` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn hourglass_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "hourglass-cog",
        r#"<path d="m14.305 19.53.923-.382"/><path d="m15.228 16.852-.923-.383"/><path d="m16.852 15.228-.383-.923"/><path d="m16.852 20.772-.383.924"/><path d="M17 2v4.172a2 2 0 0 1-.586 1.414l-8.828 8.828A2 2 0 0 0 7 17.828V22"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.696-.382-.924"/><path d="m20.772 16.852.924-.383"/><path d="m20.772 19.148.924.383"/><path d="M5 22h6.159"/><path d="M5 2h14"/><path d="M7 2v4.172a2 2 0 0 0 .586 1.414l5.188 5.188"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `house` – home, living, building, residence, architecture, homepage
#[doc(alias = "home")]
#[inline]
pub const fn house() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house",
        r#"<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#,
    ))
}

/// `house-arrow-left` – home, living, building, residence, architecture, homepage, direction, movement
#[inline]
pub const fn house_arrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house-arrow-left",
        r#"<path d="M12.343 21H5a2 2 0 0 1-2-2v-9a2 2 0 0 1 .709-1.527l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10.001v2.354"/><path d="m18 15-3 3"/><path d="M21 18h-6l3 3"/><path d="M9 21v-8a1 1 0 0 1 1-.999h4a1 1 0 0 1 .857.485"/>"#,
    ))
}

/// `house-arrow-right` – home, living, building, residence, architecture, homepage, direction, movement
#[inline]
pub const fn house_arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house-arrow-right",
        r#"<path d="M12.353 21H5a2 2 0 0 1-2-2v-9a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v2.344"/><path d="M14.87 12.508A1 1 0 0 0 14 12h-4a1 1 0 0 0-1 1v8"/><path d="m17.999 21 3-3h-6"/><path d="m20.999 18-3-3"/>"#,
    ))
}

/// `house-cog` – home, living, building, residence, architecture, homepage, cog, cogwheel
#[inline]
pub const fn house_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house-cog",
        r#"<path d="M10.584 21H5a2 2 0 0 1-2-2v-9a2 2 0 0 1 .709-1.527l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10.001v.583"/><path d="M14 12h-4a1 1 0 0 0-1 1v8"/><path d="m14.305 19.53.923-.382"/><path d="m15.229 16.852-.924-.383"/><path d="m16.852 15.228-.383-.923"/><path d="m16.852 20.773-.383.924"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.697-.382-.924"/><path d="m20.773 16.852.922-.383"/><path d="m20.773 19.148.922.383"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `house-heart` – home, living, building, residence, architecture, homepage, favorite, favourite
#[inline]
pub const fn house_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house-heart",
        r#"<path d="M8.62 13.8A2.25 2.25 0 1 1 12 10.836a2.25 2.25 0 1 1 3.38 2.966l-2.626 2.856a.998.998 0 0 1-1.507 0z"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#,
    ))
}

/// `house-plug` – home, living, building, residence, architecture, homepage, autarky, energy
#[inline]
pub const fn house_plug() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house-plug",
        r#"<path d="M10 12V8.964"/><path d="M14 12V8.964"/><path d="M15 12a1 1 0 0 1 1 1v2a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-2a1 1 0 0 1 1-1z"/><path d="M8.5 21H5a2 2 0 0 1-2-2v-9a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2h-5a2 2 0 0 1-2-2v-2"/>"#,
    ))
}

/// `house-plus` – home, living, building, residence, architecture, homepage, plus, add
#[inline]
pub const fn house_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house-plus",
        r#"<path d="M12.35 21H5a2 2 0 0 1-2-2v-9a2 2 0 0 1 .71-1.53l7-6a2 2 0 0 1 2.58 0l7 6A2 2 0 0 1 21 10v2.35"/><path d="M14.8 12.4a1 1 0 0 0-.8-.4h-4a1 1 0 0 0-1 1v8"/><path d="M15 18h6"/><path d="M18 15v6"/>"#,
    ))
}

/// `house-plus-center` – home, living, building, residence, architecture, homepage, plus, add
#[inline]
pub const fn house_plus_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house-plus-center",
        r#"<path d="M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M12 10v6"/><path d="M9 13h6"/>"#,
    ))
}

/// `house-wifi` – home, living, building, residence, architecture, homepage, connection, signal
#[inline]
pub const fn house_wifi() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "house-wifi",
        r#"<path d="M9.5 13.866a4 4 0 0 1 5 .01"/><path d="M12 17h.01"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M7 10.754a8 8 0 0 1 10 0"/>"#,
    ))
}

/// `houses` – homes, housing, estate, living, buildings, development, residences, residential
#[inline]
pub const fn houses() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "houses",
        r#"<path d="m12.681 4.24.834-.715a1.45 1.45 0 0 1 1.88 0l5.09 4.364A1.45 1.45 0 0 1 21 9v6.546a1.45 1.45 0 0 1-1 1.381"/><path d="M15.485 11.889A1.45 1.45 0 0 1 16 13v6.546A1.454 1.454 0 0 1 14.546 21H4.364a1.454 1.454 0 0 1-1.454-1.454V13a1.45 1.45 0 0 1 .515-1.111l5.09-4.364a1.45 1.45 0 0 1 1.88 0z"/><path d="M7.41 20.546v-4a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1v4"/>"#,
    ))
}

/// `ice-cream-bowl` – gelato, food, dessert, dish, restaurant, course, meal
#[doc(alias = "ice_cream_2")]
#[inline]
pub const fn ice_cream_bowl() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ice-cream-bowl",
        r#"<path d="M12 17c5 0 8-2.69 8-6H4c0 3.31 3 6 8 6m-4 4h8m-4-3v3M5.14 11a3.5 3.5 0 1 1 6.71 0"/><path d="M12.14 11a3.5 3.5 0 1 1 6.71 0"/><path d="M15.5 6.5a3.5 3.5 0 1 0-7 0"/>"#,
    ))
}

/// `ice-cream-cone` – gelato, food
#[doc(alias = "ice_cream")]
#[inline]
pub const fn ice_cream_cone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ice-cream-cone",
        r#"<path d="m7 11 4.08 10.35a1 1 0 0 0 1.84 0L17 11"/><path d="M17 7A5 5 0 0 0 7 7"/><path d="M17 7a2 2 0 0 1 0 4H7a2 2 0 0 1 0-4"/>"#,
    ))
}

/// `ice-skate` – skates, ice rink, figure skating, speed skating, boots, shoes, footwear, winter
#[inline]
pub const fn ice_skate() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ice-skate",
        r#"<path d="M12 3 6.45 4.585A2 2 0 0 0 5 6.51V16a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2 3 3 0 0 0-1.8-2.8L12 11l-3 1"/><path d="M12 2v9"/><path d="M12 7 9 8"/><path d="M16 18v4"/><path d="M3 22h14c2.1 0 3.9-1.1 5-2.7"/><path d="M8 18v4"/>"#,
    ))
}

/// `id-card` – card, badge, identity, authentication, secure
#[inline]
pub const fn id_card() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "id-card",
        r#"<path d="M13 19a4 4 0 0 0-8 0"/><path d="M16 10h2"/><path d="M16 14h2"/><circle cx="9" cy="12" r="3"/><rect x="2" y="5" width="20" height="14" rx="2"/>"#,
    ))
}

/// `id-card-lanyard` – card, badge, identity, authentication, secure, id-card, id-card-lanyard, employee
#[inline]
pub const fn id_card_lanyard() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "id-card-lanyard",
        r#"<path d="M13.5 8h-3"/><path d="m15 2-1 2h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h3"/><path d="M16 22a4 4 0 0 0-8 0"/><path d="m9 2 3 6"/><circle cx="12" cy="15" r="3"/>"#,
    ))
}

/// `image` – picture, photo
#[inline]
pub const fn image() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"#,
    ))
}

/// `image-down` – picture, photo, direction, movement, vertical, downward, downwards, south
#[inline]
pub const fn image_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-down",
        r#"<path d="M10.3 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v10l-3.1-3.1a2 2 0 0 0-2.814.014L6 21"/><path d="m14 19 3 3v-5.5"/><path d="m17 22 3-3"/><circle cx="9" cy="9" r="2"/>"#,
    ))
}

/// `image-exclamation-point` – picture, photo, alert, warning, danger, caution, notice, error
#[inline]
pub const fn image_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-exclamation-point",
        r#"<path d="M16.99 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v4"/><path d="M17.286 11.49a2 2 0 0 0-2.2.424L6 21"/><path d="M20.99 13v4"/><path d="M20.99 21H21"/><circle cx="9" cy="9" r="2"/>"#,
    ))
}

/// `image-minus` – picture, photo, minus, remove, delete, cancel, erase, subtract
#[inline]
pub const fn image_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-minus",
        r#"<path d="M21 9v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7"/><line x1="16" x2="22" y1="5" y2="5"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"#,
    ))
}

/// `image-off` – picture, photo, off, disable, hide, restricted, turn off, block
#[inline]
pub const fn image_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-off",
        r#"<line x1="2" x2="22" y1="2" y2="22"/><path d="M10.41 10.41a2 2 0 1 1-2.83-2.83"/><line x1="13.5" x2="6" y1="13.5" y2="21"/><line x1="18" x2="21" y1="12" y2="15"/><path d="M3.59 3.59A2 2 0 0 0 3 5v14a2 2 0 0 0 2 2h14c.55 0 1.052-.22 1.41-.59"/><path d="M21 15V5a2 2 0 0 0-2-2H9"/>"#,
    ))
}

/// `image-play` – picture, photo, start, run, running, execute, launch, resume
#[inline]
pub const fn image_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-play",
        r#"<path d="M15 15.003a1 1 0 0 1 1.517-.859l4.997 2.997a1 1 0 0 1 0 1.718l-4.997 2.997a1 1 0 0 1-1.517-.86z"/><path d="M21 12.17V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h6"/><path d="m6 21 5-5"/><circle cx="9" cy="9" r="2"/>"#,
    ))
}

/// `image-plus` – picture, photo, plus, add, new, create, +, increase
#[inline]
pub const fn image_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-plus",
        r#"<path d="M16 5h6"/><path d="M19 2v6"/><path d="M21 11.5V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7.5"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/><circle cx="9" cy="9" r="2"/>"#,
    ))
}

/// `image-sparkles` – picture, photo, sparkle, magic, ai, stars, glitter, shimmer
#[inline]
pub const fn image_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-sparkles",
        r#"<path d="M13 3h2"/><path d="M14 2v2"/><path d="M18 6h4"/><path d="M20 4v4"/><path d="M21 11.873V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="m6 21 9.086-9.086a2 2 0 0 1 2.828 0L21 15"/><circle cx="9" cy="9" r="2"/>"#,
    ))
}

/// `image-up` – picture, photo, direction, movement, vertical, upward, upwards, north
#[inline]
pub const fn image_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-up",
        r#"<path d="M10.3 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v10l-3.1-3.1a2 2 0 0 0-2.814.014L6 21"/><path d="m14 19.5 3-3 3 3"/><path d="M17 22v-5.5"/><circle cx="9" cy="9" r="2"/>"#,
    ))
}

/// `image-upscale` – picture, photo, resize, sharpen, increase
#[inline]
pub const fn image_upscale() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "image-upscale",
        r#"<path d="M16 3h5v5"/><path d="M17 21h2a2 2 0 0 0 2-2"/><path d="M21 12v3"/><path d="m21 3-5 5"/><path d="M3 7V5a2 2 0 0 1 2-2"/><path d="m5 21 4.144-4.144a1.21 1.21 0 0 1 1.712 0L13 19"/><path d="M9 3h3"/><rect x="3" y="11" width="10" height="10" rx="1"/>"#,
    ))
}

/// `images` – picture, photo, multiple, copy, gallery, album, collection, slideshow
#[inline]
pub const fn images() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "images",
        r#"<path d="m22 11-1.296-1.296a2.4 2.4 0 0 0-3.408 0L11 16"/><path d="M4 8a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2"/><circle cx="13" cy="7" r="1" fill="currentColor"/><rect x="8" y="2" width="14" height="14" rx="2"/>"#,
    ))
}

/// `import` – save
#[inline]
pub const fn import() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "import",
        r#"<path d="M12 3v12"/><path d="m8 11 4 4 4-4"/><path d="M8 5H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-4"/>"#,
    ))
}

/// `inbox` – email
#[inline]
pub const fn inbox() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "inbox",
        r#"<polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11"/>"#,
    ))
}

/// `indian-rupee` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn indian_rupee() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "indian-rupee",
        r#"<path d="m14 20-8-8h4c5.333 0 5.333-8 0-8"/><path d="M6 4h12"/><path d="M6 8h12"/>"#,
    ))
}

/// `infinity` – unlimited, forever, loop, math, ci/cd, cicd, devops, pipeline
#[inline]
pub const fn infinity() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "infinity",
        r#"<path d="M6 16c5 0 7-8 12-8a4 4 0 0 1 0 8c-5 0-7-8-12-8a4 4 0 1 0 0 8"/>"#,
    ))
}

/// `info` – alphabet, character, text, font, typography, about, advice, clue
#[inline]
pub const fn info() -> Icon {
    Icon::Svg(SvgIcon::lucide("info", r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>"#))
}

/// `inspection-panel` – access, cover, tile, metal, materials, screws
#[inline]
pub const fn inspection_panel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "inspection-panel",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 7h.01"/><path d="M17 7h.01"/><path d="M7 17h.01"/><path d="M17 17h.01"/>"#,
    ))
}

/// `italic` – alphabet, character, text, font, typography, oblique, format
#[inline]
pub const fn italic() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "italic",
        r#"<line x1="19" x2="10" y1="4" y2="4"/><line x1="14" x2="5" y1="20" y2="20"/><line x1="15" x2="9" y1="4" y2="20"/>"#,
    ))
}

/// `iteration-ccw` – arrow, right
#[inline]
pub const fn iteration_ccw() -> Icon {
    Icon::Svg(SvgIcon::lucide("iteration-ccw", r#"<path d="m16 14 4 4-4 4"/><path d="M20 10a8 8 0 1 0-8 8h8"/>"#))
}

/// `iteration-cw` – arrow, left
#[inline]
pub const fn iteration_cw() -> Icon {
    Icon::Svg(SvgIcon::lucide("iteration-cw", r#"<path d="M4 10a8 8 0 1 1 8 8H4"/><path d="m8 22-4-4 4-4"/>"#))
}

/// `iv-bag` – intravenous, therapy, infusion, medicine, medication, treatment, healthcare, hydration
#[inline]
pub const fn iv_bag() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "iv-bag",
        r#"<path d="M12 18v2a2 2 0 0 0 2 2h6"/><path d="M6 11c.72.5 1.44 1 3 1 3 0 3-2 6-2 1.56 0 2.28.5 3 1"/><path d="M9.293 3c.453 0 .887-.18 1.207-.5s.754-.5 1.207-.5h.586c.453 0 .887.18 1.207.5s.754.5 1.207.5H16a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/>"#,
    ))
}

/// `jacket` – outerwear, fashion, apparel, styled, warm, outfit, wear, coat
#[inline]
pub const fn jacket() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "jacket",
        r#"<path d="M11 2a3 3 0 0 0-3 3c0 2.6 4 4.4 4 7 0-2.6 4-4.4 4-7a3 3 0 0 0-3-3"/><path d="M12 12v10"/><path d="M18 10v10a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V10"/><path d="M18 17h-2"/><path d="M18 20h3a1 1 0 0 0 1-1V9a7 7 0 0 0-7-7H9a7 7 0 0 0-7 7v10a1 1 0 0 0 1 1h3"/><path d="M6 17h2"/>"#,
    ))
}

/// `japanese-yen` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn japanese_yen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "japanese-yen",
        r#"<path d="M12 12v8"/><path d="m6 4 6 8 6-8"/><path d="M8 13h8"/><path d="M8 17h8"/>"#,
    ))
}

/// `joystick` – game, console, control stick
#[inline]
pub const fn joystick() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "joystick",
        r#"<path d="M21 17a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v2a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2z"/><path d="M6 15v-2"/><path d="M12 15V9"/><circle cx="12" cy="6" r="3"/>"#,
    ))
}

/// `kanban` – projects, manage, overview, board, tickets, issues, roadmap, plan
#[inline]
pub const fn kanban() -> Icon {
    Icon::Svg(SvgIcon::lucide("kanban", r#"<path d="M5 3v14"/><path d="M12 3v8"/><path d="M19 3v18"/>"#))
}

/// `kayak` – kayak, boat, paddle, water, sport, recreation, adventure, outdoors
#[inline]
pub const fn kayak() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "kayak",
        r#"<path d="M18 17a1 1 0 0 0-1 1v1a2 2 0 1 0 2-2z"/><path d="M20.97 3.61a.45.45 0 0 0-.58-.58C10.2 6.6 6.6 10.2 3.03 20.39a.45.45 0 0 0 .58.58C13.8 17.4 17.4 13.8 20.97 3.61"/><path d="m6.707 6.707 10.586 10.586"/><path d="M7 5a2 2 0 1 0-2 2h1a1 1 0 0 0 1-1z"/>"#,
    ))
}

/// `kazakh-tenge` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn kazakh_tenge() -> Icon {
    Icon::Svg(SvgIcon::lucide("kazakh-tenge", r#"<path d="M12 8v12"/><path d="M6 4h12"/><path d="M6 8h12"/>"#))
}

/// `key` – key, password, security, secure, keychain, key ring, access, credentials
#[inline]
pub const fn key() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "key",
        r#"<path d="m2 21 9.6-9.6"/><path d="m7.5 15.5 2.3 2.3a1 1 0 0 1 0 1.4l-2.1 2.1a1 1 0 0 1-1.4 0L4 19"/><circle cx="15.5" cy="7.5" r="5.5"/>"#,
    ))
}

/// `key-round` – key, password, security, secure, keychain, key ring, access, credentials
#[inline]
pub const fn key_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "key-round",
        r#"<path d="M2.586 17.414A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814a6.5 6.5 0 1 0-4-4z"/><circle cx="16.5" cy="7.5" r=".5" fill="currentColor"/>"#,
    ))
}

/// `key-square` – key, password, security, secure, keychain, key ring, access, credentials
#[inline]
pub const fn key_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "key-square",
        r#"<path d="M12.4 2.7a2.5 2.5 0 0 1 3.4 0l5.5 5.5a2.5 2.5 0 0 1 0 3.4l-3.7 3.7a2.5 2.5 0 0 1-3.4 0L8.7 9.8a2.5 2.5 0 0 1 0-3.4z"/><path d="m14 7 3 3"/><path d="m9.4 10.6-6.814 6.814A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814"/>"#,
    ))
}

/// `keyboard` – layout, spell, settings, mouse
#[inline]
pub const fn keyboard() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "keyboard",
        r#"<path d="M10 8h.01"/><path d="M12 12h.01"/><path d="M14 8h.01"/><path d="M16 12h.01"/><path d="M18 8h.01"/><path d="M6 8h.01"/><path d="M7 16h10"/><path d="M8 12h.01"/><rect width="20" height="16" x="2" y="4" rx="2"/>"#,
    ))
}

/// `keyboard-music` – music, audio, sound, noise, notes, keys, chord, octave
#[inline]
pub const fn keyboard_music() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "keyboard-music",
        r#"<rect width="20" height="16" x="2" y="4" rx="2"/><path d="M6 8h4"/><path d="M14 8h.01"/><path d="M18 8h.01"/><path d="M2 12h20"/><path d="M6 12v4"/><path d="M10 12v4"/><path d="M14 12v4"/><path d="M18 12v4"/>"#,
    ))
}

/// `keyboard-off` – layout, spell, settings, mouse, off, disable, hide, restricted
#[inline]
pub const fn keyboard_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "keyboard-off",
        r#"<path d="M20 4a2 2 0 0 1 2 2"/><path d="M22 6v10.41"/><path d="M7 16h9"/><path d="M9.69 4H20"/><path d="M14 8h.01"/><path d="M18 8h.01"/><path d="m2 2 20 20"/><path d="M20 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2"/><path d="M6 8h.01"/><path d="M8 12h.01"/>"#,
    ))
}

/// `lambda` – alphabet, character, text, font, typography, greek, symbol, math
#[inline]
pub const fn lambda() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lambda",
        r#"<path d="M11.38 10 5 20"/><path d="M19 18a2 2 0 0 1-2 2c-4.87-.003-5.052-16-10-16a2 2 0 0 0-2 2"/>"#,
    ))
}

/// `lamp` – lighting, household, home, furniture
#[inline]
pub const fn lamp() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lamp",
        r#"<path d="M12 12v6"/><path d="M4.077 10.615A1 1 0 0 0 5 12h14a1 1 0 0 0 .923-1.385l-3.077-7.384A2 2 0 0 0 15 2H9a2 2 0 0 0-1.846 1.23Z"/><path d="M8 20a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1z"/>"#,
    ))
}

/// `lamp-ceiling` – lighting, household, home, furniture
#[inline]
pub const fn lamp_ceiling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lamp-ceiling",
        r#"<path d="M12 2v5"/><path d="M14.829 15.998a3 3 0 1 1-5.658 0"/><path d="M20.92 14.606A1 1 0 0 1 20 16H4a1 1 0 0 1-.92-1.394l3-7A1 1 0 0 1 7 7h10a1 1 0 0 1 .92.606z"/>"#,
    ))
}

/// `lamp-desk` – lighting, household, home, furniture, office, desk
#[inline]
pub const fn lamp_desk() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lamp-desk",
        r#"<path d="M10.293 2.293a1 1 0 0 1 1.414 0l2.5 2.5 5.994 1.227a1 1 0 0 1 .506 1.687l-7 7a1 1 0 0 1-1.687-.506l-1.227-5.994-2.5-2.5a1 1 0 0 1 0-1.414z"/><path d="m14.207 4.793-3.414 3.414"/><path d="M3 20a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z"/><path d="m9.086 6.5-4.793 4.793a1 1 0 0 0-.18 1.17L7 18"/>"#,
    ))
}

/// `lamp-floor` – lighting, household, home, furniture, floor
#[inline]
pub const fn lamp_floor() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lamp-floor",
        r#"<path d="M12 10v12"/><path d="M17.929 7.629A1 1 0 0 1 17 9H7a1 1 0 0 1-.928-1.371l2-5A1 1 0 0 1 9 2h6a1 1 0 0 1 .928.629z"/><path d="M9 22h6"/>"#,
    ))
}

/// `lamp-wall-down` – lighting, household, home, furniture, direction, movement, vertical, downward
#[inline]
pub const fn lamp_wall_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lamp-wall-down",
        r#"<path d="M19.929 18.629A1 1 0 0 1 19 20H9a1 1 0 0 1-.928-1.371l2-5A1 1 0 0 1 11 13h6a1 1 0 0 1 .928.629z"/><path d="M6 3a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z"/><path d="M8 6h4a2 2 0 0 1 2 2v5"/>"#,
    ))
}

/// `lamp-wall-up` – lighting, household, home, furniture, direction, movement, vertical, upward
#[inline]
pub const fn lamp_wall_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lamp-wall-up",
        r#"<path d="M19.929 9.629A1 1 0 0 1 19 11H9a1 1 0 0 1-.928-1.371l2-5A1 1 0 0 1 11 4h6a1 1 0 0 1 .928.629z"/><path d="M6 15a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2H5a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z"/><path d="M8 18h4a2 2 0 0 0 2-2v-5"/>"#,
    ))
}

/// `land-plot` – area, surface, square metres, allotment, parcel, property, plane, acres
#[inline]
pub const fn land_plot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "land-plot",
        r#"<path d="m12 8 6-3-6-3v10"/><path d="m8 11.99-5.5 3.14a1 1 0 0 0 0 1.74l8.5 4.86a2 2 0 0 0 2 0l8.5-4.86a1 1 0 0 0 0-1.74L16 12"/><path d="m6.49 12.85 11.02 6.3"/><path d="M17.51 12.85 6.5 19.15"/>"#,
    ))
}

/// `landmark` – bank, building, capitol, finance, money, museum, art gallery, hall
#[inline]
pub const fn landmark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "landmark",
        r#"<path d="M10 18v-7"/><path d="M11.119 2.205a2 2 0 0 1 1.762 0l7.84 3.846A.5.5 0 0 1 20.5 7h-17a.5.5 0 0 1-.22-.949z"/><path d="M14 18v-7"/><path d="M18 18v-7"/><path d="M3 22h18"/><path d="M6 18v-7"/>"#,
    ))
}

/// `languages` – alphabet, character, text, font, typography, translate
#[inline]
pub const fn languages() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "languages",
        r#"<path d="m5 8 6 6"/><path d="m4 14 6-6 2-3"/><path d="M2 5h12"/><path d="M7 2h1"/><path d="m22 22-5-10-5 10"/><path d="M14 18h6"/>"#,
    ))
}

/// `laptop` – computer, screen, remote
#[inline]
pub const fn laptop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "laptop",
        r#"<path d="M18 5a2 2 0 0 1 2 2v8.526a2 2 0 0 0 .212.897l1.068 2.127a1 1 0 0 1-.9 1.45H3.62a1 1 0 0 1-.9-1.45l1.068-2.127A2 2 0 0 0 4 15.526V7a2 2 0 0 1 2-2z"/><path d="M20.054 15.987H3.946"/>"#,
    ))
}

/// `laptop-minimal` – computer, screen, remote
#[doc(alias = "laptop_2")]
#[inline]
pub const fn laptop_minimal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "laptop-minimal",
        r#"<rect width="18" height="12" x="3" y="4" rx="2" ry="2"/><line x1="2" x2="22" y1="20" y2="20"/>"#,
    ))
}

/// `laptop-minimal-check` – computer, screen, remote, checkmark, done, completed, finished, successful
#[inline]
pub const fn laptop_minimal_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "laptop-minimal-check",
        r#"<path d="M2 20h20"/><path d="m9 10 2 2 4-4"/><rect x="3" y="4" width="18" height="12" rx="2"/>"#,
    ))
}

/// `laser` – annotation, beam, draw, guide, highlight, pointer, presentation, screen
#[inline]
pub const fn laser() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "laser",
        r#"<path d="m13 8 .95-.95"/><path d="M13.95 16.95 13 16"/><path d="M22 12h-9"/><path d="M4 12H2"/><path d="M4.05 16.95 5 16"/><path d="m5 8-.95-.95"/><path d="M9 12h.01"/><path d="M9 19v-2"/><path d="M9 7V5"/>"#,
    ))
}

/// `lasso` – select, cursor
#[inline]
pub const fn lasso() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lasso",
        r#"<path d="M3.704 14.467a10 8 0 1 1 3.115 2.375"/><path d="M7 22a5 5 0 0 1-2-3.994"/><circle cx="5" cy="16" r="2"/>"#,
    ))
}

/// `lasso-select` – select, cursor
#[inline]
pub const fn lasso_select() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lasso-select",
        r#"<path d="M7 22a5 5 0 0 1-2-4"/><path d="M7 16.93c.96.43 1.96.74 2.99.91"/><path d="M3.34 14A6.8 6.8 0 0 1 2 10c0-4.42 4.48-8 10-8s10 3.58 10 8a7.2 7.2 0 0 1-.33 2"/><path d="M5 18a2 2 0 1 0 0-4 2 2 0 0 0 0 4"/><path d="M14.33 22h-.09a.35.35 0 0 1-.24-.32v-10a.34.34 0 0 1 .33-.34c.08 0 .15.03.21.08l7.34 6a.33.33 0 0 1-.21.59h-4.49l-2.57 3.85a.35.35 0 0 1-.28.14"/>"#,
    ))
}

/// `layer-arrow-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn layer_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layer-arrow-down",
        r#"<path d="M12 10v10"/><path d="M22 10a1 1 0 0 1-.59.92l-5.077 2.308"/><path d="M22.017 10.005a1 1 0 0 0-.597-.916l-8.59-3.91a2 2 0 0 0-1.66.001L2.6 9.08a1 1 0 0 0-.02 1.831l5.093 2.316"/><path d="m9 17 3 3 3-3"/>"#,
    ))
}

/// `layer-arrow-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn layer_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layer-arrow-up",
        r#"<path d="M12 14V4"/><path d="M7.674 10.774 2.58 13.09a1 1 0 0 0 0 1.822l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9a1 1 0 0 0 .59-.92 1 1 0 0 0-.59-.922l-5.078-2.308"/><path d="m9 7 3-3 3 3"/>"#,
    ))
}

/// `layers` – stack, pile, pages, sheets, paperwork, copies, copy
#[doc(alias = "layers_3")]
#[inline]
pub const fn layers() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layers",
        r#"<path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z"/><path d="M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12"/><path d="M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17"/>"#,
    ))
}

/// `layers-2` – stack, pile, pages, sheets, paperwork, copies, copy, duplicate
#[inline]
pub const fn layers_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layers-2",
        r#"<path d="M13 13.74a2 2 0 0 1-2 0L2.5 8.87a1 1 0 0 1 0-1.74L11 2.26a2 2 0 0 1 2 0l8.5 4.87a1 1 0 0 1 0 1.74z"/><path d="m20 14.285 1.5.845a1 1 0 0 1 0 1.74L13 21.74a2 2 0 0 1-2 0l-8.5-4.87a1 1 0 0 1 0-1.74l1.5-.845"/>"#,
    ))
}

/// `layers-arrow-down` – stack, pile, pages, sheets, paperwork, copies, copy, direction
#[inline]
pub const fn layers_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layers-arrow-down",
        r#"<path d="M12 7v15"/><path d="M2 12a1 1 0 0 0 .58.91l5.093 2.316"/><path d="M22 12a1 1 0 0 1-.59.92l-5.077 2.308"/><path d="M8 10.37 2.6 7.91a1 1 0 0 1 0-1.831l8.57-3.9a2 2 0 0 1 1.66.001l8.59 3.91a1 1 0 0 1 0 1.831l-5.392 2.45"/><path d="m9 19 3 3 3-3"/>"#,
    ))
}

/// `layers-arrow-up` – stack, pile, pages, sheets, paperwork, copies, copy, direction
#[inline]
pub const fn layers_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layers-arrow-up",
        r#"<path d="M12 12V2"/><path d="M2 17.002a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9a1 1 0 0 0 .59-.92"/><path d="M7.674 8.774 2.58 11.09a1 1 0 0 0 0 1.822l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9a1 1 0 0 0 .59-.92 1 1 0 0 0-.59-.922l-5.078-2.308"/><path d="m9 5 3-3 3 3"/>"#,
    ))
}

/// `layers-minus` – stack, pile, pages, sheets, paperwork, copies, copy, minus
#[inline]
pub const fn layers_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layers-minus",
        r#"<path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 .83.18 2 2 0 0 0 .83-.18l8.58-3.9a1 1 0 0 0 0-1.832z"/><path d="M16 17h6"/><path d="M2.003 11.995a1 1 0 0 0 .597.915l8.58 3.91a2 2 0 0 0 .83.18"/><path d="M2.003 16.995a1 1 0 0 0 .597.915l8.58 3.91a2 2 0 0 0 .83.18 2 2 0 0 0 .83-.18l2.11-.96"/><path d="M22.018 12.004a1 1 0 0 1-.598.916l-.177.08"/>"#,
    ))
}

/// `layers-plus` – stack, pile, pages, sheets, paperwork, copies, copy, plus
#[inline]
pub const fn layers_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layers-plus",
        r#"<path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 .83.18 2 2 0 0 0 .83-.18l8.58-3.9a1 1 0 0 0 0-1.831z"/><path d="M16 17h6"/><path d="M19 14v6"/><path d="M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 .825.178"/><path d="M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l2.116-.962"/>"#,
    ))
}

/// `layout-arrow-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn layout_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-arrow-down",
        r#"<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/><path d="M18 3v18"/><path d="m21 18-3 3-3-3"/>"#,
    ))
}

/// `layout-arrow-right` – direction, movement, horizontal, rightward, rightwards, east, layout, flex
#[inline]
pub const fn layout_arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-arrow-right",
        r#"<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><path d="M3 18h18"/><path d="m18 21 3-3-3-3"/>"#,
    ))
}

/// `layout-dashboard` – masonry, brick
#[inline]
pub const fn layout_dashboard() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-dashboard",
        r#"<rect width="7" height="9" x="3" y="3" rx="1"/><rect width="7" height="5" x="14" y="3" rx="1"/><rect width="7" height="9" x="14" y="12" rx="1"/><rect width="7" height="5" x="3" y="16" rx="1"/>"#,
    ))
}

/// `layout-freeform` – layout, freeform, free, absolute, position, auto layout, unaligned, scattered
#[inline]
pub const fn layout_freeform() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-freeform",
        r#"<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="4" rx="1"/><rect width="7" height="7" x="4" y="14" rx="1"/>"#,
    ))
}

/// `layout-grid` – app, home, start, apps, menu, block, applications, collection
#[inline]
pub const fn layout_grid() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-grid",
        r#"<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/>"#,
    ))
}

/// `layout-grid-circles` – app, home, start, apps, menu, block, applications, collection
#[inline]
pub const fn layout_grid_circles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-grid-circles",
        r#"<circle cx="17.5" cy="17.5" r="3.5"/><circle cx="17.5" cy="6.5" r="3.5"/><circle cx="6.5" cy="17.5" r="3.5"/><circle cx="6.5" cy="6.5" r="3.5"/>"#,
    ))
}

/// `layout-grid-plus` – app, home, start, apps, menu, block, applications, collection
#[inline]
pub const fn layout_grid_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-grid-plus",
        r#"<path d="M15 18h6"/><path d="M18 15v6"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="3" y="3" width="7" height="7" rx="1"/>"#,
    ))
}

/// `layout-list` – text, typography, typesetting, formatting, writing, lines, paragraph, todo
#[inline]
pub const fn layout_list() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-list",
        r#"<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/><path d="M14 4h7"/><path d="M14 9h7"/><path d="M14 15h7"/><path d="M14 20h7"/>"#,
    ))
}

/// `layout-panel-left` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[inline]
pub const fn layout_panel_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-panel-left",
        r#"<rect width="7" height="18" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/>"#,
    ))
}

/// `layout-panel-top` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn layout_panel_top() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-panel-top",
        r#"<rect width="18" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/>"#,
    ))
}

/// `layout-template` – window, webpage, block, section
#[inline]
pub const fn layout_template() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "layout-template",
        r#"<rect width="18" height="7" x="3" y="3" rx="1"/><rect width="9" height="7" x="3" y="14" rx="1"/><rect width="5" height="7" x="16" y="14" rx="1"/>"#,
    ))
}

/// `leaf` – sustainability, nature, energy, plant, autumn
#[inline]
pub const fn leaf() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "leaf",
        r#"<path d="M11 20a10 10 0 0 0 10-10 25.9 25.9 0 0 0-1.04-7.281 1 1 0 0 0-1.755-.325C15.833 5.5 13 5.5 9.8 6.1A7 7 0 0 0 11 20"/><path d="M2 21a5 5 0 0 1 2.911-4.544C7.613 15.212 8.351 15.24 11 13"/>"#,
    ))
}

/// `leafy-green` – salad, lettuce, vegetable, chard, cabbage, bok choy
#[inline]
pub const fn leafy_green() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "leafy-green",
        r#"<path d="M2 22c1.25-.987 2.27-1.975 3.9-2.2a5.56 5.56 0 0 1 3.8 1.5 4 4 0 0 0 6.187-2.353 3.5 3.5 0 0 0 3.69-5.116A3.5 3.5 0 0 0 20.95 8 3.5 3.5 0 1 0 16 3.05a3.5 3.5 0 0 0-5.831 1.373 3.5 3.5 0 0 0-5.116 3.69 4 4 0 0 0-2.348 6.155C3.499 15.42 4.409 16.712 4.2 18.1 3.926 19.743 3.014 20.732 2 22"/><path d="M2 22 17 7"/>"#,
    ))
}

/// `lectern` – pulpit, podium, stand
#[inline]
pub const fn lectern() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lectern",
        r#"<path d="M15 13h4a2 2 0 0 0 1.901-1.38l1.057-4.333A1 1 0 0 0 21 6H3a1 1 0 0 0-.958 1.287L3.1 11.621A2 2 0 0 0 5.001 13h4"/><path d="M15 22V11a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v11"/><path d="M18 22H6"/><path d="M18 6V3a1 1 0 0 0-1-1h-3"/>"#,
    ))
}

/// `lens` – optics, reflection, camera, photography, focus, effect, shader, post-process
#[inline]
pub const fn lens() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lens",
        r#"<path d="M15.725 7.296h.01"/><path d="M6 12a6 6 0 0 1 6-6"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `lens-concave` – concave, lens, optics, light, magnification, curved, focus, refraction
#[inline]
pub const fn lens_concave() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lens-concave",
        r#"<path d="M7 2a1 1 0 0 0-.8 1.6 14 14 0 0 1 0 16.8A1 1 0 0 0 7 22h10a1 1 0 0 0 .8-1.6 14 14 0 0 1 0-16.8A1 1 0 0 0 17 2z"/>"#,
    ))
}

/// `lens-convex` – convex, lens, optics, magnification, focus, light, refraction, physics
#[inline]
pub const fn lens_convex() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lens-convex",
        r#"<path d="M13.433 2a1 1 0 0 1 .824.448 18 18 0 0 1 0 19.104 1 1 0 0 1-.824.448h-2.866a1 1 0 0 1-.824-.448 18 18 0 0 1 0-19.104A1 1 0 0 1 10.567 2z"/>"#,
    ))
}

/// `letter-a` – alphabet, character, text, font, typography, uppercase, grade, rating
#[inline]
pub const fn letter_a() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-a",
        r#"<path d="M17.117 14H6.883"/><path d="m4 20 7.55-15.712a.5.5 0 0 1 .9 0L20 20"/>"#,
    ))
}

/// `letter-b` – strong, emphasis, format, alphabet, character, text, font, typography
#[doc(alias = "bold")]
#[inline]
pub const fn letter_b() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-b",
        r#"<path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8"/>"#,
    ))
}

/// `letter-c` – alphabet, character, text, font, typography, uppercase, celsius, temperature
#[inline]
pub const fn letter_c() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-c", r#"<path d="M19 6.708a8 8 0 1 0 0 10.584"/>"#))
}

/// `letter-d` – alphabet, character, text, font, typography, uppercase, drive, gear
#[inline]
pub const fn letter_d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-d",
        r#"<path d="M11 4a8 8 0 0 1 0 16H6.406A.406.406 0 0 1 6 19.594V4.406A.406.406 0 0 1 6.406 4z"/>"#,
    ))
}

/// `letter-e` – alphabet, character, text, font, typography, uppercase, explicit, content rating
#[inline]
pub const fn letter_e() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-e",
        r#"<path d="M18 4H7a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h11"/><path d="M6 12h8"/>"#,
    ))
}

/// `letter-f` – alphabet, character, text, font, typography, uppercase, fahrenheit, temperature
#[inline]
pub const fn letter_f() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-f", r#"<path d="M6 12h8"/><path d="M6 20V5a1 1 0 0 1 1-1h11"/>"#))
}

/// `letter-g` – alphabet, character, text, font, typography, uppercase, gravity, g-force
#[inline]
pub const fn letter_g() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-g",
        r#"<path d="M19 6.708a8 8 0 1 0-.526 11.126c.355-.333.526-.811.526-1.299V13a1 1 0 0 0-1-1h-4"/>"#,
    ))
}

/// `letter-h` – html, markup, markdown, alphabet, character, text, font, typography
#[doc(alias = "heading")]
#[inline]
pub const fn letter_h() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-h", r#"<path d="M18 20V4"/><path d="M6 12h12"/><path d="M6 20V4"/>"#))
}

/// `letter-i` – alphabet, character, text, font, typography, uppercase, information, help
#[inline]
pub const fn letter_i() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-i", r#"<path d="M12 20V4"/>"#))
}

/// `letter-j` – alphabet, character, text, font, typography, uppercase, joule, energy
#[inline]
pub const fn letter_j() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-j", r#"<path d="M17 4v11a5 5 0 0 1-10 0"/>"#))
}

/// `letter-k` – alphabet, character, text, font, typography, uppercase, thousand, kilo
#[inline]
pub const fn letter_k() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-k", r#"<path d="M17 4 6 15"/><path d="M6 20V4"/><path d="m9 12 8 8"/>"#))
}

/// `letter-l` – alphabet, character, text, font, typography, uppercase, learner, driver
#[inline]
pub const fn letter_l() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-l", r#"<path d="M6 4v15a1 1 0 0 0 1 1h11"/>"#))
}

/// `letter-m` – alphabet, character, text, font, typography, uppercase, million, mega
#[inline]
pub const fn letter_m() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-m",
        r#"<path d="M4 20V4.253a.25.25 0 0 1 .454-.144l6.727 9.467a1 1 0 0 0 1.63 0l6.735-9.468a.25.25 0 0 1 .454.145V20"/>"#,
    ))
}

/// `letter-n` – alphabet, character, text, font, typography, uppercase, north, neutral
#[inline]
pub const fn letter_n() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-n",
        r#"<path d="M6 20V4.25a.25.25 0 0 1 .455-.143l11.09 15.786a.25.25 0 0 0 .455-.144V4"/>"#,
    ))
}

/// `letter-o` – alphabet, character, text, font, typography, uppercase, oxygen, chemistry
#[inline]
pub const fn letter_o() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-o", r#"<circle cx="12" cy="12" r="8"/>"#))
}

/// `letter-p` – alphabet, character, text, font, typography, uppercase, parking, phosphorus
#[inline]
pub const fn letter_p() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-p", r#"<path d="M6 12h8a4 4 0 0 0 0-8H7a1 1 0 0 0-1 1v15"/>"#))
}

/// `letter-q` – alphabet, character, text, font, typography, uppercase, question, help
#[inline]
pub const fn letter_q() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-q", r#"<circle cx="12" cy="12" r="8"/><path d="m20 20-5-5"/>"#))
}

/// `letter-r` – alphabet, character, text, font, typography, uppercase, registered trademark, trademark
#[inline]
pub const fn letter_r() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-r",
        r#"<path d="m10 12 8 8"/><path d="M6 12h8a4 4 0 0 0 0-8H7a1 1 0 0 0-1 1v15"/>"#,
    ))
}

/// `letter-s` – alphabet, character, text, font, typography, uppercase, south, small
#[inline]
pub const fn letter_s() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-s", r#"<path d="M17 4h-7a4 4 0 0 0 0 8h4a4 4 0 0 1 0 8H6"/>"#))
}

/// `letter-spacing` – alphabet, character, text, font, typography, tracking, kerning, design
#[inline]
pub const fn letter_spacing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-spacing",
        r#"<path d="M15 14H9"/><path d="M21 3v18"/><path d="M3 3v18"/><path d="m8 16 3.453-7.648a.6.6 0 0 1 1.094.001L16 16"/>"#,
    ))
}

/// `letter-t` – alphabet, character, text, font, typography, uppercase, tesla, magnetism
#[inline]
pub const fn letter_t() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-t", r#"<path d="M12 20V4"/><path d="M5 4h14"/>"#))
}

/// `letter-u` – alphabet, character, text, font, typography, uppercase, rack unit, server
#[inline]
pub const fn letter_u() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-u", r#"<path d="M6 4v10a6 6 0 0 0 12 0V4"/>"#))
}

/// `letter-v` – alphabet, character, text, font, typography, uppercase, voltage, volt
#[inline]
pub const fn letter_v() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-v", r#"<path d="m6 4 5.765 15.835a.25.25 0 0 0 .47 0L18 4"/>"#))
}

/// `letter-w` – alphabet, character, text, font, typography, uppercase, watt, power
#[inline]
pub const fn letter_w() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-w",
        r#"<path d="m21 4-4.794 15.821a.25.25 0 0 1-.471.021l-3.503-8.685a.25.25 0 0 0-.464 0l-3.503 8.685a.25.25 0 0 1-.47-.021L3 4"/>"#,
    ))
}

/// `letter-x` – alphabet, character, text, font, typography, uppercase, close, dismiss
#[inline]
pub const fn letter_x() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-x", r#"<path d="M18 4 6 20"/><path d="m6 4 12 16"/>"#))
}

/// `letter-y` – alphabet, character, text, font, typography, uppercase, y-axis, axis
#[inline]
pub const fn letter_y() -> Icon {
    Icon::Svg(SvgIcon::lucide("letter-y", r#"<path d="M12 12v8"/><path d="m6 4 6 8 6-8"/>"#))
}

/// `letter-z` – alphabet, character, text, font, typography, uppercase, z-axis, axis
#[inline]
pub const fn letter_z() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letter-z",
        r#"<path d="M6 4h11.5a.5.5 0 0 1 .387.817L6.114 19.183a.5.5 0 0 0 .387.817H18"/>"#,
    ))
}

/// `letters` – alphabet, character, text, font, typography, abc, alphabetical, characters
#[inline]
pub const fn letters() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "letters",
        r#"<path d="M15 8H9"/><path d="M21 15.354a4 4 0 1 0 0 5.292"/><path d="M3 18h4a2 2 0 0 1 0 4H3.5a.5.5 0 0 1-.5-.5v-7a.5.5 0 0 1 .5-.5H6a2 2 0 0 1 0 4"/><path d="m8 10 3.453-7.648a.6.6 0 0 1 1.094 0L16 10"/>"#,
    ))
}

/// `library` – books, reading, written, authors, stories, fiction, novels, information
#[inline]
pub const fn library() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "library",
        r#"<path d="m16 6 4 14"/><path d="M12 6v14"/><path d="M8 8v12"/><path d="M4 4v16"/>"#,
    ))
}

/// `library-big` – books, reading, written, authors, stories, fiction, novels, information
#[inline]
pub const fn library_big() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "library-big",
        r#"<rect width="8" height="18" x="3" y="3" rx="1"/><path d="M7 3v18"/><path d="M20.4 18.9c.2.5-.1 1.1-.6 1.3l-1.9.7c-.5.2-1.1-.1-1.3-.6L11.1 5.1c-.2-.5.1-1.1.6-1.3l1.9-.7c.5-.2 1.1.1 1.3.6Z"/>"#,
    ))
}

/// `life-buoy` – preserver, life belt, lifesaver, help, rescue, ship, ring, raft
#[inline]
pub const fn life_buoy() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "life-buoy",
        r#"<circle cx="12" cy="12" r="10"/><path d="m4.93 4.93 4.24 4.24"/><path d="m14.83 9.17 4.24-4.24"/><path d="m14.83 14.83 4.24 4.24"/><path d="m9.17 14.83-4.24 4.24"/><circle cx="12" cy="12" r="4"/>"#,
    ))
}

/// `ligature` – alphabet, character, text, font, typography, alternates, alternatives
#[inline]
pub const fn ligature() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ligature",
        r#"<path d="M14 12h2v8"/><path d="M14 20h4"/><path d="M6 12h4"/><path d="M6 20h4"/><path d="M8 20V8a4 4 0 0 1 7.464-2"/>"#,
    ))
}

/// `lightbulb` – idea, bright, lights, suggest, suggestion
#[inline]
pub const fn lightbulb() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lightbulb",
        r#"<path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5"/><path d="M9 18h6"/><path d="M10 22h4"/>"#,
    ))
}

/// `lightbulb-off` – idea, bright, lights, suggest, suggestion, off, disable, hide
#[inline]
pub const fn lightbulb_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lightbulb-off",
        r#"<path d="M16.8 11.2c.8-.9 1.2-2 1.2-3.2a6 6 0 0 0-9.3-5"/><path d="m2 2 20 20"/><path d="M6.3 6.3a4.67 4.67 0 0 0 1.2 5.2c.7.7 1.3 1.5 1.5 2.5"/><path d="M9 18h6"/><path d="M10 22h4"/>"#,
    ))
}

/// `lighthouse` – lighthouse, beacon, coast, navigation, tower, sea, ocean, maritime
#[inline]
pub const fn lighthouse() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lighthouse",
        r#"<path d="M12 3V2"/><path d="M16.066 16.865 7 22l2-11V6a3 3 0 0 1 6 0v5l2 11"/><path d="m19.792 4.5.866-.5"/><path d="m19.797 13.5.866.5"/><path d="M21 9h1"/><path d="M3 9H2"/><path d="m4.203 13.5-.866.5"/><path d="M4.208 4.5 3.342 4"/><path d="M5.5 22h13"/><path d="m7.932 16.875 7.377-4.178"/><path d="M8 11h8"/><path d="M8 7h8"/>"#,
    ))
}

/// `line-dot-bottom-vertical` – code, version, control, station, waypoint, start, first
#[inline]
pub const fn line_dot_bottom_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide("line-dot-bottom-vertical", r#"<path d="M12 3v12"/><circle cx="12" cy="18" r="3"/>"#))
}

/// `line-dot-left-horizontal` – direction, movement, horizontal, leftward, leftwards, west, line, left
#[inline]
pub const fn line_dot_left_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide("line-dot-left-horizontal", r#"<path d="M9 12h12"/><circle cx="6" cy="12" r="3"/>"#))
}

/// `line-dot-right-horizontal` – direction, movement, horizontal, rightward, rightwards, east, code, version control
#[inline]
pub const fn line_dot_right_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide("line-dot-right-horizontal", r#"<path d="M3 12h12"/><circle cx="18" cy="12" r="3"/>"#))
}

/// `line-dot-top-vertical` – arrow, pointer, direction, indicator, code, version, control, waypoint
#[inline]
pub const fn line_dot_top_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide("line-dot-top-vertical", r#"<path d="M12 9v12"/><circle cx="12" cy="6" r="3"/>"#))
}

/// `line-height` – alphabet, character, text, font, typography, leading, letters, characters
#[inline]
pub const fn line_height() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "line-height",
        r#"<path d="M15 14H9"/><path d="M21 21H3"/><path d="M21 3H3"/><path d="m8 16 3.453-7.648a.6.6 0 0 1 1.094.001L16 16"/>"#,
    ))
}

/// `line-squiggle` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn line_squiggle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "line-squiggle",
        r#"<path d="M7 3.5c5-2 7 2.5 3 4C1.5 10 2 15 5 16c5 2 9-10 14-7s.5 13.5-4 12c-5-2.5.5-11 6-2"/>"#,
    ))
}

/// `line-style` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn line_style() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "line-style",
        r#"<path d="M11 5h2"/><path d="M15 12h6"/><path d="M19 5h2"/><path d="M3 12h6"/><path d="M3 19h18"/><path d="M3 5h2"/>"#,
    ))
}

/// `link` – chain, url, www, http, https, website, hyperlink, web address
#[inline]
pub const fn link() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "link",
        r#"<path d="m11 6 1.5-1.5a5 5 0 0 1 8.415 3.51A5 5 0 0 1 19.5 11.5L18 13"/><path d="m13 18-1.5 1.5a5 5 0 0 1-8.415-3.51A5 5 0 0 1 4.5 12.5L6 11"/><path d="m9 15 6-6"/>"#,
    ))
}

/// `link-broken` – chain, url, www, http, https, website, hyperlink, web address
#[doc(alias = "unlink")]
#[inline]
pub const fn link_broken() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "link-broken",
        r#"<path d="m11 6 1.5-1.5a5 5 0 0 1 8.415 3.51A5 5 0 0 1 19.5 11.5L18 13"/><path d="m13 18-1.5 1.5a5 5 0 0 1-8.415-3.51A5 5 0 0 1 4.5 12.5L6 11"/><path d="M17 20v2"/><path d="M2 7h2"/><path d="M20 17h2"/><path d="M7 2v2"/>"#,
    ))
}

/// `link-horizontal` – chain, url, www, http, https, website, hyperlink, web address
#[doc(alias = "link_2")]
#[inline]
pub const fn link_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "link-horizontal",
        r#"<path d="M9 17H7A5 5 0 0 1 7 7h2"/><path d="M15 7h2a5 5 0 1 1 0 10h-2"/><line x1="8" x2="16" y1="12" y2="12"/>"#,
    ))
}

/// `link-horizontal-broken` – chain, url, www, http, https, website, hyperlink, web address
#[doc(alias = "unlink_2")]
#[inline]
pub const fn link_horizontal_broken() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "link-horizontal-broken",
        r#"<path d="M15 7h2a5 5 0 0 1 0 10h-2m-6 0H7A5 5 0 0 1 7 7h2"/>"#,
    ))
}

/// `link-horizontal-off` – chain, url, www, http, https, website, hyperlink, web address
#[doc(alias = "link_2_off")]
#[inline]
pub const fn link_horizontal_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "link-horizontal-off",
        r#"<path d="M9 17H7A5 5 0 0 1 7 7"/><path d="M15 7h2a5 5 0 0 1 4 8"/><line x1="8" x2="12" y1="12" y2="12"/><line x1="2" x2="22" y1="2" y2="22"/>"#,
    ))
}

/// `link-interlocked` – chain, url, www, http, https, website, hyperlink, web address
#[inline]
pub const fn link_interlocked() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "link-interlocked",
        r#"<path d="M10 13a5 5 0 0 0 7.54.54l2-2a5 5 0 0 0-7.07-7.07l-.72.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-2 2a5 5 0 0 0 7.07 7.07l.71-.71"/>"#,
    ))
}

/// `link-off` – chain, url, www, http, https, website, hyperlink, web address
#[inline]
pub const fn link_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "link-off",
        r#"<path d="M11.328 5.672 12.5 4.5a5 5 0 0 1 8.415 3.51A5 5 0 0 1 19.5 11.5l-1.172 1.172"/><path d="m13 18-1.5 1.5a5 5 0 0 1-8.415-3.51A5 5 0 0 1 4.5 12.5L6 11"/><path d="M14.828 9.172 15 9"/><path d="m2 2 20 20"/><path d="m9 15 3-3"/>"#,
    ))
}

/// `list` – text, typography, typesetting, formatting, writing, lines, paragraph, options
#[inline]
pub const fn list() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list",
        r#"<path d="M3 5h.01"/><path d="M3 12h.01"/><path d="M3 19h.01"/><path d="M8 5h13"/><path d="M8 12h13"/><path d="M8 19h13"/>"#,
    ))
}

/// `list-check` – text, typography, typesetting, formatting, writing, lines, paragraph, checkmark
#[inline]
pub const fn list_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-check",
        r#"<path d="M16 5H3"/><path d="M16 12H3"/><path d="M11 19H3"/><path d="m15 18 2 2 4-4"/>"#,
    ))
}

/// `list-checks` – text, typography, typesetting, formatting, writing, lines, paragraph, checkmark
#[inline]
pub const fn list_checks() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-checks",
        r#"<path d="M13 5h8"/><path d="M13 12h8"/><path d="M13 19h8"/><path d="m3 17 2 2 4-4"/><path d="m3 7 2 2 4-4"/>"#,
    ))
}

/// `list-chevrons-down-up` – text, typography, typesetting, formatting, writing, lines, paragraph, options
#[inline]
pub const fn list_chevrons_down_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-chevrons-down-up",
        r#"<path d="M3 5h8"/><path d="M3 12h8"/><path d="M3 19h8"/><path d="m15 5 3 3 3-3"/><path d="m15 19 3-3 3 3"/>"#,
    ))
}

/// `list-chevrons-up-down` – text, typography, typesetting, formatting, writing, lines, paragraph, options
#[inline]
pub const fn list_chevrons_up_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-chevrons-up-down",
        r#"<path d="M3 5h8"/><path d="M3 12h8"/><path d="M3 19h8"/><path d="m15 8 3-3 3 3"/><path d="m15 16 3 3 3-3"/>"#,
    ))
}

/// `list-clock` – text, typography, typesetting, formatting, writing, lines, paragraph, clock
#[inline]
pub const fn list_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-clock",
        r#"<path d="M17 13.5v1.7l1 .625"/><path d="M3 12h5.341"/><path d="M3 19h5.462"/><path d="M3 5h18"/><circle cx="17" cy="15" r="5"/>"#,
    ))
}

/// `list-collapse` – text, typography, typesetting, formatting, writing, lines, paragraph, items
#[inline]
pub const fn list_collapse() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-collapse",
        r#"<path d="M10 5h11"/><path d="M10 12h11"/><path d="M10 19h11"/><path d="m3 10 3-3-3-3"/><path d="m3 20 3-3-3-3"/>"#,
    ))
}

/// `list-end` – text, typography, typesetting, formatting, writing, lines, paragraph, queue
#[inline]
pub const fn list_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-end",
        r#"<path d="M16 5H3"/><path d="M16 12H3"/><path d="M9 19H3"/><path d="m16 16-3 3 3 3"/><path d="M21 5v12a2 2 0 0 1-2 2h-6"/>"#,
    ))
}

/// `list-filter` – text, typography, typesetting, formatting, writing, lines, paragraph, options
#[inline]
pub const fn list_filter() -> Icon {
    Icon::Svg(SvgIcon::lucide("list-filter", r#"<path d="M2 5h20"/><path d="M6 12h12"/><path d="M9 19h6"/>"#))
}

/// `list-filter-plus` – text, typography, typesetting, formatting, writing, lines, paragraph, options
#[inline]
pub const fn list_filter_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-filter-plus",
        r#"<path d="M12 5H2"/><path d="M6 12h12"/><path d="M9 19h6"/><path d="M16 5h6"/><path d="M19 8V2"/>"#,
    ))
}

/// `list-indent-decrease` – text, typography, typesetting, formatting, writing, lines, paragraph, tab
#[doc(alias = "indent_decrease")]
#[doc(alias = "outdent")]
#[inline]
pub const fn list_indent_decrease() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-indent-decrease",
        r#"<path d="M21 5H11"/><path d="M21 12H11"/><path d="M21 19H11"/><path d="m7 8-4 4 4 4"/>"#,
    ))
}

/// `list-indent-increase` – text, typography, typesetting, formatting, writing, lines, paragraph, tab
#[doc(alias = "indent_increase")]
#[doc(alias = "indent")]
#[inline]
pub const fn list_indent_increase() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-indent-increase",
        r#"<path d="M21 5H11"/><path d="M21 12H11"/><path d="M21 19H11"/><path d="m3 8 4 4-4 4"/>"#,
    ))
}

/// `list-minus` – text, typography, typesetting, formatting, writing, lines, paragraph, minus
#[inline]
pub const fn list_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-minus",
        r#"<path d="M16 5H3"/><path d="M11 12H3"/><path d="M16 19H3"/><path d="M21 12h-6"/>"#,
    ))
}

/// `list-music` – text, typography, typesetting, formatting, writing, lines, paragraph, playlist
#[inline]
pub const fn list_music() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-music",
        r#"<path d="M16 5H3"/><path d="M11 12H3"/><path d="M11 19H3"/><path d="M21 16V5"/><circle cx="18" cy="16" r="3"/>"#,
    ))
}

/// `list-ordered` – text, typography, typesetting, formatting, writing, lines, paragraph, digit
#[inline]
pub const fn list_ordered() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-ordered",
        r#"<path d="M11 5h10"/><path d="M11 12h10"/><path d="M11 19h10"/><path d="M4 4h1v5"/><path d="M4 9h2"/><path d="M6.5 20H3.4c0-1 2.6-1.925 2.6-3.5a1.5 1.5 0 0 0-2.6-1.02"/>"#,
    ))
}

/// `list-plus` – text, typography, typesetting, formatting, writing, lines, paragraph, plus
#[inline]
pub const fn list_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-plus",
        r#"<path d="M16 5H3"/><path d="M11 12H3"/><path d="M16 19H3"/><path d="M18 9v6"/><path d="M21 12h-6"/>"#,
    ))
}

/// `list-restart` – text, typography, typesetting, formatting, writing, lines, paragraph, reset
#[inline]
pub const fn list_restart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-restart",
        r#"<path d="M21 5H3"/><path d="M7 12H3"/><path d="M7 19H3"/><path d="M12 18a5 5 0 0 0 9-3 4.5 4.5 0 0 0-4.5-4.5c-1.33 0-2.54.54-3.41 1.41L11 14"/><path d="M11 10v4h4"/>"#,
    ))
}

/// `list-sort-ascending` – text, typography, typesetting, formatting, writing, lines, paragraph, sort
#[inline]
pub const fn list_sort_ascending() -> Icon {
    Icon::Svg(SvgIcon::lucide("list-sort-ascending", r#"<path d="M3 19h18"/><path d="M15 12H3"/><path d="M9 5H3"/>"#))
}

/// `list-sort-descending` – text, typography, typesetting, formatting, writing, lines, paragraph, sort
#[inline]
pub const fn list_sort_descending() -> Icon {
    Icon::Svg(SvgIcon::lucide("list-sort-descending", r#"<path d="M15 12H3"/><path d="M3 5h18"/><path d="M9 19H3"/>"#))
}

/// `list-start` – text, typography, typesetting, formatting, writing, lines, paragraph, queue
#[inline]
pub const fn list_start() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-start",
        r#"<path d="M3 5h6"/><path d="M3 12h13"/><path d="M3 19h13"/><path d="m16 8-3-3 3-3"/><path d="M21 19V7a2 2 0 0 0-2-2h-6"/>"#,
    ))
}

/// `list-todo` – text, typography, typesetting, formatting, writing, lines, paragraph, todo
#[inline]
pub const fn list_todo() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-todo",
        r#"<path d="M13 5h8"/><path d="M13 12h8"/><path d="M13 19h8"/><path d="m3 17 2 2 4-4"/><rect x="3" y="4" width="6" height="6" rx="1"/>"#,
    ))
}

/// `list-tree` – text, typography, typesetting, formatting, writing, lines, paragraph, tree
#[inline]
pub const fn list_tree() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-tree",
        r#"<path d="M8 5h13"/><path d="M13 12h8"/><path d="M13 19h8"/><path d="M3 10a2 2 0 0 0 2 2h3"/><path d="M3 5v12a2 2 0 0 0 2 2h3"/>"#,
    ))
}

/// `list-video` – text, typography, typesetting, formatting, writing, lines, paragraph, playlist
#[inline]
pub const fn list_video() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-video",
        r#"<path d="M21 5H3"/><path d="M10 12H3"/><path d="M10 19H3"/><path d="M15 12.003a1 1 0 0 1 1.517-.859l4.997 2.997a1 1 0 0 1 0 1.718l-4.997 2.997a1 1 0 0 1-1.517-.86z"/>"#,
    ))
}

/// `list-x` – text, typography, typesetting, formatting, writing, lines, paragraph, x
#[inline]
pub const fn list_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-x",
        r#"<path d="M16 5H3"/><path d="M11 12H3"/><path d="M16 19H3"/><path d="m15.5 9.5 5 5"/><path d="m20.5 9.5-5 5"/>"#,
    ))
}

/// `list-x-corner` – text, typography, typesetting, formatting, writing, lines, paragraph, x
#[inline]
pub const fn list_x_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "list-x-corner",
        r#"<path d="m15 16 5 5"/><path d="M16 12H3"/><path d="M16 5H3"/><path d="m20 16-5 5"/><path d="M3 19h8.5"/>"#,
    ))
}

/// `loader` – loading, wait, busy, progress, spinner, spinning, throbber
#[inline]
pub const fn loader() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "loader",
        r#"<path d="M12 2v4"/><path d="m16.2 7.8 2.9-2.9"/><path d="M18 12h4"/><path d="m16.2 16.2 2.9 2.9"/><path d="M12 18v4"/><path d="m4.9 19.1 2.9-2.9"/><path d="M2 12h4"/><path d="m4.9 4.9 2.9 2.9"/>"#,
    ))
}

/// `loader-circle` – loading, wait, busy, progress, spinner, spinning, throbber, circle
#[doc(alias = "loader_2")]
#[inline]
pub const fn loader_circle() -> Icon {
    Icon::Svg(SvgIcon::lucide("loader-circle", r#"<path d="M21 12a9 9 0 1 1-6.219-8.56"/>"#))
}

/// `loader-pinwheel` – loading, wait, busy, progress, spinner, spinning, throbber, beach ball
#[inline]
pub const fn loader_pinwheel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "loader-pinwheel",
        r#"<path d="M17 3.34A5 5 0 1 1 12 12a5 5 0 1 0-5 8.66"/><path d="M22 12a5 5 0 0 1-10 0 5 5 0 0 0-10 0"/><path d="M7 3.34A5 5 0 1 1 12 12a5 5 0 1 0 5 8.66"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `locate` – map, gps, location, cross
#[inline]
pub const fn locate() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "locate",
        r#"<line x1="2" x2="5" y1="12" y2="12"/><line x1="19" x2="22" y1="12" y2="12"/><line x1="12" x2="12" y1="2" y2="5"/><line x1="12" x2="12" y1="19" y2="22"/><circle cx="12" cy="12" r="7"/>"#,
    ))
}

/// `locate-fixed` – map, gps, location, cross
#[inline]
pub const fn locate_fixed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "locate-fixed",
        r#"<line x1="2" x2="5" y1="12" y2="12"/><line x1="19" x2="22" y1="12" y2="12"/><line x1="12" x2="12" y1="2" y2="5"/><line x1="12" x2="12" y1="19" y2="22"/><circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="3"/>"#,
    ))
}

/// `locate-off` – map, gps, location, cross, off, disable, hide, restricted
#[inline]
pub const fn locate_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "locate-off",
        r#"<path d="M12 19v3"/><path d="M12 2v3"/><path d="M18.89 13.24a7 7 0 0 0-8.13-8.13"/><path d="M19 12h3"/><path d="M2 12h3"/><path d="m2 2 20 20"/><path d="M7.05 7.05a7 7 0 0 0 9.9 9.9"/>"#,
    ))
}

/// `lock` – lock, padlock, private, privacy, protection, password, secure, security
#[inline]
pub const fn lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lock",
        r#"<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#,
    ))
}

/// `lock-keyhole` – lock, padlock, private, privacy, protection, password, secure, security
#[inline]
pub const fn lock_keyhole() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lock-keyhole",
        r#"<circle cx="12" cy="16" r="1"/><rect x="3" y="10" width="18" height="12" rx="2"/><path d="M7 10V7a5 5 0 0 1 10 0v3"/>"#,
    ))
}

/// `lock-keyhole-open` – lock, padlock, private, privacy, protection, password, secure, security
#[doc(alias = "unlock_keyhole")]
#[inline]
pub const fn lock_keyhole_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lock-keyhole-open",
        r#"<circle cx="12" cy="16" r="1"/><rect width="18" height="12" x="3" y="10" rx="2"/><path d="M7 10V7a5 5 0 0 1 9.33-2.5"/>"#,
    ))
}

/// `lock-open` – lock, padlock, private, privacy, protection, password, secure, security
#[doc(alias = "unlock")]
#[inline]
pub const fn lock_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lock-open",
        r#"<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 9.9-1"/>"#,
    ))
}

/// `log-in` – sign in, arrow, enter, auth
#[inline]
pub const fn log_in() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "log-in",
        r#"<path d="m10 17 5-5-5-5"/><path d="M15 12H3"/><path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"/>"#,
    ))
}

/// `log-out` – sign out, arrow, exit, auth, quit
#[inline]
pub const fn log_out() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "log-out",
        r#"<path d="m16 17 5-5-5-5"/><path d="M21 12H9"/><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/>"#,
    ))
}

/// `logs` – text, typography, typesetting, formatting, writing, lines, paragraph, options
#[inline]
pub const fn logs() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "logs",
        r#"<path d="M3 5h1"/><path d="M3 12h1"/><path d="M3 19h1"/><path d="M8 5h1"/><path d="M8 12h1"/><path d="M8 19h1"/><path d="M13 5h8"/><path d="M13 12h8"/><path d="M13 19h8"/>"#,
    ))
}

/// `lollipop` – lolly, candy, sugar, food, sweet, dessert, spiral
#[inline]
pub const fn lollipop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "lollipop",
        r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/><path d="M11 11a2 2 0 0 0 4 0 4 4 0 0 0-8 0 6 6 0 0 0 12 0"/>"#,
    ))
}

/// `luggage` – baggage, luggage, travel, suitcase
#[inline]
pub const fn luggage() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "luggage",
        r#"<path d="M6 20a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2"/><path d="M8 18V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v14"/><path d="M10 20h4"/><circle cx="16" cy="20" r="2"/><circle cx="8" cy="20" r="2"/>"#,
    ))
}

/// `magnet` – horseshoe, lock, science, snap
#[inline]
pub const fn magnet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "magnet",
        r#"<path d="m12 15 4 4"/><path d="M2.352 10.648a1.205 1.205 0 0 0 0 1.704l2.296 2.296a1.205 1.205 0 0 0 1.704 0l6.029-6.029a1 1 0 1 1 3 3l-6.029 6.029a1.205 1.205 0 0 0 0 1.704l2.296 2.296a1.205 1.205 0 0 0 1.704 0l6.365-6.367A1 1 0 0 0 8.716 4.282z"/><path d="m5 8 4 4"/>"#,
    ))
}

/// `mail` – email, message, letter, unread
#[inline]
pub const fn mail() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail",
        r#"<path d="m22 7-8.991 5.727a2 2 0 0 1-2.009 0L2 7"/><rect x="2" y="4" width="20" height="16" rx="2"/>"#,
    ))
}

/// `mail-badge` – email, message, letter, unread, certified, registered, seal, stamp
#[inline]
pub const fn mail_badge() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-badge",
        r#"<path d="M22 7.7V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h8.25"/><path d="M12 12.996a1.94 1.94 0 0 1-1.03-.296L2 7"/><path d="m20.69 16.479 1.29 4.88a.5.5 0 0 1-.698.591l-1.843-.849a1 1 0 0 0-.879.001l-1.846.85a.5.5 0 0 1-.692-.593l1.29-4.88"/><circle cx="19" cy="14" r="3"/>"#,
    ))
}

/// `mail-check` – email, message, letter, unread, checkmark, done, completed, finished
#[inline]
pub const fn mail_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-check",
        r#"<path d="M22 13V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12c0 1.1.9 2 2 2h8"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/><path d="m16 19 2 2 4-4"/>"#,
    ))
}

/// `mail-clock` – email, message, letter, unread, clock, time, hour, minute
#[inline]
pub const fn mail_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-clock",
        r#"<path d="M17 15.5v1.7l1 .625"/><path d="m22 7-2.244 1.43"/><path d="M22 9.516V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h4.512"/><path d="M9.62 11.848 2 7"/><circle cx="17" cy="17" r="5"/>"#,
    ))
}

/// `mail-dot` – email, message, letter, unread, notification, indicator, badge, pill
#[inline]
pub const fn mail_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-dot",
        r#"<path d="M12.674 4H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-4.675"/><path d="m2 7 9 5.701a2 2 0 0 0 2 0l1.084-.686"/><circle cx="19" cy="7" r="3"/>"#,
    ))
}

/// `mail-exclamation-point` – email, message, letter, unread, alert, warning, danger, caution
#[doc(alias = "mail_alert")]
#[doc(alias = "mail_warning")]
#[inline]
pub const fn mail_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-exclamation-point",
        r#"<path d="M22 10.5V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12c0 1.1.9 2 2 2h12.5"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/><path d="M20 14v4"/><path d="M20 22v.01"/>"#,
    ))
}

/// `mail-minus` – email, message, letter, unread, minus, remove, delete, cancel
#[inline]
pub const fn mail_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-minus",
        r#"<path d="M22 15V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12c0 1.1.9 2 2 2h8"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/><path d="M16 19h6"/>"#,
    ))
}

/// `mail-open` – email, message, letter, unread, read
#[inline]
pub const fn mail_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-open",
        r#"<path d="M21.2 8.4c.5.38.8.97.8 1.6v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V10a2 2 0 0 1 .8-1.6l8-6a2 2 0 0 1 2.4 0z"/><path d="m22 10-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 10"/>"#,
    ))
}

/// `mail-pen` – email, message, letter, unread, edit, modify, update, revise
#[inline]
pub const fn mail_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-pen",
        r#"<path d="M15.363 17.634a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506l3.013-3.009a1 1 0 1 0-3.004-3.004z"/><path d="M22 10.38V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h6.25"/><path d="m22 7-8.991 5.727a2 2 0 0 1-2.009 0L2 7"/>"#,
    ))
}

/// `mail-plus` – email, message, letter, unread, plus, add, new, create
#[inline]
pub const fn mail_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-plus",
        r#"<path d="M22 13V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12c0 1.1.9 2 2 2h8"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/><path d="M19 16v6"/><path d="M16 19h6"/>"#,
    ))
}

/// `mail-question-mark` – email, message, letter, unread, help, assistance, support, guide
#[doc(alias = "mail_question")]
#[inline]
pub const fn mail_question_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-question-mark",
        r#"<path d="M22 10.35V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12.3"/><path d="m22 7-8.97 5.7a2 2 0 0 1-2.06 0L2 7"/><path d="M20 18.5c.5-1 2-1 2-2.5a2 2 0 0 0-2-2 2.5 2.5 0 0 0-2 1"/><path d="M20 22h.01"/>"#,
    ))
}

/// `mail-search` – email, message, letter, unread, search, magnifier, scan, scanning
#[inline]
pub const fn mail_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-search",
        r#"<path d="M22 12.5V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12c0 1.1.9 2 2 2h7.5"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/><path d="M18 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6"/><circle cx="18" cy="18" r="3"/><path d="m22 22-1.5-1.5"/>"#,
    ))
}

/// `mail-send` – email, message, letter, unread, send, resend, retry, invite
#[inline]
pub const fn mail_send() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-send",
        r#"<path d="M21.317 14.035a.5.5 0 0 1 .649.647l-2.75 7a.5.5 0 0 1-.928.01l-1.012-2.428a1 1 0 0 0-.54-.54l-2.427-1.008a.5.5 0 0 1 .008-.927z"/><path d="M22 10V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h6.93"/><path d="m22 7-8.97 5.7a2 2 0 0 1-2.06 0L2 7"/>"#,
    ))
}

/// `mail-x` – email, message, letter, unread, x, remove, delete, cancel
#[inline]
pub const fn mail_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mail-x",
        r#"<path d="M22 12.532V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h8.792"/><path d="m22 7-8.991 5.727a2 2 0 0 1-2.009 0L2 7"/><path d="m16.5 16.5 5 5"/><path d="m21.5 16.5-5 5"/>"#,
    ))
}

/// `mailbox` – emails, messages, letters, mailing list, newsletter
#[inline]
pub const fn mailbox() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mailbox",
        r#"<path d="M22 17a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9.5C2 7 4 5 6.5 5H18c2.2 0 4 1.8 4 4z"/><polyline points="15,9 18,9 18,11"/><path d="M6.5 5C9 5 11 7 11 9.5V17a2 2 0 0 1-2 2"/><line x1="6" x2="7" y1="10" y2="10"/>"#,
    ))
}

/// `mails` – emails, messages, letters, multiple, mailing list, newsletter, copy
#[inline]
pub const fn mails() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mails",
        r#"<path d="M17 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 1-1.732"/><path d="m22 5.5-6.419 4.179a2 2 0 0 1-2.162 0L7 5.5"/><rect x="7" y="3" width="15" height="12" rx="2"/>"#,
    ))
}

/// `mango` – fruit, food, tropical, summer, exotic, healthy, ripe, yellow
#[inline]
pub const fn mango() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mango",
        r#"<path d="m17 6 3-3"/><path d="M7 22a4 4 0 0 1-2.62-7.023A2 2 0 0 0 5 13.383V10a8 8 0 1 1 16 0A12 12 0 0 1 9 22z"/>"#,
    ))
}

/// `map` – location, navigation, travel
#[inline]
pub const fn map() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map",
        r#"<path d="M14.106 5.553a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619v12.764a1 1 0 0 1-.553.894l-4.553 2.277a2 2 0 0 1-1.788 0l-4.212-2.106a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0z"/><path d="M15 5.764v15"/><path d="M9 3.236v15"/>"#,
    ))
}

/// `map-minus` – location, navigation, travel, minus, remove, delete, cancel, erase
#[inline]
pub const fn map_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-minus",
        r#"<path d="m11 19-1.106-.552a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0l4.212 2.106a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619V14"/><path d="M15 5.764V14"/><path d="M21 18h-6"/><path d="M9 3.236v15"/>"#,
    ))
}

/// `map-pin` – location, waypoint, marker, drop
#[inline]
pub const fn map_pin() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin",
        r#"<path d="M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0"/><circle cx="12" cy="10" r="3"/>"#,
    ))
}

/// `map-pin-check` – location, waypoint, marker, drop, checkmark, done, completed, finished
#[inline]
pub const fn map_pin_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-check",
        r#"<path d="M19.43 12.935c.357-.967.57-1.955.57-2.935a8 8 0 0 0-16 0c0 4.993 5.539 10.193 7.399 11.799a1 1 0 0 0 1.202 0 32 32 0 0 0 .813-.728"/><circle cx="12" cy="10" r="3"/><path d="m16 18 2 2 4-4"/>"#,
    ))
}

/// `map-pin-check-inside` – location, waypoint, marker, drop, checkmark, done, completed, finished
#[inline]
pub const fn map_pin_check_inside() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-check-inside",
        r#"<path d="M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0"/><path d="m9 10 2 2 4-4"/>"#,
    ))
}

/// `map-pin-house` – location, waypoint, marker, drop, home, living, building, residence
#[inline]
pub const fn map_pin_house() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-house",
        r#"<path d="M15 22a1 1 0 0 1-1-1v-4a1 1 0 0 1 .445-.832l3-2a1 1 0 0 1 1.11 0l3 2A1 1 0 0 1 22 17v4a1 1 0 0 1-1 1z"/><path d="M18 10a8 8 0 0 0-16 0c0 4.993 5.539 10.193 7.399 11.799a1 1 0 0 0 .601.2"/><path d="M18 22v-3"/><circle cx="10" cy="10" r="3"/>"#,
    ))
}

/// `map-pin-minus` – location, waypoint, marker, drop, minus, remove, delete, cancel
#[inline]
pub const fn map_pin_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-minus",
        r#"<path d="M18.977 14C19.6 12.701 20 11.343 20 10a8 8 0 0 0-16 0c0 4.993 5.539 10.193 7.399 11.799a1 1 0 0 0 1.202 0 32 32 0 0 0 .824-.738"/><circle cx="12" cy="10" r="3"/><path d="M16 18h6"/>"#,
    ))
}

/// `map-pin-minus-inside` – location, waypoint, marker, drop, minus, remove, delete, cancel
#[inline]
pub const fn map_pin_minus_inside() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-minus-inside",
        r#"<path d="M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0"/><path d="M9 10h6"/>"#,
    ))
}

/// `map-pin-off` – location, waypoint, marker, drop, off, disable, hide, restricted
#[inline]
pub const fn map_pin_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-off",
        r#"<path d="M12.75 7.09a3 3 0 0 1 2.16 2.16"/><path d="M17.072 17.072c-1.634 2.17-3.527 3.912-4.471 4.727a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 1.432-4.568"/><path d="m2 2 20 20"/><path d="M8.475 2.818A8 8 0 0 1 20 10c0 1.183-.31 2.377-.81 3.533"/><path d="M9.13 9.13a3 3 0 0 0 3.74 3.74"/>"#,
    ))
}

/// `map-pin-pen` – location, waypoint, marker, drop, edit, modify, update, revise
#[doc(alias = "location_edit")]
#[inline]
pub const fn map_pin_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-pen",
        r#"<path d="M17.97 9.304A8 8 0 0 0 2 10c0 4.69 4.887 9.562 7.022 11.468"/><path d="M21.378 16.626a1 1 0 0 0-3.004-3.004l-4.01 4.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/><circle cx="10" cy="10" r="3"/>"#,
    ))
}

/// `map-pin-plus` – location, waypoint, marker, drop, plus, add, new, create
#[inline]
pub const fn map_pin_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-plus",
        r#"<path d="M19.914 11.105A7 7 0 0 0 20 10a8 8 0 0 0-16 0c0 4.993 5.539 10.193 7.399 11.799a1 1 0 0 0 1.202 0 32 32 0 0 0 .824-.738"/><circle cx="12" cy="10" r="3"/><path d="M16 18h6"/><path d="M19 15v6"/>"#,
    ))
}

/// `map-pin-plus-inside` – location, waypoint, marker, drop, plus, add, new, create
#[inline]
pub const fn map_pin_plus_inside() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-plus-inside",
        r#"<path d="M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0"/><path d="M12 7v6"/><path d="M9 10h6"/>"#,
    ))
}

/// `map-pin-search` – location, waypoint, marker, drop, search, magnifier, scan, scanning
#[inline]
pub const fn map_pin_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-search",
        r#"<path d="M12.248 21.969a1 1 0 0 1-.849-.17C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0q-.001.63-.112 1.262"/><path d="m22 22-1.88-1.88"/><circle cx="12" cy="10" r="3"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `map-pin-x` – location, waypoint, marker, drop, x, remove, delete, cancel
#[inline]
pub const fn map_pin_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-x",
        r#"<path d="M19.752 11.901A7.8 7.8 0 0 0 20 10a8 8 0 0 0-16 0c0 4.993 5.539 10.193 7.399 11.799a1 1 0 0 0 1.202 0l.09-.077"/><circle cx="12" cy="10" r="3"/><path d="m21.5 15.5-5 5"/><path d="m21.5 20.5-5-5"/>"#,
    ))
}

/// `map-pin-x-inside` – location, waypoint, marker, drop, x, remove, delete, cancel
#[inline]
pub const fn map_pin_x_inside() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pin-x-inside",
        r#"<path d="M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0"/><path d="m14.5 7.5-5 5"/><path d="m9.5 7.5 5 5"/>"#,
    ))
}

/// `map-pinned` – location, waypoint, marker, drop
#[inline]
pub const fn map_pinned() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-pinned",
        r#"<path d="M18 8c0 3.613-3.869 7.429-5.393 8.795a1 1 0 0 1-1.214 0C9.87 15.429 6 11.613 6 8a6 6 0 0 1 12 0"/><path d="M4.474 15h-.197a1 1 0 0 0-.969.753l-1.097 4.35a1.5 1.5 0 0 0 1.444 1.898L20.344 22a1.5 1.5 0 0 0 1.446-1.897l-1.098-4.35a1 1 0 0 0-.969-.753h-.197"/><circle cx="12" cy="8" r="2"/>"#,
    ))
}

/// `map-plus` – location, navigation, travel, plus, add, new, create, +
#[inline]
pub const fn map_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "map-plus",
        r#"<path d="m11 19-1.106-.552a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0l4.212 2.106a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619V12"/><path d="M15 5.764V12"/><path d="M18 15v6"/><path d="M21 18h-6"/><path d="M9 3.236v15"/>"#,
    ))
}

/// `margin` – margin, design, style, padding, spacing, gap, outer spacing, box model
#[inline]
pub const fn margin() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "margin",
        r#"<rect x="9" y="9" width="6" height="6" rx="1"/><path d="M21 6v12"/><path d="M3 6v12"/><path d="M6 21h12"/><path d="M6 3h12"/>"#,
    ))
}

/// `margin-bottom` – margin, design, style, padding, spacing, gap, outer spacing, box model
#[inline]
pub const fn margin_bottom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "margin-bottom",
        r#"<rect x="9" y="9" width="6" height="6" rx="1"/><path d="M3 21h18"/>"#,
    ))
}

/// `margin-horizontal` – margin, design, style, padding, spacing, gap, outer spacing, box model
#[inline]
pub const fn margin_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "margin-horizontal",
        r#"<rect x="9" y="9" width="6" height="6" rx="1"/><path d="M21 3v18"/><path d="M3 3v18"/>"#,
    ))
}

/// `margin-left` – margin, design, style, padding, spacing, gap, outer spacing, box model
#[inline]
pub const fn margin_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("margin-left", r#"<rect x="9" y="9" width="6" height="6" rx="1"/><path d="M3 3v18"/>"#))
}

/// `margin-right` – margin, design, style, padding, spacing, gap, outer spacing, box model
#[inline]
pub const fn margin_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("margin-right", r#"<rect x="9" y="9" width="6" height="6" rx="1"/><path d="M21 3v18"/>"#))
}

/// `margin-top` – margin, design, style, padding, spacing, gap, outer spacing, box model
#[inline]
pub const fn margin_top() -> Icon {
    Icon::Svg(SvgIcon::lucide("margin-top", r#"<rect x="9" y="9" width="6" height="6" rx="1"/><path d="M3 3h18"/>"#))
}

/// `margin-vertical` – margin, design, style, padding, spacing, gap, outer spacing, box model
#[inline]
pub const fn margin_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "margin-vertical",
        r#"<rect x="9" y="9" width="6" height="6" rx="1"/><path d="M3 21h18"/><path d="M3 3h18"/>"#,
    ))
}

/// `mars` – gender, sex, male, masculine, man, boy
#[inline]
pub const fn mars() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mars",
        r#"<path d="M16 3h5v5"/><path d="m21 3-6.75 6.75"/><circle cx="10" cy="14" r="6"/>"#,
    ))
}

/// `mars-stroke` – gender, androgyne, transgender
#[inline]
pub const fn mars_stroke() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mars-stroke",
        r#"<path d="m14 6 4 4"/><path d="M17 3h4v4"/><path d="m21 3-7.75 7.75"/><circle cx="9" cy="15" r="6"/>"#,
    ))
}

/// `martini` – cocktail, alcohol, beverage, bar, drink, glass, spirit, party
#[inline]
pub const fn martini() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "martini",
        r#"<path d="M12 12 4.207 4.207A.707.707 0 0 1 4.707 3h14.586a.707.707 0 0 1 .5 1.207z"/><path d="M12 12v10"/><path d="M7 22h10"/>"#,
    ))
}

/// `maximize` – fullscreen, expand, unfold, dashed
#[inline]
pub const fn maximize() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "maximize",
        r#"<path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/>"#,
    ))
}

/// `maximize-2` – fullscreen, expand, unfold, dashed, arrows
#[inline]
pub const fn maximize_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "maximize-2",
        r#"<path d="M15 3h6v6"/><path d="m21 3-7 7"/><path d="m3 21 7-7"/><path d="M9 21H3v-6"/>"#,
    ))
}

/// `medal` – prize, sports, winner, trophy, award, achievement
#[inline]
pub const fn medal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "medal",
        r#"<path d="M7.21 15 2.66 7.14a2 2 0 0 1 .13-2.2L4.4 2.8A2 2 0 0 1 6 2h12a2 2 0 0 1 1.6.8l1.6 2.14a2 2 0 0 1 .14 2.2L16.79 15"/><path d="M11 12 5.12 2.2"/><path d="m13 12 5.88-9.8"/><path d="M8 7h8"/><circle cx="12" cy="17" r="5"/><path d="M12 18v-2h-.5"/>"#,
    ))
}

/// `megaphone` – advertisement, announcement, attention, alert, loudspeaker, megaphone, notification
#[inline]
pub const fn megaphone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "megaphone",
        r#"<path d="M11 6a13 13 0 0 0 8.4-2.8A1 1 0 0 1 21 4v12a1 1 0 0 1-1.6.8A13 13 0 0 0 11 14H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z"/><path d="M6 14a12 12 0 0 0 2.4 7.2 2 2 0 0 0 3.2-2.4A8 8 0 0 1 10 14"/><path d="M8 6v8"/>"#,
    ))
}

/// `megaphone-off` – advertisement, announcement, attention, alert, loudspeaker, megaphone, notification, off
#[inline]
pub const fn megaphone_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "megaphone-off",
        r#"<path d="M11.636 6A13 13 0 0 0 19.4 3.2 1 1 0 0 1 21 4v11.344"/><path d="M14.378 14.357A13 13 0 0 0 11 14H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h1"/><path d="m2 2 20 20"/><path d="M6 14a12 12 0 0 0 2.4 7.2 2 2 0 0 0 3.2-2.4A8 8 0 0 1 10 14"/><path d="M8 8v6"/>"#,
    ))
}

/// `memory-stick` – ram, random access, technology, computer, chip, circuit, specs, capacity
#[inline]
pub const fn memory_stick() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "memory-stick",
        r#"<path d="M12 12v-2"/><path d="M12 18v-2"/><path d="M16 12v-2"/><path d="M16 18v-2"/><path d="M2 11h1.5"/><path d="M20 18v-2"/><path d="M20.5 11H22"/><path d="M4 18v-2"/><path d="M8 12v-2"/><path d="M8 18v-2"/><rect x="2" y="6" width="20" height="10" rx="2"/>"#,
    ))
}

/// `menu` – bars, navigation, hamburger, options
#[inline]
pub const fn menu() -> Icon {
    Icon::Svg(SvgIcon::lucide("menu", r#"<path d="M4 5h16"/><path d="M4 12h16"/><path d="M4 19h16"/>"#))
}

/// `merge` – combine, join, unite
#[inline]
pub const fn merge() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "merge",
        r#"<path d="m8 6 4-4 4 4"/><path d="M12 2v10.3a4 4 0 0 1-1.172 2.872L4 22"/><path d="m20 22-5-5"/>"#,
    ))
}

/// `message-circle` – comment, chat, conversation, dialog, feedback, speech bubble
#[inline]
pub const fn message_circle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/>"#,
    ))
}

/// `message-circle-check` – comment, chat, conversation, dialog, feedback, speech bubble, checkmark, done
#[inline]
pub const fn message_circle_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-check",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/><path d="m16 9-5.5 5.5L8 12"/>"#,
    ))
}

/// `message-circle-code` – comment, chat, conversation, dialog, feedback, speech bubble, coding, programming
#[inline]
pub const fn message_circle_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-code",
        r#"<path d="m10 9-3 3 3 3"/><path d="m14 15 3-3-3-3"/><path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/>"#,
    ))
}

/// `message-circle-dashed` – comment, chat, conversation, dialog, feedback, speech bubble, dashed, dotted
#[inline]
pub const fn message_circle_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-dashed",
        r#"<path d="M10.1 2.182a10 10 0 0 1 3.8 0"/><path d="M13.9 21.818a10 10 0 0 1-3.8 0"/><path d="M17.609 3.72a10 10 0 0 1 2.69 2.7"/><path d="M2.182 13.9a10 10 0 0 1 0-3.8"/><path d="M20.28 17.61a10 10 0 0 1-2.7 2.69"/><path d="M21.818 10.1a10 10 0 0 1 0 3.8"/><path d="M3.721 6.391a10 10 0 0 1 2.7-2.69"/><path d="m6.163 21.117-2.906.85a1 1 0 0 1-1.236-1.169l.965-2.98"/>"#,
    ))
}

/// `message-circle-dashed-check` – comment, chat, conversation, dialog, feedback, speech bubble, dashed, dotted
#[inline]
pub const fn message_circle_dashed_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-dashed-check",
        r#"<path d="M10.1 2.182a10 10 0 0 1 3.8 0"/><path d="M13.9 21.818a10 10 0 0 1-3.8 0"/><path d="M17.609 3.72a10 10 0 0 1 2.69 2.7"/><path d="M2.182 13.9a10 10 0 0 1 0-3.8"/><path d="M20.28 17.61a10 10 0 0 1-2.7 2.69"/><path d="M21.818 10.1a10 10 0 0 1 0 3.8"/><path d="M3.721 6.391a10 10 0 0 1 2.7-2.69"/><path d="m6.163 21.117-2.906.85a1 1 0 0 1-1.236-1.169l.965-2.98"/><path d="m16 9-5.5 5.5L8 12"/>"#,
    ))
}

/// `message-circle-exclamation-point` – comment, chat, conversation, dialog, feedback, speech bubble, alert, warning
#[doc(alias = "message_circle_alert")]
#[doc(alias = "message_circle_warning")]
#[inline]
pub const fn message_circle_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-exclamation-point",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/><path d="M12 8v4"/><path d="M12 16h.01"/>"#,
    ))
}

/// `message-circle-heart` – comment, chat, conversation, dialog, feedback, speech bubble, favorite, favourite
#[inline]
pub const fn message_circle_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-heart",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/><path d="M7.828 13.07A3 3 0 0 1 12 8.764a3 3 0 0 1 5.004 2.224 3 3 0 0 1-.832 2.083l-3.447 3.62a1 1 0 0 1-1.45-.001z"/>"#,
    ))
}

/// `message-circle-more` – comment, chat, conversation, dialog, feedback, speech bubble, typing, writing
#[inline]
pub const fn message_circle_more() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-more",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/><path d="M8 12h.01"/><path d="M12 12h.01"/><path d="M16 12h.01"/>"#,
    ))
}

/// `message-circle-off` – comment, chat, conversation, dialog, feedback, speech bubble, x, remove
#[inline]
pub const fn message_circle_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-off",
        r#"<path d="m2 2 20 20"/><path d="M4.93 4.929a10 10 0 0 0-1.938 11.412 2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 0 0 11.302-1.989"/><path d="M8.35 2.69A10 10 0 0 1 21.3 15.65"/>"#,
    ))
}

/// `message-circle-plus` – comment, chat, conversation, dialog, feedback, speech bubble, plus, add
#[inline]
pub const fn message_circle_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-plus",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/><path d="M8 12h8"/><path d="M12 8v8"/>"#,
    ))
}

/// `message-circle-question-mark` – comment, chat, conversation, dialog, feedback, speech bubble, help, assistance
#[doc(alias = "message_circle_question")]
#[inline]
pub const fn message_circle_question_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-question-mark",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/><path d="M9 9.5a3 2.5 0 0 1 6 0c0 2-2 2-3 3.5"/><path d="M12 17h.01"/>"#,
    ))
}

/// `message-circle-reply` – comment, chat, conversation, dialog, feedback, speech bubble, reply, response
#[inline]
pub const fn message_circle_reply() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-reply",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/><path d="M8 12h6a2 2 0 0 1 2 2v1"/><path d="m11 15-3-3 3-3"/>"#,
    ))
}

/// `message-circle-text` – comment, chat, conversation, dialog, feedback, speech bubble, text, typography
#[inline]
pub const fn message_circle_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-text",
        r#"<path d="M3.086 17.509a2 2 0 0 0-.094-1.167 10 10 0 1 1 4.777 4.719 2 2 0 0 0-1.099-.092l-3.413.998a1 1 0 0 1-1.236-1.168z"/><path d="M8 12h9"/><path d="M8 16h5"/><path d="M8 8h7"/>"#,
    ))
}

/// `message-circle-x` – comment, chat, conversation, dialog, feedback, speech bubble, x, remove
#[inline]
pub const fn message_circle_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-circle-x",
        r#"<path d="M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092 10 10 0 1 0-4.777-4.719"/><path d="m15 9-6 6"/><path d="m9 9 6 6"/>"#,
    ))
}

/// `message-square` – comment, chat, conversation, dialog, feedback, speech bubble
#[inline]
pub const fn message_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/>"#,
    ))
}

/// `message-square-check` – comment, chat, conversation, dialog, feedback, speech bubble, checkmark, done
#[inline]
pub const fn message_square_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-check",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.7.7 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="m9 11 2 2 4-4"/>"#,
    ))
}

/// `message-square-code` – comment, chat, conversation, dialog, feedback, speech bubble, coding, programming
#[inline]
pub const fn message_square_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-code",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="m10 8-3 3 3 3"/><path d="m14 14 3-3-3-3"/>"#,
    ))
}

/// `message-square-dashed` – comment, chat, conversation, dialog, feedback, speech bubble, dashed, dotted
#[inline]
pub const fn message_square_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-dashed",
        r#"<path d="M14 3h2"/><path d="M16 19h-2"/><path d="M2 12v-2"/><path d="M2 16v5.286a.71.71 0 0 0 1.212.502l1.149-1.149"/><path d="M20 19a2 2 0 0 0 2-2v-1"/><path d="M22 10v2"/><path d="M22 6V5a2 2 0 0 0-2-2"/><path d="M4 3a2 2 0 0 0-2 2v1"/><path d="M8 19h2"/><path d="M8 3h2"/>"#,
    ))
}

/// `message-square-diff` – comment, chat, conversation, dialog, feedback, speech bubble, add, patch
#[inline]
pub const fn message_square_diff() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-diff",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="M10 15h4"/><path d="M10 9h4"/><path d="M12 7v4"/>"#,
    ))
}

/// `message-square-dot` – comment, chat, conversation, dialog, feedback, speech bubble, notification, indicator
#[inline]
pub const fn message_square_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-dot",
        r#"<path d="M12.7 3H4a2 2 0 0 0-2 2v16.286a.71.71 0 0 0 1.212.502l2.202-2.202A2 2 0 0 1 6.828 19H20a2 2 0 0 0 2-2v-4.7"/><circle cx="19" cy="6" r="3"/>"#,
    ))
}

/// `message-square-exclamation-point` – comment, chat, conversation, dialog, feedback, speech bubble, alert, warning
#[doc(alias = "message_square_alert")]
#[doc(alias = "message_square_warning")]
#[inline]
pub const fn message_square_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-exclamation-point",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="M12 15h.01"/><path d="M12 7v4"/>"#,
    ))
}

/// `message-square-heart` – comment, chat, conversation, dialog, feedback, speech bubble, favorite, favourite
#[inline]
pub const fn message_square_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-heart",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="M7.5 9.5c0 .687.265 1.383.697 1.844l3.009 3.264a1.14 1.14 0 0 0 .407.314 1 1 0 0 0 .783-.004 1.14 1.14 0 0 0 .398-.31l3.008-3.264A2.77 2.77 0 0 0 16.5 9.5 2.5 2.5 0 0 0 12 8a2.5 2.5 0 0 0-4.5 1.5"/>"#,
    ))
}

/// `message-square-lock` – comment, chat, conversation, dialog, feedback, speech bubble, lock, padlock
#[inline]
pub const fn message_square_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-lock",
        r#"<path d="M22 8.5V5a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v16.286a.71.71 0 0 0 1.212.502l2.202-2.202A2 2 0 0 1 6.828 19H10"/><path d="M20 15v-2a2 2 0 0 0-4 0v2"/><rect x="14" y="15" width="8" height="5" rx="1"/>"#,
    ))
}

/// `message-square-more` – comment, chat, conversation, dialog, feedback, speech bubble, typing, writing
#[inline]
pub const fn message_square_more() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-more",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="M12 11h.01"/><path d="M16 11h.01"/><path d="M8 11h.01"/>"#,
    ))
}

/// `message-square-off` – comment, chat, conversation, dialog, feedback, speech bubble, x, remove
#[inline]
pub const fn message_square_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-off",
        r#"<path d="M19 19H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.7.7 0 0 1 2 21.286V5a2 2 0 0 1 1.184-1.826"/><path d="m2 2 20 20"/><path d="M8.656 3H20a2 2 0 0 1 2 2v11.344"/>"#,
    ))
}

/// `message-square-plus` – comment, chat, conversation, dialog, feedback, speech bubble, plus, add
#[inline]
pub const fn message_square_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-plus",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="M12 8v6"/><path d="M9 11h6"/>"#,
    ))
}

/// `message-square-quote` – comment, chat, conversation, dialog, feedback, speech bubble, blockquote, quotation
#[inline]
pub const fn message_square_quote() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-quote",
        r#"<path d="M14 14a2 2 0 0 0 2-2V8h-2"/><path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="M8 14a2 2 0 0 0 2-2V8H8"/>"#,
    ))
}

/// `message-square-reply` – comment, chat, conversation, dialog, feedback, speech bubble, reply, response
#[inline]
pub const fn message_square_reply() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-reply",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.7.7 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="M16 14v-1a2 2 0 0 0-2-2H8"/><path d="m11 8-3 3 3 3"/>"#,
    ))
}

/// `message-square-share` – comment, chat, conversation, dialog, feedback, speech bubble, network, forward
#[inline]
pub const fn message_square_share() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-share",
        r#"<path d="M12 3H4a2 2 0 0 0-2 2v16.286a.71.71 0 0 0 1.212.502l2.202-2.202A2 2 0 0 1 6.828 19H20a2 2 0 0 0 2-2v-4"/><path d="M16 3h6v6"/><path d="m16 9 6-6"/>"#,
    ))
}

/// `message-square-text` – comment, chat, conversation, dialog, feedback, speech bubble, text, typography
#[inline]
pub const fn message_square_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-text",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="M7 11h10"/><path d="M7 15h6"/><path d="M7 7h8"/>"#,
    ))
}

/// `message-square-x` – comment, chat, conversation, dialog, feedback, speech bubble, x, remove
#[inline]
pub const fn message_square_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "message-square-x",
        r#"<path d="M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"/><path d="m14.5 8.5-5 5"/><path d="m9.5 8.5 5 5"/>"#,
    ))
}

/// `messages-circle` – comment, chat, conversation, dialog, feedback, speech bubbles, copy, multiple
#[inline]
pub const fn messages_circle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "messages-circle",
        r#"<path d="M19.95 10.05a7 7 0 0 1 1.412 7.872 1 1 0 0 0-.058.787l.675 2.089a1 1 0 0 1-1.236 1.168l-2.155-.631a1 1 0 0 0-.745.06 7 7 0 0 1-7.793-1.445"/><path d="M2.696 12.708a1 1 0 0 0-.058-.785 7 7 0 1 1 3.518 3.473 1 1 0 0 0-.744-.061l-2.155.63a1 1 0 0 1-1.236-1.167z"/>"#,
    ))
}

/// `messages-square` – comment, chat, conversation, dialog, feedback, speech bubbles, copy, multiple
#[inline]
pub const fn messages_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "messages-square",
        r#"<path d="M16 10a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 14.286V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"/><path d="M20 9a2 2 0 0 1 2 2v10.286a.71.71 0 0 1-1.212.502l-2.202-2.202A2 2 0 0 0 17.172 19H10a2 2 0 0 1-2-2v-1"/>"#,
    ))
}

/// `metronome` – metronome, tempo, rhythm, beat, bpm, music, audio, sound
#[inline]
pub const fn metronome() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "metronome",
        r#"<path d="M12 11.4V9.1"/><path d="m12 17 6.59-6.59"/><path d="m15.05 5.7-.218-.691a3 3 0 0 0-5.663 0L4.418 19.695A1 1 0 0 0 5.37 21h13.253a1 1 0 0 0 .951-1.31L18.45 16.2"/><circle cx="20" cy="9" r="2"/>"#,
    ))
}

/// `mic` – record, sound, listen, radio, podcast, microphone
#[inline]
pub const fn mic() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mic",
        r#"<path d="M12 19v3"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><rect x="9" y="2" width="6" height="13" rx="3"/>"#,
    ))
}

/// `mic-audio-lines` – record, sound, listen, radio, podcast, microphone, audio, waveform
#[inline]
pub const fn mic_audio_lines() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mic-audio-lines",
        r#"<path d="M10 3v2.341"/><path d="M12 17v4"/><path d="M14 5v.341"/><path d="M18 5v13"/><path d="M2 10v3"/><path d="M22 10v3"/><path d="M6 6v11"/><path d="M9 21h6"/><rect width="4" height="8" x="10" y="9" rx="2"/>"#,
    ))
}

/// `mic-off` – record, sound, listen, radio, podcast, microphone, off, disable
#[inline]
pub const fn mic_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mic-off",
        r#"<path d="M12 19v3"/><path d="M15 9.34V5a3 3 0 0 0-5.68-1.33"/><path d="M16.95 16.95A7 7 0 0 1 5 12v-2"/><path d="M18.89 13.23A7 7 0 0 0 19 12v-2"/><path d="m2 2 20 20"/><path d="M9 9v3a3 3 0 0 0 5.12 2.12"/>"#,
    ))
}

/// `mic-signal` – record, sound, listen, radio, podcast, microphone, audio, broadcast
#[doc(alias = "podcast")]
#[inline]
pub const fn mic_signal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mic-signal",
        r#"<path d="M12 17v4"/><path d="M18 11a6 6 0 0 0-3-5.197"/><path d="M2 11a10 10 0 0 1 5-8.662"/><path d="M22 11a10 10 0 0 0-5-8.662"/><path d="M6 11a6 6 0 0 1 3-5.197"/><path d="M9 21h6"/><rect x="10" y="9" width="4" height="8" rx="2"/>"#,
    ))
}

/// `mic-vocal` – record, sound, listen, radio, podcast, microphone, lyrics, voice
#[doc(alias = "mic_2")]
#[inline]
pub const fn mic_vocal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mic-vocal",
        r#"<path d="m11 7.601-5.994 8.19a1 1 0 0 0 .1 1.298l.817.818a1 1 0 0 0 1.314.087L15.09 12"/><path d="M16.5 21.174C15.5 20.5 14.372 20 13 20c-2.058 0-3.928 2.356-6 2s-2.775-3.369-1.5-4.5"/><circle cx="16" cy="7" r="5"/>"#,
    ))
}

/// `microchip` – processor, cores, technology, computer, chip, integrated circuit, memory, ram
#[inline]
pub const fn microchip() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "microchip",
        r#"<path d="M10 12h4"/><path d="M10 17h4"/><path d="M10 7h4"/><path d="M18 12h2"/><path d="M18 18h2"/><path d="M18 6h2"/><path d="M4 12h2"/><path d="M4 18h2"/><path d="M4 6h2"/><rect x="6" y="2" width="12" height="20" rx="2"/>"#,
    ))
}

/// `microscope` – medical, education, science, imaging, research
#[inline]
pub const fn microscope() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "microscope",
        r#"<path d="M6 18h8"/><path d="M3 22h18"/><path d="M14 22a7 7 0 1 0 0-14h-1"/><path d="M9 14h2"/><path d="M9 12a2 2 0 0 1-2-2V6h6v4a2 2 0 0 1-2 2Z"/><path d="M12 6V3a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1v3"/>"#,
    ))
}

/// `microwave` – oven, cooker, toaster oven, bake
#[inline]
pub const fn microwave() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "microwave",
        r#"<rect width="20" height="15" x="2" y="4" rx="2"/><rect width="8" height="7" x="6" y="8" rx="1"/><path d="M18 8v7"/><path d="M6 19v2"/><path d="M18 19v2"/>"#,
    ))
}

/// `midi-port` – musical instrument digital interface, port, connector, socket, jack, din, 5-pin, audio
#[inline]
pub const fn midi_port() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "midi-port",
        r#"<path d="M12 18h.01"/><path d="M15 2.458V5a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V2.458"/><path d="M16 16h.01"/><path d="M18 12h.01"/><path d="M6 12h.01"/><path d="M8 16h.01"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `milestone` – signpost, direction, right, east, forward, version control, waypoint
#[inline]
pub const fn milestone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "milestone",
        r#"<path d="M12 13v8"/><path d="M12 3v3"/><path d="M18.172 6a2 2 0 0 1 1.414.586l2.06 2.06a1.207 1.207 0 0 1 0 1.708l-2.06 2.06a2 2 0 0 1-1.414.586H4a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1z"/>"#,
    ))
}

/// `milk` – lactose, bottle, beverage, drink, water, diet
#[inline]
pub const fn milk() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "milk",
        r#"<path d="M8 2h8"/><path d="M9 2v2.789a4 4 0 0 1-.672 2.219l-.656.984A4 4 0 0 0 7 10.212V20a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-9.789a4 4 0 0 0-.672-2.219l-.656-.984A4 4 0 0 1 15 4.788V2"/><path d="M7 15a6.47 6.47 0 0 1 5 0 6.47 6.47 0 0 0 5 0"/>"#,
    ))
}

/// `milk-off` – lactose, bottle, beverage, drink, water, diet, off, disable
#[inline]
pub const fn milk_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "milk-off",
        r#"<path d="M8 2h8"/><path d="M9 2v1.343M15 2v2.789a4 4 0 0 0 .672 2.219l.656.984a4 4 0 0 1 .672 2.22v1.131M7.8 7.8l-.128.192A4 4 0 0 0 7 10.212V20a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-3"/><path d="M7 15a6.47 6.47 0 0 1 5 0 6.47 6.47 0 0 0 3.435.435"/><line x1="2" x2="22" y1="2" y2="22"/>"#,
    ))
}

/// `minimize` – collapse, fold, exit fullscreen, close, shrink
#[inline]
pub const fn minimize() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "minimize",
        r#"<path d="M8 3v3a2 2 0 0 1-2 2H3"/><path d="M21 8h-3a2 2 0 0 1-2-2V3"/><path d="M3 16h3a2 2 0 0 1 2 2v3"/><path d="M16 21v-3a2 2 0 0 1 2-2h3"/>"#,
    ))
}

/// `minimize-2` – collapse, fold, exit fullscreen, close, shrink, arrows
#[inline]
pub const fn minimize_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "minimize-2",
        r#"<path d="m14 10 7-7"/><path d="M20 10h-6V4"/><path d="m3 21 7-7"/><path d="M4 14h6v6"/>"#,
    ))
}

/// `minus` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn minus() -> Icon {
    Icon::Svg(SvgIcon::lucide("minus", r#"<path d="M5 12h14"/>"#))
}

/// `mirror-rectangular` – reflection, optics, glass, surface, image, physics, science, bathroom
#[inline]
pub const fn mirror_rectangular() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mirror-rectangular",
        r#"<path d="M11 6 8 9"/><path d="m16 7-8 8"/><rect x="4" y="2" width="16" height="20" rx="2"/>"#,
    ))
}

/// `mirror-round` – reflection, optics, glass, surface, image, physics, science, bathroom
#[inline]
pub const fn mirror_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mirror-round",
        r#"<path d="M10 6.6 8.6 8"/><path d="M12 18v4"/><path d="M15 7.5 9.5 13"/><path d="M7 22h10"/><circle cx="12" cy="10" r="8"/>"#,
    ))
}

/// `monitor` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor",
        r#"<rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/>"#,
    ))
}

/// `monitor-activity` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_activity() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-activity",
        r#"<path d="M12 17v4"/><path d="M18 10h-2.315a1 1 0 0 0-.932.64l-.787 2.034a.5.5 0 0 1-.932 0l-2.068-5.348a.5.5 0 0 0-.932 0l-.787 2.035a1 1 0 0 1-.932.639H6"/><path d="M8 21h8"/><rect x="2" y="3" width="20" height="14" rx="2"/>"#,
    ))
}

/// `monitor-check` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-check",
        r#"<path d="m9 10 2 2 4-4"/><rect width="20" height="14" x="2" y="3" rx="2"/><path d="M12 17v4"/><path d="M8 21h8"/>"#,
    ))
}

/// `monitor-cloud` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_cloud() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-cloud",
        r#"<path d="M11 13a3 3 0 1 1 2.83-4H14a2 2 0 0 1 0 4z"/><path d="M12 17v4"/><path d="M8 21h8"/><rect x="2" y="3" width="20" height="14" rx="2"/>"#,
    ))
}

/// `monitor-cog` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-cog",
        r#"<path d="M12 17v4"/><path d="m14.305 7.53.923-.382"/><path d="m15.228 4.852-.923-.383"/><path d="m16.852 3.228-.383-.924"/><path d="m16.852 8.772-.383.923"/><path d="m19.148 3.228.383-.924"/><path d="m19.53 9.696-.382-.924"/><path d="m20.772 4.852.924-.383"/><path d="m20.772 7.148.924.383"/><path d="M22 13v2a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7"/><path d="M8 21h8"/><circle cx="18" cy="6" r="3"/>"#,
    ))
}

/// `monitor-dot` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-dot",
        r#"<path d="M12 17v4"/><path d="M22 12.307V15a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h8.693"/><path d="M8 21h8"/><circle cx="19" cy="6" r="3"/>"#,
    ))
}

/// `monitor-down` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-down",
        r#"<path d="M12 13V7"/><path d="m15 10-3 3-3-3"/><rect width="20" height="14" x="2" y="3" rx="2"/><path d="M12 17v4"/><path d="M8 21h8"/>"#,
    ))
}

/// `monitor-off` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-off",
        r#"<path d="M12 17v4"/><path d="M17 17H4a2 2 0 0 1-2-2V5a2 2 0 0 1 1.184-1.826"/><path d="m2 2 20 20"/><path d="M8 21h8"/><path d="M8.656 3H20a2 2 0 0 1 2 2v10a2 2 0 0 1-.293 1.042"/>"#,
    ))
}

/// `monitor-pause` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_pause() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-pause",
        r#"<path d="M10 13V7"/><path d="M14 13V7"/><rect width="20" height="14" x="2" y="3" rx="2"/><path d="M12 17v4"/><path d="M8 21h8"/>"#,
    ))
}

/// `monitor-pc` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_pc() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-pc",
        r#"<path d="M10 15H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h6"/><path d="M10 19H5"/><path d="M14 11h8"/><path d="M14 7h8"/><path d="M18 17h.01"/><path d="M9 19v-4"/><rect x="14" y="3" width="8" height="18" rx="1"/>"#,
    ))
}

/// `monitor-play` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-play",
        r#"<path d="M15.033 9.44a.647.647 0 0 1 0 1.12l-4.065 2.352a.645.645 0 0 1-.968-.56V7.648a.645.645 0 0 1 .967-.56z"/><path d="M12 17v4"/><path d="M8 21h8"/><rect x="2" y="3" width="20" height="14" rx="2"/>"#,
    ))
}

/// `monitor-smartphone` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_smartphone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-smartphone",
        r#"<path d="M10 14v4"/><path d="M18 5a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h7"/><path d="M7 18h4"/><rect x="15" y="9" width="7" height="12" rx="2"/>"#,
    ))
}

/// `monitor-speaker` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_speaker() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-speaker",
        r#"<path d="M5.5 20H8"/><path d="M17 9h.01"/><rect width="10" height="16" x="12" y="4" rx="2"/><path d="M8 6H4a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h4"/><circle cx="17" cy="15" r="1"/>"#,
    ))
}

/// `monitor-stop` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_stop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-stop",
        r#"<path d="M12 17v4"/><path d="M8 21h8"/><rect x="2" y="3" width="20" height="14" rx="2"/><rect x="9" y="7" width="6" height="6" rx="1"/>"#,
    ))
}

/// `monitor-up` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-up",
        r#"<path d="m9 10 3-3 3 3"/><path d="M12 13V7"/><rect width="20" height="14" x="2" y="3" rx="2"/><path d="M12 17v4"/><path d="M8 21h8"/>"#,
    ))
}

/// `monitor-x` – tv, computer, desktop, screen, display, external display, screen sharing, virtual machine
#[inline]
pub const fn monitor_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "monitor-x",
        r#"<path d="m14.5 12.5-5-5"/><path d="m9.5 12.5 5-5"/><rect width="20" height="14" x="2" y="3" rx="2"/><path d="M12 17v4"/><path d="M8 21h8"/>"#,
    ))
}

/// `moon` – dark, night
#[inline]
pub const fn moon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "moon",
        r#"<path d="M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401"/>"#,
    ))
}

/// `moon-star` – dark, night, star
#[inline]
pub const fn moon_star() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "moon-star",
        r#"<path d="M18 5h4"/><path d="M20 3v4"/><path d="M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401"/>"#,
    ))
}

/// `mop` – cleaning, sweeping, scrubbing, housekeeping, hygiene, sanitation, chores, swab
#[inline]
pub const fn mop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mop",
        r#"<path d="M10 22c2.761 0 5-1.79 5-4-4.42 0-4.08-5-8.5-5a1 1 0 1 0 0 9za3 3 0 0 1-3-3"/><path d="M12.5 11.5 22 2"/><path d="m6.98 13.02 2.665-2.664a1.21 1.21 0 0 1 1.71 0l2.29 2.288a1.21 1.21 0 0 1 0 1.712l-2.088 2.087"/>"#,
    ))
}

/// `mop-sparkles` – cleaning, sweeping, scrubbing, housekeeping, hygiene, sanitation, chores, swab
#[inline]
pub const fn mop_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mop-sparkles",
        r#"<path d="M10 22a3 3 0 0 1-3-3"/><path d="M10 22c2.761 0 5-1.79 5-4-4.42 0-4.08-5-8.5-5a4.501 4.501 0 0 0 0 9z"/><path d="M10 3H8"/><path d="M12.5 11.5 22 2"/><path d="M20 13v4"/><path d="M22 15h-4"/><path d="M4 5v4"/><path d="M6 7H2"/><path d="m6.98 13.02 2.665-2.664a1.21 1.21 0 0 1 1.71 0l2.29 2.288a1.21 1.21 0 0 1 0 1.712l-2.088 2.087"/><path d="M9 2v2"/>"#,
    ))
}

/// `moped` – scooter, two-wheeler, commute, urban, city, courier, motorbike, moto
#[inline]
pub const fn moped() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "moped",
        r#"<path d="m18.16 14.12-2.927-8.447A1 1 0 0 0 14.288 5H13"/><path d="M19 10a7 7 0 0 0-6.928 6"/><path d="M2 10h5.5a3 3 0 0 1 2.747 1.795l1.669 3.803A1 1 0 0 1 11.01 17H8"/><circle cx="19" cy="17" r="3"/><circle cx="5" cy="17" r="3"/>"#,
    ))
}

/// `mosque` – mosque, masjid, islam, muslim, ramadan, eid, prayer, worship
#[inline]
pub const fn mosque() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mosque",
        r#"<path d="M12.268 2a2 2 0 0 0 3.465 2"/><path d="M14 5v3"/><path d="M16 22v-3a2 2 0 0 0-4 0v3"/><path d="M21 13c-.662-1.497-1.666-2.753-2.9-3.63C16.825 8.47 15.422 8 14 8s-2.826.47-4.1 1.37C8.668 10.248 7.663 11.504 7 13z"/><path d="M3 9h4"/><path d="M7 22V6a5 5 0 0 0-2-4 5 5 0 0 0-2 4v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/>"#,
    ))
}

/// `motorbike` – moto, motorcycle, transport, vehicle, drive, ride, trip, race
#[inline]
pub const fn motorbike() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "motorbike",
        r#"<path d="m18 14-1-3"/><path d="m3 9 6 2a2 2 0 0 1 2-2h2a2 2 0 0 1 1.99 1.81"/><path d="M8 17h3a1 1 0 0 0 1-1 6 6 0 0 1 6-6 1 1 0 0 0 1-1v-.75A5 5 0 0 0 17 5"/><circle cx="19" cy="17" r="3"/><circle cx="5" cy="17" r="3"/>"#,
    ))
}

/// `mound-shovel` – dig, spade, treasure, sand, pile, grain, desert, nature
#[inline]
pub const fn mound_shovel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mound-shovel",
        r#"<path d="m16 16 1.553-3.106a1 1 0 0 0-.447-1.341l-2.212-1.106a1 1 0 0 0-1.341.447l-1.193 2.387"/><path d="m20 3-4 8"/><path d="M21 21a1 1 0 0 0 .599-1.801c-1.333-.998-.992-4.21-3.599-4.199-1.271.006-1.5 1-2 1-2.5 0-3.209-4-6.5-4-5.106 0-4 5.107-7.059 7.17A1 1 0 0 0 3 21z"/><path d="m22 4-4-2"/>"#,
    ))
}

/// `mountain` – climb, hike, rock
#[inline]
pub const fn mountain() -> Icon {
    Icon::Svg(SvgIcon::lucide("mountain", r#"<path d="m8 3 4 8 5-5 5 15H2z"/>"#))
}

/// `mountain-snow` – alpine, climb, snow
#[inline]
pub const fn mountain_snow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mountain-snow",
        r#"<path d="m8 3 4 8 5-5 5 15H2z"/><path d="M4.14 15.08q3.93-2.355 7.86.42c2.74 1.94 5.49 2 8.23.19"/>"#,
    ))
}

/// `mouse` – device, scroll, click
#[inline]
pub const fn mouse() -> Icon {
    Icon::Svg(SvgIcon::lucide("mouse", r#"<rect x="5" y="2" width="14" height="20" rx="7"/><path d="M12 6v4"/>"#))
}

/// `mouse-left` – device, scroll, click, position, placement, left, left edge, leftmost
#[inline]
pub const fn mouse_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouse-left",
        r#"<path d="M12 7.318V10"/><path d="M5 10v5a7 7 0 0 0 14 0V9c0-3.527-2.608-6.515-6-7"/><circle cx="7" cy="4" r="2"/>"#,
    ))
}

/// `mouse-off` – device, scroll, click, off, disable, hide, restricted, turn off
#[inline]
pub const fn mouse_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouse-off",
        r#"<path d="M12 6v.343"/><path d="M18.218 18.218A7 7 0 0 1 5 15V9a7 7 0 0 1 .782-3.218"/><path d="M19 13.343V9A7 7 0 0 0 8.56 2.902"/><path d="M22 22 2 2"/>"#,
    ))
}

/// `mouse-pointer` – click, select
#[inline]
pub const fn mouse_pointer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouse-pointer",
        r#"<path d="M12.79 14.52a3 3 0 0 1 1.73-1.73l4.98-1.92a1 1 0 0 0-.13-1.8l-15-6a1 1 0 0 0-1.3 1.3l6 15a1 1 0 0 0 1.86-.01z"/><path d="M13.47 13.47 21 21"/>"#,
    ))
}

/// `mouse-pointer-2` – click, select
#[inline]
pub const fn mouse_pointer_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouse-pointer-2",
        r#"<path d="M13.97 15.76a3 3 0 0 1 1.8-1.8l5.71-2.08a1 1 0 0 0-.1-1.8l-17-7a1 1 0 0 0-1.3 1.3l7 17a1 1 0 0 0 1.86-.04z"/>"#,
    ))
}

/// `mouse-pointer-2-off` – click, select, off, disable, hide, restricted, turn off, block
#[inline]
pub const fn mouse_pointer_2_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouse-pointer-2-off",
        r#"<path d="M12.1 6.25 4.38 3.07a1 1 0 0 0-1.3 1.31l3.17 7.71"/><path d="M22 2 2 22"/><path d="m7.9 16.1 2.17 5.28a1 1 0 0 0 1.87-.04l2.03-5.58a3 3 0 0 1 1.8-1.8l5.71-2.08a1 1 0 0 0-.1-1.8L16.1 7.9"/>"#,
    ))
}

/// `mouse-pointer-ban` – wait, busy, loading, blocked, frozen, freeze
#[inline]
pub const fn mouse_pointer_ban() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouse-pointer-ban",
        r#"<path d="M2.034 2.681a.498.498 0 0 1 .647-.647l9 3.5a.5.5 0 0 1-.033.944L8.204 7.545a1 1 0 0 0-.66.66l-1.066 3.443a.5.5 0 0 1-.944.033z"/><circle cx="16" cy="16" r="6"/><path d="m11.8 11.8 8.4 8.4"/>"#,
    ))
}

/// `mouse-pointer-click` – click, select
#[inline]
pub const fn mouse_pointer_click() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouse-pointer-click",
        r#"<path d="M14 4.1 12 6"/><path d="m5.1 8-2.9-.8"/><path d="m6 12-1.9 2"/><path d="M7.2 2.2 8 5.1"/><path d="M9.037 9.69a.498.498 0 0 1 .653-.653l11 4.5a.5.5 0 0 1-.074.949l-4.349 1.041a1 1 0 0 0-.74.739l-1.04 4.35a.5.5 0 0 1-.95.074z"/>"#,
    ))
}

/// `mouse-right` – device, scroll, click, position, placement, right, right edge, rightmost
#[inline]
pub const fn mouse_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouse-right",
        r#"<path d="M12 7.318V10"/><path d="M19 10v5a7 7 0 0 1-14 0V9c0-3.527 2.608-6.515 6-7"/><circle cx="17" cy="4" r="2"/>"#,
    ))
}

/// `mouth` – speech, voice, talk, speaking, taste, tasting, flavor, palate
#[inline]
pub const fn mouth() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouth",
        r#"<path d="M2 12a50.5 50.5 0 0 0 20 0 1 1 0 0 0-1-1"/><path d="M2.457 11.159a1 1 0 0 0-.307 1.369 11.59 11.59 0 0 0 19.7 0 1 1 0 0 0-.308-1.368c-2.426-1.568-3.65-2.284-5.479-3.644a2.6 2.6 0 0 0-3.373.208 1 1 0 0 1-1.38 0 2.62 2.62 0 0 0-3.373-.208c-1.83 1.36-3.053 2.076-5.48 3.643"/>"#,
    ))
}

/// `mouth-off` – speech, voice, talk, speaking, taste, tasting, flavor, palate
#[inline]
pub const fn mouth_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "mouth-off",
        r#"<path d="M13.074 7.417a2.6 2.6 0 0 1 2.989.099c1.829 1.36 3.053 2.076 5.479 3.644a1 1 0 0 1 .308 1.368 11.6 11.6 0 0 1-1.617 2.05"/><path d="M2 12a50.5 50.5 0 0 0 10.99.99"/><path d="m2 2 20 20"/><path d="M21 11a1 1 0 0 1 1 1 51 51 0 0 1-3.734.61"/><path d="M7.695 7.695c-1.7 1.247-2.92 1.967-5.238 3.464a1 1 0 0 0-.307 1.369 11.6 11.6 0 0 0 14.766 4.388"/>"#,
    ))
}

/// `move` – arrows
#[inline]
pub const fn move_() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "move",
        r#"<path d="M12 2v20"/><path d="m15 19-3 3-3-3"/><path d="m19 9 3 3-3 3"/><path d="M2 12h20"/><path d="m5 9-3 3 3 3"/><path d="m9 5 3-3 3 3"/>"#,
    ))
}

/// `move-3d` – arrows, axis, gizmo, coordinates, transform, translate
#[doc(alias = "move_3_d")]
#[inline]
pub const fn move_3d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "move-3d",
        r#"<path d="M5 3v16h16"/><path d="m5 19 6-6"/><path d="m2 6 3-3 3 3"/><path d="m18 16 3 3-3 3"/>"#,
    ))
}

/// `move-diagonal` – double, arrow
#[inline]
pub const fn move_diagonal() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-diagonal", r#"<path d="M11 19H5v-6"/><path d="M13 5h6v6"/><path d="M19 5 5 19"/>"#))
}

/// `move-diagonal-2` – double, arrow
#[inline]
pub const fn move_diagonal_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "move-diagonal-2",
        r#"<path d="M19 13v6h-6"/><path d="M5 11V5h6"/><path d="m5 5 14 14"/>"#,
    ))
}

/// `move-down` – arrows, direction, movement, vertical, downward, downwards, south, descend
#[inline]
pub const fn move_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-down", r#"<path d="m8 18 4 4 4-4"/><path d="M12 2v20"/>"#))
}

/// `move-down-left` – arrows, direction, movement, diagonal, southwest, south-west, south west
#[inline]
pub const fn move_down_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-down-left", r#"<path d="M11 19H5v-6"/><path d="M19 5 5 19"/>"#))
}

/// `move-down-right` – arrows, direction, movement, diagonal, southeast, south-east, south east
#[inline]
pub const fn move_down_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-down-right", r#"<path d="M19 13v6h-6"/><path d="m5 5 14 14"/>"#))
}

/// `move-horizontal` – double, arrow
#[inline]
pub const fn move_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "move-horizontal",
        r#"<path d="m18 8 4 4-4 4"/><path d="M2 12h20"/><path d="m6 8-4 4 4 4"/>"#,
    ))
}

/// `move-left` – arrows, direction, movement, horizontal, leftward, leftwards, west, back
#[inline]
pub const fn move_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-left", r#"<path d="m6 8-4 4 4 4"/><path d="M2 12h20"/>"#))
}

/// `move-right` – arrows, direction, movement, horizontal, rightward, rightwards, east, trend flat
#[inline]
pub const fn move_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-right", r#"<path d="m18 8 4 4-4 4"/><path d="M2 12h20"/>"#))
}

/// `move-up` – arrows, direction, movement, vertical, upward, upwards, north, ascend
#[inline]
pub const fn move_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-up", r#"<path d="m8 6 4-4 4 4"/><path d="M12 2v20"/>"#))
}

/// `move-up-left` – arrows, direction, movement, diagonal, northwest, north-west, north west
#[inline]
pub const fn move_up_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-up-left", r#"<path d="M5 11V5h6"/><path d="m5 5 14 14"/>"#))
}

/// `move-up-right` – arrows, direction, movement, diagonal, northeast, north-east, north east
#[inline]
pub const fn move_up_right() -> Icon {
    Icon::Svg(SvgIcon::lucide("move-up-right", r#"<path d="M13 5h6v6"/><path d="M19 5 5 19"/>"#))
}

/// `move-vertical` – double, arrow
#[inline]
pub const fn move_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "move-vertical",
        r#"<path d="M12 2v20"/><path d="m8 18 4 4 4-4"/><path d="m8 6 4-4 4 4"/>"#,
    ))
}

/// `navigation` – location, travel
#[inline]
pub const fn navigation() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "navigation",
        r#"<path d="M10.03 15.76a3 3 0 0 0-1.8-1.8l-5.71-2.08a1 1 0 0 1 .1-1.8l17-7a1 1 0 0 1 1.3 1.3l-7 17a1 1 0 0 1-1.86-.04z"/>"#,
    ))
}

/// `navigation-off` – location, travel, off, disable, hide, restricted, turn off, block
#[inline]
pub const fn navigation_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "navigation-off",
        r#"<path d="m11.9 6.25 7.72-3.18a1 1 0 0 1 1.3 1.31l-3.17 7.71"/><path d="m16.1 16.1-2.17 5.28a1 1 0 0 1-1.87-.04l-2.03-5.58a3 3 0 0 0-1.8-1.8l-5.71-2.08a1 1 0 0 1 .1-1.8L7.9 7.9"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `navigation-vertical` – location, travel
#[doc(alias = "navigation_2")]
#[inline]
pub const fn navigation_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "navigation-vertical",
        r#"<path d="M5.43 20.9a1 1 0 0 1-1.36-1.28l7-17a1 1 0 0 1 1.85 0l7 17a1 1 0 0 1-1.35 1.28l-5.28-2.5a3 3 0 0 0-2.58 0z"/>"#,
    ))
}

/// `navigation-vertical-off` – location, travel, off, disable, hide, restricted, turn off, block
#[doc(alias = "navigation_2_off")]
#[inline]
pub const fn navigation_vertical_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "navigation-vertical-off",
        r#"<path d="m10.26 4.6.81-1.98a1 1 0 0 1 1.86 0l3.25 7.9"/><path d="m2 2 20 20"/><path d="M20 19.97a1 1 0 0 1-1.43.93l-5.28-2.5a3 3 0 0 0-2.58 0l-5.28 2.5a1 1 0 0 1-1.36-1.28L8.61 8.61"/>"#,
    ))
}

/// `nepali-rupee` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn nepali_rupee() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "nepali-rupee",
        r#"<path d="m14 20-8-8h4c5.333 0 5.333-8 0-8"/><path d="M14 8c4.078 0 5.038 4.678 2.88 6.88"/><path d="M6 4h12"/>"#,
    ))
}

/// `network` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn network() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "network",
        r#"<rect x="16" y="16" width="6" height="6" rx="1"/><rect x="2" y="16" width="6" height="6" rx="1"/><rect x="9" y="2" width="6" height="6" rx="1"/><path d="M5 16v-3a1 1 0 0 1 1-1h12a1 1 0 0 1 1 1v3"/><path d="M12 12V8"/>"#,
    ))
}

/// `newspaper` – text, typography, typesetting, formatting, writing, lines, paragraph, news
#[inline]
pub const fn newspaper() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "newspaper",
        r#"<path d="M15 18h-5"/><path d="M18 14h-8"/><path d="M4 22h16a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2H8a2 2 0 0 0-2 2v16a2 2 0 0 1-4 0v-9a2 2 0 0 1 2-2h2"/><rect width="8" height="4" x="10" y="6" rx="1"/>"#,
    ))
}

/// `nfc` – contactless, payment, near-field communication
#[inline]
pub const fn nfc() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "nfc",
        r#"<path d="M6 8.32a7.43 7.43 0 0 1 0 7.36"/><path d="M9.46 6.21a11.76 11.76 0 0 1 0 11.58"/><path d="M12.91 4.1a15.91 15.91 0 0 1 .01 15.8"/><path d="M16.37 2a20.16 20.16 0 0 1 0 20"/>"#,
    ))
}

/// `nigerian-naira` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn nigerian_naira() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "nigerian-naira",
        r#"<path d="M4 10h16"/><path d="M4 14h16"/><path d="M6 20V4.25a.25.25 0 0 1 .455-.143l11.09 15.786a.25.25 0 0 0 .455-.144V4"/>"#,
    ))
}

/// `non-binary` – gender, nonbinary, enby
#[inline]
pub const fn non_binary() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "non-binary",
        r#"<path d="M12 2v10"/><path d="m8.5 4 7 4"/><path d="m8.5 8 7-4"/><circle cx="12" cy="17" r="5"/>"#,
    ))
}

/// `notebook` – notepad, notes, stationery, sketchbook, moleskine, closure, strap, band
#[inline]
pub const fn notebook() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "notebook",
        r#"<path d="M2 6h4"/><path d="M2 10h4"/><path d="M2 14h4"/><path d="M2 18h4"/><rect width="16" height="20" x="4" y="2" rx="2"/><path d="M16 2v20"/>"#,
    ))
}

/// `notebook-dot` – notepad, notes, stationery, sketchbook, moleskine, closure, strap, band
#[inline]
pub const fn notebook_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "notebook-dot",
        r#"<path d="M16 11.75V22"/><path d="M2 10h4"/><path d="M2 14h4"/><path d="M2 18h4"/><path d="M2 6h4"/><path d="M20 11.75V20a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h5.65"/><circle cx="18" cy="5" r="3"/>"#,
    ))
}

/// `notebook-pen` – notepad, notes, stationery, sketchbook, moleskine, closure, strap, band
#[inline]
pub const fn notebook_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "notebook-pen",
        r#"<path d="M13.4 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-7.4"/><path d="M2 6h4"/><path d="M2 10h4"/><path d="M2 14h4"/><path d="M2 18h4"/><path d="M21.378 5.626a1 1 0 1 0-3.004-3.004l-5.01 5.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/>"#,
    ))
}

/// `notebook-tabs` – notepad, notes, stationery, sketchbook, moleskine, closure, strap, band
#[inline]
pub const fn notebook_tabs() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "notebook-tabs",
        r#"<path d="M2 6h4"/><path d="M2 10h4"/><path d="M2 14h4"/><path d="M2 18h4"/><rect width="16" height="20" x="4" y="2" rx="2"/><path d="M15 2v20"/><path d="M15 7h5"/><path d="M15 12h5"/><path d="M15 17h5"/>"#,
    ))
}

/// `notebook-text` – notepad, notes, stationery, sketchbook, moleskine, closure, strap, band
#[inline]
pub const fn notebook_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "notebook-text",
        r#"<path d="M2 6h4"/><path d="M2 10h4"/><path d="M2 14h4"/><path d="M2 18h4"/><rect width="16" height="20" x="4" y="2" rx="2"/><path d="M9.5 8h5"/><path d="M9.5 12H16"/><path d="M9.5 16H14"/>"#,
    ))
}

/// `notepad-text` – text, typography, typesetting, formatting, writing, lines, paragraph, notebook
#[inline]
pub const fn notepad_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "notepad-text",
        r#"<path d="M8 2v4"/><path d="M12 2v4"/><path d="M16 2v4"/><rect width="16" height="18" x="4" y="4" rx="2"/><path d="M8 10h6"/><path d="M8 14h8"/><path d="M8 18h5"/>"#,
    ))
}

/// `notepad-text-dashed` – text, typography, typesetting, formatting, writing, lines, paragraph, notebook
#[inline]
pub const fn notepad_text_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "notepad-text-dashed",
        r#"<path d="M8 2v4"/><path d="M12 2v4"/><path d="M16 2v4"/><path d="M16 4h2a2 2 0 0 1 2 2v2"/><path d="M20 12v2"/><path d="M20 18v2a2 2 0 0 1-2 2h-1"/><path d="M13 22h-2"/><path d="M7 22H6a2 2 0 0 1-2-2v-2"/><path d="M4 14v-2"/><path d="M4 8V6a2 2 0 0 1 2-2h2"/><path d="M8 10h6"/><path d="M8 14h8"/><path d="M8 18h5"/>"#,
    ))
}

/// `numbers` – digit, number, numeral, numeric, numerical, 123, digits, counting
#[inline]
pub const fn numbers() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "numbers",
        r#"<path d="m10 4 2.6-1.95a.25.25 0 0 1 .4.2V10"/><path d="M16 14.535A4 4 0 0 1 18 14a2 2 0 0 1 0 4 2 2 0 0 1 0 4 4 4 0 0 1-2-.535"/><path d="M8 22H4.5a.5.5 0 0 1-.5-.5c0-2.68 4-2.932 4-5.5a2 2 0 0 0-2-2 2.5 2.5 0 0 0-2 1"/>"#,
    ))
}

/// `nut` – hazelnut, acorn, food, diet
#[inline]
pub const fn nut() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "nut",
        r#"<path d="M16.847 5.847 20 9a7.23 7.23 0 0 1 1.551 7.516C21.241 17.352 21 17.932 21 19v1a1 1 0 0 1-1 1h-1c-1.069 0-1.648.242-2.485.552A7.2 7.2 0 0 1 9.002 20l-3.155-3.153"/><path d="M18.21 5.43c-1.71.69-5.07 1.07-6.71 1.07.46 1.38.91 2.74.61 4.88a.88.88 0 0 1-.73.74c-1.78.28-3.54-.17-4.88-.62 0 1.64-.38 5-1.07 6.71-.21.52-.82.55-1.17.12A10 10 0 0 1 18.33 4.26c.43.35.4.97-.12 1.17"/><path d="M4.93 4.93 3 3a.7.7 0 0 1 0-1"/>"#,
    ))
}

/// `nut-off` – hazelnut, acorn, food, diet, off, disable, hide, restricted
#[inline]
pub const fn nut_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "nut-off",
        r#"<path d="M11.868 11.868a.88.88 0 0 1-.488.252c-1.78.28-3.54-.17-4.88-.62 0 1.272-.229 3.578-.653 5.347a10 10 0 0 1-.417 1.363c-.21.52-.82.55-1.17.12a10 10 0 0 1 .677-13.393"/><path d="M12.14 6.485a27.4 27.4 0 0 0 4.707-.638L20 9a7.23 7.23 0 0 1 1.706 7.05"/><path d="m2 2 20 20"/><path d="M20.707 20.707A1 1 0 0 1 20 21h-1c-1.069 0-1.648.242-2.485.552A7.2 7.2 0 0 1 9.002 20l-3.155-3.153"/><path d="M8.356 2.7a10 10 0 0 1 9.974 1.56c.43.35.4.97-.12 1.17a10 10 0 0 1-1.363.417"/>"#,
    ))
}

/// `octagon` – stop, shape
#[inline]
pub const fn octagon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "octagon",
        r#"<path d="M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z"/>"#,
    ))
}

/// `octagon-exclamation-point` – alert, warning, danger, caution, notice, error, risk, concern
#[doc(alias = "alert_octagon")]
#[doc(alias = "octagon_alert")]
#[inline]
pub const fn octagon_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "octagon-exclamation-point",
        r#"<path d="M12 16h.01"/><path d="M12 8v4"/><path d="M15.312 2a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586l-4.688-4.688A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2z"/>"#,
    ))
}

/// `octagon-minus` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn octagon_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "octagon-minus",
        r#"<path d="M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z"/><path d="M8 12h8"/>"#,
    ))
}

/// `octagon-pause` – suspend, hold, halt, wait, freeze, stop, break, interruption
#[doc(alias = "pause_octagon")]
#[inline]
pub const fn octagon_pause() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "octagon-pause",
        r#"<path d="M10 15V9"/><path d="M14 15V9"/><path d="M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z"/>"#,
    ))
}

/// `octagon-x` – x, remove, delete, cancel, clear, close, discard, dismiss
#[doc(alias = "x_octagon")]
#[inline]
pub const fn octagon_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "octagon-x",
        r#"<path d="m15 9-6 6"/><path d="M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z"/><path d="m9 9 6 6"/>"#,
    ))
}

/// `omega` – alphabet, character, text, font, typography, greek, symbol, mathematics
#[inline]
pub const fn omega() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "omega",
        r#"<path d="M3 20h4.5a.5.5 0 0 0 .5-.5v-.282a.52.52 0 0 0-.247-.437 8 8 0 1 1 8.494-.001.52.52 0 0 0-.247.438v.282a.5.5 0 0 0 .5.5H21"/>"#,
    ))
}

/// `opacity` – opacity, opaque, transparency, visibility, fade, lens, glass, blur
#[inline]
pub const fn opacity() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "opacity",
        r#"<path d="M12 3h.01"/><path d="M12 9h.01"/><path d="M15 6h.01"/><path d="M18 3h.01"/><path d="M21 6v13a2 2 0 0 1-2 2H6"/><path d="M3 12h.01"/><path d="M3 18h.01"/><path d="M3 6h.01"/><path d="M6 15h.01"/><path d="M6 3h.01"/><path d="M6 9h.01"/><path d="M9 12h.01"/><path d="M9 6h.01"/>"#,
    ))
}

/// `option` – keyboard, key, mac, alt, button
#[inline]
pub const fn option() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "option",
        r#"<path d="M14 3h7"/><path d="M3 3h5.28a1 1 0 0 1 .948.684l5.544 16.632a1 1 0 0 0 .949.684H21"/>"#,
    ))
}

/// `orbit` – planet, space, physics, satellites, moons
#[inline]
pub const fn orbit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "orbit",
        r#"<path d="M20.341 6.484A10 10 0 0 1 10.266 21.85"/><path d="M3.659 17.516A10 10 0 0 1 13.74 2.152"/><circle cx="12" cy="12" r="3"/><circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/>"#,
    ))
}

/// `origami` – paper, bird
#[inline]
pub const fn origami() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "origami",
        r#"<path d="M12 12V4a1 1 0 0 1 1-1h6.297a1 1 0 0 1 .651 1.759l-4.696 4.025"/><path d="m12 21-7.414-7.414A2 2 0 0 1 4 12.172V6.415a1.002 1.002 0 0 1 1.707-.707L20 20.009"/><path d="m12.214 3.381 8.414 14.966a1 1 0 0 1-.167 1.199l-1.168 1.163a1 1 0 0 1-.706.291H6.351a1 1 0 0 1-.625-.219L3.25 18.8a1 1 0 0 1 .631-1.781l4.165.027"/>"#,
    ))
}

/// `package` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package",
        r#"<path d="M11 21.73a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73z"/><path d="M12 22V12"/><polyline points="3.29 7 12 12 20.71 7"/><path d="m7.5 4.27 9 5.15"/>"#,
    ))
}

/// `package-2` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-2",
        r#"<path d="M12 3v6"/><path d="M16.76 3a2 2 0 0 1 1.8 1.1l2.23 4.479a2 2 0 0 1 .21.891V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9.472a2 2 0 0 1 .211-.894L5.45 4.1A2 2 0 0 1 7.24 3z"/><path d="M3.054 9.013h17.893"/>"#,
    ))
}

/// `package-arrow-bend-up-left` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_arrow_bend_up_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-arrow-bend-up-left",
        r#"<path d="M12 15.343V12l8.71-5"/><path d="m17 22-3-3 3-3"/><path d="M21 15V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4"/><path d="M22 22v-1a2 2 0 0 0-2-2h-6"/><path d="M3.29 7 12 12"/><path d="m7.5 4.27 9 5.15"/>"#,
    ))
}

/// `package-check` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-check",
        r#"<path d="M12 22V12"/><path d="m16 17 2 2 4-4"/><path d="M21 11.127V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.729l7 4a2 2 0 0 0 2 .001l1.32-.753"/><path d="M3.29 7 12 12l8.71-5"/><path d="m7.5 4.27 8.997 5.148"/>"#,
    ))
}

/// `package-minus` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-minus",
        r#"<path d="M12 22V12"/><path d="M16 17h6"/><path d="M21 13V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.729l7 4a2 2 0 0 0 2 .001l1.675-.955"/><path d="M3.29 7 12 12l8.71-5"/><path d="m7.5 4.27 8.997 5.148"/>"#,
    ))
}

/// `package-open` – box, container, storage, unpack, unarchive, unzip, opened, delivered
#[inline]
pub const fn package_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-open",
        r#"<path d="M12 22v-9"/><path d="M15.17 2.21a1.67 1.67 0 0 1 1.63 0L21 4.57a1.93 1.93 0 0 1 0 3.36L8.82 14.79a1.66 1.66 0 0 1-1.64 0L3 12.43a1.93 1.93 0 0 1 0-3.36z"/><path d="M20 13v3.87a2.06 2.06 0 0 1-1.11 1.83l-6 3.08a1.93 1.93 0 0 1-1.78 0l-6-3.08A2.06 2.06 0 0 1 4 16.87V13"/><path d="M21 12.43a1.93 1.93 0 0 0 0-3.36L8.83 2.2a1.64 1.64 0 0 0-1.63 0L3 4.57a1.93 1.93 0 0 0 0 3.36l12.18 6.86a1.64 1.64 0 0 0 1.63 0z"/>"#,
    ))
}

/// `package-pen` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-pen",
        r#"<path d="M12 14.34V12l8.71-5"/><path d="M16.511 21.141a2 2 0 0 0 .854-.506l4.013-4.009a1 1 0 1 0-3.004-3.004l-4.01 4.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .599.626z"/><path d="M21 9.114V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l5.087 2.907"/><path d="M3.29 7 12 12"/><path d="m7.5 4.27 9 5.15"/>"#,
    ))
}

/// `package-plus` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-plus",
        r#"<path d="M12 22V12"/><path d="M16 17h6"/><path d="M19 14v6"/><path d="M21 10.535V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.729l7 4a2 2 0 0 0 2 .001l1.675-.955"/><path d="M3.29 7 12 12l8.71-5"/><path d="m7.5 4.27 8.997 5.148"/>"#,
    ))
}

/// `package-question-mark` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_question_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-question-mark",
        r#"<path d="M12 22V12l8.71-5"/><path d="M21 10.342V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l2.33-1.332"/><path d="M3.29 7 12 12"/><path d="m7.5 4.27 9 5.15"/><path d="M19 18.5c.5-1 2-1 2-2.5a2 2 0 0 0-2-2 2.5 2.5 0 0 0-2 1"/><path d="M19 22h.01"/>"#,
    ))
}

/// `package-search` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-search",
        r#"<path d="M12 22V12"/><path d="M20.27 18.27 22 20"/><path d="M21 10.498V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.729l7 4a2 2 0 0 0 2 .001l.98-.559"/><path d="M3.29 7 12 12l8.71-5"/><path d="m7.5 4.27 8.997 5.148"/><circle cx="18.5" cy="16.5" r="2.5"/>"#,
    ))
}

/// `package-x` – box, container, storage, sealed, delivery, undelivered, unopened, packed
#[inline]
pub const fn package_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "package-x",
        r#"<path d="M12 22V12"/><path d="m16.5 14.5 5 5"/><path d="m16.5 19.5 5-5"/><path d="M21 10.5V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.729l7 4a2 2 0 0 0 2 .001l.13-.074"/><path d="M3.29 7 12 12l8.71-5"/><path d="m7.5 4.27 8.997 5.148"/>"#,
    ))
}

/// `paint-bucket` – fill, paint, bucket, color, colour
#[inline]
pub const fn paint_bucket() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "paint-bucket",
        r#"<path d="M11 7 6 2"/><path d="M18.992 12H2.041"/><path d="M21.145 18.38A3.34 3.34 0 0 1 20 16.5a3.3 3.3 0 0 1-1.145 1.88c-.575.46-.855 1.02-.855 1.595A2 2 0 0 0 20 22a2 2 0 0 0 2-2.025c0-.58-.285-1.13-.855-1.595"/><path d="m8.5 4.5 2.148-2.148a1.205 1.205 0 0 1 1.704 0l7.296 7.296a1.205 1.205 0 0 1 0 1.704l-7.592 7.592a3.615 3.615 0 0 1-5.112 0l-3.888-3.888a3.615 3.615 0 0 1 0-5.112L5.67 7.33"/>"#,
    ))
}

/// `paint-gun` – spray, airbrush, aerosol, painter, tool, diy, automotive, finishing
#[inline]
pub const fn paint_gun() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "paint-gun",
        r#"<path d="M11 10v-.172a2 2 0 0 1 .586-1.414l.828-.828A2 2 0 0 0 13 6.172V3a1 1 0 0 0-1-1H6a1 1 0 0 0-1 1v3.172a2 2 0 0 0 .586 1.414l.828.828A2 2 0 0 1 7 9.828V10"/><path d="m12 14-.81 3.242a1 1 0 0 1-.97.758H7"/><path d="M13 12h1"/><path d="M18.01 10h.01"/><path d="M18.01 14h.01"/><path d="M22.01 12h.01"/><path d="M22.01 16h.01"/><path d="M22.01 8h.01"/><path d="m4 14-1.845 7.379A.5.5 0 0 0 2.64 22h2.58a1 1 0 0 0 .97-.758L8 14"/><rect x="2" y="10" width="11" height="4" rx="1"/>"#,
    ))
}

/// `paint-roller` – brush, color, colour, decoration, diy
#[inline]
pub const fn paint_roller() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "paint-roller",
        r#"<rect width="16" height="6" x="2" y="2" rx="2"/><path d="M10 16v-2a2 2 0 0 1 2-2h8a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-2"/><rect width="4" height="6" x="8" y="16" rx="1"/>"#,
    ))
}

/// `paintbrush` – brush, paintbrush, design, color, colour, decoration, diy
#[inline]
pub const fn paintbrush() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "paintbrush",
        r#"<path d="m14.622 17.897-10.68-2.913"/><path d="M18.376 2.622a1 1 0 1 1 3.002 3.002L17.36 9.643a.5.5 0 0 0 0 .707l.944.944a2.41 2.41 0 0 1 0 3.408l-.944.944a.5.5 0 0 1-.707 0L8.354 7.348a.5.5 0 0 1 0-.707l.944-.944a2.41 2.41 0 0 1 3.408 0l.944.944a.5.5 0 0 0 .707 0z"/><path d="M9 8c-1.804 2.71-3.97 3.46-6.583 3.948a.507.507 0 0 0-.302.819l7.32 8.883a1 1 0 0 0 1.185.204C12.735 20.405 16 16.792 16 15"/>"#,
    ))
}

/// `paintbrush-vertical` – brush, paintbrush, design, color, colour, decoration, diy
#[doc(alias = "paintbrush_2")]
#[inline]
pub const fn paintbrush_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "paintbrush-vertical",
        r#"<path d="M10 2v2"/><path d="M14 2v4"/><path d="M17 2a1 1 0 0 1 1 1v9H6V3a1 1 0 0 1 1-1z"/><path d="M6 12a1 1 0 0 0-1 1v1a2 2 0 0 0 2 2h2a1 1 0 0 1 1 1v2.9a2 2 0 1 0 4 0V17a1 1 0 0 1 1-1h2a2 2 0 0 0 2-2v-1a1 1 0 0 0-1-1"/>"#,
    ))
}

/// `palette` – colors, colours, theme, scheme, paint, watercolor, watercolour, artist
#[inline]
pub const fn palette() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "palette",
        r#"<path d="M12 22a1 1 0 0 1 0-20 10 9 0 0 1 10 9 5 5 0 0 1-5 5h-2.25a1.75 1.75 0 0 0-1.4 2.8l.3.4a1.75 1.75 0 0 1-1.4 2.8z"/><circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/>"#,
    ))
}

/// `panda` – animal, wildlife, bear, zoo, bamboo
#[inline]
pub const fn panda() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panda",
        r#"<path d="M11.25 17.25h1.5L12 18z"/><path d="m15 12 2 2"/><path d="M17.902 6.599a8 8 0 0 0-.5-.5"/><path d="M2 14.5C2 19.47 6.48 22 12 22s10-2.53 10-7.5a10 10 0 0 0-1.3-4.83 4.5 4.5 0 1 0-7.05-5.5 8 8 0 0 0-3.3 0 4.5 4.5 0 1 0-7.04 5.5A10 10 0 0 0 2 14.5"/><path d="M6.099 6.599a8 8 0 0 1 .5-.5"/><path d="m9 12-2 2"/>"#,
    ))
}

/// `panel-bottom` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn panel_bottom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-bottom",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 15h18"/>"#,
    ))
}

/// `panel-bottom-close` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn panel_bottom_close() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-bottom-close",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 15h18"/><path d="m15 8-3 3-3-3"/>"#,
    ))
}

/// `panel-bottom-dashed` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[doc(alias = "panel_bottom_inactive")]
#[inline]
pub const fn panel_bottom_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-bottom-dashed",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M14 15h1"/><path d="M19 15h2"/><path d="M3 15h2"/><path d="M9 15h1"/>"#,
    ))
}

/// `panel-bottom-open` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn panel_bottom_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-bottom-open",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 15h18"/><path d="m9 10 3-3 3 3"/>"#,
    ))
}

/// `panel-left` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[doc(alias = "sidebar")]
#[inline]
pub const fn panel_left() -> Icon {
    Icon::Svg(SvgIcon::lucide("panel-left", r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/>"#))
}

/// `panel-left-close` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[doc(alias = "sidebar_close")]
#[inline]
pub const fn panel_left_close() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-left-close",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="m16 15-3-3 3-3"/>"#,
    ))
}

/// `panel-left-dashed` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[doc(alias = "panel_left_inactive")]
#[inline]
pub const fn panel_left_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-left-dashed",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 14v1"/><path d="M9 19v2"/><path d="M9 3v2"/><path d="M9 9v1"/>"#,
    ))
}

/// `panel-left-open` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[doc(alias = "sidebar_open")]
#[inline]
pub const fn panel_left_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-left-open",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="m14 9 3 3-3 3"/>"#,
    ))
}

/// `panel-left-right-dashed` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[inline]
pub const fn panel_left_right_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-left-right-dashed",
        r#"<path d="M15 10V9"/><path d="M15 15v-1"/><path d="M15 21v-2"/><path d="M15 5V3"/><path d="M9 10V9"/><path d="M9 15v-1"/><path d="M9 21v-2"/><path d="M9 5V3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `panel-right` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[inline]
pub const fn panel_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-right",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/>"#,
    ))
}

/// `panel-right-close` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[inline]
pub const fn panel_right_close() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-right-close",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/><path d="m8 9 3 3-3 3"/>"#,
    ))
}

/// `panel-right-dashed` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[doc(alias = "panel_right_inactive")]
#[inline]
pub const fn panel_right_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-right-dashed",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 14v1"/><path d="M15 19v2"/><path d="M15 3v2"/><path d="M15 9v1"/>"#,
    ))
}

/// `panel-right-open` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[inline]
pub const fn panel_right_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-right-open",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/><path d="m10 15-3-3 3-3"/>"#,
    ))
}

/// `panel-top` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn panel_top() -> Icon {
    Icon::Svg(SvgIcon::lucide("panel-top", r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/>"#))
}

/// `panel-top-bottom-dashed` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn panel_top_bottom_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-top-bottom-dashed",
        r#"<path d="M14 15h1"/><path d="M14 9h1"/><path d="M19 15h2"/><path d="M19 9h2"/><path d="M3 15h2"/><path d="M3 9h2"/><path d="M9 15h1"/><path d="M9 9h1"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `panel-top-close` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn panel_top_close() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-top-close",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/><path d="m9 16 3-3 3 3"/>"#,
    ))
}

/// `panel-top-dashed` – position, placement, top, topmost, top edge, upper edge, upper, above
#[doc(alias = "panel_top_inactive")]
#[inline]
pub const fn panel_top_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-top-dashed",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M14 9h1"/><path d="M19 9h2"/><path d="M3 9h2"/><path d="M9 9h1"/>"#,
    ))
}

/// `panel-top-open` – position, placement, top, topmost, top edge, upper edge, upper, above
#[inline]
pub const fn panel_top_open() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panel-top-open",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/><path d="m15 14-3 3-3-3"/>"#,
    ))
}

/// `panels-left-bottom` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn panels_left_bottom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panels-left-bottom",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/><path d="M9 15h12"/>"#,
    ))
}

/// `panels-right-bottom` – position, placement, bottom, bottommost, bottom edge, lower edge, lower, below
#[inline]
pub const fn panels_right_bottom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panels-right-bottom",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 15h12"/><path d="M15 3v18"/>"#,
    ))
}

/// `panels-top-left` – position, placement, top, topmost, top edge, upper edge, upper, above
#[doc(alias = "layout")]
#[inline]
pub const fn panels_top_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "panels-top-left",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/><path d="M9 21V9"/>"#,
    ))
}

/// `paper-bag` – storage, package, lunch, takeout, eco-friendly, kraft, retail, doggy bag
#[inline]
pub const fn paper_bag() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "paper-bag",
        r#"<path d="M5.364 3.848C4 6 3 9.652 3 12.652V19a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-5c0-2.334-1.816-4.668-2.622-7.002"/><path d="M7 3h11.379a2 2 0 0 1 1.789 1.106l.723 1.447A1 1 0 0 1 19.997 7h-8.525a2 2 0 0 1-1.789-1.106L8.79 4.105a2 2 0 1 0-3.579 1.789l2.261 4.522A5 5 0 0 1 8 12.652V21"/>"#,
    ))
}

/// `paperclip` – attachment, file
#[inline]
pub const fn paperclip() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "paperclip",
        r#"<path d="m16 6-8.414 8.586a2 2 0 0 0 2.829 2.829l8.414-8.586a4 4 0 1 0-5.657-5.657l-8.379 8.551a6 6 0 1 0 8.485 8.485l8.379-8.551"/>"#,
    ))
}

/// `parasol` – umbrella, sunshade, beach, shade, sun, protection, cover, canopy
#[inline]
pub const fn parasol() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "parasol",
        r#"<path d="M12.5 11.134 18.196 21"/><path d="M20.425 5.299a10 10 0 0 0-16.941 9.78c.183.563.843.774 1.355.478L20.16 6.711c.512-.296.66-.973.264-1.413"/><path d="M21 21H3"/>"#,
    ))
}

/// `parentheses` – code, token, parenthesis, parens, brackets, parameters, arguments, args
#[inline]
pub const fn parentheses() -> Icon {
    Icon::Svg(SvgIcon::lucide("parentheses", r#"<path d="M8 21s-4-3-4-9 4-9 4-9"/><path d="M16 3s4 3 4 9-4 9-4 9"/>"#))
}

/// `park` – nature, green, trees, landscape, rest, walk, leisure, environment
#[inline]
pub const fn park() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "park",
        r#"<path d="M12 18h10"/><path d="M13.248 9.998A4.5 4.5 0 0 0 11.75 8.6V8a1 1 0 0 0-7.5 0 4.9 4.9 0 0 0 2.25 9H8"/><path d="m15 14-2 6"/><path d="m19 14 2 6"/><path d="M21 14h-8"/><path d="M8 20v-5.922a2 2 0 0 0-.586-1.414L6.5 11.75"/><path d="M9.205 12.795 8 14"/><circle cx="19" cy="6" r="2"/>"#,
    ))
}

/// `parking-meter` – driving, car park, pay, sidewalk, pavement
#[inline]
pub const fn parking_meter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "parking-meter",
        r#"<path d="M11 15h2"/><path d="M12 12v3"/><path d="M12 19v3"/><path d="M15.282 19a1 1 0 0 0 .948-.68l2.37-6.988a7 7 0 1 0-13.2 0l2.37 6.988a1 1 0 0 0 .948.68z"/><path d="M9 9a3 3 0 1 1 6 0"/>"#,
    ))
}

/// `party-popper` – emoji, congratulations, celebration, party, tada, 🎉, 🎊, excitement
#[inline]
pub const fn party_popper() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "party-popper",
        r#"<path d="M10 2.015a3 3 0 0 1 .836 3.216"/><path d="M14.53 8.849c0-.798.37-1.596 1.755-1.596 1.126 0 1.855-.515 1.855-1.684C18.153 2.948 20.6 2 22 2"/><path d="M15 2h.01"/><path d="M21 16h.01"/><path d="M22 11.764a3 3 0 0 0-4.246.247"/><path d="M22 7h.01"/><path d="M3.828 15.828 8.13 20.13"/><path d="m5.46 11.462 7.001 7"/><path d="M6 3h.01"/><path d="M6.591 8.465a1 1 0 0 1 1.585-.249l7.595 7.454a1 1 0 0 1-.341 1.646l-12.134 4.68A1 1 0 0 1 2 20.713L6.54 8.579z"/>"#,
    ))
}

/// `pause` – suspend, hold, halt, wait, freeze, stop, break, interruption
#[inline]
pub const fn pause() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pause",
        r#"<rect x="14" y="3" width="5" height="18" rx="1"/><rect x="5" y="3" width="5" height="18" rx="1"/>"#,
    ))
}

/// `paw-print` – pets, vets, veterinarian, domesticated, cat, dog, bear
#[inline]
pub const fn paw_print() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "paw-print",
        r#"<circle cx="11" cy="4" r="2"/><circle cx="18" cy="8" r="2"/><circle cx="20" cy="16" r="2"/><path d="M9 10a5 5 0 0 1 5 5v3.5a3.5 3.5 0 0 1-6.84 1.045q-.64-2.065-2.7-2.705A3.5 3.5 0 0 1 5.5 10Z"/>"#,
    ))
}

/// `pc-case` – personal computer, computer, chassis, workstation, tower, hardware, setup, gaming
#[inline]
pub const fn pc_case() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pc-case",
        r#"<rect width="14" height="20" x="5" y="2" rx="2"/><path d="M15 14h.01"/><path d="M9 6h6"/><path d="M9 10h6"/>"#,
    ))
}

/// `pen` – edit, modify, update, revise, amend, create, change, write
#[doc(alias = "edit_2")]
#[inline]
pub const fn pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pen",
        r#"<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/>"#,
    ))
}

/// `pen-line` – edit, modify, update, revise, amend, create, change, write
#[doc(alias = "edit_3")]
#[inline]
pub const fn pen_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pen-line",
        r#"<path d="M13 21h8"/><path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/>"#,
    ))
}

/// `pen-off` – edit, modify, update, revise, amend, create, change, write
#[inline]
pub const fn pen_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pen-off",
        r#"<path d="m10 10-6.157 6.162a2 2 0 0 0-.5.833l-1.322 4.36a.5.5 0 0 0 .622.624l4.358-1.323a2 2 0 0 0 .83-.5L14 13.982"/><path d="m12.829 7.172 4.359-4.346a1 1 0 1 1 3.986 3.986l-4.353 4.353"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `pen-tool` – vector, drawing, path
#[inline]
pub const fn pen_tool() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pen-tool",
        r#"<path d="m18 13-.654-4.736a4 4 0 0 0-2.756-3.266l-9.163-2.9a2 2 0 0 0-2.017.493l-.82.819a2 2 0 0 0-.492 2.017l2.9 9.163a4 4 0 0 0 3.266 2.756L13 18"/><path d="M18.648 12.352a1.205 1.205 0 0 1 1.704 0l1.296 1.296a1.205 1.205 0 0 1 0 1.704l-6.296 6.296a1.205 1.205 0 0 1-1.704 0l-1.296-1.296a1.205 1.205 0 0 1 0-1.704z"/><path d="m3 3 6.586 6.586"/><circle cx="11" cy="11" r="2"/>"#,
    ))
}

/// `pencil` – edit, modify, update, revise, amend, create, change, write
#[inline]
pub const fn pencil() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pencil",
        r#"<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/>"#,
    ))
}

/// `pencil-line` – edit, modify, update, revise, amend, create, change, write
#[inline]
pub const fn pencil_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pencil-line",
        r#"<path d="M13 21h8"/><path d="m15 5 4 4"/><path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/>"#,
    ))
}

/// `pencil-off` – edit, modify, update, revise, amend, create, change, write
#[inline]
pub const fn pencil_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pencil-off",
        r#"<path d="m10 10-6.157 6.162a2 2 0 0 0-.5.833l-1.322 4.36a.5.5 0 0 0 .622.624l4.358-1.323a2 2 0 0 0 .83-.5L14 13.982"/><path d="m12.829 7.172 4.359-4.346a1 1 0 1 1 3.986 3.986l-4.353 4.353"/><path d="m15 5 4 4"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `pencil-ruler` – edit, modify, update, revise, amend, create, change, write
#[inline]
pub const fn pencil_ruler() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pencil-ruler",
        r#"<path d="M13 7 8.7 2.7a2.41 2.41 0 0 0-3.4 0L2.7 5.3a2.41 2.41 0 0 0 0 3.4L7 13"/><path d="m8 6 2-2"/><path d="m18 16 2-2"/><path d="m17 11 4.3 4.3c.94.94.94 2.46 0 3.4l-2.6 2.6c-.94.94-2.46.94-3.4 0L11 17"/><path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/>"#,
    ))
}

/// `pencil-sparkles` – edit, modify, update, revise, amend, create, change, write
#[inline]
pub const fn pencil_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pencil-sparkles",
        r#"<path d="M10 3H8"/><path d="m15.007 5.008 3.987 3.986"/><path d="M20 15v4"/><path d="M21.174 6.813a2.82 2.82 0 0 0-3.986-3.987L3.842 16.175a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="M22 17h-4"/><path d="M4 5v4"/><path d="M6 7H2"/><path d="M9 2v2"/>"#,
    ))
}

/// `pentagon` – shape
#[inline]
pub const fn pentagon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pentagon",
        r#"<path d="M10.83 2.38a2 2 0 0 1 2.34 0l8 5.74a2 2 0 0 1 .73 2.25l-3.04 9.26a2 2 0 0 1-1.9 1.37H7.04a2 2 0 0 1-1.9-1.37L2.1 10.37a2 2 0 0 1 .73-2.25z"/>"#,
    ))
}

/// `percent` – discount, sale, offer, deal, markdown, savings, reduction, rate
#[inline]
pub const fn percent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "percent",
        r#"<line x1="19" x2="5" y1="5" y2="19"/><circle cx="6.5" cy="6.5" r="2.5"/><circle cx="17.5" cy="17.5" r="2.5"/>"#,
    ))
}

/// `perfume-bottle` – eau de parfum, eau de toilette, essence, aftershave, cologne, aroma, fragrance, smell
#[inline]
pub const fn perfume_bottle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "perfume-bottle",
        r#"<path d="M5 22h6.072"/><path d="M15 5c8-1 8.328 7.676 5 9.536"/><path d="M15.802 10.308C14.776 9.465 14 8.496 14 7"/><path d="M2 2h.01"/><path d="M2 7h.01"/><path d="M5 4.5h.01"/><path d="M8.127 22A8 8 0 0 1 4 15a3 3 0 0 1 .879-2.121C6.879 10.879 10 10 10 7"/><circle cx="18" cy="18" r="4"/><rect x="9" y="2" width="6" height="5" rx="1"/>"#,
    ))
}

/// `person` – people, human, body, stick figure, upright, posture, stance, idle
#[inline]
pub const fn person() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person",
        r#"<path d="M12 8v6"/><path d="m15 21-.578-1.734A26.6 26.6 0 0 0 12 14a26.6 26.6 0 0 0-2.422 5.266L9 21"/><path d="M7 13s2.415-5 5-5 5 5 5 5"/><circle cx="12" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-arms-spread` – people, human, body, stick figure, accessibility, inclusion, universal, stretching
#[doc(alias = "person_standing")]
#[inline]
pub const fn person_arms_spread() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-arms-spread",
        r#"<path d="M12 8v6"/><path d="m16 21-.59-1.27A32.6 32.6 0 0 0 12 14a32.6 32.6 0 0 0-3.41 5.73L8 21"/><path d="M5 6s3.5 2 7 2 7-2 7-2"/><circle cx="12" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-cycling` – people, human, body, stick figure, bicycle, bike, cyclist, ride
#[doc(alias = "bike")]
#[inline]
pub const fn person_cycling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-cycling",
        r#"<path d="M12 17.5v-2.672a2 2 0 0 0-.586-1.414l-2.006-2.006a.5.5 0 0 1 .053-.754l3.116-2.337a.5.5 0 0 1 .716.123l1.113 1.67a2 2 0 0 0 1.664.89H17"/><circle cx="16" cy="5" r="1" fill="currentColor"/><circle cx="18.5" cy="17.5" r="3.5"/><circle cx="5.5" cy="17.5" r="3.5"/>"#,
    ))
}

/// `person-ellipse` – people, human, body, stick figure, street view, street, panorama, panoramic
#[inline]
pub const fn person_ellipse() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-ellipse",
        r#"<path d="M12 7v5.077"/><path d="m14 18-.097-.679A13.6 13.6 0 0 0 12 12.077a13.6 13.6 0 0 0-1.903 5.244L10 18"/><path d="M6.43 14.678C3.758 15.396 2 16.616 2 18c0 2.21 4.477 4 10 4s10-1.79 10-4c0-1.384-1.758-2.604-4.43-3.322"/><path d="M8 11s1.932-4 4-4 4 4 4 4"/><circle cx="12" cy="3" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-height` – people, human, body, stick figure, measurement, stature, tall, short
#[inline]
pub const fn person_height() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-height",
        r#"<path d="m11 21-.578-1.734A26.6 26.6 0 0 0 8 14a26.6 26.6 0 0 0-2.422 5.266L5 21"/><path d="M21 12h-4"/><path d="M21 16h-2"/><path d="M21 20h-4"/><path d="M21 4h-4"/><path d="M21 8h-2"/><path d="M3 13s2.415-5 5-5 5 5 5 5"/><path d="M8 8v6"/><circle cx="8" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-running` – people, human, body, stick figure, run, jogging, jog, sprint
#[inline]
pub const fn person_running() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-running",
        r#"<path d="M14 21v-3.599a2 2 0 0 0-.857-1.64l-1.886-1.314a2 2 0 0 1-.74-2.317L12 8"/><path d="M19 11h-2.173a1 1 0 0 1-.835-.45L14.904 8.9a2 2 0 0 0-1.67-.9H9.597a2 2 0 0 0-1.485.66L6 11"/><path d="M4 19h2.354a2 2 0 0 0 1.725-.988l.58-.988"/><circle cx="13" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-sitting` – people, human, body, stick figure, seated, seat, chair, rest
#[inline]
pub const fn person_sitting() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-sitting",
        r#"<path d="M13 18h-2.959a3 3 0 0 1-2.959-2.507L6 9"/><path d="M17 21v-6a1 1 0 0 0-1-1h-4.153a1 1 0 0 1-.986-.836L10 8"/><circle cx="10" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-swimming` – people, human, body, stick figure, swim, swimmer, pool, water
#[inline]
pub const fn person_swimming() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-swimming",
        r#"<path d="m11 10-4 5"/><path d="M2 15q2.5 2 5 0t5 0 5 0 5 0"/><path d="M2 20q2.5 2 5 0t5 0 5 0 5 0"/><path d="M6 4s.17 4.706 5 6c.978.262 2.092.617 2.745 1C16.315 12.507 17 15 17 15"/><circle cx="14.914" cy="6.414" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-walking` – people, human, body, stick figure, walk, pedestrian, steps, stroll
#[inline]
pub const fn person_walking() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-walking",
        r#"<path d="m17 21-1.774-4.119a2 2 0 0 0-.694-.85l-2.275-1.584a2 2 0 0 1-.74-2.317L13 8"/><path d="m6 21 2.429-1.62a2 2 0 0 0 .788-1.031l.442-1.325"/><path d="m7 12 1.16-2.32a2 2 0 0 1 1.046-.962l1.436-.575A2 2 0 0 1 11.385 8h2.174a2 2 0 0 1 1.897 1.367l.282.847a2 2 0 0 0 1.003 1.156L18 12"/><circle cx="14" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-walking-cane` – people, human, body, stick figure, white cane, blind, blindness, low vision
#[inline]
pub const fn person_walking_cane() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-walking-cane",
        r#"<path d="m12 21-1.796-5.069a2 2 0 0 0-.693-.937l-1.56-1.16a1 1 0 0 1-.4-.893L8 8"/><path d="m21 21-6-9h-1.392a2 2 0 0 1-1.696-.94l-1.325-2.12A2 2 0 0 0 8.893 8H7.385a2 2 0 0 0-.743.143l-1.436.575a2 2 0 0 0-1.046.962L3 12"/><path d="m3 21 2.035-1.645a2 2 0 0 0 .696-1.122l.384-1.733"/><circle cx="9" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-walking-stick` – people, human, body, stick figure, cane, support, balance, assistance
#[inline]
pub const fn person_walking_stick() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-walking-stick",
        r#"<path d="m15 21-1.774-4.119a2 2 0 0 0-.694-.85l-2.275-1.584a2 2 0 0 1-.74-2.317L11 8"/><path d="M19 21v-9"/><path d="m4 21 2.429-1.62a2 2 0 0 0 .788-1.031l.442-1.325"/><path d="m5 12 1.16-2.32a2 2 0 0 1 1.046-.962l1.436-.575A2 2 0 0 1 9.385 8h2.379a2 2 0 0 1 1.789 1.106l1.036 2.071a2 2 0 0 0 1.303 1.046L19 13"/><circle cx="12" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-wheelchair` – people, human, body, stick figure, accessibility, accessible, disability, disabled
#[inline]
pub const fn person_wheelchair() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-wheelchair",
        r#"<path d="M5 13a5 5 0 0 0 8 6"/><path d="M9 11h4"/><path d="M9 8v6a1 1 0 0 0 1 1h5.256a1 1 0 0 1 .958.713l1.072 3.574a1 1 0 0 0 .958.713H19"/><circle cx="9" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `person-wheelchair-mobility` – people, human, body, stick figure, accessibility, accessible, disability, disabled
#[doc(alias = "accessibility")]
#[inline]
pub const fn person_wheelchair_mobility() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "person-wheelchair-mobility",
        r#"<path d="M13.76 17.5a5 5 0 0 0-6.88-6"/><path d="M18 19v-5.78a1 1 0 0 0-1.196-.98L13 13"/><path d="M4.24 14.5a5 5 0 0 0 6.88 6"/><path d="m5 8 2.527-2.527a1 1 0 0 1 1.091-.215l4.802 2a.5.5 0 0 1 .215.753L11.14 11.5"/><circle cx="16" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `persons-holding-hands` – people, human, body, stick figure, together, pair, couple, relationship
#[inline]
pub const fn persons_holding_hands() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "persons-holding-hands",
        r#"<path d="m10 21-.578-1.734A26.6 26.6 0 0 0 7 14a26.6 26.6 0 0 0-2.422 5.266L4 21"/><path d="M17 8v6"/><path d="M2 13s2.415-5 5-5 5 5 5 5 2.415-5 5-5 5 5 5 5"/><path d="m20 21-.578-1.734A26.6 26.6 0 0 0 17 14a26.6 26.6 0 0 0-2.422 5.266L14 21"/><path d="M7 8v6"/><circle cx="17" cy="4" r="1" fill="currentColor"/><circle cx="7" cy="4" r="1" fill="currentColor"/>"#,
    ))
}

/// `phi` – alphabet, character, text, font, typography, math, golden-ratio, symbol
#[inline]
pub const fn phi() -> Icon {
    Icon::Svg(SvgIcon::lucide("phi", r#"<path d="M12 2v20"/><circle cx="12" cy="12" r="7"/>"#))
}

/// `philippine-peso` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn philippine_peso() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "philippine-peso",
        r#"<path d="M4 12h16"/><path d="M4 8h16"/><path d="M6 20V5a1 1 0 0 1 1-1h5a6 6 0 0 1 0 12H6"/>"#,
    ))
}

/// `phone` – call
#[inline]
pub const fn phone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "phone",
        r#"<path d="M13.832 16.568a1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233 14 14 0 0 0 6.392 6.384"/>"#,
    ))
}

/// `phone-call` – ring
#[inline]
pub const fn phone_call() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "phone-call",
        r#"<path d="M13 2a9 9 0 0 1 9 9"/><path d="M13 6a5 5 0 0 1 5 5"/><path d="M13.832 16.568a1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233 14 14 0 0 0 6.392 6.384"/>"#,
    ))
}

/// `phone-forwarded` – call
#[inline]
pub const fn phone_forwarded() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "phone-forwarded",
        r#"<path d="M14 6h8"/><path d="m18 2 4 4-4 4"/><path d="M13.832 16.568a1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233 14 14 0 0 0 6.392 6.384"/>"#,
    ))
}

/// `phone-incoming` – call
#[inline]
pub const fn phone_incoming() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "phone-incoming",
        r#"<path d="M16 2v6h6"/><path d="m22 2-6 6"/><path d="M13.832 16.568a1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233 14 14 0 0 0 6.392 6.384"/>"#,
    ))
}

/// `phone-log` – call, telephone, communication, mobile, device, contact, history, data
#[inline]
pub const fn phone_log() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "phone-log",
        r#"<path d="M13.832 16.568a1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233 14 14 0 0 0 6.392 6.384"/><path d="M14.396 4.171h7.171"/><path d="M17.343 8.17h4.224"/>"#,
    ))
}

/// `phone-missed` – call
#[inline]
pub const fn phone_missed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "phone-missed",
        r#"<path d="m16 2 6 6"/><path d="m22 2-6 6"/><path d="M13.832 16.568a1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233 14 14 0 0 0 6.392 6.384"/>"#,
    ))
}

/// `phone-off` – call, off, disable, hide, restricted, turn off, block, /
#[inline]
pub const fn phone_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "phone-off",
        r#"<path d="M10.1 13.9a14 14 0 0 0 3.732 2.668 1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2 18 18 0 0 1-12.728-5.272"/><path d="M22 2 2 22"/><path d="M4.76 13.582A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233 14 14 0 0 0 .244.473"/>"#,
    ))
}

/// `phone-outgoing` – call
#[inline]
pub const fn phone_outgoing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "phone-outgoing",
        r#"<path d="m16 8 6-6"/><path d="M22 8V2h-6"/><path d="M13.832 16.568a1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233 14 14 0 0 0 6.392 6.384"/>"#,
    ))
}

/// `pi` – alphabet, character, text, font, typography, constant, code, coding
#[inline]
pub const fn pi() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pi",
        r#"<line x1="9" x2="9" y1="4" y2="20"/><path d="M4 7c0-1.7 1.3-3 3-3h13"/><path d="M18 20c-1.7 0-3-1.3-3-3V4"/>"#,
    ))
}

/// `piano` – music, audio, sound, noise, notes, chord, keys, octave
#[inline]
pub const fn piano() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "piano",
        r#"<path d="M10 13v4"/><path d="M14 13v4"/><path d="M18 13v4"/><path d="M2 13h20"/><path d="M22 11.5A3.5 3.5 0 0 0 18.5 8a3.52 3.52 0 0 1-3.173-2A7 7 0 0 0 2 9v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2z"/><path d="M6 13v4"/>"#,
    ))
}

/// `pickaxe` – mining, mine, land worker, extraction, labor, construction, progress, advancement
#[inline]
pub const fn pickaxe() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pickaxe",
        r#"<path d="m14 13-8.381 8.38a1 1 0 0 1-3.001-3L11 9.999"/><path d="M15.973 4.027A13 13 0 0 0 5.902 2.373c-1.398.342-1.092 2.158.277 2.601a19.9 19.9 0 0 1 5.822 3.024"/><path d="M16.001 11.999a19.9 19.9 0 0 1 3.024 5.824c.444 1.369 2.26 1.676 2.603.278A13 13 0 0 0 20 8.069"/><path d="M18.352 3.352a1.205 1.205 0 0 0-1.704 0l-5.296 5.296a1.205 1.205 0 0 0 0 1.704l2.296 2.296a1.205 1.205 0 0 0 1.704 0l5.296-5.296a1.205 1.205 0 0 0 0-1.704z"/>"#,
    ))
}

/// `picture-in-picture` – display, play, video, pop out, always on top, window, inset, multitask
#[inline]
pub const fn picture_in_picture() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "picture-in-picture",
        r#"<path d="M2 10h6V4"/><path d="m2 4 6 6"/><path d="M21 10V7a2 2 0 0 0-2-2h-7"/><path d="M3 14v2a2 2 0 0 0 2 2h3"/><rect x="12" y="14" width="10" height="7" rx="1"/>"#,
    ))
}

/// `picture-in-picture-2` – display, play, video, pop out, always on top, window, inset, multitask
#[inline]
pub const fn picture_in_picture_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "picture-in-picture-2",
        r#"<path d="M21 9V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v10c0 1.1.9 2 2 2h4"/><rect width="10" height="7" x="12" y="13" rx="2"/>"#,
    ))
}

/// `piggy-bank` – money, savings, budget
#[inline]
pub const fn piggy_bank() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "piggy-bank",
        r#"<path d="M11 17h3v2a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1v-3a3.16 3.16 0 0 0 2-2h1a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1h-1a5 5 0 0 0-2-4V3a4 4 0 0 0-3.2 1.6l-.3.4H11a6 6 0 0 0-6 6v1a5 5 0 0 0 2 4v3a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1z"/><path d="M16 10h.01"/><path d="M2 8v1a2 2 0 0 0 2 2h1"/>"#,
    ))
}

/// `pilcrow` – paragraph, mark, paraph, blind, typography, type, text, prose
#[inline]
pub const fn pilcrow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pilcrow",
        r#"<path d="M13 4v16"/><path d="M17 4v16"/><path d="M19 4H9.5a4.5 4.5 0 0 0 0 9H13"/>"#,
    ))
}

/// `pilcrow-left` – paragraph, mark, paraph, blind, typography, type, text, prose
#[inline]
pub const fn pilcrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pilcrow-left",
        r#"<path d="M14 3v11"/><path d="M14 9h-3a3 3 0 0 1 0-6h9"/><path d="M18 3v11"/><path d="M22 18H2l4-4"/><path d="m6 22-4-4"/>"#,
    ))
}

/// `pilcrow-right` – paragraph, mark, paraph, blind, typography, type, text, prose
#[inline]
pub const fn pilcrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pilcrow-right",
        r#"<path d="M10 3v11"/><path d="M10 9H7a1 1 0 0 1 0-6h8"/><path d="M14 3v11"/><path d="m18 14 4 4H2"/><path d="m22 18-4 4"/>"#,
    ))
}

/// `pill` – medicine, medication, drug, prescription, tablet, pharmacy, sick, illness
#[inline]
pub const fn pill() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pill",
        r#"<path d="m10.5 20.5 10-10a4.95 4.95 0 1 0-7-7l-10 10a4.95 4.95 0 1 0 7 7"/><path d="m8.5 8.5 7 7"/>"#,
    ))
}

/// `pill-bottle` – medicine, medication, drug, prescription, tablet, pharmacy, sick, illness
#[inline]
pub const fn pill_bottle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pill-bottle",
        r#"<path d="M18 11h-4a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1h4"/><path d="M6 7v13a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7"/><rect width="16" height="5" x="4" y="2" rx="1"/>"#,
    ))
}

/// `pin` – save, map, lock, fix
#[inline]
pub const fn pin() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pin",
        r#"<path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/>"#,
    ))
}

/// `pin-off` – save, map, lock, fix, off, disable, hide, restricted
#[inline]
pub const fn pin_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pin-off",
        r#"<path d="M12 17v5"/><path d="M15 9.34V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H7.89"/><path d="m2 2 20 20"/><path d="M9 9v1.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h11"/>"#,
    ))
}

/// `pipette` – eye dropper, color picker, lab, chemistry
#[inline]
pub const fn pipette() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pipette",
        r#"<path d="m12 9-8.414 8.414A2 2 0 0 0 3 18.828v1.344a2 2 0 0 1-.586 1.414A2 2 0 0 1 3.828 21h1.344a2 2 0 0 0 1.414-.586L15 12"/><path d="m18 9 .4.4a1 1 0 1 1-3 3l-3.8-3.8a1 1 0 1 1 3-3l.4.4 3.4-3.4a1 1 0 1 1 3 3z"/><path d="m2 22 .414-.414"/>"#,
    ))
}

/// `pizza` – pie, quiche, food
#[inline]
pub const fn pizza() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pizza",
        r#"<path d="m12 14-1 1"/><path d="m13.75 18.25-1.25 1.42"/><path d="M17.775 5.654a15.68 15.68 0 0 0-12.121 12.12"/><path d="M18.8 9.3a1 1 0 0 0 2.1 7.7"/><path d="M21.964 20.732a1 1 0 0 1-1.232 1.232l-18-5a1 1 0 0 1-.695-1.232A19.68 19.68 0 0 1 15.732 2.037a1 1 0 0 1 1.232.695z"/>"#,
    ))
}

/// `plane` – plane, trip, airplane
#[inline]
pub const fn plane() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "plane",
        r#"<path d="M17.8 19.2 16 11l3.5-3.5C21 6 21.5 4 21 3c-1-.5-3 0-4.5 1.5L13 8 4.8 6.2c-.5-.1-.9.1-1.1.5l-.3.5c-.2.5-.1 1 .3 1.3L9 12l-2 3H4l-1 1 3 2 2 3 1-1v-3l3-2 3.5 5.3c.3.4.8.5 1.3.3l.5-.2c.4-.3.6-.7.5-1.2"/>"#,
    ))
}

/// `plane-landing` – plane, trip, airplane, arrival, landing
#[inline]
pub const fn plane_landing() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "plane-landing",
        r#"<path d="M2 22h20"/><path d="M3.77 10.77 2 9l2-4.5 1.1.55c.55.28.9.84.9 1.45s.35 1.17.9 1.45L8 8.5l3-6 1.05.53a2 2 0 0 1 1.09 1.52l.72 5.4a2 2 0 0 0 1.09 1.52l4.4 2.2c.42.22.78.55 1.01.96l.6 1.03c.49.88-.06 1.98-1.06 2.1l-1.18.15c-.47.06-.95-.02-1.37-.24L4.29 11.15a2 2 0 0 1-.52-.38"/>"#,
    ))
}

/// `plane-off` – plane, trip, airplane
#[inline]
pub const fn plane_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "plane-off",
        r#"<path d="M16.328 10.672 19.5 7.5C21 6 21.5 4 21 3c-1-.5-3 0-4.5 1.5l-3.172 3.172"/><path d="m2 2 20 20"/><path d="M6.594 6.594 4.8 6.2c-.5-.1-.9.1-1.1.5l-.3.5c-.2.5-.1 1 .3 1.3L9 12l-2 3H4l-1 1 3 2 2 3 1-1v-3l3-2 3.5 5.3c.3.4.8.5 1.3.3l.5-.2c.4-.3.6-.7.5-1.2l-.394-1.794"/>"#,
    ))
}

/// `plane-takeoff` – plane, trip, airplane, departure, takeoff
#[inline]
pub const fn plane_takeoff() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "plane-takeoff",
        r#"<path d="M2 22h20"/><path d="M6.36 17.4 4 17l-2-4 1.1-.55a2 2 0 0 1 1.8 0l.17.1a2 2 0 0 0 1.8 0L8 12 5 6l.9-.45a2 2 0 0 1 2.09.2l4.02 3a2 2 0 0 0 2.1.2l4.19-2.06a2.4 2.4 0 0 1 1.73-.17L21 7a1.4 1.4 0 0 1 .87 1.99l-.38.76c-.23.46-.6.84-1.07 1.08L7.58 17.2a2 2 0 0 1-1.22.18Z"/>"#,
    ))
}

/// `plant-pot` – plant, leaf, nature, pot, houseplant, gardening, planter, decor
#[inline]
pub const fn plant_pot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "plant-pot",
        r#"<path d="M14 8.536V6a4 4 0 0 1 4-4h1.5a.5.5 0 0 1 .5.5V4a4 4 0 0 1-4 4 4 4 0 0 0-4 4 5 5 0 0 1-8-4 5 5 0 0 1 8 4c0 2 1 3 1 5"/><path d="m18 17-1.085 3.58A2 2 0 0 1 15 22H9.002a2 2 0 0 1-1.913-1.418L6 17"/><path d="M5 17h14"/>"#,
    ))
}

/// `play` – start, run, running, execute, launch, resume, preview, begin
#[inline]
pub const fn play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "play",
        r#"<path d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z"/>"#,
    ))
}

/// `play-off` – start, run, running, execute, launch, resume, preview, begin
#[inline]
pub const fn play_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "play-off",
        r#"<path d="m10.215 4.56 9.79 5.71a2 2 0 0 1 .003 3.458l-.393.23"/><path d="m16.042 16.042-8.034 4.686A2 2 0 0 1 5 19V5"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `playing-card` – deck, draw, deal, shuffle, chance, random, selection, tabletop
#[inline]
pub const fn playing_card() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "playing-card",
        r#"<path d="M12.832 8.445a1 1 0 0 0-1.589-.098l-2.075 3.098a1 1 0 0 0 0 1.11l2 3a1 1 0 0 0 1.664 0l2-3a1 1 0 0 0 0-1.11z"/><rect x="5" y="2" width="14" height="20" rx="2"/>"#,
    ))
}

/// `playing-cards` – deck, stack, shuffle, deal, draw, hand, tabletop, planning poker
#[inline]
pub const fn playing_cards() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "playing-cards",
        r#"<path d="M14.832 8.445a1 1 0 0 0-1.589-.098l-2.075 3.098a1 1 0 0 0 0 1.11l2 3a1 1 0 0 0 1.664 0l2-3a1 1 0 0 0 0-1.11z"/><path d="m7.18 20.827-5-11a2 2 0 0 1 .993-2.647L7 5.44"/><rect x="7" y="2" width="14" height="20" rx="2"/>"#,
    ))
}

/// `playing-cards-fan` – deck, stack, shuffle, deal, draw, hand, tabletop, planning poker
#[inline]
pub const fn playing_cards_fan() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "playing-cards-fan",
        r#"<path d="M12.65 7.65a2 2 0 0 1 2.629-1.046l5.51 2.374a2 2 0 0 1 1.046 2.628l-3.957 9.184a2 2 0 0 1-2.628 1.046l-5.51-2.374a2 2 0 0 1-1.046-2.628z"/><path d="M18 7.777V4a2 2 0 0 0-2-2h-6a2 2 0 0 0-2 2v10a2 2 0 0 0 1.137 1.805"/><path d="m8 4.389-4.364.809a2 2 0 0 0-1.602 2.33l1.822 9.833a2 2 0 0 0 2.331 1.602l2.542-.47"/>"#,
    ))
}

/// `plug` – electricity, energy, electronics, socket, outlet, power, voltage, current
#[inline]
pub const fn plug() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "plug",
        r#"<path d="M12 22v-5"/><path d="M15 8V2"/><path d="M17 8a1 1 0 0 1 1 1v4a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V9a1 1 0 0 1 1-1z"/><path d="M9 8V2"/>"#,
    ))
}

/// `plug-2` – electricity, energy, electronics, socket, outlet, power, voltage, current
#[inline]
pub const fn plug_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "plug-2",
        r#"<path d="M9 2v6"/><path d="M15 2v6"/><path d="M12 17v5"/><path d="M5 8h14"/><path d="M6 11V8h12v3a6 6 0 1 1-12 0"/>"#,
    ))
}

/// `plug-zap` – electricity, energy, electronics, socket, outlet, power, voltage, current
#[doc(alias = "plug_zap_2")]
#[inline]
pub const fn plug_zap() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "plug-zap",
        r#"<path d="M6.3 20.3a2.4 2.4 0 0 0 3.4 0L12 18l-6-6-2.3 2.3a2.4 2.4 0 0 0 0 3.4Z"/><path d="m2 22 3-3"/><path d="M7.5 13.5 10 11"/><path d="M10.5 16.5 13 14"/><path d="m18 3-4 4h6l-4 4"/>"#,
    ))
}

/// `plus` – plus, add, new, create, +, increase, increment, extra
#[inline]
pub const fn plus() -> Icon {
    Icon::Svg(SvgIcon::lucide("plus", r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#))
}

/// `pocket-knife` – swiss army knife, penknife, multi-tool, multitask, blade, cutter, gadget, corkscrew
#[inline]
pub const fn pocket_knife() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pocket-knife",
        r#"<path d="M3 2v1c0 1 2 1 2 2S3 6 3 7s2 1 2 2-2 1-2 2 2 1 2 2"/><path d="M18 6h.01"/><path d="M6 18h.01"/><path d="M20.83 8.83a4 4 0 0 0-5.66-5.66l-12 12a4 4 0 1 0 5.66 5.66Z"/><path d="M18 11.66V22a4 4 0 0 0 4-4V6"/>"#,
    ))
}

/// `podium` – digit, number, numeral, numeric, numerical, award, stage, winner
#[inline]
pub const fn podium() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "podium",
        r#"<path d="M12 6V2h-1"/><path d="M9 15a1 1 0 0 0-1-1H4a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1h16a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1"/><path d="M9 21V11a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v10"/>"#,
    ))
}

/// `pointer` – mouse
#[inline]
pub const fn pointer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pointer",
        r#"<path d="M22 14a8 8 0 0 1-8 8"/><path d="M18 11v-1a2 2 0 0 0-2-2 2 2 0 0 0-2 2"/><path d="M14 10V9a2 2 0 0 0-2-2 2 2 0 0 0-2 2v1"/><path d="M10 9.5V4a2 2 0 0 0-2-2 2 2 0 0 0-2 2v10"/><path d="M18 11a2 2 0 1 1 4 0v3a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15"/>"#,
    ))
}

/// `pointer-off` – mouse, off, disable, hide, restricted, turn off, block, /
#[inline]
pub const fn pointer_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pointer-off",
        r#"<path d="M10 4.5V4a2 2 0 0 0-2.41-1.957"/><path d="M13.9 8.4a2 2 0 0 0-1.26-1.295"/><path d="M21.7 16.2A8 8 0 0 0 22 14v-3a2 2 0 1 0-4 0v-1a2 2 0 0 0-3.63-1.158"/><path d="m7 15-1.8-1.8a2 2 0 0 0-2.79 2.86L6 19.7a7.74 7.74 0 0 0 6 2.3h2a8 8 0 0 0 5.657-2.343"/><path d="M6 6v8"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `popcorn` – cinema, movies, films, salted, sweet, sugar, candy, snack
#[inline]
pub const fn popcorn() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "popcorn",
        r#"<path d="M18 8a2 2 0 0 0 0-4 2 2 0 0 0-4 0 2 2 0 0 0-4 0 2 2 0 0 0-4 0 2 2 0 0 0 0 4"/><path d="M10 22 9 8"/><path d="m14 22 1-14"/><path d="M20 8c.5 0 .9.4.8 1l-2.6 12c-.1.5-.7 1-1.2 1H7c-.6 0-1.1-.4-1.2-1L3.2 9c-.1-.6.3-1 .8-1Z"/>"#,
    ))
}

/// `popsicle` – ice lolly, ice cream, sweet, food
#[inline]
pub const fn popsicle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "popsicle",
        r#"<path d="M18.6 14.4c.8-.8.8-2 0-2.8l-8.1-8.1a4.95 4.95 0 1 0-7.1 7.1l8.1 8.1c.9.7 2.1.7 2.9-.1Z"/><path d="m22 22-5.5-5.5"/>"#,
    ))
}

/// `pound-sterling` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn pound_sterling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pound-sterling",
        r#"<path d="M17 18a2 2 0 0 1-2 2H5a3 3 0 0 0 3-3V8a4 4 0 0 1 8 0"/><path d="M6 12h7"/>"#,
    ))
}

/// `power` – on, off, device, switch, toggle, binary, boolean, reboot
#[inline]
pub const fn power() -> Icon {
    Icon::Svg(SvgIcon::lucide("power", r#"<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>"#))
}

/// `power-off` – on, off, device, switch, toggle, binary, boolean, reboot
#[inline]
pub const fn power_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "power-off",
        r#"<path d="M18.36 6.64A9 9 0 0 1 20.77 15"/><path d="M6.16 6.16a9 9 0 1 0 12.68 12.68"/><path d="M12 2v4"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `presentation` – screen, whiteboard, marker pens, markers, blackboard, chalk, easel, school
#[inline]
pub const fn presentation() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "presentation",
        r#"<path d="M2 3h20"/><path d="M21 3v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V3"/><path d="m7 21 5-5 5 5"/>"#,
    ))
}

/// `printer` – fax, office, device
#[inline]
pub const fn printer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "printer",
        r#"<path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><path d="M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6"/><rect x="6" y="14" width="12" height="8" rx="1"/>"#,
    ))
}

/// `printer-3d` – model, hardware, technology, device, factory, manufacturing, art, extruder
#[doc(alias = "printer_3_d")]
#[inline]
pub const fn printer_3d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "printer-3d",
        r#"<path d="M10 11v1"/><path d="M12 8h8"/><path d="M15 20v-3a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1v3"/><path d="M4 20h16"/><path d="M4 22V4a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v18"/><path d="M4 8h4"/><path d="M8.635 10.093A2 2 0 0 1 8 8.631V7a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1v2a1 1 0 0 1-.293.707l-1 1a1 1 0 0 1-1.414 0z"/>"#,
    ))
}

/// `printer-check` – fax, office, device, checkmark, done, completed, finished, successful
#[inline]
pub const fn printer_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "printer-check",
        r#"<path d="M13.5 22H7a1 1 0 0 1-1-1v-6a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v.5"/><path d="m16 19 2 2 4-4"/><path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v2"/><path d="M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6"/>"#,
    ))
}

/// `printer-x` – fax, office, device, x, remove, delete, cancel, clear
#[inline]
pub const fn printer_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "printer-x",
        r#"<path d="M12.531 22H7a1 1 0 0 1-1-1v-6a1 1 0 0 1 1-1h6.377"/><path d="m16.5 16.5 5 5"/><path d="m16.5 21.5 5-5"/><path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v1.5"/><path d="M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6"/>"#,
    ))
}

/// `projector` – cinema, film, movie, home video, presentation, slideshow, office, meeting
#[inline]
pub const fn projector() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "projector",
        r#"<path d="M5 7 3 5"/><path d="M9 6V3"/><path d="m13 7 2-2"/><circle cx="9" cy="13" r="3"/><path d="M11.83 12H20a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h2.17"/><path d="M16 16h2"/>"#,
    ))
}

/// `proportions` – screens, sizes, rotate, rotation, adjust, aspect ratio, 16:9, widescreen
#[inline]
pub const fn proportions() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "proportions",
        r#"<rect width="20" height="16" x="2" y="4" rx="2"/><path d="M12 9v11"/><path d="M2 9h13a2 2 0 0 1 2 2v9"/>"#,
    ))
}

/// `puzzle` – component, module, part, piece
#[inline]
pub const fn puzzle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "puzzle",
        r#"<path d="M15.39 4.39a1 1 0 0 0 1.68-.474 2.5 2.5 0 1 1 3.014 3.015 1 1 0 0 0-.474 1.68l1.683 1.682a2.414 2.414 0 0 1 0 3.414L19.61 15.39a1 1 0 0 1-1.68-.474 2.5 2.5 0 1 0-3.014 3.015 1 1 0 0 1 .474 1.68l-1.683 1.682a2.414 2.414 0 0 1-3.414 0L8.61 19.61a1 1 0 0 0-1.68.474 2.5 2.5 0 1 1-3.014-3.015 1 1 0 0 0 .474-1.68l-1.683-1.682a2.414 2.414 0 0 1 0-3.414L4.39 8.61a1 1 0 0 1 1.68.474 2.5 2.5 0 1 0 3.014-3.015 1 1 0 0 1-.474-1.68l1.683-1.682a2.414 2.414 0 0 1 3.414 0z"/>"#,
    ))
}

/// `pyramid` – prism, triangle, triangular, hierarchy, structure, geometry, ancient, egyptian
#[inline]
pub const fn pyramid() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "pyramid",
        r#"<path d="M2.5 16.88a1 1 0 0 1-.32-1.43l9-13.02a1 1 0 0 1 1.64 0l9 13.01a1 1 0 0 1-.32 1.44l-8.51 4.86a2 2 0 0 1-1.98 0Z"/><path d="M12 2v20"/>"#,
    ))
}

/// `qr-code` – barcode, scan, link, url, information, digital
#[inline]
pub const fn qr_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "qr-code",
        r#"<rect width="5" height="5" x="3" y="3" rx="1"/><rect width="5" height="5" x="16" y="3" rx="1"/><rect width="5" height="5" x="3" y="16" rx="1"/><path d="M21 16h-3a2 2 0 0 0-2 2v3"/><path d="M21 21v.01"/><path d="M12 7v3a2 2 0 0 1-2 2H7"/><path d="M3 12h.01"/><path d="M12 3h.01"/><path d="M12 16v.01"/><path d="M16 12h1"/><path d="M21 12v.01"/><path d="M12 21v-1"/>"#,
    ))
}

/// `question-mark` – help, assistance, support, guide, tutorial, manual, faq, hint
#[inline]
pub const fn question_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "question-mark",
        r#"<path d="M12 15c0-2.48 5-2.99 5-6.5a5 4.5 0 0 0-10 0"/><path d="M12 20h.01"/>"#,
    ))
}

/// `quote` – quotation
#[inline]
pub const fn quote() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "quote",
        r#"<path d="M16 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z"/><path d="M5 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z"/>"#,
    ))
}

/// `rabbit` – animal, rodent, pet, pest, bunny, hare, fast, speed
#[inline]
pub const fn rabbit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rabbit",
        r#"<path d="M13 16a3 3 0 0 1 2.24 5"/><path d="M18 12h.01"/><path d="M18 21h-8a4 4 0 0 1-4-4 7 7 0 0 1 7-7h.2L9.6 6.4a1 1 0 1 1 2.8-2.8L15.8 7h.2c3.3 0 6 2.7 6 6v1a2 2 0 0 1-2 2h-1a3 3 0 0 0-3 3"/><path d="M20 8.54V4a2 2 0 1 0-4 0v3"/><path d="M7.612 12.524a3 3 0 1 0-1.6 4.3"/>"#,
    ))
}

/// `radar` – scan, sonar, detect, find, locate
#[inline]
pub const fn radar() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "radar",
        r#"<path d="M19.07 4.93A10 10 0 0 0 6.99 3.34"/><path d="M4 6h.01"/><path d="M2.29 9.62a10 10 0 1 0 19.02-1.27"/><path d="M16.24 7.76a6 6 0 1 0-8.01 8.91"/><path d="M12 18h.01"/><path d="M17.99 11.66a6 6 0 0 1-2.22 5.01"/><circle cx="12" cy="12" r="2"/><path d="m13.41 10.59 5.66-5.66"/>"#,
    ))
}

/// `radiation` – radioactive, nuclear, fallout, waste, atomic, physics, particle, element
#[inline]
pub const fn radiation() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "radiation",
        r#"<path d="M12 12h.01"/><path d="M14 15.464a4 4 0 0 1-4 0l-2.472 4.282a1 1 0 0 0 .465 1.416 10 10 0 0 0 8.014 0 1 1 0 0 0 .465-1.416z"/><path d="M16 12a4 4 0 0 0-2-3.464l2.472-4.282a1 1 0 0 1 1.46-.305 10 10 0 0 1 4.006 6.94A1 1 0 0 1 21 12z"/><path d="M8 12a4 4 0 0 1 2-3.464L7.528 4.254a1 1 0 0 0-1.46-.305 10 10 0 0 0-4.006 6.94A1 1 0 0 0 3 12z"/>"#,
    ))
}

/// `radical` – calculate, formula, math, operator, root, square, symbol
#[inline]
pub const fn radical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "radical",
        r#"<path d="M3 12h3.28a1 1 0 0 1 .948.684l2.298 7.934a.5.5 0 0 0 .96-.044L13.82 4.771A1 1 0 0 1 14.792 4H21"/>"#,
    ))
}

/// `radio` – signal, broadcast, connectivity, live, frequency
#[inline]
pub const fn radio() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "radio",
        r#"<path d="M16.247 7.761a6 6 0 0 1 0 8.478"/><path d="M19.075 4.933a10 10 0 0 1 0 14.134"/><path d="M4.925 19.067a10 10 0 0 1 0-14.134"/><path d="M7.753 16.239a6 6 0 0 1 0-8.478"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `radio-off` – signal, broadcast, connectivity, live, frequency, off, disable, hide
#[inline]
pub const fn radio_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "radio-off",
        r#"<path d="M13.414 13.414a2 2 0 1 1-2.828-2.828"/><path d="M16.247 7.761a6 6 0 0 1 1.744 4.572"/><path d="M19.075 4.933a10 10 0 0 1 2.234 10.72"/><path d="m2 2 20 20"/><path d="M4.925 19.067a10 10 0 0 1 0-14.134"/><path d="M7.753 16.239a6 6 0 0 1 0-8.478"/>"#,
    ))
}

/// `radio-receiver` – device, music, connect
#[inline]
pub const fn radio_receiver() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "radio-receiver",
        r#"<path d="M5 16v2"/><path d="M19 16v2"/><rect width="20" height="8" x="2" y="8" rx="2"/><path d="M18 12h.01"/>"#,
    ))
}

/// `radio-tower` – signal, broadcast, connectivity, live, frequency
#[inline]
pub const fn radio_tower() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "radio-tower",
        r#"<path d="M4.9 16.1C1 12.2 1 5.8 4.9 1.9"/><path d="M7.8 4.7a6.14 6.14 0 0 0-.8 7.5"/><circle cx="12" cy="9" r="2"/><path d="M16.2 4.8c2 2 2.26 5.11.8 7.47"/><path d="M19.1 1.9a9.96 9.96 0 0 1 0 14.1"/><path d="M9.5 18h5"/><path d="m8 22 4-11 4 11"/>"#,
    ))
}

/// `radius` – shape, circle, geometry, trigonometry, radii, calculate, measure, size
#[inline]
pub const fn radius() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "radius",
        r#"<path d="M20.34 17.52a10 10 0 1 0-2.82 2.82"/><circle cx="19" cy="19" r="2"/><path d="m13.41 13.41 4.18 4.18"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `rainbow` – colors, colours, spectrum, light, prism, arc, clear, sunshine
#[inline]
pub const fn rainbow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rainbow",
        r#"<path d="M22 17a10 10 0 0 0-20 0"/><path d="M6 17a6 6 0 0 1 12 0"/><path d="M10 17a2 2 0 0 1 4 0"/>"#,
    ))
}

/// `rat` – mouse, mice, gerbil, rodent, pet, pest, plague, disease
#[inline]
pub const fn rat() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rat",
        r#"<path d="M13 22H4a2 2 0 0 1 0-4h12"/><path d="M13.236 18a3 3 0 0 0-2.2-5"/><path d="M16 9h.01"/><path d="M16.82 3.94a3 3 0 1 1 3.237 4.868l1.815 2.587a1.5 1.5 0 0 1-1.5 2.1l-2.872-.453a3 3 0 0 0-3.5 3"/><path d="M17 4.988a3 3 0 1 0-5.2 2.052A7 7 0 0 0 4 14.015 4 4 0 0 0 8 18"/>"#,
    ))
}

/// `ratio` – screens, sizes, rotate, rotation, adjust, aspect ratio, proportions, 16:9
#[inline]
pub const fn ratio() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ratio",
        r#"<rect width="12" height="20" x="6" y="2" rx="2"/><rect width="20" height="12" x="2" y="6" rx="2"/>"#,
    ))
}

/// `receipt` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt",
        r#"<path d="M12 17V7"/><path d="M16 8h-6a2 2 0 0 0 0 4h4a2 2 0 0 1 0 4H8"/><path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/>"#,
    ))
}

/// `receipt-cent` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_cent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-cent",
        r#"<path d="M12 7v10"/><path d="M14.828 14.829a4 4 0 0 1-5.656 0 4 4 0 0 1 0-5.657 4 4 0 0 1 5.656 0"/><path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/>"#,
    ))
}

/// `receipt-euro` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_euro() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-euro",
        r#"<path d="M15.828 14.829a4 4 0 0 1-5.656 0 4 4 0 0 1 0-5.657 4 4 0 0 1 5.656 0"/><path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/><path d="M8 12h5"/>"#,
    ))
}

/// `receipt-indian-rupee` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_indian_rupee() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-indian-rupee",
        r#"<path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/><path d="M8 11h8"/><path d="M8 7h8"/><path d="M9 7a4 4 0 0 1 0 8H8l3 2"/>"#,
    ))
}

/// `receipt-japanese-yen` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_japanese_yen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-japanese-yen",
        r#"<path d="m12 10 3-3"/><path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/><path d="M9 11h6"/><path d="M9 15h6"/><path d="m9 7 3 3v7"/>"#,
    ))
}

/// `receipt-pound-sterling` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_pound_sterling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-pound-sterling",
        r#"<path d="M10 17V9.5a1 1 0 0 1 5 0"/><path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/><path d="M8 13h5"/><path d="M8 17h7"/>"#,
    ))
}

/// `receipt-russian-ruble` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_russian_ruble() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-russian-ruble",
        r#"<path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/><path d="M8 11h5a2 2 0 0 0 0-4h-3v10"/><path d="M8 15h5"/>"#,
    ))
}

/// `receipt-swiss-franc` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_swiss_franc() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-swiss-franc",
        r#"<path d="M10 11h4"/><path d="M10 17V7h5"/><path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/><path d="M8 15h5"/>"#,
    ))
}

/// `receipt-text` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-text",
        r#"<path d="M13 16H8"/><path d="M14 8H8"/><path d="M16 12H8"/><path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/>"#,
    ))
}

/// `receipt-turkish-lira` – bill, voucher, slip, check, counterfoil, currency, dollar, usd
#[inline]
pub const fn receipt_turkish_lira() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "receipt-turkish-lira",
        r#"<path d="M10 7v10a5 5 0 0 0 5-5"/><path d="m14 8-6 3"/><path d="M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"/>"#,
    ))
}

/// `rectangle-circle` – compose, keyboard, key, button
#[inline]
pub const fn rectangle_circle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rectangle-circle",
        r#"<path d="M14 4v16H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z"/><circle cx="14" cy="12" r="8"/>"#,
    ))
}

/// `rectangle-ellipsis` – login, password, authenticate, 2fa, field, fill, ellipsis, et cetera
#[doc(alias = "form_input")]
#[inline]
pub const fn rectangle_ellipsis() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rectangle-ellipsis",
        r#"<rect width="20" height="12" x="2" y="6" rx="2"/><path d="M12 12h.01"/><path d="M17 12h.01"/><path d="M7 12h.01"/>"#,
    ))
}

/// `rectangle-goggles` – vr, virtual, augmented, reality, headset, goggles
#[inline]
pub const fn rectangle_goggles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rectangle-goggles",
        r#"<path d="M20 6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-4a2 2 0 0 1-1.6-.8l-1.6-2.13a1 1 0 0 0-1.6 0L9.6 17.2A2 2 0 0 1 8 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z"/>"#,
    ))
}

/// `rectangle-horizontal` – rectangle, aspect ratio, 16:9, horizontal, shape, widget, card, panel
#[inline]
pub const fn rectangle_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide("rectangle-horizontal", r#"<rect x="2" y="5" width="20" height="14" rx="2"/>"#))
}

/// `rectangle-horizontal-play` – music, video, start, movie
#[doc(alias = "rectangle_landscape_play")]
#[inline]
pub const fn rectangle_horizontal_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rectangle-horizontal-play",
        r#"<path d="M15.033 11.44a.65.65 0 0 1 0 1.12l-4.065 2.352a.65.65 0 0 1-.968-.56V9.648a.65.65 0 0 1 .967-.56z"/><rect x="2" y="5" width="20" height="14" rx="2"/>"#,
    ))
}

/// `rectangle-horizontal-plus` – rectangle, aspect ratio, 16:9, horizontal, shape, widget, card, panel
#[inline]
pub const fn rectangle_horizontal_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rectangle-horizontal-plus",
        r#"<path d="M12 9v6"/><path d="M9 12h6"/><rect x="2" y="5" width="20" height="14" rx="2"/>"#,
    ))
}

/// `rectangle-vertical` – rectangle, aspect ratio, 9:16, vertical, shape
#[inline]
pub const fn rectangle_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide("rectangle-vertical", r#"<rect width="14" height="20" x="5" y="2" rx="2"/>"#))
}

/// `rectangle-vertical-arrow-down` – import, export, save, pull, install, installation, rectangle, aspect ratio
#[inline]
pub const fn rectangle_vertical_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rectangle-vertical-arrow-down",
        r#"<rect width="14" height="20" x="5" y="2" rx="2" ry="2"/><path d="M12 15V9"/><path d="m15 12-3 3-3-3"/>"#,
    ))
}

/// `recycle` – sustainability, salvage, arrows
#[inline]
pub const fn recycle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "recycle",
        r#"<path d="M7 19H4.815a1.83 1.83 0 0 1-1.57-.881 1.79 1.79 0 0 1-.004-1.784L7.196 9.5"/><path d="M11 19h8.203a1.83 1.83 0 0 0 1.556-.89 1.78 1.78 0 0 0 0-1.775l-1.226-2.12"/><path d="m14 16-3 3 3 3"/><path d="M8.293 13.596 7.196 9.5 3.1 10.598"/><path d="m9.344 5.811 1.093-1.892A1.83 1.83 0 0 1 11.985 3a1.78 1.78 0 0 1 1.546.888l3.943 6.843"/><path d="m13.378 9.633 4.096 1.098 1.097-4.096"/>"#,
    ))
}

/// `redo` – undo, rerun, history
#[inline]
pub const fn redo() -> Icon {
    Icon::Svg(SvgIcon::lucide("redo", r#"<path d="M21 7v6h-6"/><path d="M3 17a9 9 0 0 1 9-9 9 9 0 0 1 6 2.3l3 2.7"/>"#))
}

/// `redo-2` – undo, rerun, history
#[inline]
pub const fn redo_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "redo-2",
        r#"<path d="m15 14 5-5-5-5"/><path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5 5.5 5.5 0 0 0 9.5 20H13"/>"#,
    ))
}

/// `redo-dot` – undo, rerun, history, redo, step, over, forward
#[inline]
pub const fn redo_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "redo-dot",
        r#"<circle cx="12" cy="17" r="1"/><path d="M21 7v6h-6"/><path d="M3 17a9 9 0 0 1 9-9 9 9 0 0 1 6 2.3l3 2.7"/>"#,
    ))
}

/// `refresh-ccw` – synchronize, synchronise, refresh, reload, update, reconnect, retry, renew
#[inline]
pub const fn refresh_ccw() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "refresh-ccw",
        r#"<path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"/><path d="M16 16h5v5"/>"#,
    ))
}

/// `refresh-ccw-dot` – synchronize, synchronise, refresh, reload, update, reconnect, retry, renew
#[inline]
pub const fn refresh_ccw_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "refresh-ccw-dot",
        r#"<path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"/><path d="M16 16h5v5"/><circle cx="12" cy="12" r="1"/>"#,
    ))
}

/// `refresh-cw` – synchronize, synchronise, refresh, reload, update, reconnect, retry, renew
#[inline]
pub const fn refresh_cw() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "refresh-cw",
        r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>"#,
    ))
}

/// `refresh-cw-off` – synchronize, synchronise, refresh, reload, update, reconnect, retry, renew
#[inline]
pub const fn refresh_cw_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "refresh-cw-off",
        r#"<path d="m21 8-2.26-2.26A9.75 9.75 0 0 0 12 3c-1 0-1.97.16-2.87.47"/><path d="M8 16H3v5"/><path d="M3 12c0-2.49 1-4.74 2.64-6.36"/><path d="m3 16 2.26 2.26A9.75 9.75 0 0 0 12 21c2.49 0 4.74-1 6.36-2.64"/><path d="M21 12c0 1-.16 1.97-.47 2.87"/><path d="M21 3v5h-5"/><path d="M22 22 2 2"/>"#,
    ))
}

/// `refrigerator` – fridge, freezer, cooler, icebox, chiller, cold storage
#[inline]
pub const fn refrigerator() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "refrigerator",
        r#"<path d="M5 6a4 4 0 0 1 4-4h6a4 4 0 0 1 4 4v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2z"/><path d="M5 10h14"/><path d="M15 7v6"/>"#,
    ))
}

/// `regex` – search, text, code
#[inline]
pub const fn regex() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "regex",
        r#"<path d="M17 3v10"/><path d="m12.67 5.5 8.66 5"/><path d="m12.67 10.5 8.66-5"/><path d="M9 17a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v2a2 2 0 0 0 2 2h2a2 2 0 0 0 2-2z"/>"#,
    ))
}

/// `remove-formatting` – alphabet, character, text, font, typography, minus, remove, delete
#[inline]
pub const fn remove_formatting() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "remove-formatting",
        r#"<path d="M4 7V4h16v3"/><path d="M5 20h6"/><path d="M13 4 8 20"/><path d="m15 15 5 5"/><path d="m20 15-5 5"/>"#,
    ))
}

/// `repeat` – loop, arrows
#[inline]
pub const fn repeat() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "repeat",
        r#"<path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>"#,
    ))
}

/// `repeat-1` – digit, number, numeral, numeric, numerical, replay
#[inline]
pub const fn repeat_1() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "repeat-1",
        r#"<path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/><path d="M11 10h1v4"/>"#,
    ))
}

/// `repeat-2` – loop, arrows, retweet, repost, share, repeat
#[inline]
pub const fn repeat_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "repeat-2",
        r#"<path d="m2 9 3-3 3 3"/><path d="M13 18H7a2 2 0 0 1-2-2V6"/><path d="m22 15-3 3-3-3"/><path d="M11 6h6a2 2 0 0 1 2 2v10"/>"#,
    ))
}

/// `repeat-off` – loop, arrows, off, disable, hide, restricted, turn off, block
#[inline]
pub const fn repeat_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "repeat-off",
        r#"<path d="M11.656 6H21l-4-4"/><path d="M17.898 17.898A4 4 0 0 1 17 18H3l4-4"/><path d="m2 2 20 20"/><path d="M21 13v1a4 4 0 0 1-.171 1.159"/><path d="m21 6-4 4"/><path d="M3 11v-1a4 4 0 0 1 3.102-3.898"/><path d="m7 22-4-4"/>"#,
    ))
}

/// `replace` – search, substitute, swap, change
#[inline]
pub const fn replace() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "replace",
        r#"<path d="M14 4a1 1 0 0 1 1-1"/><path d="M15 10a1 1 0 0 1-1-1"/><path d="M21 4a1 1 0 0 0-1-1"/><path d="M21 9a1 1 0 0 1-1 1"/><path d="m3 7 3 3 3-3"/><path d="M6 10V5a2 2 0 0 1 2-2h2"/><rect x="3" y="14" width="7" height="7" rx="1"/>"#,
    ))
}

/// `replace-all` – search, substitute, swap, change
#[inline]
pub const fn replace_all() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "replace-all",
        r#"<path d="M14 14a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1"/><path d="M14 4a1 1 0 0 1 1-1"/><path d="M15 10a1 1 0 0 1-1-1"/><path d="M19 14a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1"/><path d="M21 4a1 1 0 0 0-1-1"/><path d="M21 9a1 1 0 0 1-1 1"/><path d="m3 7 3 3 3-3"/><path d="M6 10V5a2 2 0 0 1 2-2h2"/><rect x="3" y="14" width="7" height="7" rx="1"/>"#,
    ))
}

/// `reply` – email
#[inline]
pub const fn reply() -> Icon {
    Icon::Svg(SvgIcon::lucide("reply", r#"<path d="M20 18v-2a4 4 0 0 0-4-4H4"/><path d="m9 17-5-5 5-5"/>"#))
}

/// `reply-all` – email
#[inline]
pub const fn reply_all() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "reply-all",
        r#"<path d="m12 17-5-5 5-5"/><path d="M22 18v-2a4 4 0 0 0-4-4H7"/><path d="m7 17-5-5 5-5"/>"#,
    ))
}

/// `rewind` – music
#[inline]
pub const fn rewind() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rewind",
        r#"<path d="M12 6a2 2 0 0 0-3.414-1.414l-6 6a2 2 0 0 0 0 2.828l6 6A2 2 0 0 0 12 18z"/><path d="M22 6a2 2 0 0 0-3.414-1.414l-6 6a2 2 0 0 0 0 2.828l6 6A2 2 0 0 0 22 18z"/>"#,
    ))
}

/// `ribbon` – awareness, strip, band, tape, strap, cordon
#[inline]
pub const fn ribbon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ribbon",
        r#"<path d="M12 11.22C11 9.997 10 9 10 8a2 2 0 0 1 4 0c0 1-.998 2.002-2.01 3.22"/><path d="m12 18 2.57-3.5"/><path d="M6.243 9.016a7 7 0 0 1 11.507-.009"/><path d="M9.35 14.53 12 11.22"/><path d="M9.35 14.53C7.728 12.246 6 10.221 6 7a6 5 0 0 1 12 0c-.005 3.22-1.778 5.235-3.43 7.5l3.557 4.527a1 1 0 0 1-.203 1.43l-1.894 1.36a1 1 0 0 1-1.384-.215L12 18l-2.679 3.593a1 1 0 0 1-1.39.213l-1.865-1.353a1 1 0 0 1-.203-1.422z"/>"#,
    ))
}

/// `road` – road, street, highway, route, path, transport, traffic, drive
#[inline]
pub const fn road() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "road",
        r#"<path d="M12 17v4"/><path d="M12 5V3"/><path d="M12 9v3"/><path d="M2.077 18.449A2 2 0 0 0 4 21h16a2 2 0 0 0 1.924-2.55l-4-14A2 2 0 0 0 16 3H8a2 2 0 0 0-1.924 1.45z"/>"#,
    ))
}

/// `robot-arm` – mechanical, automation, factory, manufacture, technology, cyborg, industrial, hardware
#[inline]
pub const fn robot_arm() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "robot-arm",
        r#"<path d="M12 21 7.5 8.322"/><path d="m14 7 1.75-3.767a.5.5 0 0 1 .662-.172L20 5.005"/><path d="m20 8.998-3.588 1.944a.5.5 0 0 1-.662-.172L14 7H8"/><path d="M3.486 21h10"/><path d="M5 21V8.732"/><circle cx="6" cy="7" r="2"/>"#,
    ))
}

/// `robot-vacuum` – appliance, cleaning, household, housekeeping, tool, maintenance, sweeping, hygiene
#[inline]
pub const fn robot_vacuum() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "robot-vacuum",
        r#"<path d="M11 17h2"/><path d="M12 12h.01"/><path d="M17 12a5 5 0 0 0-10 0"/><path d="M19 2v2.8"/><path d="M2 5h2.8"/><path d="M22 5h-2.8"/><path d="M5 2v2.8"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `rocket` – release, boost, launch, space, version, deploy, deployment
#[inline]
pub const fn rocket() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rocket",
        r#"<path d="M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5"/><path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09"/><path d="M9 12a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.4 22.4 0 0 1-4 2z"/><path d="M9 12H4s.55-3.03 2-4c1.62-1.08 5 .05 5 .05"/>"#,
    ))
}

/// `rocking-chair` – chair, furniture, seat, comfort, relax
#[inline]
pub const fn rocking_chair() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rocking-chair",
        r#"<path d="m15 13 3.708 7.416"/><path d="M3 19a15 15 0 0 0 18 0"/><path d="m3 2 3.21 9.633A2 2 0 0 0 8.109 13H18"/><path d="m9 13-3.708 7.416"/>"#,
    ))
}

/// `roller-coaster` – attraction, entertainment, amusement park, theme park, funfair
#[inline]
pub const fn roller_coaster() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "roller-coaster",
        r#"<path d="M6 19V5"/><path d="M10 19V6.8"/><path d="M14 19v-7.8"/><path d="M18 5v4"/><path d="M18 19v-6"/><path d="M22 19V9"/><path d="M2 19V9a4 4 0 0 1 4-4c2 0 4 1.33 6 4s4 4 6 4a4 4 0 1 0-3-6.65"/>"#,
    ))
}

/// `rose` – roses, thorns, petals, plant, stem, leaves, spring, bloom
#[inline]
pub const fn rose() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rose",
        r#"<path d="M17 10h-1a4 4 0 1 1 4-4v.534"/><path d="M17 6h1a4 4 0 0 1 1.42 7.74l-2.29.87a6 6 0 0 1-5.339-10.68l2.069-1.31"/><path d="M4.5 17c2.8-.5 4.4 0 5.5.8s1.8 2.2 2.3 3.7c-2 .4-3.5.4-4.8-.3-1.2-.6-2.3-1.9-3-4.2"/><path d="M9.77 12C4 15 2 22 2 22"/><circle cx="17" cy="8" r="2"/>"#,
    ))
}

/// `rotate-3d` – gizmo, transform, orientation, orbit, axis
#[doc(alias = "rotate_3_d")]
#[inline]
pub const fn rotate_3d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-3d",
        r#"<path d="m15.194 13.707 3.814 1.86-1.86 3.814"/><path d="M16.472 7.528A5 10 0 1 0 13 21.798"/><path d="M21.798 11A10 5 0 1 0 19 15.57"/>"#,
    ))
}

/// `rotate-ccw` – arrow, left, counter-clockwise, restart, reload, rerun, refresh, backup
#[inline]
pub const fn rotate_ccw() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-ccw",
        r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>"#,
    ))
}

/// `rotate-ccw-clock` – arrow, left, counter-clockwise, restart, reload, rerun, refresh, backup
#[doc(alias = "history")]
#[inline]
pub const fn rotate_ccw_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-ccw-clock",
        r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/>"#,
    ))
}

/// `rotate-ccw-key` – arrow, left, counter-clockwise, restart, reload, rerun, refresh, backup
#[inline]
pub const fn rotate_ccw_key() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-ccw-key",
        r#"<path d="M12 7v6"/><path d="M12 9h2"/><path d="M3 12a9 9 0 1 0 9-9 9.74 9.74 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><circle cx="12" cy="15" r="2"/>"#,
    ))
}

/// `rotate-ccw-square` – arrow, left, counter-clockwise, restart, reload, rerun, refresh, backup
#[inline]
pub const fn rotate_ccw_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-ccw-square",
        r#"<path d="M20 9V7a2 2 0 0 0-2-2h-6"/><path d="m15 2-3 3 3 3"/><path d="M20 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h2"/>"#,
    ))
}

/// `rotate-cw` – arrow, right, clockwise, refresh, reload, rerun, redo
#[inline]
pub const fn rotate_cw() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-cw",
        r#"<path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/>"#,
    ))
}

/// `rotate-cw-clock` – arrow, right, clockwise, refresh, reload, rerun, redo, clock
#[inline]
pub const fn rotate_cw_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-cw-clock",
        r#"<path d="M12 7v5l4 2"/><path d="M16 8h5V3"/><path d="m21 8-2.3-2.3A9.7 9.7 0 0 0 12 3a9 9 0 1 0 9 9"/>"#,
    ))
}

/// `rotate-cw-fading-clock` – arrow, right, clockwise, refresh, reload, rerun, redo, clock
#[inline]
pub const fn rotate_cw_fading_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-cw-fading-clock",
        r#"<path d="M12 3a9.75 9.75 0 0 1 6.74 2.74"/><path d="M18.74 5.74 21 8"/><path d="M21 8V3"/><path d="M7.5 19.794c-6-3.464-6-12.124 0-15.588"/><path d="M7.5 4.206A9 9 0 0 1 12 3"/><path d="M12 7v5l4 2"/><path d="M14 20.775A9 9 0 0 1 12 21"/><path d="M19 17.656a9 9 0 0 1-1.5 1.456"/><path d="M21 12a9 9 0 0 1-.228 2"/><path d="M21 8h-5"/>"#,
    ))
}

/// `rotate-cw-square` – arrow, right, clockwise, refresh, reload, rerun, redo, rotate
#[inline]
pub const fn rotate_cw_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rotate-cw-square",
        r#"<path d="M12 5H6a2 2 0 0 0-2 2v3"/><path d="m9 8 3-3-3-3"/><path d="M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-2"/>"#,
    ))
}

/// `route` – path, journey, planner, points, stops, stations, direction, right
#[inline]
pub const fn route() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "route",
        r#"<path d="M9 5h8.5a1 1 0 0 1 0 7h-11a1 1 0 0 0 0 7H15"/><circle cx="18" cy="19" r="3"/><circle cx="6" cy="5" r="3"/>"#,
    ))
}

/// `route-arrow-right` – path, journey, planner, points, stops, stations, direction, right
#[inline]
pub const fn route_arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "route-arrow-right",
        r#"<path d="m18 22 3-3-3-3"/><path d="M9 5h8.5a1 1 0 0 1 0 7h-11a1 1 0 0 0 0 7H21"/><circle cx="6" cy="5" r="3"/>"#,
    ))
}

/// `route-off` – path, journey, planner, points, stops, stations, direction, right
#[inline]
pub const fn route_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "route-off",
        r#"<circle cx="6" cy="19" r="3"/><path d="M9 19h8.5c.4 0 .9-.1 1.3-.2"/><path d="M5.2 5.2A3.5 3.53 0 0 0 6.5 12H12"/><path d="m2 2 20 20"/><path d="M21 15.3a3.5 3.5 0 0 0-3.3-3.3"/><path d="M15 5h-4.3"/><circle cx="18" cy="5" r="3"/>"#,
    ))
}

/// `router` – computer, server, cloud
#[inline]
pub const fn router() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "router",
        r#"<rect width="20" height="8" x="2" y="14" rx="2"/><path d="M6.01 18H6"/><path d="M10.01 18H10"/><path d="M15 10v4"/><path d="M17.84 7.17a4 4 0 0 0-5.66 0"/><path d="M20.66 4.34a8 8 0 0 0-11.31 0"/>"#,
    ))
}

/// `rows-2` – lines, list, queue, preview, panel, paragraphs, parallel, series
#[doc(alias = "rows")]
#[inline]
pub const fn rows_2() -> Icon {
    Icon::Svg(SvgIcon::lucide("rows-2", r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 12h18"/>"#))
}

/// `rows-2-plus-bottom` – lines, list, queue, preview, panel, paragraphs, parallel, series
#[inline]
pub const fn rows_2_plus_bottom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rows-2-plus-bottom",
        r#"<path d="M12 22v-6"/><path d="M18.464 21H19a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h.535"/><path d="M21 12H3"/><path d="M9 19h6"/>"#,
    ))
}

/// `rows-2-plus-top` – lines, list, queue, preview, panel, paragraphs, parallel, series
#[inline]
pub const fn rows_2_plus_top() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rows-2-plus-top",
        r#"<path d="M12 2v6"/><path d="M18.464 3H19a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h.535"/><path d="M21 12H3"/><path d="M9 5h6"/>"#,
    ))
}

/// `rows-3` – lines, list, queue, preview, paragraphs, parallel, series, split
#[doc(alias = "panels_top_bottom")]
#[inline]
pub const fn rows_3() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rows-3",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M21 9H3"/><path d="M21 15H3"/>"#,
    ))
}

/// `rows-4` – lines, list, queue, preview, paragraphs, parallel, series, split
#[inline]
pub const fn rows_4() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rows-4",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M21 7.5H3"/><path d="M21 12H3"/><path d="M21 16.5H3"/>"#,
    ))
}

/// `rss` – feed, subscribe, news, updates, notifications, content, blog, articles
#[inline]
pub const fn rss() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rss",
        r#"<path d="M4 11a9 9 0 0 1 9 9"/><path d="M4 4a16 16 0 0 1 16 16"/><circle cx="5" cy="19" r="1"/>"#,
    ))
}

/// `rugby-ball` – rugby, american football, goal, sport, american, gridiron, pigskin, quarterback
#[inline]
pub const fn rugby_ball() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "rugby-ball",
        r#"<path d="M15.34 2.138A15 15 0 0 0 2.138 15.34c-.357 2.94.004 4.919.805 5.717.798.8 2.778 1.162 5.718.805A15 15 0 0 0 21.862 8.661c.357-2.94-.004-4.92-.805-5.718-.798-.8-2.778-1.162-5.717-.805"/><path d="m10 10 4 4"/><path d="m13 7 4 4"/><path d="M17 7 7 17"/><path d="m7 13 4 4"/>"#,
    ))
}

/// `ruler` – measurements, centimeters, cm, millimeters, mm, metre, foot, feet
#[inline]
pub const fn ruler() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ruler",
        r#"<path d="M21.3 15.3a2.4 2.4 0 0 1 0 3.4l-2.6 2.6a2.4 2.4 0 0 1-3.4 0L2.7 8.7a2.41 2.41 0 0 1 0-3.4l2.6-2.6a2.41 2.41 0 0 1 3.4 0Z"/><path d="m14.5 12.5 2-2"/><path d="m11.5 9.5 2-2"/><path d="m8.5 6.5 2-2"/><path d="m17.5 15.5 2-2"/>"#,
    ))
}

/// `ruler-dimension-line` – measurements, centimeters, cm, millimeters, mm, metre, foot, feet
#[inline]
pub const fn ruler_dimension_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ruler-dimension-line",
        r#"<path d="M10 15v-3"/><path d="M14 15v-3"/><path d="M18 15v-3"/><path d="M2 8V4"/><path d="M22 6H2"/><path d="M22 8V4"/><path d="M6 15v-3"/><rect x="2" y="12" width="20" height="8" rx="2"/>"#,
    ))
}

/// `russian-ruble` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn russian_ruble() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "russian-ruble",
        r#"<path d="M4 16h6"/><path d="M7 20V5a1 1 0 0 1 1-1h6a4 4 0 0 1 0 8H4"/>"#,
    ))
}

/// `sailboat` – ship, boat, harbor, harbour, dock
#[inline]
pub const fn sailboat() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sailboat",
        r#"<path d="M10 2v15"/><path d="M7 22a4 4 0 0 1-4-4 1 1 0 0 1 1-1h16a1 1 0 0 1 1 1 4 4 0 0 1-4 4z"/><path d="M9.159 2.46a1 1 0 0 1 1.521-.193l9.977 8.98A1 1 0 0 1 20 13H4a1 1 0 0 1-.824-1.567z"/>"#,
    ))
}

/// `salad` – food, vegetarian, dish, restaurant, course, meal, side, vegetables
#[inline]
pub const fn salad() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "salad",
        r#"<path d="M19.496 12a2.5 2.5 0 0 0 .399-2.214A2 2 0 0 0 20.32 6.5 2 2 0 0 0 19 3a2 2 0 0 0-1.5.68 2 2 0 0 0-3.287.424 2.5 2.5 0 0 0-3.189 2.06A3 3 0 0 0 12 12l4-4"/><path d="M4 12a1 1 0 0 0-.99 1.133A9 9 0 0 0 12 21a9 9 0 0 0 8.99-7.867A1 1 0 0 0 20 12z"/><path d="M7 21h10"/><path d="M9.85 6.907A3.5 3.5 0 0 0 5.05 12"/>"#,
    ))
}

/// `sandwich` – food, snack, dish, restaurant, lunch, meal
#[inline]
pub const fn sandwich() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sandwich",
        r#"<path d="m2.37 11.223 8.372-6.777a2 2 0 0 1 2.516 0l8.371 6.777"/><path d="M21 15a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-5.25"/><path d="M3 15a1 1 0 0 0-1 1v2a1 1 0 0 0 1 1h9"/><path d="m6.67 15 6.13 4.6a2 2 0 0 0 2.8-.4l3.15-4.2"/><rect width="20" height="4" x="2" y="11" rx="1"/>"#,
    ))
}

/// `satellite` – space station, orbit, transmitter
#[inline]
pub const fn satellite() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "satellite",
        r#"<path d="m13.5 6.5-3.148-3.148a1.205 1.205 0 0 0-1.704 0L6.352 5.648a1.205 1.205 0 0 0 0 1.704L9.5 10.5"/><path d="M16.5 7.5 19 5"/><path d="m17.5 10.5 3.148 3.148a1.205 1.205 0 0 1 0 1.704l-2.296 2.296a1.205 1.205 0 0 1-1.704 0L13.5 14.5"/><path d="M9 21a6 6 0 0 0-6-6"/><path d="M9.352 10.648a1.205 1.205 0 0 0 0 1.704l2.296 2.296a1.205 1.205 0 0 0 1.704 0l4.296-4.296a1.205 1.205 0 0 0 0-1.704l-2.296-2.296a1.205 1.205 0 0 0-1.704 0z"/>"#,
    ))
}

/// `satellite-dish` – antenna, receiver, dish aerial, saucer, communication, broadcast, signal
#[inline]
pub const fn satellite_dish() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "satellite-dish",
        r#"<path d="M18 12a6 6 0 0 0-6-6"/><path d="M2.824 10.459a8 8 0 0 0 10.717 10.717c.558-.276.623-1.012.183-1.452l-9.448-9.448c-.44-.44-1.176-.375-1.452.183"/><path d="M22 12A10 10 0 0 0 12 2"/><path d="m9 15 4-4"/>"#,
    ))
}

/// `saudi-riyal` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn saudi_riyal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "saudi-riyal",
        r#"<path d="M10 2.977v13.19a2 2 0 0 1-1.23 1.846L4 19.999"/><path d="M14 4v9.523a1 1 0 0 0 1.371.928L19 13"/><path d="m19 18-5 2"/><path d="M19 8 4 14"/>"#,
    ))
}

/// `save` – floppy disk
#[inline]
pub const fn save() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "save",
        r#"<path d="M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7"/><path d="M7 3v4a1 1 0 0 0 1 1h7"/>"#,
    ))
}

/// `save-all` – floppy disk, floppy disks, copy
#[inline]
pub const fn save_all() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "save-all",
        r#"<path d="M10 2v3a1 1 0 0 0 1 1h5"/><path d="M18 18v-6a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6"/><path d="M18 22H4a2 2 0 0 1-2-2V6"/><path d="M8 18a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9.172a2 2 0 0 1 1.414.586l2.828 2.828A2 2 0 0 1 22 6.828V16a2 2 0 0 1-2.01 2z"/>"#,
    ))
}

/// `save-check` – floppy disk, checkmark, done, completed, finished, successful, confirmed, verified
#[inline]
pub const fn save_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "save-check",
        r#"<path d="M12.5 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h10.2a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4v4.35"/><path d="m16 19 2 2 4-4"/><path d="M17 15.13V14a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7"/><path d="M7 3v4a1 1 0 0 0 1 1h7"/>"#,
    ))
}

/// `save-off` – floppy disk, off, disable, hide, restricted, turn off, block, /
#[inline]
pub const fn save_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "save-off",
        r#"<path d="M13 13H8a1 1 0 0 0-1 1v7"/><path d="M14 8h1"/><path d="M17 21v-4"/><path d="m2 2 20 20"/><path d="M20.41 20.41A2 2 0 0 1 19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 .59-1.41"/><path d="M9 3h6.2a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V15"/>"#,
    ))
}

/// `save-pen` – floppy disk, edit, modify, update, revise, amend, create, change
#[inline]
pub const fn save_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "save-pen",
        r#"<path d="M13.33 13H8a1 1 0 0 0-1 1v7"/><path d="M14.363 17.634a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506l4.013-4.009a1 1 0 1 0-3.004-3.004z"/><path d="M7 3v4a1 1 0 0 0 1 1h7"/><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h10.2a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4v.3"/>"#,
    ))
}

/// `save-plus` – floppy disk, plus, add, new, create, +, increase, increment
#[inline]
pub const fn save_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "save-plus",
        r#"<path d="M12.5 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h10.2a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V12"/><path d="M16 13H8a1 1 0 0 0-1 1v7"/><path d="M19 22v-6"/><path d="M22 19h-6"/><path d="M7 3v4a1 1 0 0 0 1 1h7"/>"#,
    ))
}

/// `scale` – balance, legal, license, right, rule, law, justice, weight
#[inline]
pub const fn scale() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scale",
        r#"<path d="M12 3v18"/><path d="m19 8 3 8a5 5 0 0 1-6 0zV7"/><path d="M3 7h1a17 17 0 0 0 8-2 17 17 0 0 0 8 2h1"/><path d="m5 8 3 8a5 5 0 0 1-6 0zV7"/><path d="M7 21h10"/>"#,
    ))
}

/// `scale-3d` – gizmo, transform, size, axis
#[doc(alias = "scale_3_d")]
#[inline]
pub const fn scale_3d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scale-3d",
        r#"<path d="M5 7v11a1 1 0 0 0 1 1h11"/><path d="M5.293 18.707 11 13"/><circle cx="19" cy="19" r="2"/><circle cx="5" cy="5" r="2"/>"#,
    ))
}

/// `scaling` – scale, resize, design
#[inline]
pub const fn scaling() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scaling",
        r#"<path d="M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M14 15H9v-5"/><path d="M16 3h5v5"/><path d="M21 3 9 15"/>"#,
    ))
}

/// `scan` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/>"#,
    ))
}

/// `scan-barcode` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_barcode() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-barcode",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><path d="M8 7v10"/><path d="M12 7v10"/><path d="M17 7v10"/>"#,
    ))
}

/// `scan-box` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_box() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-box",
        r#"<path d="M12 12v5.5"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><path d="M7.264 9.252 12 12l4.737-2.748"/><path d="M7.995 8.514A2 2 0 0 0 7 10.244v3.516a2 2 0 0 0 .996 1.73l3 1.74a2 2 0 0 0 2.008 0l3-1.74A2 2 0 0 0 17 13.76v-3.517a2 2 0 0 0-.995-1.73l-3-1.742a2 2 0 0 0-1.892-.064z"/>"#,
    ))
}

/// `scan-eye` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_eye() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-eye",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><circle cx="12" cy="12" r="1"/><path d="M18.944 12.33a1 1 0 0 0 0-.66 7.5 7.5 0 0 0-13.888 0 1 1 0 0 0 0 .66 7.5 7.5 0 0 0 13.888 0"/>"#,
    ))
}

/// `scan-face` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_face() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-face",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><path d="M8 14s1.5 2 4 2 4-2 4-2"/><path d="M9 9h.01"/><path d="M15 9h.01"/>"#,
    ))
}

/// `scan-heart` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_heart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-heart",
        r#"<path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><path d="M7.828 13.07A3 3 0 0 1 12 8.764a3 3 0 0 1 4.172 4.306l-3.447 3.62a1 1 0 0 1-1.449 0z"/>"#,
    ))
}

/// `scan-line` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_line() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-line",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><path d="M7 12h10"/>"#,
    ))
}

/// `scan-qr-code` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_qr_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-qr-code",
        r#"<path d="M17 12v4a1 1 0 0 1-1 1h-4"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M17 8V7"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M7 17h.01"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><rect x="7" y="7" width="5" height="5" rx="1"/>"#,
    ))
}

/// `scan-search` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-search",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><circle cx="12" cy="12" r="3"/><path d="m16 16-1.9-1.9"/>"#,
    ))
}

/// `scan-square` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-square",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><rect width="8" height="8" x="8" y="8" rx="1"/>"#,
    ))
}

/// `scan-text` – qr-code, barcode, checkout, augmented reality, ar, target, surveillance, camera
#[inline]
pub const fn scan_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scan-text",
        r#"<path d="M3 7V5a2 2 0 0 1 2-2h2"/><path d="M17 3h2a2 2 0 0 1 2 2v2"/><path d="M21 17v2a2 2 0 0 1-2 2h-2"/><path d="M7 21H5a2 2 0 0 1-2-2v-2"/><path d="M7 8h8"/><path d="M7 12h10"/><path d="M7 16h6"/>"#,
    ))
}

/// `school` – building, education, childhood, university, learning, campus, scholar, student
#[inline]
pub const fn school() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "school",
        r#"<path d="M14 21v-3a2 2 0 0 0-4 0v3"/><path d="M18 4.933V21"/><path d="m4 6 7.106-3.79a2 2 0 0 1 1.788 0L20 6"/><path d="m6 11-3.52 2.147a1 1 0 0 0-.48.854V19a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-5a1 1 0 0 0-.48-.853L18 11"/><path d="M6 4.933V21"/><circle cx="12" cy="9" r="2"/>"#,
    ))
}

/// `scissors` – cut, snip, chop, stationery, crafts
#[inline]
pub const fn scissors() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scissors",
        r#"<circle cx="6" cy="6" r="3"/><path d="M8.12 8.12 12 12"/><path d="M20 4 8.12 15.88"/><circle cx="6" cy="18" r="3"/><path d="M14.8 14.8 20 20"/>"#,
    ))
}

/// `scissors-line-dashed` – cut, snip, chop, stationery, crafts, dashed, dotted, broken line
#[inline]
pub const fn scissors_line_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scissors-line-dashed",
        r#"<path d="M5.42 9.42 8 12"/><circle cx="4" cy="8" r="2"/><path d="m14 6-8.58 8.58"/><circle cx="4" cy="16" r="2"/><path d="M10.8 14.8 14 18"/><path d="M16 12h-2"/><path d="M22 12h-2"/>"#,
    ))
}

/// `scooter` – vehicle, drive, trip, journey, transport, electric, ride, urban
#[inline]
pub const fn scooter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scooter",
        r#"<path d="M21 4h-3.5l2 11.05"/><path d="M6.95 17h5.142c.523 0 .95-.406 1.063-.916a6.5 6.5 0 0 1 5.345-5.009"/><circle cx="19.5" cy="17.5" r="2.5"/><circle cx="4.5" cy="17.5" r="2.5"/>"#,
    ))
}

/// `scratch-blocks` – code, blocks, scratch, turbowarp, mistwarp, visual programming, block-based, drag-and-drop
#[inline]
pub const fn scratch_blocks() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scratch-blocks",
        r#"<path d="M19 5a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2h-5.586a1 1 0 0 0-.707.293l-1.414 1.414a1 1 0 0 1-.707.293H8.414a1 1 0 0 1-.707-.293l-1.414-1.414A1 1 0 0 0 5.586 20H5a2 2 0 0 1-2-2V5.286c0-.394.11-.785.36-1.09a6 6 0 0 1 9.168-.133C12.996 4.6 13.637 5 14.35 5z"/><path d="M21 12h-7.586a1 1 0 0 0-.707.293l-1.414 1.414a1 1 0 0 1-.707.293H8.414a1 1 0 0 1-.707-.293l-1.414-1.414A1 1 0 0 0 5.586 12H3"/>"#,
    ))
}

/// `screen-share` – host, desktop, monitor
#[inline]
pub const fn screen_share() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "screen-share",
        r#"<path d="M13 3H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-3"/><path d="M8 21h8"/><path d="M12 17v4"/><path d="m17 8 5-5"/><path d="M17 3h5v5"/>"#,
    ))
}

/// `screen-share-off` – host, desktop, monitor, off, disable, hide, restricted, turn off
#[inline]
pub const fn screen_share_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "screen-share-off",
        r#"<path d="M13 3H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-3"/><path d="M8 21h8"/><path d="M12 17v4"/><path d="m22 3-5 5"/><path d="m17 3 5 5"/>"#,
    ))
}

/// `screw` – fastener, hardware, bolt, screwdriver, repair, assembly, diy, flathead
#[inline]
pub const fn screw() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "screw",
        r#"<path d="M10 9v10"/><path d="M14 13v2"/><path d="M16.5 10.5 5.706 21.294A2.4 2.4 0 0 1 4.002 22H2.5a.5.5 0 0 1-.5-.5v-1.502a2.4 2.4 0 0 1 .706-1.704L13.5 7.5"/><path d="M20.819 11.575a6 6 0 0 0 .969-5.162.6.6 0 0 0-.981-.219l-.455.454a1.2 1.2 0 0 1-1.704 0l-1.296-1.296a1.2 1.2 0 0 1 0-1.704l.454-.453a.595.595 0 0 0-.219-.98 6 6 0 0 0-5.162.967 2 2 0 0 0-.222 3.019l5.596 5.597a2 2 0 0 0 3.02-.222"/><path d="M6 13v8"/>"#,
    ))
}

/// `screwdriver` – tool, hardware, repair, screw, flathead, phillips, diy, fix
#[inline]
pub const fn screwdriver() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "screwdriver",
        r#"<path d="M17 7h2.75a1 1 0 0 0 .874-.515l1.25-2.253a1 1 0 0 0-.168-1.194l-.75-.747a1 1 0 0 0-1.041-.233l-2.4 1.318A1 1 0 0 0 17 4.25zl-5 5"/><path d="M9.648 11.351a1.2 1.2 0 0 1 1.703 0l1.295 1.297a1.2 1.2 0 0 1 0 1.704l-.312.312c-.264.264-.605.43-.94.595a2.5 2.5 0 0 0-1.135 1.136c-.166.335-.332.677-.597.94L5.623 21.38a2.1 2.1 0 0 1-3.462-2.312 2.1 2.1 0 0 1 .46-.688l4.04-4.042c.264-.265.607-.432.943-.597a2.5 2.5 0 0 0 1.136-1.137c.166-.337.333-.68.598-.945z"/>"#,
    ))
}

/// `scroll` – paper, log, scripture, document, notes, parchment, list, long
#[inline]
pub const fn scroll() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scroll",
        r#"<path d="M19 17V5a2 2 0 0 0-2-2H4"/><path d="M8 21h12a2 2 0 0 0 2-2v-1a1 1 0 0 0-1-1H11a1 1 0 0 0-1 1v1a2 2 0 1 1-4 0V5a2 2 0 1 0-4 0v2a1 1 0 0 0 1 1h3"/>"#,
    ))
}

/// `scroll-text` – paper, log, scripture, document, notes, parchment, list, long
#[inline]
pub const fn scroll_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "scroll-text",
        r#"<path d="M15 12h-5"/><path d="M15 8h-5"/><path d="M19 17V5a2 2 0 0 0-2-2H4"/><path d="M8 21h12a2 2 0 0 0 2-2v-1a1 1 0 0 0-1-1H11a1 1 0 0 0-1 1v1a2 2 0 1 1-4 0V5a2 2 0 1 0-4 0v2a1 1 0 0 0 1 1h3"/>"#,
    ))
}

/// `search` – search, magnifier, scan, scanning, browsing, finding, find, lookup
#[inline]
pub const fn search() -> Icon {
    Icon::Svg(SvgIcon::lucide("search", r#"<path d="m21 21-4.34-4.34"/><circle cx="11" cy="11" r="8"/>"#))
}

/// `search-check` – search, magnifier, scan, scanning, browsing, finding, find, lookup
#[inline]
pub const fn search_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "search-check",
        r#"<path d="m8 11 2 2 4-4"/><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#,
    ))
}

/// `search-code` – search, magnifier, scan, scanning, browsing, finding, find, lookup
#[inline]
pub const fn search_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "search-code",
        r#"<path d="m13 13.5 2-2.5-2-2.5"/><path d="m21 21-4.3-4.3"/><path d="M9 8.5 7 11l2 2.5"/><circle cx="11" cy="11" r="8"/>"#,
    ))
}

/// `search-exclamation-point` – search, magnifier, scan, scanning, browsing, finding, find, lookup
#[doc(alias = "search_alert")]
#[inline]
pub const fn search_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "search-exclamation-point",
        r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/><path d="M11 7v4"/><path d="M11 15h.01"/>"#,
    ))
}

/// `search-slash` – search, magnifier, scan, scanning, browsing, finding, find, lookup
#[inline]
pub const fn search_slash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "search-slash",
        r#"<path d="m13.5 8.5-5 5"/><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#,
    ))
}

/// `search-sparkles` – search, magnifier, scan, scanning, browsing, finding, find, lookup
#[inline]
pub const fn search_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "search-sparkles",
        r#"<path d="M14 3h2"/><path d="M15 2v2"/><path d="M18.419 14A8 8 0 1 1 10 3.062"/><path d="M19 6v4"/><path d="m21 21-4.34-4.34"/><path d="M21 8h-4"/>"#,
    ))
}

/// `search-x` – search, magnifier, scan, scanning, browsing, finding, find, lookup
#[inline]
pub const fn search_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "search-x",
        r#"<path d="m13.5 8.5-5 5"/><path d="m8.5 8.5 5 5"/><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#,
    ))
}

/// `section` – mark, typography, punctuation, legal, type, text, prose, symbol
#[inline]
pub const fn section() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "section",
        r#"<path d="M16 5a4 3 0 0 0-8 0c0 4 8 3 8 7a4 3 0 0 1-8 0"/><path d="M8 19a4 3 0 0 0 8 0c0-4-8-3-8-7a4 3 0 0 1 8 0"/>"#,
    ))
}

/// `send` – email, message, mail, paper airplane, paper aeroplane, submit, invite, invitation
#[inline]
pub const fn send() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "send",
        r#"<path d="M10.03 15.76a3 3 0 0 0-1.8-1.8l-5.71-2.08a1 1 0 0 1 .1-1.8l17-7a1 1 0 0 1 1.3 1.3l-7 17a1 1 0 0 1-1.86-.04z"/><path d="M20.7 3.3 9.34 14.66"/>"#,
    ))
}

/// `send-horizontal` – email, message, mail, paper airplane, paper aeroplane, submit, invite, invitation
#[doc(alias = "send_horizonal")]
#[inline]
pub const fn send_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "send-horizontal",
        r#"<path d="M22 12H6"/><path d="M3.1 5.43a1 1 0 0 1 1.28-1.35l17 7a1 1 0 0 1 0 1.84l-17 7a1 1 0 0 1-1.28-1.35l2.5-5.28a3 3 0 0 0 0-2.58z"/>"#,
    ))
}

/// `send-to-back` – bring, send, move, under, back, backwards, overlap, layer
#[inline]
pub const fn send_to_back() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "send-to-back",
        r#"<rect x="14" y="14" width="8" height="8" rx="2"/><rect x="2" y="2" width="8" height="8" rx="2"/><path d="M7 14v1a2 2 0 0 0 2 2h1"/><path d="M14 7h1a2 2 0 0 1 2 2v1"/>"#,
    ))
}

/// `separator-horizontal` – move, split
#[inline]
pub const fn separator_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "separator-horizontal",
        r#"<path d="m16 16-4 4-4-4"/><path d="M3 12h18"/><path d="m8 8 4-4 4 4"/>"#,
    ))
}

/// `separator-vertical` – move, split
#[inline]
pub const fn separator_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "separator-vertical",
        r#"<path d="M12 3v18"/><path d="m16 16 4-4-4-4"/><path d="m8 8-4 4 4 4"/>"#,
    ))
}

/// `server` – cloud, storage
#[inline]
pub const fn server() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "server",
        r#"<rect width="20" height="8" x="2" y="2" rx="2" ry="2"/><rect width="20" height="8" x="2" y="14" rx="2" ry="2"/><line x1="6" x2="6.01" y1="6" y2="6"/><line x1="6" x2="6.01" y1="18" y2="18"/>"#,
    ))
}

/// `server-cog` – cloud, storage, cog, cogwheel, gear, pinion, sprocket, settings
#[inline]
pub const fn server_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "server-cog",
        r#"<path d="m10.852 14.772-.383.923"/><path d="M13.148 14.772a3 3 0 1 0-2.296-5.544l-.383-.923"/><path d="m13.148 9.228.383-.923"/><path d="m13.53 15.696-.382-.924a3 3 0 1 1-2.296-5.544"/><path d="m14.772 10.852.923-.383"/><path d="m14.772 13.148.923.383"/><path d="M4.5 10H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-.5"/><path d="M4.5 14H4a2 2 0 0 0-2 2v4a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-4a2 2 0 0 0-2-2h-.5"/><path d="M6 18h.01"/><path d="M6 6h.01"/><path d="m9.228 10.852-.923-.383"/><path d="m9.228 13.148-.923.383"/>"#,
    ))
}

/// `server-crash` – cloud, storage, problem, error
#[inline]
pub const fn server_crash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "server-crash",
        r#"<path d="M6 10H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-2"/><path d="M6 14H4a2 2 0 0 0-2 2v4a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-4a2 2 0 0 0-2-2h-2"/><path d="M6 6h.01"/><path d="M6 18h.01"/><path d="m13 6-4 6h6l-4 6"/>"#,
    ))
}

/// `server-nas` – cloud, storage, network, server, backup, raid, files, sharing
#[inline]
pub const fn server_nas() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "server-nas",
        r#"<path d="M10 16V8"/><path d="M14 16V8"/><path d="M18 16V8"/><path d="M6 12h.01"/><path d="M6 16h.01"/><rect x="2" y="4" width="20" height="16" rx="2"/>"#,
    ))
}

/// `server-off` – cloud, storage, off, disable, hide, restricted, turn off, block
#[inline]
pub const fn server_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "server-off",
        r#"<path d="M7 2h13a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-5"/><path d="M10 10 2.5 2.5C2 2 2 2.5 2 5v3a2 2 0 0 0 2 2z"/><path d="M22 17v-1a2 2 0 0 0-2-2h-1"/><path d="M4 14a2 2 0 0 0-2 2v4a2 2 0 0 0 2 2h16.5l1-.5.5.5-8-8z"/><path d="M6 18h.01"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `server-plus` – cloud, storage, plus, add, new, create, +, increase
#[inline]
pub const fn server_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "server-plus",
        r#"<path d="M12.5 10H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v2"/><path d="M16 12h6"/><path d="M19 9v6"/><path d="M22 18v2a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h8.5"/><path d="M6 18h.01"/><path d="M6 6h.01"/>"#,
    ))
}

/// `settings` – cog, cogwheel, gear, pinion, sprocket, settings, configuration, preferences
#[inline]
pub const fn settings() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "settings",
        r#"<path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915"/><circle cx="12" cy="12" r="3"/>"#,
    ))
}

/// `settings-2` – cog, cogwheel, gear, pinion, sprocket, settings, configuration, preferences
#[inline]
pub const fn settings_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "settings-2",
        r#"<path d="M14 17H5"/><path d="M19 7h-9"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/>"#,
    ))
}

/// `shapes` – triangle, equilateral, square, circle, classification, different, collection, toy
#[inline]
pub const fn shapes() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shapes",
        r#"<path d="M8.3 10a.7.7 0 0 1-.626-1.079L11.4 3a.7.7 0 0 1 1.198-.043L16.3 8.9a.7.7 0 0 1-.572 1.1Z"/><rect x="3" y="14" width="7" height="7" rx="1"/><circle cx="17.5" cy="17.5" r="3.5"/>"#,
    ))
}

/// `share` – network, connections
#[inline]
pub const fn share() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "share",
        r#"<path d="M12 2v13"/><path d="m16 6-4-4-4 4"/><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/>"#,
    ))
}

/// `share-2` – network, connections
#[inline]
pub const fn share_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "share-2",
        r#"<circle cx="18" cy="5" r="3"/><circle cx="6" cy="12" r="3"/><circle cx="18" cy="19" r="3"/><line x1="8.59" x2="15.42" y1="13.51" y2="17.49"/><line x1="15.41" x2="8.59" y1="6.51" y2="10.49"/>"#,
    ))
}

/// `sheet` – spreadsheets, table, excel, csv, xls, xlsx
#[inline]
pub const fn sheet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sheet",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><line x1="3" x2="21" y1="9" y2="9"/><line x1="3" x2="21" y1="15" y2="15"/><line x1="9" x2="9" y1="9" y2="21"/><line x1="15" x2="15" y1="9" y2="21"/>"#,
    ))
}

/// `shell` – beach, sand, holiday, sea life, fossil, ammonite, biology, ocean
#[inline]
pub const fn shell() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shell",
        r#"<path d="M14 11a2 2 0 1 1-4 0 4 4 0 0 1 8 0 6 6 0 0 1-12 0 8 8 0 0 1 16 0 10 10 0 1 1-20 0 11.93 11.93 0 0 1 2.42-7.22 2 2 0 1 1 3.16 2.44"/>"#,
    ))
}

/// `shelving-unit` – ledge, rack, storage, inventory, furniture, sill, shelves, shelf
#[inline]
pub const fn shelving_unit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shelving-unit",
        r#"<path d="M12 12V9a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1v3"/><path d="M16 20v-3a1 1 0 0 0-1-1h-2a1 1 0 0 0-1 1v3"/><path d="M20 22V2"/><path d="M4 12h16"/><path d="M4 20h16"/><path d="M4 2v20"/><path d="M4 4h16"/>"#,
    ))
}

/// `shield` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/>"#,
    ))
}

/// `shield-ban` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_ban() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-ban",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m4.243 5.21 14.39 12.472"/>"#,
    ))
}

/// `shield-check` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-check",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>"#,
    ))
}

/// `shield-cog` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-cog",
        r#"<path d="m10.929 14.467-.383.924"/><path d="M10.929 8.923 10.546 8"/><path d="M13.225 8.923 13.608 8"/><path d="m13.607 15.391-.382-.924"/><path d="m14.849 10.547.923-.383"/><path d="m14.849 12.843.923.383"/><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9.305 10.547-.923-.383"/><path d="m9.305 12.843-.923.383"/><circle cx="12.077" cy="11.695" r="3"/>"#,
    ))
}

/// `shield-cog-corner` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_cog_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-cog-corner",
        r#"<path d="M11 22c-3.806-1.45-7-3.966-7-9V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1v4"/><path d="M14.923 16.547 14 16.164"/><path d="m14.923 18.843-.923.383"/><path d="M16.547 14.923 16.164 14"/><path d="m16.547 20.467-.383.924"/><path d="m18.843 14.923.383-.923"/><path d="m19.225 21.391-.382-.924"/><path d="m20.467 16.547.923-.383"/><path d="m20.467 18.843.923.383"/><circle cx="17.695" cy="17.695" r="3"/>"#,
    ))
}

/// `shield-ellipsis` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_ellipsis() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-ellipsis",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M8 12h.01"/><path d="M12 12h.01"/><path d="M16 12h.01"/>"#,
    ))
}

/// `shield-exclamation-point` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[doc(alias = "shield_alert")]
#[inline]
pub const fn shield_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-exclamation-point",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 8v4"/><path d="M12 16h.01"/>"#,
    ))
}

/// `shield-half` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_half() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-half",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 22V2"/>"#,
    ))
}

/// `shield-house` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_house() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-house",
        r#"<path d="M15 22a1 1 0 0 1-1-1v-4a1 1 0 0 1 .445-.832l3-2a1 1 0 0 1 1.11 0l3 2A1 1 0 0 1 22 17v4a1 1 0 0 1-1 1z"/><path d="M18 22v-3"/><path d="M20 10.418V6a1 1 0 0 0-1-1c-2 0-4.49-1.19-6.24-2.72a1.17 1.17 0 0 0-1.52 0C9.5 3.8 7 5 5 5a1 1 0 0 0-1 1v7c0 4.602 2.67 7.1 6.037 8.603"/>"#,
    ))
}

/// `shield-keyhole` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_keyhole() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-keyhole",
        r#"<path d="M12 13v3"/><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><circle cx="12" cy="11" r="2"/>"#,
    ))
}

/// `shield-lock` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-lock",
        r#"<path d="M20 9.807V6a1 1 0 0 0-1-1c-2 0-4.49-1.19-6.24-2.72a1.17 1.17 0 0 0-1.52 0C9.5 3.8 7 5 5 5a1 1 0 0 0-1 1v7c0 3.88 2.107 6.254 5 7.796"/><path d="M19 17v-2a2 2 0 0 0-4 0v2"/><rect x="13" y="17" width="8" height="5" rx="1"/>"#,
    ))
}

/// `shield-minus` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-minus",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M9 12h6"/>"#,
    ))
}

/// `shield-off` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-off",
        r#"<path d="m2 2 20 20"/><path d="M5 5a1 1 0 0 0-1 1v7c0 5 3.5 7.5 7.67 8.94a1 1 0 0 0 .67.01c2.35-.82 4.48-1.97 5.9-3.71"/><path d="M9.309 3.652A12.3 12.3 0 0 0 11.24 2.28a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1v7a10 10 0 0 1-.08 1.264"/>"#,
    ))
}

/// `shield-plus` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-plus",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M9 12h6"/><path d="M12 9v6"/>"#,
    ))
}

/// `shield-question-mark` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[doc(alias = "shield_question")]
#[inline]
pub const fn shield_question_mark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-question-mark",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M9 9.5a3 2.5 0 0 1 6 0c0 2-2 2-3 3.5"/><path d="M12 17h.01"/>"#,
    ))
}

/// `shield-user` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[inline]
pub const fn shield_user() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-user",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M6.376 18.91a6 6 0 0 1 11.249.003"/><circle cx="12" cy="11" r="4"/>"#,
    ))
}

/// `shield-x` – shield, privacy, safeguard, security, cybersecurity, secure, safety, protection
#[doc(alias = "shield_close")]
#[inline]
pub const fn shield_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shield-x",
        r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m14.5 9.5-5 5"/><path d="m9.5 9.5 5 5"/>"#,
    ))
}

/// `ship` – boat, knots, nautical mile, maritime, sailing, yacht, cruise, ocean liner
#[inline]
pub const fn ship() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ship",
        r#"<path d="M12 2v2"/><path d="M12 9.189V13"/><path d="M19 12V6a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v6"/><path d="M19.38 19A11.6 11.6 0 0 0 21 13l-8.188-3.639a2 2 0 0 0-1.624 0L3 13.001a11.6 11.6 0 0 0 2.81 7.76"/><path d="M2 20c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1s1.2 1 2.5 1c2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/>"#,
    ))
}

/// `ship-cargo` – boat, knots, nautical mile, maritime, sailing, yacht, cruise, ocean liner
#[inline]
pub const fn ship_cargo() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ship-cargo",
        r#"<path d="M12 15v-3"/><path d="M12 2v2"/><path d="M16.5 12V9a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1V5a1 1 0 0 0-1-1h-13a1 1 0 0 0-1 1v2a1 1 0 0 0 1 1h1a1 1 0 0 1 1 1v3"/><path d="M19.38 19c1.076-1.815 1.636-4.89 1.628-6.008a1 1 0 0 0-1-.992H3.984a1 1 0 0 0-1 .984c-.03 1.86.97 5.621 2.826 7.776"/><path d="M2 20c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1s1.2 1 2.5 1c2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/>"#,
    ))
}

/// `ship-wheel` – boat, knots, nautical mile, maritime, sailing, yacht, cruise, ocean liner
#[inline]
pub const fn ship_wheel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ship-wheel",
        r#"<circle cx="12" cy="12" r="8"/><path d="M12 2v7.5"/><path d="m19 5-5.23 5.23"/><path d="M22 12h-7.5"/><path d="m19 19-5.23-5.23"/><path d="M12 14.5V22"/><path d="M10.23 13.77 5 19"/><path d="M9.5 12H2"/><path d="M10.23 10.23 5 5"/><circle cx="12" cy="12" r="2.5"/>"#,
    ))
}

/// `shirt` – t-shirt, shopping, store, clothing, clothes
#[inline]
pub const fn shirt() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shirt",
        r#"<path d="M20.38 3.46 16 2a4 4 0 0 1-8 0L3.62 3.46a2 2 0 0 0-1.34 2.23l.58 3.47a1 1 0 0 0 .99.84H6v10c0 1.1.9 2 2 2h8a2 2 0 0 0 2-2V10h2.15a1 1 0 0 0 .99-.84l.58-3.47a2 2 0 0 0-1.34-2.23"/>"#,
    ))
}

/// `shopping-bag` – ecommerce, cart, purchase, store
#[inline]
pub const fn shopping_bag() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shopping-bag",
        r#"<path d="M16 10a4 4 0 0 1-8 0"/><path d="M3.103 6.034h17.794"/><path d="M3.4 5.467a2 2 0 0 0-.4 1.2V20a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6.667a2 2 0 0 0-.4-1.2l-2-2.667A2 2 0 0 0 17 2H7a2 2 0 0 0-1.6.8z"/>"#,
    ))
}

/// `shopping-basket` – cart, e-commerce, store, purchase, products, items, ingredients
#[inline]
pub const fn shopping_basket() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shopping-basket",
        r#"<path d="m15 11-1 9"/><path d="m19 11-4-7"/><path d="M2 11h20"/><path d="m3.5 11 1.6 7.4a2 2 0 0 0 2 1.6h9.8a2 2 0 0 0 2-1.6l1.7-7.4"/><path d="M4.5 15.5h15"/><path d="m5 11 4-7"/><path d="m9 11 1 9"/>"#,
    ))
}

/// `shopping-cart` – trolley, cart, basket, e-commerce, store, purchase, products, items
#[inline]
pub const fn shopping_cart() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shopping-cart",
        r#"<path d="m2.05 2.05 1.099-.028a1 1 0 0 1 1.008.815l2.69 14.347A1 1 0 0 0 7.83 18H18"/><path d="M4.563 5h16.435a1 1 0 0 1 .981 1.204l-1.026 6.226A2 2 0 0 1 18.962 14H6.25"/><circle cx="18" cy="20" r="2"/><circle cx="8" cy="20" r="2"/>"#,
    ))
}

/// `shopping-cart-minus` – trolley, cart, basket, e-commerce, store, purchase, products, items
#[inline]
pub const fn shopping_cart_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shopping-cart-minus",
        r#"<path d="M16 5h6"/><path d="m2.05 2.05 1.099-.028a1 1 0 0 1 1.008.815l2.69 14.347A1 1 0 0 0 7.83 18H18"/><path d="M4.564 5H12"/><path d="M6.25 14h12.712a2 2 0 0 0 1.991-1.57l.514-3.113"/><circle cx="18" cy="20" r="2"/><circle cx="8" cy="20" r="2"/>"#,
    ))
}

/// `shopping-cart-plus` – trolley, cart, basket, e-commerce, store, purchase, products, items
#[inline]
pub const fn shopping_cart_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shopping-cart-plus",
        r#"<path d="M16 5h6"/><path d="M19 2v6"/><path d="m2.05 2.05 1.099-.028a1 1 0 0 1 1.008.815l2.69 14.347A1 1 0 0 0 7.83 18H18"/><path d="M4.564 5H12"/><path d="M6.25 14h12.712a2 2 0 0 0 1.991-1.57l.172-1.041"/><circle cx="18" cy="20" r="2"/><circle cx="8" cy="20" r="2"/>"#,
    ))
}

/// `shovel` – dig, spade, treasure
#[inline]
pub const fn shovel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shovel",
        r#"<path d="M21.56 4.56a1.5 1.5 0 0 1 0 2.122l-.47.47a3 3 0 0 1-4.212-.03 3 3 0 0 1 0-4.243l.44-.44a1.5 1.5 0 0 1 2.121 0z"/><path d="M3 22a1 1 0 0 1-1-1v-3.586a1 1 0 0 1 .293-.707l3.355-3.355a1.205 1.205 0 0 1 1.704 0l3.296 3.296a1.205 1.205 0 0 1 0 1.704l-3.355 3.355a1 1 0 0 1-.707.293z"/><path d="m9 15 7.879-7.878"/>"#,
    ))
}

/// `shower-head` – shower, bath, bathroom, amenities, services
#[inline]
pub const fn shower_head() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shower-head",
        r#"<path d="m4 4 2.5 2.5"/><path d="M13.5 6.5a4.95 4.95 0 0 0-7 7"/><path d="M15 5 5 15"/><path d="M14 17v.01"/><path d="M10 16v.01"/><path d="M13 13v.01"/><path d="M16 10v.01"/><path d="M11 20v.01"/><path d="M17 14v.01"/><path d="M20 11v.01"/>"#,
    ))
}

/// `shredder` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn shredder() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shredder",
        r#"<path d="M4 13V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v5"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/><path d="M10 22v-5"/><path d="M14 19v-2"/><path d="M18 20v-3"/><path d="M2 13h20"/><path d="M6 20v-3"/>"#,
    ))
}

/// `shrimp` – seafood, shellfish, crustacean, prawn, scallop, whelk, arthropod, littleneck
#[inline]
pub const fn shrimp() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shrimp",
        r#"<path d="M10 2a3.28 3.28 0 0 0 3.227 1.798l6.17-.561A1 1 0 1 1 19.614 8H8.5a6.44 6.44 0 0 0-5.63 9.75A6.5 6.5 0 0 0 8.5 21c1.38 0 2-.5 2.5-1"/><path d="M10 8a8.5 8.5 0 0 0 0 8"/><path d="M11 22c-.5-.5-1.12-1-2.5-1a1 1 0 0 1 0-5H12a7 7 0 0 0 7-7V8"/><path d="M13 12h.01"/><path d="M8 16c-2 0-4.5-4-4-6"/>"#,
    ))
}

/// `shrimp-off` – seafood, shellfish, crustacean, prawn, scallop, whelk, arthropod, littleneck
#[inline]
pub const fn shrimp_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shrimp-off",
        r#"<path d="M10 2a3.28 3.28 0 0 0 3.227 1.798l6.17-.561A1 1 0 1 1 19.614 8H13.5"/><path d="M11 20c-.5.5-1.12 1-2.5 1a1 1 0 0 1 0-5H12a7 7 0 0 0 3.283-.817"/><path d="M11 22c-.5-.5-1.12-1-2.5-1a6.5 6.5 0 0 1-5.63-3.25 6.44 6.44 0 0 1 5.236-9.744"/><path d="M18.04 12.54A7 7 0 0 0 19 9V8"/><path d="m2 2 20 20"/><path d="M8 16c-2 0-4.5-4-4-6"/><path d="M9.43 9.33A8.5 8.5 0 0 0 10 16"/>"#,
    ))
}

/// `shrink` – collapse, fold, scale, fullscreen
#[inline]
pub const fn shrink() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shrink",
        r#"<path d="m15 15 6 6m-6-6v4.8m0-4.8h4.8"/><path d="M9 19.8V15m0 0H4.2M9 15l-6 6"/><path d="M15 4.2V9m0 0h4.8M15 9l6-6"/><path d="M9 4.2V9m0 0H4.2M9 9 3 3"/>"#,
    ))
}

/// `shrub` – forest, undergrowth, park, nature
#[inline]
pub const fn shrub() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shrub",
        r#"<path d="M12 22v-5.172a2 2 0 0 0-.586-1.414L9.5 13.5"/><path d="M14.5 14.5 12 17"/><path d="M17 8.8A6 6 0 0 1 13.8 20H10A6.5 6.5 0 0 1 7 8a5 5 0 0 1 10 0z"/>"#,
    ))
}

/// `shuffle` – music, random, reorder
#[inline]
pub const fn shuffle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shuffle",
        r#"<path d="m18 14 4 4-4 4"/><path d="m18 2 4 4-4 4"/><path d="M2 18h1.973a4 4 0 0 0 3.3-1.7l5.454-8.6a4 4 0 0 1 3.3-1.7H22"/><path d="M2 6h1.972a4 4 0 0 1 3.6 2.2"/><path d="M22 18h-6.041a4 4 0 0 1-3.3-1.8l-.359-.45"/>"#,
    ))
}

/// `shuttlecock` – badminton, birdie, feather, racket, racquet, net, sports, equipment
#[inline]
pub const fn shuttlecock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "shuttlecock",
        r#"<path d="m12 18-6-6-2.796 2.796a1 1 0 0 0 6 6z"/><path d="m19 10 2.316.772a1 1 0 0 1 .684.949v2.535a1 1 0 0 1-.713.958L12 18"/><path d="m3.204 14.796 6 6"/><path d="m6 12 2.786-9.287A1 1 0 0 1 9.744 2h2.535a1 1 0 0 1 .949.684L14 5"/><path d="m8 14 6-9h4a1 1 0 0 1 1 1v4l-9 6"/>"#,
    ))
}

/// `sigma` – alphabet, character, text, font, typography, sum, calculate, formula
#[inline]
pub const fn sigma() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sigma",
        r#"<path d="M18 7V5a1 1 0 0 0-1-1H6.5a.5.5 0 0 0-.4.8l4.5 6a2 2 0 0 1 0 2.4l-4.5 6a.5.5 0 0 0 .4.8H17a1 1 0 0 0 1-1v-2"/>"#,
    ))
}

/// `signal` – connection, wireless, gsm, phone, 2g, 3g, 4g, 5g
#[inline]
pub const fn signal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "signal",
        r#"<path d="M2 20h.01"/><path d="M7 20v-4"/><path d="M12 20v-8"/><path d="M17 20V8"/><path d="M22 4v16"/>"#,
    ))
}

/// `signal-high` – connection, wireless, gsm, phone, 2g, 3g, 4g, 5g
#[inline]
pub const fn signal_high() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "signal-high",
        r#"<path d="M2 20h.01"/><path d="M7 20v-4"/><path d="M12 20v-8"/><path d="M17 20V8"/>"#,
    ))
}

/// `signal-low` – connection, wireless, gsm, phone, 2g, 3g, 4g, 5g
#[inline]
pub const fn signal_low() -> Icon {
    Icon::Svg(SvgIcon::lucide("signal-low", r#"<path d="M2 20h.01"/><path d="M7 20v-4"/>"#))
}

/// `signal-medium` – connection, wireless, gsm, phone, 2g, 3g, 4g, 5g
#[inline]
pub const fn signal_medium() -> Icon {
    Icon::Svg(SvgIcon::lucide("signal-medium", r#"<path d="M2 20h.01"/><path d="M7 20v-4"/><path d="M12 20v-8"/>"#))
}

/// `signal-zero` – connection, wireless, gsm, phone, 2g, 3g, 4g, 5g
#[inline]
pub const fn signal_zero() -> Icon {
    Icon::Svg(SvgIcon::lucide("signal-zero", r#"<path d="M2 20h.01"/>"#))
}

/// `signature` – text, format, input, contract, autograph, handwriting, sign, cursive
#[inline]
pub const fn signature() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "signature",
        r#"<path d="m21 17-2.156-1.868A.5.5 0 0 0 18 15.5v.5a1 1 0 0 1-1 1h-2a1 1 0 0 1-1-1c0-2.545-3.991-3.97-8.5-4a1 1 0 0 0 0 5c4.153 0 4.745-11.295 5.708-13.5a2.5 2.5 0 1 1 3.31 3.284"/><path d="M3 21h18"/>"#,
    ))
}

/// `signpost` – navigation, direction, arrow, wayfinding, guide, location, pointer, route
#[inline]
pub const fn signpost() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "signpost",
        r#"<path d="M12 13v8"/><path d="M12 3v3"/><path d="M2.354 10.354a1.207 1.207 0 0 1 0-1.708l2.06-2.06A2 2 0 0 1 5.828 6h12.344a2 2 0 0 1 1.414.586l2.06 2.06a1.207 1.207 0 0 1 0 1.708l-2.06 2.06a2 2 0 0 1-1.414.586H5.828a2 2 0 0 1-1.414-.586z"/>"#,
    ))
}

/// `signpost-big` – navigation, direction, arrow, wayfinding, guide, location, pointer, route
#[inline]
pub const fn signpost_big() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "signpost-big",
        r#"<path d="M10 9H4L2 7l2-2h6"/><path d="M14 5h6l2 2-2 2h-6"/><path d="M10 22V4a2 2 0 1 1 4 0v18"/><path d="M8 22h8"/>"#,
    ))
}

/// `siren` – police, ambulance, emergency, security, alert, alarm, light
#[inline]
pub const fn siren() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "siren",
        r#"<path d="M7 18v-6a5 5 0 1 1 10 0v6"/><path d="M5 21a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-1a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2z"/><path d="M21 12h1"/><path d="M18.5 4.5 18 5"/><path d="M2 12h1"/><path d="M12 2v1"/><path d="m4.929 4.929.707.707"/><path d="M12 12v6"/>"#,
    ))
}

/// `siren-off` – police, ambulance, emergency, security, alert, alarm, light, off
#[inline]
pub const fn siren_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "siren-off",
        r#"<path d="M12 12v6"/><path d="M12 2v1"/><path d="M12.707 7.05a5 5 0 0 1 4.243 4.243"/><path d="M17 17v1H7a2 2 0 0 0-2 2v1a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-1a2 2 0 0 0-2-2"/><path d="M18.5 4.5 18 5"/><path d="M2 12h1"/><path d="m2 2 20 20"/><path d="M21 12h1"/><path d="M7 18v-6a5 5 0 0 1 1.464-3.536"/>"#,
    ))
}

/// `sixteenth-notes` – audio, music, sound, notes, semiquavers
#[doc(alias = "music_4")]
#[inline]
pub const fn sixteenth_notes() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sixteenth-notes",
        r#"<path d="M21 16V3a1 1 0 0 0-1.28-.96l-10 2.917a1 1 0 0 0-.72.96V19"/><path d="M21 6 9 9.5"/><circle cx="18" cy="16" r="3"/><circle cx="6" cy="19" r="3"/>"#,
    ))
}

/// `skip-back` – arrow, previous, music
#[inline]
pub const fn skip_back() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "skip-back",
        r#"<path d="M17.971 4.285A2 2 0 0 1 21 6v12a2 2 0 0 1-3.029 1.715l-9.997-5.998a2 2 0 0 1-.003-3.432z"/><path d="M3 20V4"/>"#,
    ))
}

/// `skip-forward` – arrow, skip, next, music
#[inline]
pub const fn skip_forward() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "skip-forward",
        r#"<path d="M21 4v16"/><path d="M6.029 4.285A2 2 0 0 0 3 6v12a2 2 0 0 0 3.029 1.715l9.997-5.998a2 2 0 0 0 .003-3.432z"/>"#,
    ))
}

/// `skull` – death, danger, bone
#[inline]
pub const fn skull() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "skull",
        r#"<path d="m12.5 17-.5-1-.5 1z"/><path d="M15 22a1 1 0 0 0 1-1v-1a2 2 0 0 0 1.56-3.25 8 8 0 1 0-11.12 0A2 2 0 0 0 8 20v1a1 1 0 0 0 1 1z"/><circle cx="15" cy="12" r="1"/><circle cx="9" cy="12" r="1"/>"#,
    ))
}

/// `slash` – divide, division, or, /
#[inline]
pub const fn slash() -> Icon {
    Icon::Svg(SvgIcon::lucide("slash", r#"<path d="M22 2 2 22"/>"#))
}

/// `slice` – cutter, scalpel, knife
#[inline]
pub const fn slice() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "slice",
        r#"<path d="M11 16.586V19a1 1 0 0 1-1 1H2L18.37 3.63a1 1 0 1 1 3 3l-9.663 9.663a1 1 0 0 1-1.414 0L8 14"/>"#,
    ))
}

/// `sliders-horizontal` – settings, filters, controls
#[inline]
pub const fn sliders_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sliders-horizontal",
        r#"<path d="M10 5H3"/><path d="M12 19H3"/><path d="M14 3v4"/><path d="M16 17v4"/><path d="M21 12h-9"/><path d="M21 19h-5"/><path d="M21 5h-7"/><path d="M8 10v4"/><path d="M8 12H3"/>"#,
    ))
}

/// `sliders-vertical` – settings, controls
#[doc(alias = "sliders")]
#[inline]
pub const fn sliders_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sliders-vertical",
        r#"<path d="M10 8h4"/><path d="M12 21v-9"/><path d="M12 8V3"/><path d="M17 16h4"/><path d="M19 12V3"/><path d="M19 21v-5"/><path d="M3 14h4"/><path d="M5 10V3"/><path d="M5 21v-7"/>"#,
    ))
}

/// `smartphone` – phone, cellphone, device, mobile, screen, display, touchscreen, portable
#[inline]
pub const fn smartphone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "smartphone",
        r#"<rect x="6" y="2" width="12" height="20" rx="2" ry="2"/><path d="M12 18h.01"/>"#,
    ))
}

/// `smartphone-charging` – phone, cellphone, device, mobile, screen, display, touchscreen, portable
#[inline]
pub const fn smartphone_charging() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "smartphone-charging",
        r#"<path d="M12.667 8 10 12h4l-2.667 4"/><rect x="6" y="2" width="12" height="20" rx="2" ry="2"/>"#,
    ))
}

/// `smartphone-nfc` – phone, cellphone, device, mobile, screen, display, touchscreen, portable
#[inline]
pub const fn smartphone_nfc() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "smartphone-nfc",
        r#"<rect width="7" height="12" x="2" y="6" rx="2"/><path d="M13 8.32a7.43 7.43 0 0 1 0 7.36"/><path d="M16.46 6.21a11.76 11.76 0 0 1 0 11.58"/><path d="M19.91 4.1a15.91 15.91 0 0 1 .01 15.8"/>"#,
    ))
}

/// `smartphone-user-round` – phone, cellphone, device, mobile, screen, display, touchscreen, portable
#[inline]
pub const fn smartphone_user_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "smartphone-user-round",
        r#"<path d="M10 18h.01"/><path d="M21 22a4 4 0 0 0-8 0"/><path d="M9 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v4"/><circle cx="17" cy="15" r="3"/>"#,
    ))
}

/// `snail` – animal, insect, slow, speed, delicacy, spiral
#[inline]
pub const fn snail() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "snail",
        r#"<path d="M2 13a6 6 0 1 0 12 0 4 4 0 1 0-8 0 2 2 0 0 0 4 0"/><circle cx="10" cy="13" r="8"/><path d="M2 21h12c4.4 0 8-3.6 8-8V7a2 2 0 1 0-4 0v6"/><path d="m18 3 1.1 2.2"/><path d="m22 3-1.1 2.2"/>"#,
    ))
}

/// `snowflake` – cold, weather, freeze, snow, winter
#[inline]
pub const fn snowflake() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "snowflake",
        r#"<path d="m10 20-1.25-2.5L6 18"/><path d="M10 4 8.75 6.5 6 6"/><path d="m14 20 1.25-2.5L18 18"/><path d="m14 4 1.25 2.5L18 6"/><path d="m17 21-3-6h-4"/><path d="m17 3-3 6 1.5 3"/><path d="M2 12h6.5L10 9"/><path d="m20 10-1.5 2 1.5 2"/><path d="M22 12h-6.5L14 15"/><path d="m4 10 1.5 2L4 14"/><path d="m7 21 3-6-1.5-3"/><path d="m7 3 3 6h4"/>"#,
    ))
}

/// `soap-dispenser-droplet` – wash, bath, water, liquid, fluid, wet, moisture, damp
#[inline]
pub const fn soap_dispenser_droplet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "soap-dispenser-droplet",
        r#"<path d="M10.5 2v4"/><path d="M14 2H7a2 2 0 0 0-2 2"/><path d="M19.29 14.76A6.67 6.67 0 0 1 17 11a6.6 6.6 0 0 1-2.29 3.76c-1.15.92-1.71 2.04-1.71 3.19 0 2.22 1.8 4.05 4 4.05s4-1.83 4-4.05c0-1.16-.57-2.26-1.71-3.19"/><path d="M9.607 21H6a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2h7V7a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1v3"/>"#,
    ))
}

/// `sofa` – armchair, furniture, leisure, lounge, loveseat, couch
#[inline]
pub const fn sofa() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sofa",
        r#"<path d="M20 9V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v3"/><path d="M2 16a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-5a2 2 0 0 0-4 0v1.5a.5.5 0 0 1-.5.5h-11a.5.5 0 0 1-.5-.5V11a2 2 0 0 0-4 0z"/><path d="M4 18v2"/><path d="M20 18v2"/><path d="M12 4v9"/>"#,
    ))
}

/// `solar-panel` – solar panel, solar, panel, sun, energy, electricity, light
#[inline]
pub const fn solar_panel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "solar-panel",
        r#"<path d="M11 2h2"/><path d="m14.28 14-4.56 8"/><path d="m21 22-1.558-4H4.558"/><path d="M3 10v2"/><path d="M6.245 15.04A2 2 0 0 1 8 14h12a1 1 0 0 1 .864 1.505l-3.11 5.457A2 2 0 0 1 16 22H4a1 1 0 0 1-.863-1.506z"/><path d="M7 2a4 4 0 0 1-4 4"/><path d="m8.66 7.66 1.41 1.41"/>"#,
    ))
}

/// `soup` – food, dish, restaurant, course, meal, bowl, starter
#[inline]
pub const fn soup() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "soup",
        r#"<path d="M11.248 3c.273.1.808.53.747 1.36-.05.83-.938 1.2-.989 2.02-.06.78.333 1.24.727 1.62"/><path d="M16.252 3c.268.1.794.53.745 1.36-.06.83-.923 1.2-.993 2.02-.05.78.338 1.24.725 1.62"/><path d="M19.5 12 22 6"/><path d="M4 12a1 1 0 0 0-.99 1.133A9 9 0 0 0 12 21a9 9 0 0 0 8.99-7.867A1 1 0 0 0 20 12z"/><path d="M6.252 3c.268.1.794.53.745 1.36-.06.83-.923 1.2-.993 2.02-.05.78.338 1.24.735 1.62"/><path d="M7 21h10"/>"#,
    ))
}

/// `space` – text, selection, letters, characters, font, typography
#[inline]
pub const fn space() -> Icon {
    Icon::Svg(SvgIcon::lucide("space", r#"<path d="M22 17v1c0 .5-.5 1-1 1H3c-.5 0-1-.5-1-1v-1"/>"#))
}

/// `spade` – shape, suit, playing, cards
#[inline]
pub const fn spade() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "spade",
        r#"<path d="M12 18v4"/><path d="M2 14.499a5.5 5.5 0 0 0 9.591 3.675.6.6 0 0 1 .818.001A5.5 5.5 0 0 0 22 14.5c0-2.29-1.5-4-3-5.5l-5.492-5.312a2 2 0 0 0-3-.02L5 8.999c-1.5 1.5-3 3.2-3 5.5"/>"#,
    ))
}

/// `sparkle` – sparkle, magic, ai, stars, glitter, shimmer, twinkle, shine
#[inline]
pub const fn sparkle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sparkle",
        r#"<path d="M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z"/>"#,
    ))
}

/// `sparkles` – sparkle, magic, ai, stars, glitter, shimmer, twinkle, shine
#[doc(alias = "stars")]
#[inline]
pub const fn sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sparkles",
        r#"<path d="M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z"/><path d="M20 2v4"/><path d="M22 4h-4"/><circle cx="4" cy="20" r="2"/>"#,
    ))
}

/// `speaker` – sound, audio, music, tweeter, subwoofer, bass, production, producer
#[inline]
pub const fn speaker() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "speaker",
        r#"<rect width="16" height="20" x="4" y="2" rx="2"/><path d="M12 6h.01"/><circle cx="12" cy="14" r="4"/><path d="M12 14h.01"/>"#,
    ))
}

/// `speech` – disability, disabled, dda, human, accessibility, people, sound
#[inline]
pub const fn speech() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "speech",
        r#"<path d="M8.8 20v-4.1l1.9.2a2.3 2.3 0 0 0 2.164-2.1V8.3A5.37 5.37 0 0 0 2 8.25c0 2.8.656 3.054 1 4.55a5.8 5.8 0 0 1 .029 2.758L2 20"/><path d="M19.8 17.8a7.5 7.5 0 0 0 .003-10.603"/><path d="M17 15a3.5 3.5 0 0 0-.025-4.975"/>"#,
    ))
}

/// `spell-check` – alphabet, character, text, font, typography, checkmark, done, completed
#[inline]
pub const fn spell_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "spell-check",
        r#"<path d="m20 15-5.5 5.5L12 18"/><path d="m4 16 6-12 5.115 10.23"/><path d="M6 12h8"/>"#,
    ))
}

/// `spell-check-2` – alphabet, character, text, font, typography, checkmark, done, completed
#[inline]
pub const fn spell_check_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "spell-check-2",
        r#"<path d="m6 16 6-12 6 12"/><path d="M8 12h8"/><path d="M4 21c1.1 0 1.1-1 2.3-1s1.1 1 2.3 1c1.1 0 1.1-1 2.3-1 1.1 0 1.1 1 2.3 1 1.1 0 1.1-1 2.3-1 1.1 0 1.1 1 2.3 1 1.1 0 1.1-1 2.3-1"/>"#,
    ))
}

/// `spline` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn spline() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "spline",
        r#"<circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><path d="M5 17A12 12 0 0 1 17 5"/>"#,
    ))
}

/// `spline-pointer` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn spline_pointer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "spline-pointer",
        r#"<path d="M12.034 12.681a.498.498 0 0 1 .647-.647l9 3.5a.5.5 0 0 1-.033.943l-3.444 1.068a1 1 0 0 0-.66.66l-1.067 3.443a.5.5 0 0 1-.943.033z"/><path d="M5 17A12 12 0 0 1 17 5"/><circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/>"#,
    ))
}

/// `split` – break, disband, divide, separate, branch, disunite
#[inline]
pub const fn split() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "split",
        r#"<path d="M16 3h5v5"/><path d="M8 3H3v5"/><path d="M12 22v-8.3a4 4 0 0 0-1.172-2.872L3 3"/><path d="m15 9 6-6"/>"#,
    ))
}

/// `spool` – bobbin, spindle, yarn, thread, string, sewing, needlework
#[inline]
pub const fn spool() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "spool",
        r#"<path d="M17 13.44 4.442 17.082A2 2 0 0 0 4.982 21H19a2 2 0 0 0 .558-3.921l-1.115-.32A2 2 0 0 1 17 14.837V7.66"/><path d="m7 10.56 12.558-3.642A2 2 0 0 0 19.018 3H5a2 2 0 0 0-.558 3.921l1.115.32A2 2 0 0 1 7 9.163v7.178"/>"#,
    ))
}

/// `sport-shoe` – footwear, sports, running, athletic, shoe, sneaker, training, exercise
#[inline]
pub const fn sport_shoe() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sport-shoe",
        r#"<path d="m15 10.42 4.8-5.07"/><path d="M19 18h3"/><path d="M9.5 22 21.414 9.415A2 2 0 0 0 21.2 6.4l-5.61-4.208A1 1 0 0 0 14 3v2a2 2 0 0 1-1.394 1.906L8.677 8.053A1 1 0 0 0 8 9c-.155 6.393-2.082 9-4 9a2 2 0 0 0 0 4h14"/>"#,
    ))
}

/// `spotlight` – winner, soapbox, stage, entertainment, drama, podium, actor, actress
#[inline]
pub const fn spotlight() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "spotlight",
        r#"<path d="M15.295 19.562 16 22"/><path d="m17 16 3.758 2.098"/><path d="m19 12.5 3.026-.598"/><path d="M7.61 6.3a3 3 0 0 0-3.92 1.3l-1.38 2.79a3 3 0 0 0 1.3 3.91l6.89 3.597a1 1 0 0 0 1.342-.447l3.106-6.211a1 1 0 0 0-.447-1.341z"/><path d="M8 9V2"/>"#,
    ))
}

/// `spray-can` – paint, color, graffiti, decoration, aerosol, deodorant, shaving foam, air freshener
#[inline]
pub const fn spray_can() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "spray-can",
        r#"<path d="m12 19 8-3"/><path d="M14 6h-2"/><path d="M18 8.172V5a1 1 0 0 0-1-1h-2a1 1 0 0 0-1 1v3.172"/><path d="m20 11-8 3"/><path d="M20 20a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-9a3 3 0 0 1 3-3h2a3 3 0 0 1 3 3z"/><path d="M4 10h.01"/><path d="M4 2h.01"/><path d="M4 6h.01"/><path d="M8 4h.01"/><path d="M8 8h.01"/>"#,
    ))
}

/// `sprout` – eco, green, growth, leaf, nature, plant, seed, spring
#[inline]
pub const fn sprout() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sprout",
        r#"<path d="M14 9.536V7a4 4 0 0 1 4-4h1.5a.5.5 0 0 1 .5.5V5a4 4 0 0 1-4 4 4 4 0 0 0-4 4c0 2 1 3 1 5a5 5 0 0 1-1 3"/><path d="M4 9a5 5 0 0 1 8 4 5 5 0 0 1-8-4"/><path d="M5 21h14"/>"#,
    ))
}

/// `square` – stop, playback, music, audio, video, rectangle, aspect ratio, 1:1
#[inline]
pub const fn square() -> Icon {
    Icon::Svg(SvgIcon::lucide("square", r#"<rect width="18" height="18" x="3" y="3" rx="2"/>"#))
}

/// `square-activity` – pulse, action, motion, movement, exercise, fitness, healthcare, heart rate monitor
#[doc(alias = "activity_square")]
#[inline]
pub const fn square_activity() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-activity",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M17 12h-2l-2 5-2-10-2 5H7"/>"#,
    ))
}

/// `square-arrow-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[doc(alias = "arrow_down_square")]
#[inline]
pub const fn square_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M12 8v8"/><path d="m8 12 4 4 4-4"/>"#,
    ))
}

/// `square-arrow-down-enter` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn square_arrow_down_enter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down-enter",
        r#"<path d="M12 3v10"/><path d="M16 3h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3"/><path d="m8 9 4 4 4-4"/>"#,
    ))
}

/// `square-arrow-down-exit` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn square_arrow_down_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down-exit",
        r#"<path d="M12 11v10"/><path d="M17.67 21H19a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h1.33"/><path d="m8 17 4 4 4-4"/>"#,
    ))
}

/// `square-arrow-down-left` – direction, movement, diagonal, southwest, south-west, south west, sign, keyboard
#[doc(alias = "arrow_down_left_square")]
#[inline]
pub const fn square_arrow_down_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down-left",
        r#"<path d="M15 15H9l6-6"/><path d="M9 15V9"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-arrow-down-left-enter` – direction, movement, diagonal, southwest, south-west, south west, in, inside
#[inline]
pub const fn square_arrow_down_left_enter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down-left-enter",
        r#"<path d="M11 7v6h6"/><path d="m20 4-9 9"/><path d="M21 8.67V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h10.33"/>"#,
    ))
}

/// `square-arrow-down-left-exit` – direction, movement, diagonal, southwest, south-west, south west, out, outside
#[doc(alias = "arrow_down_left_from_square")]
#[doc(alias = "square_arrow_out_down_left")]
#[inline]
pub const fn square_arrow_down_left_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down-left-exit",
        r#"<path d="M13 21h6a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v6"/><path d="m3 21 9-9"/><path d="M9 21H3v-6"/>"#,
    ))
}

/// `square-arrow-down-right` – direction, movement, diagonal, southeast, south-east, south east, sign, keyboard
#[doc(alias = "arrow_down_right_square")]
#[inline]
pub const fn square_arrow_down_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down-right",
        r#"<path d="M15 15 9 9"/><path d="M9 15h6V9"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-arrow-down-right-enter` – direction, movement, diagonal, southeast, south-east, south east, in, inside
#[inline]
pub const fn square_arrow_down_right_enter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down-right-enter",
        r#"<path d="M13 7v6H7"/><path d="m4 4 9 9"/><path d="M8.67 3H19a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8.67"/>"#,
    ))
}

/// `square-arrow-down-right-exit` – direction, movement, diagonal, southeast, south-east, south east, out, outside
#[doc(alias = "arrow_down_right_from_square")]
#[doc(alias = "square_arrow_out_down_right")]
#[inline]
pub const fn square_arrow_down_right_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-down-right-exit",
        r#"<path d="M21 11V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h6"/><path d="m21 21-9-9"/><path d="M21 15v6h-6"/>"#,
    ))
}

/// `square-arrow-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[doc(alias = "arrow_left_square")]
#[inline]
pub const fn square_arrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-left",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m12 8-4 4 4 4"/><path d="M16 12H8"/>"#,
    ))
}

/// `square-arrow-left-enter` – direction, movement, horizontal, leftward, leftwards, west, in, inside
#[inline]
pub const fn square_arrow_left_enter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-left-enter",
        r#"<path d="m15 8-4 4 4 4"/><path d="M21 12H11"/><path d="M21 16v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v3"/>"#,
    ))
}

/// `square-arrow-left-exit` – direction, movement, horizontal, leftward, leftwards, west, out, outside
#[inline]
pub const fn square_arrow_left_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-left-exit",
        r#"<path d="M13 12H3"/><path d="M3 17.67V19a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v1.33"/><path d="m7 8-4 4 4 4"/>"#,
    ))
}

/// `square-arrow-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[doc(alias = "arrow_right_square")]
#[inline]
pub const fn square_arrow_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-right",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M8 12h8"/><path d="m12 16 4-4-4-4"/>"#,
    ))
}

/// `square-arrow-right-enter` – direction, movement, horizontal, rightward, rightwards, east, in, inside
#[inline]
pub const fn square_arrow_right_enter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-right-enter",
        r#"<path d="M3 12h10"/><path d="M3 8V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3"/><path d="m9 16 4-4-4-4"/>"#,
    ))
}

/// `square-arrow-right-exit` – direction, movement, horizontal, rightward, rightwards, east, out, outside
#[inline]
pub const fn square_arrow_right_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-right-exit",
        r#"<path d="M11 12h10"/><path d="m17 16 4-4-4-4"/><path d="M21 6.33V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-1.33"/>"#,
    ))
}

/// `square-arrow-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[doc(alias = "arrow_up_square")]
#[inline]
pub const fn square_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m16 12-4-4-4 4"/><path d="M12 16V8"/>"#,
    ))
}

/// `square-arrow-up-enter` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn square_arrow_up_enter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up-enter",
        r#"<path d="M12 21V11"/><path d="m16 15-4-4-4 4"/><path d="M8 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-3"/>"#,
    ))
}

/// `square-arrow-up-exit` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn square_arrow_up_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up-exit",
        r#"<path d="M12 13V3"/><path d="m16 7-4-4-4 4"/><path d="M6.33 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2h-1.33"/>"#,
    ))
}

/// `square-arrow-up-left` – direction, movement, diagonal, northwest, north-west, north west, sign, keyboard
#[doc(alias = "arrow_up_left_square")]
#[inline]
pub const fn square_arrow_up_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up-left",
        r#"<path d="M15 15 9 9"/><path d="M9 15V9h6"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-arrow-up-left-enter` – direction, movement, diagonal, northwest, north-west, north west, in, inside
#[inline]
pub const fn square_arrow_up_left_enter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up-left-enter",
        r#"<path d="M15.33 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v10.33"/><path d="M17 11h-6v6"/><path d="m20 20-9-9"/>"#,
    ))
}

/// `square-arrow-up-left-exit` – direction, movement, diagonal, northwest, north-west, north west, out, outside
#[doc(alias = "arrow_up_left_from_square")]
#[doc(alias = "square_arrow_out_up_left")]
#[inline]
pub const fn square_arrow_up_left_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up-left-exit",
        r#"<path d="M13 3h6a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-6"/><path d="m3 3 9 9"/><path d="M3 9V3h6"/>"#,
    ))
}

/// `square-arrow-up-right` – direction, movement, diagonal, northeast, north-east, north east, sign, keyboard
#[doc(alias = "arrow_up_right_square")]
#[inline]
pub const fn square_arrow_up_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up-right",
        r#"<path d="M15 15V9H9"/><path d="m9 15 6-6"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-arrow-up-right-enter` – direction, movement, diagonal, northeast, north-east, north east, in, inside
#[inline]
pub const fn square_arrow_up_right_enter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up-right-enter",
        r#"<path d="M13 17v-6H7"/><path d="M3 15.33V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H8.67"/><path d="m4 20 9-9"/>"#,
    ))
}

/// `square-arrow-up-right-exit` – direction, movement, diagonal, northeast, north-east, north east, out, outside
#[doc(alias = "arrow_up_right_from_square")]
#[doc(alias = "square_arrow_out_up_right")]
#[inline]
pub const fn square_arrow_up_right_exit() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-arrow-up-right-exit",
        r#"<path d="M21 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h6"/><path d="m21 3-9 9"/><path d="M15 3h6v6"/>"#,
    ))
}

/// `square-asterisk` – password, secret, access, key, multiply, multiplication, glob pattern, wildcard
#[doc(alias = "asterisk_square")]
#[inline]
pub const fn square_asterisk() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-asterisk",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M12 8v8"/><path d="m8.5 14 7-4"/><path d="m8.5 10 7 4"/>"#,
    ))
}

/// `square-axis-dashed-horizontal` – dashed, dotted, broken line, reflect, flip, mirror, alignment, centerline
#[doc(alias = "flip_vertical")]
#[doc(alias = "square_centerline_dashed_vertical")]
#[inline]
pub const fn square_axis_dashed_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-axis-dashed-horizontal",
        r#"<path d="M10 12H8"/><path d="M16 12h-2"/><path d="M21 16v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3"/><path d="M21 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v3"/><path d="M22 12h-2"/><path d="M4 12H2"/>"#,
    ))
}

/// `square-axis-dashed-vertical` – dashed, dotted, broken line, reflect, flip, mirror, alignment, centerline
#[doc(alias = "flip_horizontal")]
#[doc(alias = "square_centerline_dashed_horizontal")]
#[inline]
pub const fn square_axis_dashed_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-axis-dashed-vertical",
        r#"<path d="M12 14v2"/><path d="M12 20v2"/><path d="M12 2v2"/><path d="M12 8v2"/><path d="M16 3h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-3"/><path d="M8 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3"/>"#,
    ))
}

/// `square-axis-horizontal` – reflect, flip, mirror, alignment, centerline, split, divide
#[doc(alias = "split_square_vertical")]
#[doc(alias = "square_split_vertical")]
#[inline]
pub const fn square_axis_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-axis-horizontal",
        r#"<path d="M21 16v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3"/><path d="M21 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v3"/><path d="M22 12H2"/>"#,
    ))
}

/// `square-axis-vertical` – reflect, flip, mirror, alignment, centerline, split, divide
#[doc(alias = "split_square_horizontal")]
#[doc(alias = "square_split_horizontal")]
#[inline]
pub const fn square_axis_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-axis-vertical",
        r#"<path d="M12 2v20"/><path d="M16 3h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-3"/><path d="M8 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3"/>"#,
    ))
}

/// `square-bookmark` – photo, book
#[doc(alias = "album")]
#[inline]
pub const fn square_bookmark() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-bookmark",
        r#"<path d="M11 3v7.751a.25.25 0 0 0 .407.195l2.28-1.834a.5.5 0 0 1 .627 0l2.28 1.834a.25.25 0 0 0 .406-.195V3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-bottom-dashed-scissors` – dashed, dotted, broken line, cut, snippet, chop, stationery, crafts
#[doc(alias = "scissors_square_dashed_bottom")]
#[inline]
pub const fn square_bottom_dashed_scissors() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-bottom-dashed-scissors",
        r#"<path d="M14 21h1"/><path d="m17 17-2.18-2.18"/><path d="M5 21a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2"/><path d="M9 21h1"/><path d="M9.56 14.44 17 7"/><path d="M9.56 9.56 12 12"/><circle cx="8.5" cy="15.5" r="1.5"/><circle cx="8.5" cy="8.5" r="1.5"/>"#,
    ))
}

/// `square-chart-gantt` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[doc(alias = "gantt_chart_square")]
#[doc(alias = "square_gantt_chart")]
#[inline]
pub const fn square_chart_gantt() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chart-gantt",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 8h7"/><path d="M8 12h6"/><path d="M11 16h5"/>"#,
    ))
}

/// `square-check` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[doc(alias = "check_square_2")]
#[inline]
pub const fn square_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-check",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m16 9-5.5 5.5L8 12"/>"#,
    ))
}

/// `square-check-big` – checkmark, done, completed, finished, successful, confirmed, verified, validated
#[doc(alias = "check_square")]
#[inline]
pub const fn square_check_big() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-check-big",
        r#"<path d="M21 10.656V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h12.344"/><path d="m9 11 3 3L22 4"/>"#,
    ))
}

/// `square-chevron-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[doc(alias = "chevron_down_square")]
#[inline]
pub const fn square_chevron_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chevron-down",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m16 10-4 4-4-4"/>"#,
    ))
}

/// `square-chevron-left` – direction, movement, horizontal, leftward, leftwards, west, navigation, preceding
#[doc(alias = "chevron_left_square")]
#[inline]
pub const fn square_chevron_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chevron-left",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m14 16-4-4 4-4"/>"#,
    ))
}

/// `square-chevron-right` – direction, movement, horizontal, rightward, rightwards, east, navigation, following
#[doc(alias = "chevron_right_square")]
#[inline]
pub const fn square_chevron_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chevron-right",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m10 8 4 4-4 4"/>"#,
    ))
}

/// `square-chevron-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[doc(alias = "chevron_up_square")]
#[inline]
pub const fn square_chevron_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chevron-up",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m8 14 4-4 4 4"/>"#,
    ))
}

/// `square-chevrons-down` – bottom, descend, page, page down, scroll, jump, south, caret
#[inline]
pub const fn square_chevrons_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chevrons-down",
        r#"<path d="m9 14 3 3 3-3"/><path d="m9 8 3 3 3-3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-chevrons-left` – previous, back, rewind, backward, first, beginning, start, west
#[inline]
pub const fn square_chevrons_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chevrons-left",
        r#"<path d="m10 9-3 3 3 3"/><path d="m16 9-3 3 3 3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-chevrons-right` – next, forward, skip, fast forward, last, end, east, music
#[inline]
pub const fn square_chevrons_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chevrons-right",
        r#"<path d="m14 15 3-3-3-3"/><path d="m8 15 3-3-3-3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-chevrons-up` – top, ascend, page, page up, back to top, scroll, jump, north
#[inline]
pub const fn square_chevrons_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-chevrons-up",
        r#"<path d="m15 10-3-3-3 3"/><path d="m15 16-3-3-3 3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-code` – coding, programming, development, developer, dev, gist, source, html
#[doc(alias = "code_square")]
#[inline]
pub const fn square_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-code",
        r#"<path d="m10 9-3 3 3 3"/><path d="m14 15 3-3-3-3"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-dashed` – dashed, dotted, broken line, selection, square, rectangular, marquee, tool
#[doc(alias = "box_select")]
#[inline]
pub const fn square_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed",
        r#"<path d="M5 3a2 2 0 0 0-2 2"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="M21 19a2 2 0 0 1-2 2"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M9 3h1"/><path d="M9 21h1"/><path d="M14 3h1"/><path d="M14 21h1"/><path d="M3 9v1"/><path d="M21 9v1"/><path d="M3 14v1"/><path d="M21 14v1"/>"#,
    ))
}

/// `square-dashed-bottom` – dashed, dotted, broken line, rectangle, aspect ratio, 1:1, shape, snippet
#[inline]
pub const fn square_dashed_bottom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-bottom",
        r#"<path d="M5 21a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2"/><path d="M9 21h1"/><path d="M14 21h1"/>"#,
    ))
}

/// `square-dashed-bottom-code` – dashed, dotted, broken line, rectangle, aspect ratio, 1:1, shape, snippet
#[inline]
pub const fn square_dashed_bottom_code() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-bottom-code",
        r#"<path d="M10 9.5 8 12l2 2.5"/><path d="M14 21h1"/><path d="m14 9.5 2 2.5-2 2.5"/><path d="M5 21a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2"/><path d="M9 21h1"/>"#,
    ))
}

/// `square-dashed-kanban` – dashed, dotted, broken line, projects, manage, overview, board, tickets
#[doc(alias = "kanban_square_dashed")]
#[inline]
pub const fn square_dashed_kanban() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-kanban",
        r#"<path d="M8 7v7"/><path d="M12 7v4"/><path d="M16 7v9"/><path d="M5 3a2 2 0 0 0-2 2"/><path d="M9 3h1"/><path d="M14 3h1"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="M21 9v1"/><path d="M21 14v1"/><path d="M21 19a2 2 0 0 1-2 2"/><path d="M14 21h1"/><path d="M9 21h1"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M3 14v1"/><path d="M3 9v1"/>"#,
    ))
}

/// `square-dashed-mouse-pointer` – dashed, dotted, broken line, inspector, element, mouse, click, pointer
#[doc(alias = "mouse_pointer_square_dashed")]
#[inline]
pub const fn square_dashed_mouse_pointer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-mouse-pointer",
        r#"<path d="M12.034 12.681a.498.498 0 0 1 .647-.647l9 3.5a.5.5 0 0 1-.033.943l-3.444 1.068a1 1 0 0 0-.66.66l-1.067 3.443a.5.5 0 0 1-.943.033z"/><path d="M5 3a2 2 0 0 0-2 2"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M9 3h1"/><path d="M9 21h2"/><path d="M14 3h1"/><path d="M3 9v1"/><path d="M21 9v2"/><path d="M3 14v1"/>"#,
    ))
}

/// `square-dashed-plus` – dashed, dotted, broken line, selection, square, rectangular, marquee, tool
#[inline]
pub const fn square_dashed_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-plus",
        r#"<path d="M5 3a2 2 0 0 0-2 2"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="M21 19a2 2 0 0 1-2 2"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M9 3h1"/><path d="M9 21h1"/><path d="M14 3h1"/><path d="M14 21h1"/><path d="M3 9v1"/><path d="M21 9v1"/><path d="M3 14v1"/><path d="M21 14v1"/><path d="M8 12h8"/><path d="M12 8v8"/>"#,
    ))
}

/// `square-dashed-search` – dashed, dotted, broken line, selection, square, rectangular, marquee, tool
#[inline]
pub const fn square_dashed_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-search",
        r#"<path d="M14 3h1"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="m21 21-1.875-1.875"/><path d="M21 9v1"/><path d="M3 14v1"/><path d="M3 9v1"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M5 3a2 2 0 0 0-2 2"/><path d="M9 21h1"/><path d="M9 3h1"/><circle cx="17" cy="17" r="3"/>"#,
    ))
}

/// `square-dashed-text` – dashed, dotted, broken line, text, typography, typesetting, formatting, writing
#[doc(alias = "text_select")]
#[doc(alias = "text_selection")]
#[inline]
pub const fn square_dashed_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-text",
        r#"<path d="M14 21h1"/><path d="M14 3h1"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="M21 14v1"/><path d="M21 19a2 2 0 0 1-2 2"/><path d="M21 9v1"/><path d="M3 14v1"/><path d="M3 9v1"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M5 3a2 2 0 0 0-2 2"/><path d="M7 12h10"/><path d="M7 16h6"/><path d="M7 8h8"/><path d="M9 21h1"/><path d="M9 3h1"/>"#,
    ))
}

/// `square-dashed-top-solid` – dashed, dotted, broken line, selection, square, rectangular, marquee, tool
#[inline]
pub const fn square_dashed_top_solid() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-top-solid",
        r#"<path d="M14 21h1"/><path d="M21 14v1"/><path d="M21 19a2 2 0 0 1-2 2"/><path d="M21 9v1"/><path d="M3 14v1"/><path d="M3 5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2"/><path d="M3 9v1"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M9 21h1"/>"#,
    ))
}

/// `square-dashed-x` – dashed, dotted, broken line, selection, square, rectangular, marquee, tool
#[inline]
pub const fn square_dashed_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-x",
        r#"<path d="M14 21h1"/><path d="M14 3h1"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="M21 14v1"/><path d="M21 19a2 2 0 0 1-2 2"/><path d="M21 9v1"/><path d="M3 14v1"/><path d="M3 9v1"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M5 3a2 2 0 0 0-2 2"/><path d="m9 15 6-6"/><path d="M9 21h1"/><path d="M9 3h1"/><path d="m9 9 6 6"/>"#,
    ))
}

/// `square-dashed-x-corner` – dashed, dotted, broken line, selection, square, rectangular, marquee, tool
#[inline]
pub const fn square_dashed_x_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dashed-x-corner",
        r#"<path d="M14 3h1"/><path d="m16 16 5 5"/><path d="M19 3a2 2 0 0 1 2 2"/><path d="m21 16-5 5"/><path d="M21 9v1"/><path d="M3 14v1"/><path d="M3 9v1"/><path d="M5 21a2 2 0 0 1-2-2"/><path d="M5 3a2 2 0 0 0-2 2"/><path d="M9 21h1"/><path d="M9 3h1"/>"#,
    ))
}

/// `square-dimensions` – ratio, size, width, height, resize, scale, frame, proportions
#[inline]
pub const fn square_dimensions() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dimensions",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M12 7H7v5"/><path d="M12 17h5v-5"/>"#,
    ))
}

/// `square-divide` – calculate, math, ÷, /
#[doc(alias = "divide_square")]
#[inline]
pub const fn square_divide() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-divide",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><line x1="8" x2="16" y1="12" y2="12"/><line x1="12" x2="12" y1="16" y2="16"/><line x1="12" x2="12" y1="8" y2="8"/>"#,
    ))
}

/// `square-dot` – git, diff, modified, .
#[doc(alias = "dot_square")]
#[inline]
pub const fn square_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-dot",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><circle cx="12" cy="12" r="1"/>"#,
    ))
}

/// `square-equal` – calculate, =
#[doc(alias = "equal_square")]
#[inline]
pub const fn square_equal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-equal",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 10h10"/><path d="M7 14h10"/>"#,
    ))
}

/// `square-exclamation-point` – alert, warning, danger, caution, notice, error, risk, concern
#[inline]
pub const fn square_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-exclamation-point",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/>"#,
    ))
}

/// `square-function` – alphabet, character, text, font, typography, programming, code, automation
#[doc(alias = "function_square")]
#[inline]
pub const fn square_function() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-function",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><path d="M9 17c2 0 2.8-1 2.8-2.8V10c0-2 1-3.3 3.2-3"/><path d="M9 11.2h5.7"/>"#,
    ))
}

/// `square-kanban` – projects, manage, overview, board, tickets, issues, roadmap, plan
#[doc(alias = "kanban_square")]
#[inline]
pub const fn square_kanban() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-kanban",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M8 7v7"/><path d="M12 7v4"/><path d="M16 7v9"/>"#,
    ))
}

/// `square-kanban-plus` – board, project, add, create, plus, agile, tickets, issues
#[inline]
pub const fn square_kanban_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-kanban-plus",
        r#"<path d="M12 7v4"/><path d="M12.354 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v7.354"/><path d="M15 18h6"/><path d="M16 7v4.536"/><path d="M18 21v-6"/><path d="M8 7v7"/>"#,
    ))
}

/// `square-letter-a` – alphabet, character, text, font, typography, uppercase, grade, rating
#[inline]
pub const fn square_letter_a() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-a",
        r#"<path d="m8 16 3.453-7.648a.6.6 0 0 1 1.094 0L16 16"/><path d="M15 14H9"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-b` – strong, emphasis, format, alphabet, character, text, font, typography
#[inline]
pub const fn square_letter_b() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-b",
        r#"<path d="M9 12h4.846a2.24 2.24 0 0 1 1.523.586 2 2 0 0 1 .001 2.828 2.24 2.24 0 0 1-1.524.586H9.5a.5.5 0 0 1-.5-.5v-7a.5.5 0 0 1 .5-.5H13a2 2 0 0 1 0 4"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-letter-c` – alphabet, character, text, font, typography, uppercase, celsius, temperature
#[inline]
pub const fn square_letter_c() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-c",
        r#"<path d="M15 9.354a4 4 0 1 0 0 5.292"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-d` – alphabet, character, text, font, typography, uppercase, drive, gear
#[inline]
pub const fn square_letter_d() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-d",
        r#"<path d="M12 8a4 4 0 0 1 0 8H9.412A.41.41 0 0 1 9 15.588V8.412A.41.41 0 0 1 9.412 8z"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-e` – alphabet, character, text, font, typography, uppercase, explicit, content rating
#[inline]
pub const fn square_letter_e() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-e",
        r#"<path d="M15 8H9.5a.5.5 0 0 0-.5.5v7a.5.5 0 0 0 .5.5H15"/><path d="M9 12h4"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-f` – alphabet, character, text, font, typography, uppercase, fahrenheit, temperature
#[inline]
pub const fn square_letter_f() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-f",
        r#"<path d="M9 16V8.5a.5.5 0 0 1 .5-.5H15"/><path d="M9 12h4"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-g` – alphabet, character, text, font, typography, uppercase, gravity, g-force
#[inline]
pub const fn square_letter_g() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-g",
        r#"<path d="M12.5 12H15v2.268a.88.88 0 0 1-.263.65A4 4 0 1 1 12 8h2.5"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-h` – h1, html, markup, markdown, alphabet, character, text, font
#[inline]
pub const fn square_letter_h() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-h",
        r#"<path d="M9 16V8"/><path d="M15 16V8"/><path d="M9 12h6"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-i` – alphabet, character, text, font, typography, uppercase, information, help
#[inline]
pub const fn square_letter_i() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-i",
        r#"<path d="M12 16V8"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-j` – alphabet, character, text, font, typography, uppercase, joule, energy
#[inline]
pub const fn square_letter_j() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-j",
        r#"<path d="M14 8v5.5a1 1 0 0 1-5 0V13"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-k` – alphabet, character, text, font, typography, uppercase, thousand, kilo
#[inline]
pub const fn square_letter_k() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-k",
        r#"<path d="M9 16V8"/><path d="m11 12 4 4"/><path d="m15 8-6 6"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-l` – alphabet, character, text, font, typography, uppercase, learner, driver
#[inline]
pub const fn square_letter_l() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-l",
        r#"<path d="M9 8v7.5a.5.5 0 0 0 .5.5H15"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-m` – metro, subway, underground, track, line, alphabet, character, text
#[doc(alias = "m_square")]
#[doc(alias = "square_m")]
#[inline]
pub const fn square_letter_m() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-m",
        r#"<path d="M8 16.001v-7.5a.5.5 0 0 1 .9-.3l2.7 3.599a.5.5 0 0 0 .8 0l2.7-3.6a.5.5 0 0 1 .9.3v7.501"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-n` – alphabet, character, text, font, typography, uppercase, north, neutral
#[inline]
pub const fn square_letter_n() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-n",
        r#"<path d="M9 16V8.576a.496.496 0 0 1 .937-.243l4.126 7.43A.496.496 0 0 0 15 15.52V8"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-letter-o` – alphabet, character, text, font, typography, uppercase, oxygen, chemistry
#[inline]
pub const fn square_letter_o() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-o",
        r#"<circle cx="12" cy="12" r="4"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-p` – parking lot, car park, alphabet, character, text, font, typography, uppercase
#[doc(alias = "parking_square")]
#[doc(alias = "square_parking")]
#[inline]
pub const fn square_letter_p() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-p",
        r#"<path d="M9 12h4a2 2 0 0 0 0-4H9.5a.5.5 0 0 0-.5.5V16"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-p-off` – parking lot, car park, alphabet, character, text, font, typography, uppercase
#[doc(alias = "parking_square_off")]
#[doc(alias = "square_parking_off")]
#[inline]
pub const fn square_letter_p_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-p-off",
        r#"<path d="M12 12h1a2 2 0 0 0 0-4H9.5a.5.5 0 0 0-.5.5V9"/><path d="M15.343 21H5a2 2 0 0 1-2-2V8.657"/><path d="M22 22 2 2"/><path d="M3.586 3.586A2 2 0 0 1 5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-.586 1.414"/><path d="M9 14.657V16"/>"#,
    ))
}

/// `square-letter-q` – alphabet, character, text, font, typography, uppercase, question, help
#[inline]
pub const fn square_letter_q() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-q",
        r#"<circle cx="12" cy="12" r="4"/><path d="m16 16-2.5-2.5"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-r` – alphabet, character, text, font, typography, uppercase, registered trademark, trademark
#[inline]
pub const fn square_letter_r() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-r",
        r#"<path d="m11 12 4 4"/><path d="M9 12h4a2 2 0 0 0 0-4H9.5a.5.5 0 0 0-.5.5V16"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-s` – alphabet, character, text, font, typography, uppercase, south, small
#[inline]
pub const fn square_letter_s() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-s",
        r#"<path d="M14.5 8H11a2 2 0 1 0 0 4h2a2 2 0 1 1 0 4H9"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-letter-t` – alphabet, character, text, font, typography, uppercase, tesla, magnetism
#[inline]
pub const fn square_letter_t() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-t",
        r#"<path d="M12 16V8"/><path d="M9 8h6"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-letter-u` – alphabet, character, text, font, typography, uppercase, rack unit, server
#[inline]
pub const fn square_letter_u() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-u",
        r#"<path d="M15 8v5a3 3 0 1 1-6 0V8"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-v` – alphabet, character, text, font, typography, uppercase, voltage, volt
#[inline]
pub const fn square_letter_v() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-v",
        r#"<path d="m9 8 2.525 7.66a.5.5 0 0 0 .95 0L15 8"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-w` – alphabet, character, text, font, typography, uppercase, watt, power
#[inline]
pub const fn square_letter_w() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-w",
        r#"<path d="m16 8-1.591 7.598a.497.497 0 0 1-.97.038l-.96-3.276a.5.5 0 0 0-.959 0l-.96 3.276a.496.496 0 0 1-.969-.038L8 8"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-letter-x` – alphabet, character, text, font, typography, uppercase, close, dismiss
#[inline]
pub const fn square_letter_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-x",
        r#"<path d="m9 16 6-8"/><path d="m9 8 6 8"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-letter-y` – alphabet, character, text, font, typography, uppercase, y-axis, axis
#[inline]
pub const fn square_letter_y() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-y",
        r#"<path d="m9 8 3 4 3-4"/><path d="M12 12v4"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-letter-z` – alphabet, character, text, font, typography, uppercase, z-axis, axis
#[inline]
pub const fn square_letter_z() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-letter-z",
        r#"<path d="M9 8h5.501a.5.5 0 0 1 .37.836L9.13 15.164A.5.5 0 0 0 9.5 16H15"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-library` – books, reading, written, authors, stories, fiction, novels, information
#[doc(alias = "library_square")]
#[inline]
pub const fn square_library() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-library",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 7v10"/><path d="M11 7v10"/><path d="m15 7 2 10"/>"#,
    ))
}

/// `square-list` – text, typography, typesetting, formatting, writing, lines, paragraph, options
#[inline]
pub const fn square_list() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-list",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M12 12h4"/><path d="M12 16h4"/><path d="M12 8h4"/><path d="M8 12h.01"/><path d="M8 16h.01"/><path d="M8 8h.01"/>"#,
    ))
}

/// `square-menu` – bars, navigation, hamburger, options, menu bar, panel
#[doc(alias = "menu_square")]
#[inline]
pub const fn square_menu() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-menu",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 8h10"/><path d="M7 12h10"/><path d="M7 16h10"/>"#,
    ))
}

/// `square-minus` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[doc(alias = "minus_square")]
#[inline]
pub const fn square_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-minus",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M8 12h8"/>"#,
    ))
}

/// `square-mouse-pointer` – inspector, element, mouse, click, pointer, box, browser, selector
#[doc(alias = "inspect")]
#[inline]
pub const fn square_mouse_pointer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-mouse-pointer",
        r#"<path d="M12.034 12.681a.498.498 0 0 1 .647-.647l9 3.5a.5.5 0 0 1-.033.943l-3.444 1.068a1 1 0 0 0-.66.66l-1.067 3.443a.5.5 0 0 1-.943.033z"/><path d="M21 11V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h6"/>"#,
    ))
}

/// `square-off` – off, disable, hide, restricted, turn off, block, /, cancel
#[inline]
pub const fn square_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-off",
        r#"<path d="M20.4 20.4a2 2 0 0 1-1.4.6H5a2 2 0 0 1-2-2V5a2 2 0 0 1 .59-1.41"/><path d="M21 15.3V5a2 2 0 0 0-2-2H8.7"/><path d="M22 22 2 2"/>"#,
    ))
}

/// `square-padding` – padding, design, style, margin, spacing, gap, inner spacing, box model
#[inline]
pub const fn square_padding() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-padding",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M14 17h-4"/><path d="M14 7h-4"/><path d="M17 14v-4"/><path d="M7 14v-4"/>"#,
    ))
}

/// `square-padding-bottom` – padding, design, style, margin, spacing, gap, inner spacing, box model
#[inline]
pub const fn square_padding_bottom() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-padding-bottom",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M8 17h8"/>"#,
    ))
}

/// `square-padding-horizontal` – padding, design, style, margin, spacing, gap, inner spacing, box model
#[inline]
pub const fn square_padding_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-padding-horizontal",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M17 16V8"/><path d="M7 16V8"/>"#,
    ))
}

/// `square-padding-left` – padding, design, style, margin, spacing, gap, inner spacing, box model
#[inline]
pub const fn square_padding_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-padding-left",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M7 16V8"/>"#,
    ))
}

/// `square-padding-right` – padding, design, style, margin, spacing, gap, inner spacing, box model
#[inline]
pub const fn square_padding_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-padding-right",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M17 16V8"/>"#,
    ))
}

/// `square-padding-top` – padding, design, style, margin, spacing, gap, inner spacing, box model
#[inline]
pub const fn square_padding_top() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-padding-top",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M8 7h8"/>"#,
    ))
}

/// `square-padding-vertical` – padding, design, style, margin, spacing, gap, inner spacing, box model
#[inline]
pub const fn square_padding_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-padding-vertical",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M8 17h8"/><path d="M8 7h8"/>"#,
    ))
}

/// `square-pause` – suspend, hold, halt, wait, freeze, stop, break, interruption
#[inline]
pub const fn square_pause() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-pause",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><line x1="10" x2="10" y1="15" y2="9"/><line x1="14" x2="14" y1="15" y2="9"/>"#,
    ))
}

/// `square-pen` – edit, modify, update, revise, amend, create, change, write
#[doc(alias = "edit")]
#[doc(alias = "pen_box")]
#[doc(alias = "pen_square")]
#[inline]
pub const fn square_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-pen",
        r#"<path d="M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.375 2.625a1 1 0 0 1 3 3l-9.013 9.014a2 2 0 0 1-.853.505l-2.873.84a.5.5 0 0 1-.62-.62l.84-2.873a2 2 0 0 1 .506-.852z"/>"#,
    ))
}

/// `square-percent` – discount, sale, offer, deal, markdown, savings, reduction, rate
#[doc(alias = "percent_square")]
#[inline]
pub const fn square_percent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-percent",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="m15 9-6 6"/><path d="M9 9h.01"/><path d="M15 15h.01"/>"#,
    ))
}

/// `square-pi` – alphabet, character, text, font, typography, constant, code, coding
#[doc(alias = "pi_square")]
#[inline]
pub const fn square_pi() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-pi",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 7h10"/><path d="M10 7v10"/><path d="M16 17a2 2 0 0 1-2-2V7"/>"#,
    ))
}

/// `square-pilcrow` – paragraph, mark, paraph, blind, typography, type, text, prose
#[doc(alias = "pilcrow_square")]
#[inline]
pub const fn square_pilcrow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-pilcrow",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M12 12H9.5a2.5 2.5 0 0 1 0-5H17"/><path d="M12 7v10"/><path d="M16 7v10"/>"#,
    ))
}

/// `square-play` – start, run, running, execute, launch, resume, preview, begin
#[doc(alias = "play_square")]
#[inline]
pub const fn square_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-play",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M9 9.003a1 1 0 0 1 1.517-.859l4.997 2.997a1 1 0 0 1 0 1.718l-4.997 2.997A1 1 0 0 1 9 14.996z"/>"#,
    ))
}

/// `square-plus` – plus, add, new, create, +, increase, increment, extra
#[doc(alias = "plus_square")]
#[inline]
pub const fn square_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-plus",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M8 12h8"/><path d="M12 8v8"/>"#,
    ))
}

/// `square-plus-corner` – plus, add, new, create, +, increase, increment, extra
#[inline]
pub const fn square_plus_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-plus-corner",
        r#"<path d="M12.354 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v7.354"/><path d="M15 18h6"/><path d="M18 15v6"/>"#,
    ))
}

/// `square-power` – on, off, device, switch, toggle, binary, boolean, reboot
#[doc(alias = "power_square")]
#[inline]
pub const fn square_power() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-power",
        r#"<path d="M12 7v4"/><path d="M7.998 9.003a5 5 0 1 0 8-.005"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-radical` – calculate, formula, math, operator, root, square, symbol
#[inline]
pub const fn square_radical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-radical",
        r#"<path d="M7 12h2l2 5 2-10h4"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-round-corner` – border, radius, style, design, corner, layout, round, rounded
#[inline]
pub const fn square_round_corner() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-round-corner",
        r#"<path d="M21 11a8 8 0 0 0-8-8"/><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/>"#,
    ))
}

/// `square-scissors` – cut, snippet, chop, stationery, crafts, toolbar, button
#[doc(alias = "scissors_square")]
#[inline]
pub const fn square_scissors() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-scissors",
        r#"<path d="m17 17-2.18-2.18"/><path d="M9.56 14.44 17 7"/><path d="M9.56 9.56 12 12"/><circle cx="8.5" cy="15.5" r="1.5"/><circle cx="8.5" cy="8.5" r="1.5"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-sigma` – alphabet, character, text, font, typography, sum, calculate, formula
#[doc(alias = "sigma_square")]
#[inline]
pub const fn square_sigma() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-sigma",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M15 9a1 1 0 0 0-.999-1H9.499a.5.5 0 0 0-.416.777l1.774 2.67a1 1 0 0 1 0 1.107l-1.774 2.67a.5.5 0 0 0 .416.776h4.602a.9.9 0 0 0 .9-.9"/>"#,
    ))
}

/// `square-slash` – git, diff, ignored, divide, division, shortcut, or, /
#[doc(alias = "slash_square")]
#[inline]
pub const fn square_slash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-slash",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><line x1="9" x2="15" y1="15" y2="9"/>"#,
    ))
}

/// `square-sparkles` – sparkle, magic, ai, stars, glitter, shimmer, twinkle, shine
#[inline]
pub const fn square_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-sparkles",
        r#"<path d="M11 15H7"/><path d="M15.41 2.49a.6.6 0 0 1 1.18 0l.63 3.334a1.2 1.2 0 0 0 .956.955l3.334.631a.6.6 0 0 1 0 1.18l-3.334.63a1.2 1.2 0 0 0-.955.956l-.631 3.334a.6.6 0 0 1-1.18 0l-.63-3.334a1.2 1.2 0 0 0-.956-.955L10.49 8.59a.6.6 0 0 1 0-1.18l3.334-.63a1.2 1.2 0 0 0 .955-.956z"/><path d="M21 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h6"/><path d="M9 13v4"/>"#,
    ))
}

/// `square-square` – float, center, centre, middle, rectangle
#[inline]
pub const fn square_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-square",
        r#"<rect x="3" y="3" width="18" height="18" rx="2"/><rect x="8" y="8" width="8" height="8" rx="1"/>"#,
    ))
}

/// `square-stack` – versions, clone, copy, duplicate, multiple, revisions, version control, backup
#[inline]
pub const fn square_stack() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-stack",
        r#"<path d="M4 10c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h4c1.1 0 2 .9 2 2"/><path d="M10 16c-1.1 0-2-.9-2-2v-4c0-1.1.9-2 2-2h4c1.1 0 2 .9 2 2"/><rect width="8" height="8" x="14" y="14" rx="2"/>"#,
    ))
}

/// `square-star` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn square_star() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-star",
        r#"<path d="M11.035 7.69a1 1 0 0 1 1.909.024l.737 1.452a1 1 0 0 0 .737.535l1.634.256a1 1 0 0 1 .588 1.806l-1.172 1.168a1 1 0 0 0-.282.866l.259 1.613a1 1 0 0 1-1.541 1.134l-1.465-.75a1 1 0 0 0-.912 0l-1.465.75a1 1 0 0 1-1.539-1.133l.258-1.613a1 1 0 0 0-.282-.866l-1.156-1.153a1 1 0 0 1 .572-1.822l1.633-.256a1 1 0 0 0 .737-.535z"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `square-stop` – halt, end, terminate, finish, cancel, abort, discontinue, interrupt
#[inline]
pub const fn square_stop() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-stop",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><rect x="9" y="9" width="6" height="6" rx="1"/>"#,
    ))
}

/// `square-terminal` – coding, programming, development, developer, dev, code, command line, prompt
#[doc(alias = "terminal_square")]
#[inline]
pub const fn square_terminal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-terminal",
        r#"<path d="m7 11 2-2-2-2"/><path d="M11 13h4"/><rect width="18" height="18" x="3" y="3" rx="2" ry="2"/>"#,
    ))
}

/// `square-text` – text, typography, typesetting, formatting, writing, lines, paragraph, content
#[inline]
pub const fn square_text() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 8h8"/><path d="M7 12h10"/><path d="M7 16h6"/>"#,
    ))
}

/// `square-text-align-bottom-center` – text, typography, typesetting, formatting, writing, lines, paragraph, position
#[inline]
pub const fn square_text_align_bottom_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-bottom-center",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M8 13h8"/><path d="M10 17h4"/>"#,
    ))
}

/// `square-text-align-bottom-left` – text, typography, typesetting, formatting, writing, lines, paragraph, position
#[inline]
pub const fn square_text_align_bottom_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-bottom-left",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 13h8"/><path d="M7 17h3"/>"#,
    ))
}

/// `square-text-align-bottom-right` – text, typography, typesetting, formatting, writing, lines, paragraph, position
#[inline]
pub const fn square_text_align_bottom_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-bottom-right",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 13h8"/><path d="M13 17h4"/>"#,
    ))
}

/// `square-text-align-middle-center` – text, typography, typesetting, formatting, writing, lines, paragraph, center
#[inline]
pub const fn square_text_align_middle_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-middle-center",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M8 10h8"/><path d="M10 14h4"/>"#,
    ))
}

/// `square-text-align-middle-left` – text, typography, typesetting, formatting, writing, lines, paragraph, center
#[inline]
pub const fn square_text_align_middle_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-middle-left",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 10h8"/><path d="M7 14h3"/>"#,
    ))
}

/// `square-text-align-middle-right` – text, typography, typesetting, formatting, writing, lines, paragraph, center
#[inline]
pub const fn square_text_align_middle_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-middle-right",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 10h8"/><path d="M13 14h4"/>"#,
    ))
}

/// `square-text-align-top-center` – text, typography, typesetting, formatting, writing, lines, paragraph, position
#[inline]
pub const fn square_text_align_top_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-top-center",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M8 7h8"/><path d="M10 11h4"/>"#,
    ))
}

/// `square-text-align-top-left` – text, typography, typesetting, formatting, writing, lines, paragraph, position
#[inline]
pub const fn square_text_align_top_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-top-left",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 7h8"/><path d="M7 11h3"/>"#,
    ))
}

/// `square-text-align-top-right` – text, typography, typesetting, formatting, writing, lines, paragraph, position
#[inline]
pub const fn square_text_align_top_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-text-align-top-right",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 7h8"/><path d="M13 11h4"/>"#,
    ))
}

/// `square-user` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_square")]
#[inline]
pub const fn square_user() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-user",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><circle cx="12" cy="10" r="3"/><path d="M7 21v-2a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v2"/>"#,
    ))
}

/// `square-user-round` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_square_2")]
#[inline]
pub const fn square_user_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-user-round",
        r#"<path d="M18 21a6 6 0 0 0-12 0"/><circle cx="12" cy="11" r="4"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `square-x` – x, remove, delete, cancel, clear, close, discard, dismiss
#[doc(alias = "x_square")]
#[inline]
pub const fn square_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "square-x",
        r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><path d="m15 9-6 6"/><path d="m9 9 6 6"/>"#,
    ))
}

/// `squares-exclude` – square, pathfinder, path, exclude, invert, xor, shape, vector
#[inline]
pub const fn squares_exclude() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "squares-exclude",
        r#"<path d="M16 12v2a2 2 0 0 1-2 2H9a1 1 0 0 0-1 1v3a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V10a2 2 0 0 0-2-2"/><path d="M4 16a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v3a1 1 0 0 1-1 1h-5a2 2 0 0 0-2 2v2"/>"#,
    ))
}

/// `squares-intersect` – square, pathfinder, path, intersect, shape, include, vector
#[inline]
pub const fn squares_intersect() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "squares-intersect",
        r#"<path d="M10 22a2 2 0 0 1-2-2"/><path d="M14 2a2 2 0 0 1 2 2"/><path d="M16 22h-2"/><path d="M2 10V8"/><path d="M2 4a2 2 0 0 1 2-2"/><path d="M20 8a2 2 0 0 1 2 2"/><path d="M22 14v2"/><path d="M22 20a2 2 0 0 1-2 2"/><path d="M4 16a2 2 0 0 1-2-2"/><path d="M8 10a2 2 0 0 1 2-2h5a1 1 0 0 1 1 1v5a2 2 0 0 1-2 2H9a1 1 0 0 1-1-1z"/><path d="M8 2h2"/>"#,
    ))
}

/// `squares-subtract` – square, pathfinder, path, minus, subtract, subtraction, shape, front
#[inline]
pub const fn squares_subtract() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "squares-subtract",
        r#"<path d="M10 22a2 2 0 0 1-2-2"/><path d="M16 22h-2"/><path d="M16 4a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h3a1 1 0 0 0 1-1v-5a2 2 0 0 1 2-2h5a1 1 0 0 0 1-1z"/><path d="M20 8a2 2 0 0 1 2 2"/><path d="M22 14v2"/><path d="M22 20a2 2 0 0 1-2 2"/>"#,
    ))
}

/// `squares-unite` – square, pathfinder, path, unite, union, shape, merge, vector
#[inline]
pub const fn squares_unite() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "squares-unite",
        r#"<path d="M4 16a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v3a1 1 0 0 0 1 1h3a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H10a2 2 0 0 1-2-2v-3a1 1 0 0 0-1-1z"/>"#,
    ))
}

/// `squircle` – shape
#[inline]
pub const fn squircle() -> Icon {
    Icon::Svg(SvgIcon::lucide("squircle", r#"<path d="M12 3c7.2 0 9 1.8 9 9s-1.8 9-9 9-9-1.8-9-9 1.8-9 9-9"/>"#))
}

/// `squircle-dashed` – shape, dashed, dotted, broken line, pending, progress, issue, draft
#[inline]
pub const fn squircle_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "squircle-dashed",
        r#"<path d="M13.77 3.043a34 34 0 0 0-3.54 0"/><path d="M13.771 20.956a33 33 0 0 1-3.541.001"/><path d="M20.18 17.74c-.51 1.15-1.29 1.93-2.439 2.44"/><path d="M20.18 6.259c-.51-1.148-1.291-1.929-2.44-2.438"/><path d="M20.957 10.23a33 33 0 0 1 0 3.54"/><path d="M3.043 10.23a34 34 0 0 0 .001 3.541"/><path d="M6.26 20.179c-1.15-.508-1.93-1.29-2.44-2.438"/><path d="M6.26 3.82c-1.149.51-1.93 1.291-2.44 2.44"/>"#,
    ))
}

/// `squirrel` – animal, rodent, pet, pest, nuts, retrieve, updates, storage
#[inline]
pub const fn squirrel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "squirrel",
        r#"<path d="M15.236 22a3 3 0 0 0-2.2-5"/><path d="M16 20a3 3 0 0 1 3-3h1a2 2 0 0 0 2-2v-2a4 4 0 0 0-4-4V4"/><path d="M18 13h.01"/><path d="M18 6a4 4 0 0 0-4 4 7 7 0 0 0-7 7c0-5 4-5 4-10.5a4.5 4.5 0 1 0-9 0 2.5 2.5 0 0 0 5 0C7 10 3 11 3 17c0 2.8 2.2 5 5 5h10"/>"#,
    ))
}

/// `stairs-arrow-down-left` – steps, stairwell, staircase, descending, downstairs, floor, level, wayfinding
#[inline]
pub const fn stairs_arrow_down_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stairs-arrow-down-left",
        r#"<path d="M2 21h4a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h3a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h3a1 1 0 0 0 1-1V7a1 1 0 0 1 1-1h4"/><path d="m3 9 6-6"/><path d="M7 9H3V5"/>"#,
    ))
}

/// `stairs-arrow-up-right` – steps, stairwell, staircase, ascending, upstairs, floor, level, wayfinding
#[inline]
pub const fn stairs_arrow_up_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stairs-arrow-up-right",
        r#"<path d="M2 21h4a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h3a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h3a1 1 0 0 0 1-1V7a1 1 0 0 1 1-1h4"/><path d="M5 3h4v4"/><path d="M9 3 3 9"/>"#,
    ))
}

/// `stamp` – mark, print, clone, loyalty, library
#[inline]
pub const fn stamp() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stamp",
        r#"<path d="M14 13V8.5C14 7 15 7 15 5a3 3 0 0 0-6 0c0 2 1 2 1 3.5V13"/><path d="M20 15.5a2.5 2.5 0 0 0-2.5-2.5h-11A2.5 2.5 0 0 0 4 15.5V17a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1z"/><path d="M5 22h14"/>"#,
    ))
}

/// `star` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn star() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "star",
        r#"<path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.12 2.12 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16z"/>"#,
    ))
}

/// `star-check` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn star_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "star-check",
        r#"<path d="m19.06 12.501 2.78-2.707a.53.53 0 0 0-.294-.905l-5.166-.755a2.1 2.1 0 0 1-1.595-1.16l-2.31-4.68a.53.53 0 0 0-.95.001L9.216 6.974a2.1 2.1 0 0 1-1.597 1.16l-5.165.755a.53.53 0 0 0-.294.906l3.736 3.637a2.1 2.1 0 0 1 .611 1.879l-.88 5.139a.53.53 0 0 0 .769.56l4.617-2.428.027-.014"/><path d="m15 18 2 2 4-4"/>"#,
    ))
}

/// `star-half` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn star_half() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "star-half",
        r#"<path d="M12 18.338a2.1 2.1 0 0 0-.987.244L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16l2.309-4.679A.53.53 0 0 1 12 2"/>"#,
    ))
}

/// `star-minus` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn star_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "star-minus",
        r#"<path d="M15 18h6"/><path d="M17.688 14a2.1 2.1 0 0 1 .416-.568l3.736-3.638a.53.53 0 0 0-.294-.905l-5.166-.755a2.1 2.1 0 0 1-1.595-1.16l-2.31-4.68a.53.53 0 0 0-.95.001L9.216 6.974a2.1 2.1 0 0 1-1.597 1.16l-5.165.755a.53.53 0 0 0-.294.906l3.736 3.637a2.1 2.1 0 0 1 .611 1.879l-.88 5.139a.53.53 0 0 0 .769.56l4.617-2.428.027-.014"/>"#,
    ))
}

/// `star-off` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn star_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "star-off",
        r#"<path d="m10.344 4.688 1.181-2.393a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.237 3.152"/><path d="m17.945 17.945.43 2.505a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a8 8 0 0 0 .4-.099"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `star-plus` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn star_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "star-plus",
        r#"<path d="M11.013 18.582 6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16l2.309-4.679a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904L20 11.5"/><path d="M15 18h6"/><path d="M18 15v6"/>"#,
    ))
}

/// `star-x` – starred, featured, favorite, favourite, save, wishlist, bookmark, highlight
#[inline]
pub const fn star_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "star-x",
        r#"<path d="m15.5 15.5 5 5"/><path d="m20.063 11.525 1.777-1.731a.53.53 0 0 0-.294-.905l-5.166-.755a2.1 2.1 0 0 1-1.595-1.16l-2.31-4.68a.53.53 0 0 0-.95.001L9.216 6.974a2.1 2.1 0 0 1-1.597 1.16l-5.165.755a.53.53 0 0 0-.294.906l3.736 3.637a2.1 2.1 0 0 1 .611 1.879l-.88 5.139a.53.53 0 0 0 .769.56l4.617-2.428a2.1 2.1 0 0 1 .987-.243 2 2 0 0 1 .132.004"/><path d="m20.5 15.5-5 5"/>"#,
    ))
}

/// `steering-wheel` – driving, driver, steering, wheel, helm, racing, racer, motor sport
#[inline]
pub const fn steering_wheel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "steering-wheel",
        r#"<path d="M10.07 11.483 2.341 9.412"/><path d="M12 22v-8"/><path d="m13.933 11.483 7.728-2.071"/><circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `step-back` – arrow, previous, music, left, reverse
#[inline]
pub const fn step_back() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "step-back",
        r#"<path d="M13.971 4.285A2 2 0 0 1 17 6v12a2 2 0 0 1-3.029 1.715l-9.997-5.998a2 2 0 0 1-.003-3.432z"/><path d="M21 20V4"/>"#,
    ))
}

/// `step-forward` – arrow, next, music, right, continue
#[inline]
pub const fn step_forward() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "step-forward",
        r#"<path d="M10.029 4.285A2 2 0 0 0 7 6v12a2 2 0 0 0 3.029 1.715l9.997-5.998a2 2 0 0 0 .003-3.432z"/><path d="M3 4v16"/>"#,
    ))
}

/// `stethoscope` – phonendoscope, medical, heart, lungs, sound, patient
#[inline]
pub const fn stethoscope() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stethoscope",
        r#"<path d="M11 2v2"/><path d="M5 2v2"/><path d="M5 3H4a2 2 0 0 0-2 2v4a6 6 0 0 0 12 0V5a2 2 0 0 0-2-2h-1"/><path d="M8 15a6 6 0 0 0 12 0v-3"/><circle cx="20" cy="10" r="2"/>"#,
    ))
}

/// `sticker` – reaction, emotion, smile, happy, feedback
#[inline]
pub const fn sticker() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sticker",
        r#"<path d="M21 9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2z"/><path d="M15 3v5a1 1 0 0 0 1 1h5"/><path d="M8 13h.01"/><path d="M16 13h.01"/><path d="M10 16s.8 1 2 1c1.3 0 2-1 2-1"/>"#,
    ))
}

/// `sticky-note` – post-it, comment, annotation, reaction, memo, reminder, todo, task
#[inline]
pub const fn sticky_note() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sticky-note",
        r#"<path d="M21 9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2z"/><path d="M15 3v5a1 1 0 0 0 1 1h5"/>"#,
    ))
}

/// `sticky-note-check` – post-it, comment, annotation, reaction, memo, reminder, todo, task
#[inline]
pub const fn sticky_note_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sticky-note-check",
        r#"<path d="m15 19 2 2 4-4"/><path d="M15 3v5a1 1 0 0 0 1 1h5"/><path d="M21 13V9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h6.5"/>"#,
    ))
}

/// `sticky-note-minus` – post-it, comment, annotation, reaction, memo, reminder, todo, task
#[inline]
pub const fn sticky_note_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sticky-note-minus",
        r#"<path d="M15 3v5a1 1 0 0 0 1 1h5"/><path d="M21 14V9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h7.35"/><path d="M21 18h-6"/>"#,
    ))
}

/// `sticky-note-off` – post-it, comment, annotation, reaction, memo, reminder, todo, task
#[inline]
pub const fn sticky_note_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sticky-note-off",
        r#"<path d="M15 3v5a1 1 0 0 0 1 1h5"/><path d="m2 2 20 20"/><path d="M3.586 3.586A2 2 0 0 0 3 5v14a2 2 0 0 0 2 2h14a2 2 0 0 0 1.414-.586"/><path d="M8.656 3H15a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 21 9v6.344"/>"#,
    ))
}

/// `sticky-note-plus` – post-it, comment, annotation, reaction, memo, reminder, todo, task
#[inline]
pub const fn sticky_note_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sticky-note-plus",
        r#"<path d="M15 3v5a1 1 0 0 0 1 1h5"/><path d="M18 15v6"/><path d="M21 12.356V9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h7.355"/><path d="M21 18h-6"/>"#,
    ))
}

/// `sticky-note-x` – post-it, comment, annotation, reaction, memo, reminder, todo, task
#[inline]
pub const fn sticky_note_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sticky-note-x",
        r#"<path d="M15 3v5a1 1 0 0 0 1 1h5"/><path d="m16 16 5 5"/><path d="M21 12V9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h7"/><path d="m21 16-5 5"/>"#,
    ))
}

/// `sticky-notes` – post-it, annotation, memo, reminder, todo, tasks, ideas, brainstorm
#[inline]
pub const fn sticky_notes() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sticky-notes",
        r#"<path d="M10 8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 16 14v6a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2z"/><path d="M10 8v5a1 1 0 0 0 1 1h5"/><path d="M8 4a2 2 0 0 1 2-2h6a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 22 8v6a2 2 0 0 1-2 2"/><path d="M16 2v5a1 1 0 0 0 1 1h5"/>"#,
    ))
}

/// `stone` – mineral, geology, nature, solid, pebble, crystal, ore, hard
#[inline]
pub const fn stone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stone",
        r#"<path d="M11.264 2.205A4 4 0 0 0 6.42 4.211l-4 8a4 4 0 0 0 1.359 5.117l6 4a4 4 0 0 0 4.438 0l6-4a4 4 0 0 0 1.576-4.592l-2-6a4 4 0 0 0-2.53-2.53z"/><path d="M11.99 22 14 12l7.822 3.184"/><path d="M14 12 8.47 2.302"/>"#,
    ))
}

/// `store` – shop, supermarket, stand, boutique, building, sell, selling, merchant
#[inline]
pub const fn store() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "store",
        r#"<path d="M15 21v-5a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v5"/><path d="M17.774 10.31a1.12 1.12 0 0 0-1.549 0 2.5 2.5 0 0 1-3.451 0 1.12 1.12 0 0 0-1.548 0 2.5 2.5 0 0 1-3.452 0 1.12 1.12 0 0 0-1.549 0 2.5 2.5 0 0 1-3.77-3.248l2.889-4.184A2 2 0 0 1 7 2h10a2 2 0 0 1 1.653.873l2.895 4.192a2.5 2.5 0 0 1-3.774 3.244"/><path d="M4 10.95V19a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8.05"/>"#,
    ))
}

/// `stretch-horizontal` – items, flex, justify, distribute
#[inline]
pub const fn stretch_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stretch-horizontal",
        r#"<rect width="20" height="6" x="2" y="4" rx="2"/><rect width="20" height="6" x="2" y="14" rx="2"/>"#,
    ))
}

/// `stretch-vertical` – items, flex, justify, distribute
#[inline]
pub const fn stretch_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stretch-vertical",
        r#"<rect width="6" height="20" x="4" y="2" rx="2"/><rect width="6" height="20" x="14" y="2" rx="2"/>"#,
    ))
}

/// `strikethrough` – alphabet, character, text, font, typography, minus, remove, delete
#[inline]
pub const fn strikethrough() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "strikethrough",
        r#"<path d="M16 4H9a3 3 0 0 0-2.83 4"/><path d="M14 12a4 4 0 0 1 0 8H6"/><line x1="4" x2="20" y1="12" y2="12"/>"#,
    ))
}

/// `stroke-line-cap-butt` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn stroke_line_cap_butt() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stroke-line-cap-butt",
        r#"<path d="M14 12h2"/><path d="M2 12h2"/><path d="M2 4h18a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H2"/><path d="M20 12h2"/><path d="M8 12h2"/>"#,
    ))
}

/// `stroke-line-cap-round` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn stroke_line_cap_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stroke-line-cap-round",
        r#"<path d="M13.99 12H14"/><path d="M2 12h2"/><path d="M2 4h12a8 8 0 0 1 0 16H2"/><path d="M8 12h2"/>"#,
    ))
}

/// `stroke-line-cap-square` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn stroke_line_cap_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stroke-line-cap-square",
        r#"<path d="M13.99 12H14"/><path d="M2 12h2"/><path d="M2 4h18a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H2"/><path d="M8 12h2"/>"#,
    ))
}

/// `stroke-line-join-bevel` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn stroke_line_join_bevel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stroke-line-join-bevel",
        r#"<path d="M11 21v-2.002"/><path d="M3 3h8.002a2.4 2.4 0 0 1 1.704.706l7.588 7.588A2.4 2.4 0 0 1 21 12.998V21"/><path d="M5 13H3"/><path d="M9 13h1a1 1 0 0 1 1 1v1"/>"#,
    ))
}

/// `stroke-line-join-miter` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn stroke_line_join_miter() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stroke-line-join-miter",
        r#"<path d="M11 21v-2.002"/><path d="M3 3h16a2 2 0 0 1 2 2v16"/><path d="M5 13H3"/><path d="M9 13h1a1 1 0 0 1 1 1v1"/>"#,
    ))
}

/// `stroke-line-join-round` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn stroke_line_join_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stroke-line-join-round",
        r#"<path d="M11 21v-2.002"/><path d="M3 3h8a10 10 0 0 1 10 10v8"/><path d="M5 13H3"/><path d="M9 13h1a1 1 0 0 1 1 1v1"/>"#,
    ))
}

/// `stroke-width` – stroke, path, segment, vector, graphics, design, shape, curve
#[inline]
pub const fn stroke_width() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "stroke-width",
        r#"<path d="M3.25 3h17.5"/><rect x="3" y="7" width="18" height="4" rx="1"/><rect x="3" y="15" width="18" height="6" rx="1"/>"#,
    ))
}

/// `subscript` – alphabet, character, text, font, typography, digit, number, numeral
#[inline]
pub const fn subscript() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "subscript",
        r#"<path d="m4 5 8 8"/><path d="m12 5-8 8"/><path d="M20 19h-4c0-1.5.44-2 1.5-2.5S20 15.33 20 14c0-.47-.17-.93-.48-1.29a2.11 2.11 0 0 0-2.62-.44c-.42.24-.74.62-.9 1.07"/>"#,
    ))
}

/// `summary` – brief, abstract, synopsis, report, digest, outline, recap, condensation
#[inline]
pub const fn summary() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "summary",
        r#"<path d="M15 4H7"/><path d="m18 16 3 3-3 3"/><path d="M3 4v13a2 2 0 0 0 2 2h16"/><path d="M7 14h7"/><path d="M7 9h12"/>"#,
    ))
}

/// `sun` – brightness, weather, light, summer
#[inline]
pub const fn sun() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sun",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>"#,
    ))
}

/// `sun-dim` – brightness, dim, low, brightness low
#[inline]
pub const fn sun_dim() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sun-dim",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 4h.01"/><path d="M20 12h.01"/><path d="M12 20h.01"/><path d="M4 12h.01"/><path d="M17.657 6.343h.01"/><path d="M17.657 17.657h.01"/><path d="M6.343 17.657h.01"/><path d="M6.343 6.343h.01"/>"#,
    ))
}

/// `sun-medium` – brightness, medium
#[inline]
pub const fn sun_medium() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sun-medium",
        r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v1"/><path d="M12 20v1"/><path d="M3 12h1"/><path d="M20 12h1"/><path d="m18.364 5.636-.707.707"/><path d="m6.343 17.657-.707.707"/><path d="m5.636 5.636.707.707"/><path d="m17.657 17.657.707.707"/>"#,
    ))
}

/// `sun-moon` – brightness, weather, light, summer, dark, moon, sun, theme
#[inline]
pub const fn sun_moon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sun-moon",
        r#"<path d="M12 2v2"/><path d="M14.837 16.385a6 6 0 1 1-7.223-7.222c.624-.147.97.66.715 1.248a4 4 0 0 0 5.26 5.259c.589-.255 1.396.09 1.248.715"/><path d="M16 12a4 4 0 0 0-4-4"/><path d="m19 5-1.256 1.256"/><path d="M20 12h2"/>"#,
    ))
}

/// `sun-snow` – weather, air conditioning, temperature, hot, cold, seasons
#[inline]
pub const fn sun_snow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sun-snow",
        r#"<path d="M10 21v-1"/><path d="M10 4V3"/><path d="M10 9a3 3 0 0 0 0 6"/><path d="m14 20 1.25-2.5L18 18"/><path d="m14 4 1.25 2.5L18 6"/><path d="m17 21-3-6 1.5-3H22"/><path d="m17 3-3 6 1.5 3"/><path d="M2 12h1"/><path d="m20 10-1.5 2 1.5 2"/><path d="m3.64 18.36.7-.7"/><path d="m4.34 6.34-.7-.7"/>"#,
    ))
}

/// `sunrise` – weather, time, morning, day
#[inline]
pub const fn sunrise() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sunrise",
        r#"<path d="M12 3v6"/><path d="M16 17a4 4 0 0 0-8 0"/><path d="m19.07 9.93-1.41 1.41"/><path d="M2 17h2"/><path d="M20 17h2"/><path d="M22 21H2"/><path d="m4.93 9.93 1.41 1.41"/><path d="m9 6 3-3 3 3"/>"#,
    ))
}

/// `sunset` – weather, time, evening, night
#[inline]
pub const fn sunset() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sunset",
        r#"<path d="M12 9V3"/><path d="m15 6-3 3-3-3"/><path d="M16 17a4 4 0 0 0-8 0"/><path d="m19.07 9.93-1.41 1.41"/><path d="M2 17h2"/><path d="M20 17h2"/><path d="M22 21H2"/><path d="m4.93 9.93 1.41 1.41"/>"#,
    ))
}

/// `superscript` – alphabet, character, text, font, typography, digit, number, numeral
#[inline]
pub const fn superscript() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "superscript",
        r#"<path d="m4 19 8-8"/><path d="m12 19-8-8"/><path d="M20 12h-4c0-1.5.442-2 1.5-2.5S20 8.334 20 7.002c0-.472-.17-.93-.484-1.29a2.105 2.105 0 0 0-2.617-.436c-.42.239-.738.614-.899 1.06"/>"#,
    ))
}

/// `swatch-book` – colors, colours, swatches, pantone, shades, tint, hue, saturation
#[inline]
pub const fn swatch_book() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "swatch-book",
        r#"<path d="M11 17a4 4 0 0 1-8 0V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2Z"/><path d="M16.7 13H19a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H7"/><path d="M7 17h.01"/><path d="m11 8 2.3-2.3a2.4 2.4 0 0 1 3.404.004L18.6 7.6a2.4 2.4 0 0 1 .026 3.434L9.9 19.8"/>"#,
    ))
}

/// `swiss-franc` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn swiss_franc() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "swiss-franc",
        r#"<path d="M10 10h7"/><path d="M10 20V5a1 1 0 0 1 1-1h7"/><path d="M6 16h9"/>"#,
    ))
}

/// `switch-camera` – photo, selfie, front, back
#[inline]
pub const fn switch_camera() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "switch-camera",
        r#"<path d="M11 19H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h5"/><path d="M13 5h7a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-5"/><circle cx="12" cy="12" r="3"/><path d="m18 22-3-3 3-3"/><path d="m6 2 3 3-3 3"/>"#,
    ))
}

/// `sword` – battle, challenge, combat, duel, fantasy, game, knight, melee
#[inline]
pub const fn sword() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "sword",
        r#"<path d="m11 19-6-6"/><path d="m5 21-2-2"/><path d="m8 16-4 4"/><path d="M9.5 17.5 20.414 6.586A2 2 0 0 0 21 5.172V3h-2.172a2 2 0 0 0-1.414.586L6.5 14.5"/>"#,
    ))
}

/// `swords` – battle, challenge, combat, conflict, crossed, duel, faction, fantasy
#[inline]
pub const fn swords() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "swords",
        r#"<path d="m13 19 6-6"/><path d="M14.5 17.5 3.586 6.586A2 2 0 0 1 3 5.172V3h2.172a2 2 0 0 1 1.414.586L17.5 14.5"/><path d="m14.828 6.172 2.586-2.586A2 2 0 0 1 18.828 3H21v2.172a2 2 0 0 1-.586 1.414l-2.586 2.586"/><path d="m16 16 4 4"/><path d="m19 21 2-2"/><path d="m5 14 4 4"/><path d="m5 21-2-2"/><path d="M7.5 16.5 4 20"/>"#,
    ))
}

/// `syringe` – medicine, medical, needle, pump, plunger, nozzle, blood
#[inline]
pub const fn syringe() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "syringe",
        r#"<path d="m18 2 4 4"/><path d="m17 7 3-3"/><path d="M19 9 8.7 19.3c-1 1-2.5 1-3.4 0l-.6-.6c-1-1-1-2.5 0-3.4L15 5"/><path d="m9 11 4 4"/><path d="m5 19-3 3"/><path d="m14 4 6 6"/>"#,
    ))
}

/// `table` – spreadsheet, grid, csv, xls, xlsx, excel
#[inline]
pub const fn table() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table",
        r#"<path d="M12 3v18"/><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/><path d="M3 15h18"/>"#,
    ))
}

/// `table-2` – spreadsheet, grid, csv, xls, xlsx, excel
#[inline]
pub const fn table_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table-2",
        r#"<path d="M3 9h18"/><path d="M9 3v18"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `table-cells-merge` – spreadsheet, grid, csv, xls, xlsx, excel, row
#[inline]
pub const fn table_cells_merge() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table-cells-merge",
        r#"<path d="M12 21v-6"/><path d="M12 9V3"/><path d="M3 15h18"/><path d="M3 9h18"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `table-cells-split` – spreadsheet, grid, csv, xls, xlsx, excel, row
#[inline]
pub const fn table_cells_split() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table-cells-split",
        r#"<path d="M12 15V9"/><path d="M3 15h18"/><path d="M3 9h18"/><rect width="18" height="18" x="3" y="3" rx="2"/>"#,
    ))
}

/// `table-columns-split` – spreadsheet, grid, csv, xls, xlsx, excel, cut, break
#[inline]
pub const fn table_columns_split() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table-columns-split",
        r#"<path d="M14 14v2"/><path d="M14 20v2"/><path d="M14 2v2"/><path d="M14 8v2"/><path d="M2 15h8"/><path d="M2 3h6a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H2"/><path d="M2 9h8"/><path d="M22 15h-4"/><path d="M22 3h-2a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h2"/><path d="M22 9h-4"/><path d="M5 3v18"/>"#,
    ))
}

/// `table-of-contents` – text, typography, typesetting, formatting, writing, lines, paragraph, toc
#[inline]
pub const fn table_of_contents() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table-of-contents",
        r#"<path d="M16 5H3"/><path d="M16 12H3"/><path d="M16 19H3"/><path d="M21 5h.01"/><path d="M21 12h.01"/><path d="M21 19h.01"/>"#,
    ))
}

/// `table-properties` – spreadsheet, grid, csv, xls, xlsx, excel, property list, plist
#[inline]
pub const fn table_properties() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table-properties",
        r#"<path d="M15 3v18"/><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M21 9H3"/><path d="M21 15H3"/>"#,
    ))
}

/// `table-rows-split` – spreadsheet, grid, csv, xls, xlsx, excel, cut, break
#[inline]
pub const fn table_rows_split() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table-rows-split",
        r#"<path d="M14 10h2"/><path d="M15 22v-8"/><path d="M15 2v4"/><path d="M2 10h2"/><path d="M20 10h2"/><path d="M3 19h18"/><path d="M3 22v-6a2 2 135 0 1 2-2h14a2 2 45 0 1 2 2v6"/><path d="M3 2v2a2 2 45 0 0 2 2h14a2 2 135 0 0 2-2V2"/><path d="M8 10h2"/><path d="M9 22v-8"/><path d="M9 2v4"/>"#,
    ))
}

/// `table-tennis` – ping-pong, bat, paddle, racquet, racket, net, bounce, score
#[inline]
pub const fn table_tennis() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "table-tennis",
        r#"<path d="M20.925 15.271A9 9 0 0 0 6.636 4.636L4.775 6.497a6 6 0 0 0 0 8.486l.267.267a.5.5 0 0 1 0 .707l-2.416 2.416a1 1 0 1 0 3.001 3l2.42-2.422a.5.5 0 0 1 .708 0l.267.267a6 6 0 0 0 6.03 1.487"/><path d="M3.79 7.79 14 18"/><circle cx="18" cy="18" r="4"/>"#,
    ))
}

/// `tablet` – device, mobile, screen, display, touchscreen, portable, responsive
#[inline]
pub const fn tablet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tablet",
        r#"<rect width="16" height="20" x="4" y="2" rx="2" ry="2"/><line x1="12" x2="12.01" y1="18" y2="18"/>"#,
    ))
}

/// `tablet-smartphone` – device, mobile, screen, display, touchscreen, portable, responsive, phone
#[inline]
pub const fn tablet_smartphone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tablet-smartphone",
        r#"<path d="M5 4a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2h-4.4"/><path d="M7 18h.01"/><rect x="3" y="8" width="8" height="14" rx="2"/>"#,
    ))
}

/// `tablets` – medicine, medication, drug, prescription, pills, pharmacy
#[inline]
pub const fn tablets() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tablets",
        r#"<circle cx="7" cy="7" r="5"/><circle cx="17" cy="17" r="5"/><path d="M12 17h10"/><path d="m3.46 10.54 7.08-7.08"/>"#,
    ))
}

/// `tag` – label, badge, ticket, mark, sell, selling, promotion, promo
#[inline]
pub const fn tag() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tag",
        r#"<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/>"#,
    ))
}

/// `tag-plus` – label, badge, ticket, mark, sell, selling, promotion, promo
#[inline]
pub const fn tag_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tag-plus",
        r#"<path d="M16 13h6"/><path d="m16.5 6.5-3.914-3.914A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l1.79-1.79"/><path d="M19 10v6"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/>"#,
    ))
}

/// `tag-x` – label, badge, ticket, mark, sell, selling, promotion, promo
#[inline]
pub const fn tag_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tag-x",
        r#"<path d="m16.5 6.5-3.914-3.914A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.43 2.43 0 0 0 3.42 0l1.79-1.79"/><path d="m16.5 10.5 5 5"/><path d="m21.5 10.5-5 5"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/>"#,
    ))
}

/// `tags` – labels, badges, tickets, marks, copy, multiple
#[inline]
pub const fn tags() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tags",
        r#"<path d="M13.172 2a2 2 0 0 1 1.414.586l6.71 6.71a2.4 2.4 0 0 1 0 3.408l-4.592 4.592a2.4 2.4 0 0 1-3.408 0l-6.71-6.71A2 2 0 0 1 6 9.172V3a1 1 0 0 1 1-1z"/><path d="M2 7v6.172a2 2 0 0 0 .586 1.414l6.71 6.71a2.4 2.4 0 0 0 3.191.193"/><circle cx="10.5" cy="6.5" r=".5" fill="currentColor"/>"#,
    ))
}

/// `tally-1` – count, score, enumerate, days, one, 1, first, bar
#[inline]
pub const fn tally_1() -> Icon {
    Icon::Svg(SvgIcon::lucide("tally-1", r#"<path d="M4 4v16"/>"#))
}

/// `tally-2` – count, score, enumerate, days, two, 2, second, double
#[inline]
pub const fn tally_2() -> Icon {
    Icon::Svg(SvgIcon::lucide("tally-2", r#"<path d="M4 4v16"/><path d="M9 4v16"/>"#))
}

/// `tally-3` – count, score, enumerate, days, three, 3, third, triple
#[inline]
pub const fn tally_3() -> Icon {
    Icon::Svg(SvgIcon::lucide("tally-3", r#"<path d="M4 4v16"/><path d="M9 4v16"/><path d="M14 4v16"/>"#))
}

/// `tally-4` – count, score, enumerate, days, 4, fourth, quadruple, bars
#[inline]
pub const fn tally_4() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tally-4",
        r#"<path d="M4 4v16"/><path d="M9 4v16"/><path d="M14 4v16"/><path d="M19 4v16"/>"#,
    ))
}

/// `tally-5` – count, score, enumerate, days, five, 5, fifth, bars
#[inline]
pub const fn tally_5() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tally-5",
        r#"<path d="M4 4v16"/><path d="M9 4v16"/><path d="M14 4v16"/><path d="M19 4v16"/><path d="M22 6 2 18"/>"#,
    ))
}

/// `tangent` – tangential, shape, circle, geometry, trigonometry, bezier curve
#[inline]
pub const fn tangent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tangent",
        r#"<circle cx="17" cy="4" r="2"/><path d="M15.59 5.41 5.41 15.59"/><circle cx="4" cy="17" r="2"/><path d="M12 22s-4-9-1.5-11.5S22 12 22 12"/>"#,
    ))
}

/// `target` – logo, bullseye, deadline, projects, overview, work, productivity, result
#[inline]
pub const fn target() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "target",
        r#"<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="6"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `telescope` – astronomy, space, discovery, exploration, explore, vision, perspective, focus
#[inline]
pub const fn telescope() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "telescope",
        r#"<path d="m10.065 12.493-6.18 1.318a.934.934 0 0 1-1.108-.702l-.537-2.15a1.07 1.07 0 0 1 .691-1.265l13.504-4.44"/><path d="m13.56 11.747 4.332-.924"/><path d="m16 21-3.105-6.21"/><path d="M16.485 5.94a2 2 0 0 1 1.455-2.425l1.09-.272a1 1 0 0 1 1.212.727l1.515 6.06a1 1 0 0 1-.727 1.213l-1.09.272a2 2 0 0 1-2.425-1.455z"/><path d="m6.158 8.633 1.114 4.456"/><path d="m8 21 3.105-6.21"/><circle cx="12" cy="13" r="2"/>"#,
    ))
}

/// `tennis-ball` – court, racquet, racket, net, deuce, love, bounce
#[inline]
pub const fn tennis_ball() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tennis-ball",
        r#"<circle cx="12" cy="12" r="10"/><path d="M2 12A10 10 0 0 0 12 2"/><path d="M22 12a10 10 0 0 0-10 10"/>"#,
    ))
}

/// `tent` – tipi, teepee, wigwam, lodge, camping, campsite, holiday, retreat
#[inline]
pub const fn tent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tent",
        r#"<path d="M3.5 21 14 3"/><path d="M20.5 21 10 3"/><path d="M15.5 21 12 15l-3.5 6"/><path d="M2 21h20"/>"#,
    ))
}

/// `tent-tree` – tipi, teepee, wigwam, lodge, camping, campsite, holiday, retreat
#[inline]
pub const fn tent_tree() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tent-tree",
        r#"<circle cx="4" cy="4" r="2"/><path d="m14 5 3-3 3 3"/><path d="m14 10 3-3 3 3"/><path d="M17 14V2"/><path d="M17 14H7l-5 8h20Z"/><path d="M8 14v8"/><path d="m9 14 5 8"/>"#,
    ))
}

/// `terminal` – coding, programming, development, developer, dev, code, command line, prompt
#[inline]
pub const fn terminal() -> Icon {
    Icon::Svg(SvgIcon::lucide("terminal", r#"<path d="M12 19h8"/><path d="m4 17 6-6-6-6"/>"#))
}

/// `test-tube` – tube, vial, phial, flask, ampoule, ampule, lab, chemistry
#[inline]
pub const fn test_tube() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "test-tube",
        r#"<path d="M14.5 2v17.5c0 1.4-1.1 2.5-2.5 2.5s-2.5-1.1-2.5-2.5V2"/><path d="M8.5 2h7"/><path d="M14.5 16h-5"/>"#,
    ))
}

/// `test-tube-diagonal` – tube, vial, phial, flask, ampoule, ampule, lab, chemistry
#[doc(alias = "test_tube_2")]
#[inline]
pub const fn test_tube_diagonal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "test-tube-diagonal",
        r#"<path d="M21 7 6.82 21.18a2.83 2.83 0 0 1-3.99-.01 2.83 2.83 0 0 1 0-4L17 3"/><path d="m16 2 6 6"/><path d="M12 16H4"/>"#,
    ))
}

/// `test-tubes` – tubes, vials, phials, flasks, ampoules, ampules, lab, chemistry
#[inline]
pub const fn test_tubes() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "test-tubes",
        r#"<path d="M9 2v17.5A2.5 2.5 0 0 1 6.5 22 2.5 2.5 0 0 1 4 19.5V2"/><path d="M20 2v17.5a2.5 2.5 0 0 1-2.5 2.5 2.5 2.5 0 0 1-2.5-2.5V2"/><path d="M3 2h7"/><path d="M14 2h7"/><path d="M9 16H4"/><path d="M20 16h-5"/>"#,
    ))
}

/// `text-align-center` – text, typography, typesetting, formatting, writing, lines, paragraph, alignment
#[doc(alias = "align_center")]
#[inline]
pub const fn text_align_center() -> Icon {
    Icon::Svg(SvgIcon::lucide("text-align-center", r#"<path d="M21 5H3"/><path d="M17 12H7"/><path d="M19 19H5"/>"#))
}

/// `text-align-end` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[doc(alias = "align_right")]
#[inline]
pub const fn text_align_end() -> Icon {
    Icon::Svg(SvgIcon::lucide("text-align-end", r#"<path d="M21 5H3"/><path d="M21 12H9"/><path d="M21 19H7"/>"#))
}

/// `text-align-justify` – text, typography, typesetting, formatting, writing, lines, paragraph, alignment
#[doc(alias = "align_justify")]
#[inline]
pub const fn text_align_justify() -> Icon {
    Icon::Svg(SvgIcon::lucide("text-align-justify", r#"<path d="M3 5h18"/><path d="M3 12h18"/><path d="M3 19h18"/>"#))
}

/// `text-align-justify-center` – text, typography, typesetting, formatting, writing, lines, paragraph, alignment
#[inline]
pub const fn text_align_justify_center() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-align-justify-center",
        r#"<path d="M3 5h18"/><path d="M3 12h18"/><path d="M7 19h10"/>"#,
    ))
}

/// `text-align-justify-end` – text, typography, typesetting, formatting, writing, lines, paragraph, position
#[inline]
pub const fn text_align_justify_end() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-align-justify-end",
        r#"<path d="M3 5h18"/><path d="M3 12h18"/><path d="M11 19h10"/>"#,
    ))
}

/// `text-align-justify-start` – text, typography, typesetting, formatting, writing, lines, paragraph, position
#[inline]
pub const fn text_align_justify_start() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-align-justify-start",
        r#"<path d="M3 5h18"/><path d="M3 12h18"/><path d="M3 19h10"/>"#,
    ))
}

/// `text-align-start` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[doc(alias = "align_left")]
#[doc(alias = "text")]
#[inline]
pub const fn text_align_start() -> Icon {
    Icon::Svg(SvgIcon::lucide("text-align-start", r#"<path d="M21 5H3"/><path d="M15 12H3"/><path d="M17 19H3"/>"#))
}

/// `text-cursor` – select, caret, type, typing, write, writing, edit, insert
#[inline]
pub const fn text_cursor() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-cursor",
        r#"<path d="M17 22h-1a4 4 0 0 1-4-4V6a4 4 0 0 1 4-4h1"/><path d="M7 22h1a4 4 0 0 0 4-4"/><path d="M7 2h1a4 4 0 0 1 4 4"/>"#,
    ))
}

/// `text-cursor-input` – select
#[inline]
pub const fn text_cursor_input() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-cursor-input",
        r#"<path d="M12 20h-1a2 2 0 0 1-2-2 2 2 0 0 1-2 2H6"/><path d="M13 8h7a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-7"/><path d="M5 16H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h1"/><path d="M6 4h1a2 2 0 0 1 2 2 2 2 0 0 1 2-2h1"/><path d="M9 6v12"/>"#,
    ))
}

/// `text-initial` – alphabet, character, text, font, typography, typesetting, formatting, writing
#[doc(alias = "letter_text")]
#[inline]
pub const fn text_initial() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-initial",
        r#"<path d="M15 5h6"/><path d="M15 12h6"/><path d="M3 19h18"/><path d="m3 12 3.553-7.724a.5.5 0 0 1 .894 0L11 12"/><path d="M3.92 10h6.16"/>"#,
    ))
}

/// `text-pen` – edit, modify, update, revise, amend, create, change, write
#[inline]
pub const fn text_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-pen",
        r#"<path d="M12 12H3"/><path d="M21 5H3"/><path d="M21.377 14.626a1 1 0 1 0-3.004-3.004l-5.01 5.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/><path d="M8 19H3"/>"#,
    ))
}

/// `text-quote` – text, typography, typesetting, formatting, writing, lines, paragraph, blockquote
#[inline]
pub const fn text_quote() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-quote",
        r#"<path d="M17 5H3"/><path d="M21 12H8"/><path d="M21 19H8"/><path d="M3 12v7"/>"#,
    ))
}

/// `text-search` – search, magnifier, scan, scanning, browsing, finding, find, lookup
#[inline]
pub const fn text_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-search",
        r#"<path d="M21 5H3"/><path d="M10 12H3"/><path d="M10 19H3"/><circle cx="17" cy="15" r="3"/><path d="m21 19-1.9-1.9"/>"#,
    ))
}

/// `text-wrap` – text, typography, typesetting, formatting, writing, lines, paragraph, words
#[doc(alias = "wrap_text")]
#[inline]
pub const fn text_wrap() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "text-wrap",
        r#"<path d="m16 16-3 3 3 3"/><path d="M3 12h14.5a1 1 0 0 1 0 7H13"/><path d="M3 19h6"/><path d="M3 5h18"/>"#,
    ))
}

/// `theater` – theater, theatre, entertainment, podium, stage, musical
#[inline]
pub const fn theater() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "theater",
        r#"<path d="M2 10s3-3 3-8"/><path d="M22 10s-3-3-3-8"/><path d="M10 2c0 4.4-3.6 8-8 8"/><path d="M14 2c0 4.4 3.6 8 8 8"/><path d="M2 10s2 2 2 5"/><path d="M22 10s-2 2-2 5"/><path d="M8 15h8"/><path d="M2 22v-1a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v1"/><path d="M14 22v-1a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v1"/>"#,
    ))
}

/// `thermometer` – temperature, celsius, fahrenheit, weather
#[inline]
pub const fn thermometer() -> Icon {
    Icon::Svg(SvgIcon::lucide("thermometer", r#"<path d="M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0"/>"#))
}

/// `thermometer-snowflake` – temperature, celsius, fahrenheit, weather, cold, freeze, freezing
#[inline]
pub const fn thermometer_snowflake() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "thermometer-snowflake",
        r#"<path d="m10 20-1.25-2.5L6 18"/><path d="M10 4 8.75 6.5 6 6"/><path d="M10.585 15H10"/><path d="M2 12h6.5L10 9"/><path d="M20 14.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0z"/><path d="m4 10 1.5 2L4 14"/><path d="m7 21 3-6-1.5-3"/><path d="m7 3 3 6h2"/>"#,
    ))
}

/// `thermometer-sun` – temperature, celsius, fahrenheit, weather, warm, hot
#[inline]
pub const fn thermometer_sun() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "thermometer-sun",
        r#"<path d="M12 2v2"/><path d="M12 8a4 4 0 0 0-1.645 7.647"/><path d="M2 12h2"/><path d="M20 14.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0z"/><path d="m4.93 4.93 1.41 1.41"/><path d="m6.34 17.66-1.41 1.41"/>"#,
    ))
}

/// `thumbs-down` – dislike, bad, emotion
#[inline]
pub const fn thumbs_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "thumbs-down",
        r#"<path d="M9 18.12 10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88"/><path d="M17 14V2"/>"#,
    ))
}

/// `thumbs-up` – like, good, emotion, recommend, recommendation
#[inline]
pub const fn thumbs_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "thumbs-up",
        r#"<path d="M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88"/><path d="M7 10v12"/>"#,
    ))
}

/// `tic-tac-toe` – alphabet, character, text, font, typography, game, board, grid
#[inline]
pub const fn tic_tac_toe() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tic-tac-toe",
        r#"<path d="M12 2v20"/><path d="m21 16-5 5"/><path d="m21 21-5-5"/><path d="M22 12H2"/><path d="M8 3 3 8"/><path d="M8 8 3 3"/><circle cx="18.5" cy="5.5" r="2.5"/><circle cx="5.5" cy="18.5" r="2.5"/>"#,
    ))
}

/// `ticket` – entry, pass, voucher, event, concert, show, perforated, dashed
#[inline]
pub const fn ticket() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ticket",
        r#"<path d="M2 9a3 3 0 0 1 0 6v2a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-2a3 3 0 0 1 0-6V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2Z"/><path d="M13 5v2"/><path d="M13 17v2"/><path d="M13 11v2"/>"#,
    ))
}

/// `ticket-check` – entry, pass, voucher, event, concert, show, perforated, dashed
#[inline]
pub const fn ticket_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ticket-check",
        r#"<path d="M2 9a3 3 0 0 1 0 6v2a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-2a3 3 0 0 1 0-6V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2Z"/><path d="m9 12 2 2 4-4"/>"#,
    ))
}

/// `ticket-minus` – entry, pass, voucher, event, concert, show, perforated, dashed
#[inline]
pub const fn ticket_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ticket-minus",
        r#"<path d="M2 9a3 3 0 0 1 0 6v2a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-2a3 3 0 0 1 0-6V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2Z"/><path d="M9 12h6"/>"#,
    ))
}

/// `ticket-percent` – entry, pass, voucher, event, concert, show, perforated, dashed
#[inline]
pub const fn ticket_percent() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ticket-percent",
        r#"<path d="M2 9a3 3 0 1 1 0 6v2a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-2a3 3 0 1 1 0-6V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2Z"/><path d="M9 9h.01"/><path d="m15 9-6 6"/><path d="M15 15h.01"/>"#,
    ))
}

/// `ticket-plus` – entry, pass, voucher, event, concert, show, perforated, dashed
#[inline]
pub const fn ticket_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ticket-plus",
        r#"<path d="M2 9a3 3 0 0 1 0 6v2a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-2a3 3 0 0 1 0-6V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2Z"/><path d="M9 12h6"/><path d="M12 9v6"/>"#,
    ))
}

/// `ticket-slash` – entry, pass, voucher, event, concert, show, perforated, dashed
#[inline]
pub const fn ticket_slash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ticket-slash",
        r#"<path d="M2 9a3 3 0 0 1 0 6v2a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-2a3 3 0 0 1 0-6V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2Z"/><path d="m9.5 14.5 5-5"/>"#,
    ))
}

/// `ticket-x` – entry, pass, voucher, event, concert, show, perforated, dashed
#[inline]
pub const fn ticket_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ticket-x",
        r#"<path d="M2 9a3 3 0 0 1 0 6v2a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-2a3 3 0 0 1 0-6V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2Z"/><path d="m9.5 14.5 5-5"/><path d="m9.5 9.5 5 5"/>"#,
    ))
}

/// `tickets` – trip, travel, pass, entry, voucher, event, concert, show
#[inline]
pub const fn tickets() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tickets",
        r#"<path d="m3.173 8.18 11-5a2 2 0 0 1 2.647.993L18.56 8"/><path d="M6 10V8"/><path d="M6 14v1"/><path d="M6 19v2"/><rect x="2" y="8" width="20" height="13" rx="2"/>"#,
    ))
}

/// `tickets-plane` – plane, trip, airplane, flight, travel, fly, takeoff, vacation
#[inline]
pub const fn tickets_plane() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tickets-plane",
        r#"<path d="M10.5 17h1.227a2 2 0 0 0 1.345-.52L18 12"/><path d="m12 13.5 3.794.506"/><path d="m3.173 8.18 11-5a2 2 0 0 1 2.647.993L18.56 8"/><path d="M6 10V8"/><path d="M6 14v1"/><path d="M6 19v2"/><rect x="2" y="8" width="20" height="13" rx="2"/>"#,
    ))
}

/// `timeline` – tags, history
#[inline]
pub const fn timeline() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "timeline",
        r#"<path d="M4 12h.01"/><path d="M4 16h.01"/><path d="M4 20h.01"/><path d="M4 4h.01"/><path d="M4 8h.01"/><path d="M9.414 13.414a2 2 0 0 0 1.414.586H19a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1h-8.172a2 2 0 0 0-1.414.586L8 12z"/><path d="M9.414 21.414a2 2 0 0 0 1.414.586H19a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1h-8.172a2 2 0 0 0-1.414.586L8 20z"/><path d="M9.414 5.414A2 2 0 0 0 10.828 6H19a1 1 0 0 0 1-1V3a1 1 0 0 0-1-1h-8.172a2 2 0 0 0-1.414.586L8 4z"/>"#,
    ))
}

/// `timer` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn timer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "timer",
        r#"<line x1="10" x2="14" y1="2" y2="2"/><line x1="12" x2="15" y1="14" y2="11"/><circle cx="12" cy="14" r="8"/>"#,
    ))
}

/// `timer-off` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn timer_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "timer-off",
        r#"<path d="M10 2h4"/><path d="M4.6 11a8 8 0 0 0 1.7 8.7 8 8 0 0 0 8.7 1.7"/><path d="M7.4 7.4a8 8 0 0 1 10.3 1 8 8 0 0 1 .9 10.2"/><path d="m2 2 20 20"/><path d="M12 12v-2"/>"#,
    ))
}

/// `timer-reset` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn timer_reset() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "timer-reset",
        r#"<path d="M10 2h4"/><path d="M12 14v-4"/><path d="M4 13a8 8 0 0 1 8-7 8 8 0 1 1-5.3 14L4 17.6"/><path d="M9 17H4v5"/>"#,
    ))
}

/// `toggle-left` – position, placement, left, left edge, leftmost, left side, horizontal, inline
#[inline]
pub const fn toggle_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "toggle-left",
        r#"<circle cx="9" cy="12" r="3"/><rect width="20" height="14" x="2" y="5" rx="7"/>"#,
    ))
}

/// `toggle-right` – position, placement, right, right edge, rightmost, right side, horizontal, inline
#[inline]
pub const fn toggle_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "toggle-right",
        r#"<circle cx="15" cy="12" r="3"/><rect width="20" height="14" x="2" y="5" rx="7"/>"#,
    ))
}

/// `toilet` – toilet, potty, bathroom, washroom
#[inline]
pub const fn toilet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "toilet",
        r#"<path d="M7 12h13a1 1 0 0 1 1 1 5 5 0 0 1-5 5h-.598a.5.5 0 0 0-.424.765l1.544 2.47a.5.5 0 0 1-.424.765H5.402a.5.5 0 0 1-.424-.765L7 18"/><path d="M8 18a5 5 0 0 1-5-5V4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v8"/>"#,
    ))
}

/// `tombstone` – grave, gravestone, headstone, cemetery, graveyard, death, memorial, funeral
#[inline]
pub const fn tombstone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tombstone",
        r#"<path d="M11 10h2"/><path d="M19 21V10a7 7 0 0 0-14 0v11"/><path d="M2 21h20"/><path d="M9 14h6"/>"#,
    ))
}

/// `tool-case` – tools, maintenance, repair
#[inline]
pub const fn tool_case() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tool-case",
        r#"<path d="M10 15h4"/><path d="m14.5 4.058.571-1.429a1 1 0 0 1 1.3-.558l5 2a1 1 0 0 1 .549.534.88.88 0 0 1 .01.765l-2.332 5.83"/><path d="M15.634 11a2 2 0 0 0-.186-.34l-1.17-1.757 1.31-1.656a2 2 0 0 0-2.109-3.165l-2.032.57-1.17-1.758a2 2 0 0 0-3.664 1.028l-.086 2.11-2.032.568a2 2 0 0 0-.155 3.8l1.617.6"/><path d="M4 12.006A1 1 0 0 1 4.994 11H19a1 1 0 0 1 1 1v7a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/>"#,
    ))
}

/// `toolbox` – toolkit, tools, trunk, chest, box, storage, utility, utilities
#[inline]
pub const fn toolbox() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "toolbox",
        r#"<path d="M16 12v4"/><path d="M16 6V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v2"/><path d="M17 6a2 2 0 0 1 1.414.586l3 3A2 2 0 0 1 22 11v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 .586-1.414l3-3A2 2 0 0 1 7 6z"/><path d="M2 14h20"/><path d="M8 12v4"/>"#,
    ))
}

/// `toothbrush` – dental care, oral hygiene, brushing, teeth, dentist, bathroom, toiletries, personal care
#[inline]
pub const fn toothbrush() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "toothbrush",
        r#"<path d="M15 11c-2 2-4 2-6 4l-7 7"/><path d="m22 4-7.414 7.414-2-2A2 2 0 0 1 14 6c0-.512.196-1.024.586-1.414A2 2 0 0 1 16 4a2 2 0 0 1 3.262-1.552l2.152 2.138"/>"#,
    ))
}

/// `toothbrush-sparkles` – dental care, oral hygiene, brushing, teeth, dentist, bathroom, toiletries, personal care
#[inline]
pub const fn toothbrush_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "toothbrush-sparkles",
        r#"<path d="M10 3H8"/><path d="M14.586 11.414 22 4"/><path d="M15 11a8 8 0 0 1-.429.4"/><path d="m2 22 7-7c1.857-1.857 3.714-1.99 5.571-3.6l-1.985-1.986A2 2 0 0 1 14 6a2 2 0 0 1 2-2 2 2 0 0 1 3.262-1.552l2.152 2.138"/><path d="M20 15v4"/><path d="M22 17h-4"/><path d="M4 5v4"/><path d="M6 7H2"/><path d="M9 2v2"/>"#,
    ))
}

/// `tornado` – weather, wind, storm, hurricane
#[inline]
pub const fn tornado() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tornado",
        r#"<path d="M21 4H3"/><path d="M18 8H6"/><path d="M19 12H9"/><path d="M16 16h-6"/><path d="M11 20H9"/>"#,
    ))
}

/// `torus` – donut, doughnut, ring, hollow, 3d, fast food, junk food, snack
#[inline]
pub const fn torus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "torus",
        r#"<ellipse cx="12" cy="11" rx="3" ry="2"/><ellipse cx="12" cy="12.5" rx="10" ry="8.5"/>"#,
    ))
}

/// `touchpad` – trackpad, cursor
#[inline]
pub const fn touchpad() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "touchpad",
        r#"<rect width="20" height="16" x="2" y="4" rx="2"/><path d="M2 14h20"/><path d="M12 20v-6"/>"#,
    ))
}

/// `touchpad-off` – trackpad, cursor, off, disable, hide, restricted, turn off, block
#[inline]
pub const fn touchpad_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "touchpad-off",
        r#"<path d="M12 20v-6"/><path d="M19.656 14H22"/><path d="M2 14h12"/><path d="m2 2 20 20"/><path d="M20 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2"/><path d="M9.656 4H20a2 2 0 0 1 2 2v10.344"/>"#,
    ))
}

/// `towel-rack` – flannel, bathroom, toiletries, sanitation, clean, fresh, dry, laundry
#[inline]
pub const fn towel_rack() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "towel-rack",
        r#"<path d="M22 7h-2"/><path d="M6.5 3h11A2.5 2.5 0 0 1 20 5.5V20a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1V5.5a1 1 0 0 0-5 0V17a1 1 0 0 0 1 1h4"/><path d="M9 7H2"/>"#,
    ))
}

/// `tower-control` – airport, travel, tower, transportation, lighthouse
#[inline]
pub const fn tower_control() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tower-control",
        r#"<path d="M18.2 12.27 20 6H4l1.8 6.27a1 1 0 0 0 .95.73h10.5a1 1 0 0 0 .96-.73Z"/><path d="M8 13v9"/><path d="M16 22v-9"/><path d="m9 6 1 7"/><path d="m15 6-1 7"/><path d="M12 6V2"/><path d="M13 2h-2"/>"#,
    ))
}

/// `toy-brick` – lego, block, addon, plugin, integration
#[inline]
pub const fn toy_brick() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "toy-brick",
        r#"<rect width="18" height="12" x="3" y="8" rx="1"/><path d="M10 8V5c0-.6-.4-1-1-1H6a1 1 0 0 0-1 1v3"/><path d="M19 8V5c0-.6-.4-1-1-1h-3a1 1 0 0 0-1 1v3"/>"#,
    ))
}

/// `tractor` – farming, farmer, ranch, harvest, equipment, vehicle
#[inline]
pub const fn tractor() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tractor",
        r#"<path d="m10 11 11 .9a1 1 0 0 1 .8 1.1l-.665 4.158a1 1 0 0 1-.988.842H20"/><path d="M16 18h-5"/><path d="M18 5a1 1 0 0 0-1 1v5.573"/><path d="M3 4h8.129a1 1 0 0 1 .99.863L13 11.246"/><path d="M4 11V4"/><path d="M7 15h.01"/><path d="M8 10.1V4"/><circle cx="18" cy="18" r="2"/><circle cx="7" cy="15" r="5"/>"#,
    ))
}

/// `traffic-cone` – roadworks, tarmac, safety, block
#[inline]
pub const fn traffic_cone() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "traffic-cone",
        r#"<path d="M16.05 10.966a5 2.5 0 0 1-8.1 0"/><path d="m16.923 14.049 4.48 2.04a1 1 0 0 1 .001 1.831l-8.574 3.9a2 2 0 0 1-1.66 0l-8.574-3.91a1 1 0 0 1 0-1.83l4.484-2.04"/><path d="M16.949 14.14a5 2.5 0 1 1-9.9 0L10.063 3.5a2 2 0 0 1 3.874 0z"/><path d="M9.194 6.57a5 2.5 0 0 0 5.61 0"/>"#,
    ))
}

/// `trailer` – tow, shipping, delivery, haulage, vehicle, equipment, freight
#[inline]
pub const fn trailer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "trailer",
        r#"<path d="M10 11.341V10"/><path d="M14 13v-3"/><path d="M18 17V8a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h2"/><path d="M22 15v1a1 1 0 0 1-1 1H10"/><path d="M6 11.341V10"/><circle cx="8" cy="17" r="2"/>"#,
    ))
}

/// `train-front` – railway, metro, subway, underground, high-speed, bullet, fast, track
#[inline]
pub const fn train_front() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "train-front",
        r#"<path d="M8 3.1V7a4 4 0 0 0 8 0V3.1"/><path d="m9 15-1-1"/><path d="m15 15 1-1"/><path d="M9 19c-2.8 0-5-2.2-5-5v-4a8 8 0 0 1 16 0v4c0 2.8-2.2 5-5 5Z"/><path d="m8 19-2 3"/><path d="m16 19 2 3"/>"#,
    ))
}

/// `train-front-tunnel` – railway, metro, subway, underground, high-speed, bullet, fast, track
#[inline]
pub const fn train_front_tunnel() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "train-front-tunnel",
        r#"<path d="M2 22V12a10 10 0 1 1 20 0v10"/><path d="M15 6.8v1.4a3 2.8 0 1 1-6 0V6.8"/><path d="M10 15h.01"/><path d="M14 15h.01"/><path d="M10 19a4 4 0 0 1-4-4v-3a6 6 0 1 1 12 0v3a4 4 0 0 1-4 4Z"/><path d="m9 19-2 3"/><path d="m15 19 2 3"/>"#,
    ))
}

/// `train-high-speed` – railway, metro, subway, underground, high-speed, bullet, fast, track
#[inline]
pub const fn train_high_speed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "train-high-speed",
        r#"<path d="M2 21h20"/><path d="M2 3c4 0 11 0 18 7 2 2 4 7-2 7H2"/><path d="M2 9h3a1 1 0 0 1 0 4H2"/><path d="M9 4c0 4 3 7 11 7"/>"#,
    ))
}

/// `train-track` – railway, line
#[inline]
pub const fn train_track() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "train-track",
        r#"<path d="M2 17 17 2"/><path d="m2 14 8 8"/><path d="m5 11 8 8"/><path d="m8 8 8 8"/><path d="m11 5 8 8"/><path d="m14 2 8 8"/><path d="M7 22 22 7"/>"#,
    ))
}

/// `tram-front` – railway, metro, subway, underground, track, line, tourism
#[doc(alias = "train")]
#[inline]
pub const fn tram_front() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tram-front",
        r#"<rect width="16" height="16" x="4" y="3" rx="2"/><path d="M4 11h16"/><path d="M12 3v8"/><path d="m8 19-2 3"/><path d="m18 22-2-3"/><path d="M8 15h.01"/><path d="M16 15h.01"/>"#,
    ))
}

/// `transgender` – gender, inclusive
#[inline]
pub const fn transgender() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "transgender",
        r#"<path d="M12 16v6"/><path d="M14 20h-4"/><path d="M18 2h4v4"/><path d="m2 2 7.17 7.17"/><path d="M2 5.355V2h3.357"/><path d="m22 2-7.17 7.17"/><path d="M8 5 5 8"/><circle cx="12" cy="12" r="4"/>"#,
    ))
}

/// `trash` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[doc(alias = "trash_2")]
#[inline]
pub const fn trash() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "trash",
        r#"<path d="M10 11v6"/><path d="M14 11v6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M3 6h18"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>"#,
    ))
}

/// `trash-leaf` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn trash_leaf() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "trash-leaf",
        r#"<path d="M10 11v3.123"/><path d="M12 22c0-1.333.84-2.382 2.31-2.667 1.1-.213 2.236-.889 2.69-1.333"/><path d="M14 11h.01"/><path d="M17 22a4 4 0 0 1-.847-7.91c2.723-.587 3.621-.885 4.568-1.996a.253.253 0 0 1 .426.053c.46 1.067.853 2.459.853 4.353 0 3-2.239 5.5-5 5.5"/><path d="M19 6v2.483"/><path d="M3 6h18"/><path d="M8 22H7a2 2 0 0 1-2-2V6"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>"#,
    ))
}

/// `trash-off` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn trash_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "trash-off",
        r#"<path d="M10 11v6"/><path d="M14 17v-3"/><path d="M16 6V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-1.576.768"/><path d="M19 6v7.344"/><path d="m2 2 20 20"/><path d="M21 6h-9.344"/><path d="M3 6h3"/><path d="M5 6v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-1"/>"#,
    ))
}

/// `tree-deciduous` – tree, forest, park, nature
#[inline]
pub const fn tree_deciduous() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tree-deciduous",
        r#"<path d="M8 19a4 4 0 0 1-2.24-7.32A3.5 3.5 0 0 1 9 6.03V6a3 3 0 1 1 6 0v.04a3.5 3.5 0 0 1 3.24 5.65A4 4 0 0 1 16 19Z"/><path d="M12 19v3"/>"#,
    ))
}

/// `tree-palm` – vacation, leisure, island
#[doc(alias = "palmtree")]
#[inline]
pub const fn tree_palm() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tree-palm",
        r#"<path d="M13 8c0-2.76-2.46-5-5.5-5S2 5.24 2 8h2l1-1 1 1h4"/><path d="M13 7.14A5.82 5.82 0 0 1 16.5 6c3.04 0 5.5 2.24 5.5 5h-3l-1-1-1 1h-3"/><path d="M5.89 9.71c-2.15 2.15-2.3 5.47-.35 7.43l4.24-4.25.7-.7.71-.71 2.12-2.12c-1.95-1.96-5.27-1.8-7.42.35"/><path d="M11 15.5c.5 2.5-.17 4.5-1 6.5h4c2-5.5-.5-12-1-14"/>"#,
    ))
}

/// `tree-pine` – tree, pine, forest, park, nature
#[inline]
pub const fn tree_pine() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tree-pine",
        r#"<path d="m17 14 3 3.3a1 1 0 0 1-.7 1.7H4.7a1 1 0 0 1-.7-1.7L7 14h-.3a1 1 0 0 1-.7-1.7L9 9h-.2A1 1 0 0 1 8 7.3L12 3l4 4.3a1 1 0 0 1-.8 1.7H15l3 3.3a1 1 0 0 1-.7 1.7z"/><path d="M12 22v-3"/>"#,
    ))
}

/// `trees` – tree, forest, park, nature
#[inline]
pub const fn trees() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "trees",
        r#"<path d="M10 10v.2A3 3 0 0 1 8.9 16H5a3 3 0 0 1-1-5.8V10a3 3 0 0 1 6 0"/><path d="M7 16v6"/><path d="M13 19v3"/><path d="M12 19h8.3a1 1 0 0 0 .7-1.7L18 14h.3a1 1 0 0 0 .7-1.7L16 9h.2a1 1 0 0 0 .8-1.7L13 3l-1.4 1.5"/>"#,
    ))
}

/// `trending-down` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn trending_down() -> Icon {
    Icon::Svg(SvgIcon::lucide("trending-down", r#"<path d="M16 17h6v-6"/><path d="m22 17-8.5-8.5-5 5L2 7"/>"#))
}

/// `trending-up` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn trending_up() -> Icon {
    Icon::Svg(SvgIcon::lucide("trending-up", r#"<path d="M16 7h6v6"/><path d="m22 7-8.5 8.5-5-5L2 17"/>"#))
}

/// `trending-up-down` – diagram, graph, visualization, data, analytics, analysis, statistics, presentation
#[inline]
pub const fn trending_up_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "trending-up-down",
        r#"<path d="M14.828 14.828 21 21"/><path d="M21 16v5h-5"/><path d="m21 3-9 9-4-4-6 6"/><path d="M21 8V3h-5"/>"#,
    ))
}

/// `triangle` – equilateral, delta, shape, pyramid, hierarchy
#[inline]
pub const fn triangle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "triangle",
        r#"<path d="M13.73 4a2 2 0 0 0-3.46 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/>"#,
    ))
}

/// `triangle-dashed` – equilateral, delta, shape, pyramid, hierarchy, dashed, dotted, broken line
#[inline]
pub const fn triangle_dashed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "triangle-dashed",
        r#"<path d="M10.17 4.193a2 2 0 0 1 3.666.013"/><path d="M14 21h2"/><path d="m15.874 7.743 1 1.732"/><path d="m18.849 12.952 1 1.732"/><path d="M21.824 18.18a2 2 0 0 1-1.835 2.824"/><path d="M4.024 21a2 2 0 0 1-1.839-2.839"/><path d="m5.136 12.952-1 1.732"/><path d="M8 21h2"/><path d="m8.102 7.743-1 1.732"/>"#,
    ))
}

/// `triangle-exclamation-point` – alert, warning, danger, caution, notice, error, risk, concern
#[doc(alias = "alert_triangle")]
#[doc(alias = "triangle_alert")]
#[inline]
pub const fn triangle_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "triangle-exclamation-point",
        r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>"#,
    ))
}

/// `triangle-right` – direction, movement, horizontal, rightward, rightwards, east, volume, controls
#[inline]
pub const fn triangle_right() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "triangle-right",
        r#"<path d="M22 18a2 2 0 0 1-2 2H3c-1.1 0-1.3-.6-.4-1.3L20.4 4.3c.9-.7 1.6-.4 1.6.7Z"/>"#,
    ))
}

/// `trophy` – prize, sports, winner, achievement, award, champion, celebration, victory
#[inline]
pub const fn trophy() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "trophy",
        r#"<path d="M10 14.66V17a1 1 0 0 1-1 1 2 2 0 0 0-2 2v2"/><path d="M14 14.66V17a1 1 0 0 0 1 1 2 2 0 0 1 2 2v2"/><path d="M17.916 10H19.5A2.5 2.5 0 0 0 22 7.5V5a1 1 0 0 0-1-1h-3"/><path d="M4 22h16"/><path d="M6 9a6 6 0 0 0 12 0V3a1 1 0 0 0-1-1H7a1 1 0 0 0-1 1z"/><path d="M6.084 10H4.5A2.5 2.5 0 0 1 2 7.5V5a1 1 0 0 1 1-1h3"/>"#,
    ))
}

/// `truck` – delivery, van, shipping, haulage, lorry
#[inline]
pub const fn truck() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "truck",
        r#"<path d="M14 18V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v11a1 1 0 0 0 1 1h2"/><path d="M15 18H9"/><path d="M19 18h2a1 1 0 0 0 1-1v-3.65a1 1 0 0 0-.22-.624l-3.48-4.35A1 1 0 0 0 17.52 8H14"/><circle cx="17" cy="18" r="2"/><circle cx="7" cy="18" r="2"/>"#,
    ))
}

/// `truck-electric` – delivery, van, shipping, haulage, lorry, electric
#[inline]
pub const fn truck_electric() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "truck-electric",
        r#"<path d="M14 19V7a2 2 0 0 0-2-2H9"/><path d="M15 19H9"/><path d="M19 19h2a1 1 0 0 0 1-1v-3.65a1 1 0 0 0-.22-.62L18.3 9.38a1 1 0 0 0-.78-.38H14"/><path d="M2 13v5a1 1 0 0 0 1 1h2"/><path d="M4 3 2.15 5.15a.495.495 0 0 0 .35.86h2.15a.47.47 0 0 1 .35.86L3 9.02"/><circle cx="17" cy="19" r="2"/><circle cx="7" cy="19" r="2"/>"#,
    ))
}

/// `tube-lotion` – sunscreen, sunblock, spf, uv, cream, skincare, toothpaste, ointment
#[inline]
pub const fn tube_lotion() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tube-lotion",
        r#"<path d="M15 18v3a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-3"/><path d="M17 2a2 2 0 0 1 1.6 3.2A8 8 0 0 0 17 10v6a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2v-6a8 8 0 0 0-1.6-4.8A2 2 0 0 1 7 2z"/><path d="M7 10a6.47 6.47 0 0 1 5 0 6.47 6.47 0 0 0 5 0"/>"#,
    ))
}

/// `turkish-lira` – currency, money, cash, banknote, funds, finance, payment, balance
#[inline]
pub const fn turkish_lira() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "turkish-lira",
        r#"<path d="m14 10-8 4"/><path d="M14 5 6 9"/><path d="M18 12a8 8 0 0 1-7.003 7.937c-.547.07-.997-.385-.997-.937V4"/>"#,
    ))
}

/// `turntable` – record player, gramophone, stereo, phonograph, vinyl, lp, disc, platter
#[inline]
pub const fn turntable() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "turntable",
        r#"<path d="M10 12.01h.01"/><path d="M18 8v4a8 8 0 0 1-1.07 4"/><circle cx="10" cy="12" r="4"/><rect x="2" y="4" width="20" height="16" rx="2"/>"#,
    ))
}

/// `turtle` – animal, pet, tortoise, slow, speed
#[inline]
pub const fn turtle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "turtle",
        r#"<path d="m12 10 2 4v3a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1v-3a8 8 0 1 0-16 0v3a1 1 0 0 0 1 1h2a1 1 0 0 0 1-1v-3l2-4z"/><path d="M4.82 7.9 8 10"/><path d="M15.18 7.9 12 10"/><path d="M16.93 10H20a2 2 0 0 1 0 4H2"/>"#,
    ))
}

/// `tv` – television, stream, display, widescreen, high-definition, hd, 1080p, 4k
#[inline]
pub const fn tv() -> Icon {
    Icon::Svg(SvgIcon::lucide("tv", r#"<path d="m17 2-5 5-5-5"/><rect width="20" height="15" x="2" y="7" rx="2"/>"#))
}

/// `tv-minimal` – television, stream, display, widescreen, high-definition, hd, 1080p, 4k
#[doc(alias = "tv_2")]
#[inline]
pub const fn tv_minimal() -> Icon {
    Icon::Svg(SvgIcon::lucide("tv-minimal", r#"<path d="M7 21h10"/><rect width="20" height="14" x="2" y="3" rx="2"/>"#))
}

/// `tv-minimal-play` – television, stream, display, widescreen, high-definition, hd, 1080p, 4k
#[inline]
pub const fn tv_minimal_play() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "tv-minimal-play",
        r#"<path d="M15.033 9.44a.647.647 0 0 1 0 1.12l-4.065 2.352a.645.645 0 0 1-.968-.56V7.648a.645.645 0 0 1 .967-.56z"/><path d="M7 21h10"/><rect width="20" height="14" x="2" y="3" rx="2"/>"#,
    ))
}

/// `type` – alphabet, character, text, font, typography
#[inline]
pub const fn type_() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "type",
        r#"<path d="M12 4v16"/><path d="M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2"/><path d="M9 20h6"/>"#,
    ))
}

/// `type-outline` – alphabet, character, text, font, typography, silhouette, profile, contour
#[inline]
pub const fn type_outline() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "type-outline",
        r#"<path d="M14 16.5a.5.5 0 0 0 .5.5h.5a2 2 0 0 1 0 4H9a2 2 0 0 1 0-4h.5a.5.5 0 0 0 .5-.5v-9a.5.5 0 0 0-.5-.5h-3a.5.5 0 0 0-.5.5V8a2 2 0 0 1-4 0V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v3a2 2 0 0 1-4 0v-.5a.5.5 0 0 0-.5-.5h-3a.5.5 0 0 0-.5.5Z"/>"#,
    ))
}

/// `umbrella` – rain, weather, insurance, coverage
#[inline]
pub const fn umbrella() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "umbrella",
        r#"<path d="M12 13v7a2 2 0 0 0 4 0"/><path d="M12 2v2"/><path d="M20.992 13a1 1 0 0 0 .97-1.274 10.284 10.284 0 0 0-19.923 0A1 1 0 0 0 3 13z"/>"#,
    ))
}

/// `umbrella-off` – rain, weather, insurance, coverage, off, disable, hide, restricted
#[inline]
pub const fn umbrella_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "umbrella-off",
        r#"<path d="M12 13v7a2 2 0 0 0 4 0"/><path d="M12 2v2"/><path d="M18.656 13h2.336a1 1 0 0 0 .97-1.274 10.284 10.284 0 0 0-12.07-7.51"/><path d="m2 2 20 20"/><path d="M5.961 5.957a10.28 10.28 0 0 0-3.922 5.769A1 1 0 0 0 3 13h10"/>"#,
    ))
}

/// `underline` – alphabet, character, text, font, typography, format
#[inline]
pub const fn underline() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "underline",
        r#"<path d="M6 4v6a6 6 0 0 0 12 0V4"/><line x1="4" x2="20" y1="20" y2="20"/>"#,
    ))
}

/// `undo` – redo, rerun, history
#[inline]
pub const fn undo() -> Icon {
    Icon::Svg(SvgIcon::lucide("undo", r#"<path d="M3 7v6h6"/><path d="M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13"/>"#))
}

/// `undo-2` – redo, rerun, history, back, return, reverse, revert, direction
#[inline]
pub const fn undo_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "undo-2",
        r#"<path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5 5.5 5.5 0 0 1-5.5 5.5H11"/>"#,
    ))
}

/// `undo-dot` – redo, rerun, history, step, back
#[inline]
pub const fn undo_dot() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "undo-dot",
        r#"<path d="M21 17a9 9 0 0 0-15-6.7L3 13"/><path d="M3 7v6h6"/><circle cx="12" cy="17" r="1"/>"#,
    ))
}

/// `ungroup` – cubes, packages, parts, units, collection, cluster, separate
#[inline]
pub const fn ungroup() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "ungroup",
        r#"<rect x="11" y="14" width="10" height="7" rx="2"/><rect x="3" y="3" width="10" height="7" rx="2"/>"#,
    ))
}

/// `university` – building, education, childhood, school, college, academy, institute
#[doc(alias = "school_2")]
#[inline]
pub const fn university() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "university",
        r#"<path d="M14 21v-3a2 2 0 0 0-4 0v3"/><path d="M18 12h.01"/><path d="M18 16h.01"/><path d="M22 7a1 1 0 0 0-1-1h-2a2 2 0 0 1-1.143-.359L13.143 2.36a2 2 0 0 0-2.286-.001L6.143 5.64A2 2 0 0 1 5 6H3a1 1 0 0 0-1 1v12a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2z"/><path d="M6 12h.01"/><path d="M6 16h.01"/><circle cx="12" cy="10" r="2"/>"#,
    ))
}

/// `unplug` – electricity, energy, electronics, socket, outlet, disconnect
#[inline]
pub const fn unplug() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "unplug",
        r#"<path d="m19 5 3-3"/><path d="m2 22 3-3"/><path d="M6.3 20.3a2.4 2.4 0 0 0 3.4 0L12 18l-6-6-2.3 2.3a2.4 2.4 0 0 0 0 3.4Z"/><path d="M7.5 13.5 10 11"/><path d="M10.5 16.5 13 14"/><path d="m12 6 6 6 2.3-2.3a2.4 2.4 0 0 0 0-3.4l-2.6-2.6a2.4 2.4 0 0 0-3.4 0Z"/>"#,
    ))
}

/// `upload` – file
#[inline]
pub const fn upload() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "upload",
        r#"<path d="M12 3v12"/><path d="m17 8-5-5-5 5"/><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>"#,
    ))
}

/// `usb` – universal, serial, bus, controller, connector, interface
#[inline]
pub const fn usb() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "usb",
        r#"<circle cx="10" cy="7" r="1"/><circle cx="4" cy="20" r="1"/><path d="M4.7 19.3 19 5"/><path d="m21 3-3 1 2 2Z"/><path d="M9.26 7.68 5 12l2 5"/><path d="m10 14 5 2 3.5-3.5"/><path d="m18 12 1-1 1 1-1 1Z"/>"#,
    ))
}

/// `usb-c-port` – universal, serial, bus, controller, connector, interface, socket, plug
#[inline]
pub const fn usb_c_port() -> Icon {
    Icon::Svg(SvgIcon::lucide("usb-c-port", r#"<path d="M6 12h12"/><rect x="2" y="8" width="20" height="8" rx="4"/>"#))
}

/// `user` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user",
        r#"<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>"#,
    ))
}

/// `user-check` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-check",
        r#"<path d="m16 11 2 2 4-4"/><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/>"#,
    ))
}

/// `user-cog` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-cog",
        r#"<path d="M10 15H6a4 4 0 0 0-4 4v2"/><path d="m14.305 16.53.923-.382"/><path d="m15.228 13.852-.923-.383"/><path d="m16.852 12.228-.383-.923"/><path d="m16.852 17.772-.383.924"/><path d="m19.148 12.228.383-.923"/><path d="m19.53 18.696-.382-.924"/><path d="m20.772 13.852.924-.383"/><path d="m20.772 16.148.924.383"/><circle cx="18" cy="15" r="3"/><circle cx="9" cy="7" r="4"/>"#,
    ))
}

/// `user-exclamation-point` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-exclamation-point",
        r#"<path d="M15 15H9a4 4 0 0 0-4 4v2"/><path d="M18.988 13v4"/><path d="M18.988 21h.01"/><circle cx="12" cy="7" r="4"/>"#,
    ))
}

/// `user-group` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_group() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-group",
        r#"<path d="M17 21v-1a2 2 0 0 0-2-2H9a2 2 0 0 0-2 2v1"/><path d="M19 10h1a2 2 0 0 1 2 2v1"/><path d="M5 10H4a2 2 0 0 0-2 2v1"/><circle cx="12" cy="11" r="3"/><circle cx="18" cy="4" r="2"/><circle cx="6" cy="4" r="2"/>"#,
    ))
}

/// `user-key` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_key() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-key",
        r#"<path d="M20 11v6"/><path d="M20 13h2"/><path d="M3 21v-2a4 4 0 0 1 4-4h6a4 4 0 0 1 2.072.578"/><circle cx="10" cy="7" r="4"/><circle cx="20" cy="19" r="2"/>"#,
    ))
}

/// `user-lock` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-lock",
        r#"<path d="M19 16v-2a2 2 0 0 0-4 0v2"/><path d="M9.5 15H7a4 4 0 0 0-4 4v2"/><circle cx="10" cy="7" r="4"/><rect x="13" y="16" width="8" height="5" rx=".899"/>"#,
    ))
}

/// `user-minus` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-minus",
        r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><line x1="22" x2="16" y1="11" y2="11"/>"#,
    ))
}

/// `user-pen` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-pen",
        r#"<path d="M11.5 15H7a4 4 0 0 0-4 4v2"/><path d="M21.378 16.626a1 1 0 0 0-3.004-3.004l-4.01 4.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/><circle cx="10" cy="7" r="4"/>"#,
    ))
}

/// `user-plus` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-plus",
        r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><line x1="19" x2="19" y1="8" y2="14"/><line x1="22" x2="16" y1="11" y2="11"/>"#,
    ))
}

/// `user-round` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_2")]
#[inline]
pub const fn user_round() -> Icon {
    Icon::Svg(SvgIcon::lucide("user-round", r#"<circle cx="12" cy="8" r="5"/><path d="M20 21a8 8 0 0 0-16 0"/>"#))
}

/// `user-round-arrow-left` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_arrow_left() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-arrow-left",
        r#"<path d="m19 16-3 3"/><path d="M2 21a8 8 0 0 1 12.664-6.5"/><path d="M22 19h-6l3 3"/><circle cx="10" cy="8" r="5"/>"#,
    ))
}

/// `user-round-check` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_check_2")]
#[inline]
pub const fn user_round_check() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-check",
        r#"<path d="M2 21a8 8 0 0 1 13.292-6"/><circle cx="10" cy="8" r="5"/><path d="m16 19 2 2 4-4"/>"#,
    ))
}

/// `user-round-clock` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_clock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-clock",
        r#"<path d="M17 15.5v1.7l1 .625"/><path d="M2 21a8 8 0 0 1 6.898-7.924"/><path d="M8.987 12.897a5 5 0 1 1 6.008-4.673"/><circle cx="17" cy="17" r="5"/>"#,
    ))
}

/// `user-round-cog` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_cog_2")]
#[inline]
pub const fn user_round_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-cog",
        r#"<path d="m14.305 19.53.923-.382"/><path d="m15.228 16.852-.923-.383"/><path d="m16.852 15.228-.383-.923"/><path d="m16.852 20.772-.383.924"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.696-.382-.924"/><path d="M2 21a8 8 0 0 1 10.434-7.62"/><path d="m20.772 16.852.924-.383"/><path d="m20.772 19.148.924.383"/><circle cx="10" cy="8" r="5"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `user-round-exclamation-point` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_exclamation_point() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-exclamation-point",
        r#"<path d="M19.99 13v4"/><path d="M19.99 21H20"/><path d="M4 21a8 8 0 0 1 11.99-6.934"/><circle cx="12" cy="8" r="5"/>"#,
    ))
}

/// `user-round-group` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_group() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-group",
        r#"<path d="M17 21a5 5 0 0 0-10 0"/><path d="M22 10.5a3.5 3.5 0 0 0-5.507-2.868"/><path d="M7.507 7.632A3.5 3.5 0 0 0 2 10.5"/><circle cx="12" cy="13" r="3"/><circle cx="18.5" cy="4.5" r="2.5"/><circle cx="5.5" cy="4.5" r="2.5"/>"#,
    ))
}

/// `user-round-key` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_key() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-key",
        r#"<path d="M19 11v6"/><path d="M19 13h2"/><path d="M2 21a8 8 0 0 1 12.868-6.349"/><circle cx="10" cy="8" r="5"/><circle cx="19" cy="19" r="2"/>"#,
    ))
}

/// `user-round-minus` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_minus_2")]
#[inline]
pub const fn user_round_minus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-minus",
        r#"<path d="M2 21a8 8 0 0 1 13.292-6"/><circle cx="10" cy="8" r="5"/><path d="M22 19h-6"/>"#,
    ))
}

/// `user-round-pen` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-pen",
        r#"<path d="M2 21a8 8 0 0 1 10.821-7.487"/><path d="M21.378 16.626a1 1 0 0 0-3.004-3.004l-4.01 4.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/><circle cx="10" cy="8" r="5"/>"#,
    ))
}

/// `user-round-plus` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_plus_2")]
#[inline]
pub const fn user_round_plus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-plus",
        r#"<path d="M2 21a8 8 0 0 1 13.292-6"/><circle cx="10" cy="8" r="5"/><path d="M19 16v6"/><path d="M22 19h-6"/>"#,
    ))
}

/// `user-round-search` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-search",
        r#"<circle cx="10" cy="8" r="5"/><path d="M2 21a8 8 0 0 1 10.434-7.62"/><circle cx="18" cy="18" r="3"/><path d="m22 22-1.9-1.9"/>"#,
    ))
}

/// `user-round-shield` – security, protection, admin, guard, privacy, account, role, permissions
#[inline]
pub const fn user_round_shield() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-shield",
        r#"<path d="M2 21a8 8 0 0 1 8-8 5 5 0 1 1 4.845-3.759"/><path d="M22 17.5c0 2.5-1.75 3.75-3.83 4.474a.5.5 0 0 1-.335-.005C15.75 21.25 14 20 14 17.5V14a.5.5 0 0 1 .5-.499c1 0 2.25-.6 3.12-1.36a.6.6 0 0 1 .76-.001c.875.765 2.12 1.36 3.12 1.36a.5.5 0 0 1 .5.5z"/>"#,
    ))
}

/// `user-round-star` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_star() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-star",
        r#"<path d="M16.051 12.616a1 1 0 0 1 1.909.024l.737 1.452a1 1 0 0 0 .737.535l1.634.256a1 1 0 0 1 .588 1.806l-1.172 1.168a1 1 0 0 0-.282.866l.259 1.613a1 1 0 0 1-1.541 1.134l-1.465-.75a1 1 0 0 0-.912 0l-1.465.75a1 1 0 0 1-1.539-1.133l.258-1.613a1 1 0 0 0-.282-.867l-1.156-1.152a1 1 0 0 1 .572-1.822l1.633-.256a1 1 0 0 0 .737-.535z"/><path d="M2 21a8 8 0 0 1 6.778-7.905"/><path d="M8.927 12.885a5 5 0 1 1 6.061-4.535"/>"#,
    ))
}

/// `user-round-stethoscope` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_round_stethoscope() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-stethoscope",
        r#"<path d="M12 21a2 2.5 0 0 1 4 0"/><path d="M14 13.258V18.5"/><path d="M20 21a8 8 0 0 0-16 0"/><path d="M8 14.08V19"/><circle cx="12" cy="8" r="5"/>"#,
    ))
}

/// `user-round-x` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "user_x_2")]
#[inline]
pub const fn user_round_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-round-x",
        r#"<path d="m16.5 16.5 5 5"/><path d="M2 21a8 8 0 0 1 11.531-7.18"/><path d="m21.5 16.5-5 5"/><circle cx="10" cy="8" r="5"/>"#,
    ))
}

/// `user-search` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_search() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-search",
        r#"<circle cx="10" cy="7" r="4"/><path d="M10.3 15H7a4 4 0 0 0-4 4v2"/><circle cx="17" cy="17" r="3"/><path d="m21 21-1.9-1.9"/>"#,
    ))
}

/// `user-shield` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_shield() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-shield",
        r#"<path d="M10 15H6a4 4 0 0 0-4 4v2"/><path d="M22 17.5c0 2.499-1.75 3.749-3.83 4.474a.5.5 0 0 1-.335-.005c-2.085-.72-3.835-1.97-3.835-4.47V14a.5.5 0 0 1 .5-.499c1 0 2.25-.6 3.12-1.36a.6.6 0 0 1 .76-.001c.875.765 2.12 1.36 3.12 1.36a.5.5 0 0 1 .5.5z"/><circle cx="9" cy="7" r="4"/>"#,
    ))
}

/// `user-star` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_star() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-star",
        r#"<path d="M16.051 12.616a1 1 0 0 1 1.909.024l.737 1.452a1 1 0 0 0 .737.535l1.634.256a1 1 0 0 1 .588 1.806l-1.172 1.168a1 1 0 0 0-.282.866l.259 1.613a1 1 0 0 1-1.541 1.134l-1.465-.75a1 1 0 0 0-.912 0l-1.465.75a1 1 0 0 1-1.539-1.133l.258-1.613a1 1 0 0 0-.282-.866l-1.156-1.153a1 1 0 0 1 .572-1.822l1.633-.256a1 1 0 0 0 .737-.535z"/><path d="M8 15H7a4 4 0 0 0-4 4v2"/><circle cx="10" cy="7" r="4"/>"#,
    ))
}

/// `user-x` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn user_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "user-x",
        r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><line x1="17" x2="22" y1="8" y2="13"/><line x1="22" x2="17" y1="8" y2="13"/>"#,
    ))
}

/// `users` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn users() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "users",
        r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><path d="M16 3.128a4 4 0 0 1 0 7.744"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><circle cx="9" cy="7" r="4"/>"#,
    ))
}

/// `users-collaboration` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn users_collaboration() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "users-collaboration",
        r#"<path d="M12.925 3.047a9 9 0 0 1 7.616 6.11"/><path d="M13 22a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2"/><path d="M3 12a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2"/><path d="M3.889 15.9a9 9 0 0 0 5.247 4.632"/><circle cx="17" cy="14" r="2"/><circle cx="7" cy="4" r="2"/>"#,
    ))
}

/// `users-round` – user, people, identity, individual, personal, person, account, contact
#[doc(alias = "users_2")]
#[inline]
pub const fn users_round() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "users-round",
        r#"<path d="M18 21a8 8 0 0 0-16 0"/><circle cx="10" cy="8" r="5"/><path d="M22 20c0-3.37-2-6.5-4-8a5 5 0 0 0-.45-8.3"/>"#,
    ))
}

/// `users-round-collaboration` – user, people, identity, individual, personal, person, account, contact
#[inline]
pub const fn users_round_collaboration() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "users-round-collaboration",
        r#"<path d="M20.453 8.911a9 9 0 0 0-6.696-5.738"/><path d="M21 22a4 4 0 0 0-8 0"/><path d="M3 12a4 4 0 0 1 7.963-.543"/><path d="M3.889 15.9a9 9 0 0 0 5.247 4.632"/><circle cx="17" cy="15" r="3"/><circle cx="7" cy="5" r="3"/>"#,
    ))
}

/// `utensils` – fork, knife, cutlery, flatware, tableware, silverware, food, restaurant
#[doc(alias = "fork_knife")]
#[inline]
pub const fn utensils() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "utensils",
        r#"<path d="M3 2v7c0 1.1.9 2 2 2h4a2 2 0 0 0 2-2V2"/><path d="M7 2v20"/><path d="M21 15V2a5 5 0 0 0-5 5v6c0 1.1.9 2 2 2zm0 0v7"/>"#,
    ))
}

/// `utensils-crossed` – fork, knife, cutlery, flatware, tableware, silverware, food, restaurant
#[doc(alias = "fork_knife_crossed")]
#[inline]
pub const fn utensils_crossed() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "utensils-crossed",
        r#"<path d="m16 2-2.3 2.3a3 3 0 0 0 0 4.2l1.8 1.8a3 3 0 0 0 4.2 0L22 8"/><path d="M15 15 3.3 3.3a4.2 4.2 0 0 0 0 6l7.3 7.3c.7.7 2 .7 2.8 0zm0 0 7 7"/><path d="m2.1 21.8 6.4-6.3"/><path d="m19 5-7 7"/>"#,
    ))
}

/// `utility-pole` – electricity, energy, transmission line, telegraph pole, power lines, phone
#[inline]
pub const fn utility_pole() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "utility-pole",
        r#"<path d="M12 2v20"/><path d="M2 5h20"/><path d="M3 3v2"/><path d="M7 3v2"/><path d="M17 3v2"/><path d="M21 3v2"/><path d="m19 5-7 7-7-7"/>"#,
    ))
}

/// `van` – minivan, cart, wagon, truck, lorry, trailer, camper, vehicle
#[inline]
pub const fn van() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "van",
        r#"<path d="M13 6v5a1 1 0 0 0 1 1h6.102a1 1 0 0 1 .712.298l.898.91a1 1 0 0 1 .288.702V17a1 1 0 0 1-1 1h-3"/><path d="M5 18H3a1 1 0 0 1-1-1V8a2 2 0 0 1 2-2h12c1.1 0 2.1.8 2.4 1.8l1.176 4.2"/><path d="M9 18h5"/><circle cx="16" cy="18" r="2"/><circle cx="7" cy="18" r="2"/>"#,
    ))
}

/// `variable` – alphabet, character, text, font, typography, code, coding, programming
#[inline]
pub const fn variable() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "variable",
        r#"<path d="M8 21s-4-3-4-9 4-9 4-9"/><path d="M16 3s4 3 4 9-4 9-4 9"/><line x1="15" x2="9" y1="9" y2="15"/><line x1="9" x2="15" y1="9" y2="15"/>"#,
    ))
}

/// `vault` – safe, lockbox, deposit, locker, coffer, strongbox, safety, secure
#[inline]
pub const fn vault() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "vault",
        r#"<rect width="18" height="18" x="3" y="3" rx="2"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/><path d="m7.9 7.9 2.7 2.7"/><circle cx="16.5" cy="7.5" r=".5" fill="currentColor"/><path d="m13.4 10.6 2.7-2.7"/><circle cx="7.5" cy="16.5" r=".5" fill="currentColor"/><path d="m7.9 16.1 2.7-2.7"/><circle cx="16.5" cy="16.5" r=".5" fill="currentColor"/><path d="m13.4 13.4 2.7 2.7"/><circle cx="12" cy="12" r="2"/>"#,
    ))
}

/// `vector-polygon` – map, vector, geometry, coordinates, shape, location, boundary, area
#[inline]
pub const fn vector_polygon() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "vector-polygon",
        r#"<path d="m12.828 4.813 5.344 2.375"/><path d="m15.769 18.153 3.461-8.306"/><path d="m5.687 14.074 7.625 4.852"/><path d="M9.772 5.579 5.228 11.42"/><circle cx="11" cy="4" r="2"/><circle cx="15" cy="20" r="2"/><circle cx="20" cy="8" r="2"/><circle cx="4" cy="13" r="2"/>"#,
    ))
}

/// `vector-square` – shape, geometry, art, width, height, size, calculate, measure
#[inline]
pub const fn vector_square() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "vector-square",
        r#"<path d="M17.055 4.533a24 24 0 0 0-10.11 0"/><path d="M19.467 17.055a24 24 0 0 0 0-10.11"/><path d="M4.533 6.945a24 24 0 0 0 0 10.11"/><path d="M6.945 19.467a24 24 0 0 0 10.11 0"/><circle cx="19" cy="19" r="2"/><circle cx="19" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><circle cx="5" cy="5" r="2"/>"#,
    ))
}

/// `vegan` – alphabet, character, text, font, typography, vegetarian, fruitarian, herbivorous
#[inline]
pub const fn vegan() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "vegan",
        r#"<path d="M16 8q6 0 6-6-6 0-6 6"/><path d="M17.41 3.59a10 10 0 1 0 3 3"/><path d="M2 2a26.6 26.6 0 0 1 10 20c.9-6.82 1.5-9.5 4-14"/>"#,
    ))
}

/// `venetian-mask` – mask, masquerade, impersonate, secret, incognito
#[inline]
pub const fn venetian_mask() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "venetian-mask",
        r#"<path d="M18 11c-1.5 0-2.5.5-3 2"/><path d="M4 6a2 2 0 0 0-2 2v4a5 5 0 0 0 5 5 8 8 0 0 1 5 2 8 8 0 0 1 5-2 5 5 0 0 0 5-5V8a2 2 0 0 0-2-2h-3a8 8 0 0 0-5 2 8 8 0 0 0-5-2z"/><path d="M6 11c1.5 0 2.5.5 3 2"/>"#,
    ))
}

/// `venus` – gender, sex, female, feminine, woman, girl
#[inline]
pub const fn venus() -> Icon {
    Icon::Svg(SvgIcon::lucide("venus", r#"<path d="M12 15v7"/><path d="M9 19h6"/><circle cx="12" cy="9" r="6"/>"#))
}

/// `venus-and-mars` – gender, sex, intersex, androgynous, hermaphrodite
#[inline]
pub const fn venus_and_mars() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "venus-and-mars",
        r#"<path d="M10 20h4"/><path d="M12 16v6"/><path d="M17 2h4v4"/><path d="m21 2-5.46 5.46"/><circle cx="12" cy="11" r="5"/>"#,
    ))
}

/// `vibrate` – smartphone, notification, rumble, haptic feedback, screen
#[inline]
pub const fn vibrate() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "vibrate",
        r#"<path d="m2 8 2 2-2 2 2 2-2 2"/><path d="m22 8-2 2 2 2-2 2 2 2"/><rect x="8" y="5" width="8" height="14" rx="2"/>"#,
    ))
}

/// `vibrate-off` – smartphone, notification, rumble, haptic feedback, screen, off, disable, hide
#[inline]
pub const fn vibrate_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "vibrate-off",
        r#"<path d="M10.657 5H14a2 2 0 0 1 2 2v3.343"/><path d="M16 16v1a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2V8"/><path d="m2 2 20 20"/><path d="m2 8 2 2-2 2 2 2-2 2"/><path d="m22 8-2 2 2 2-2 2 2 2"/>"#,
    ))
}

/// `video` – camera, movie, film, recording, motion picture, camcorder, reel
#[inline]
pub const fn video() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "video",
        r#"<path d="m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5"/><rect x="2" y="6" width="14" height="12" rx="2"/>"#,
    ))
}

/// `video-off` – camera, movie, film, recording, motion picture, camcorder, reel, off
#[inline]
pub const fn video_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "video-off",
        r#"<path d="M10.66 6H14a2 2 0 0 1 2 2v2.5l5.248-3.062A.5.5 0 0 1 22 7.87v8.196"/><path d="M16 16a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h2"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `videotape` – vhs, movie, film, recording, motion picture, showreel, cassette
#[inline]
pub const fn videotape() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "videotape",
        r#"<rect width="20" height="16" x="2" y="4" rx="2"/><path d="M2 8h20"/><circle cx="8" cy="14" r="2"/><path d="M8 12h8"/><circle cx="16" cy="14" r="2"/>"#,
    ))
}

/// `view` – eye, look
#[inline]
pub const fn view() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "view",
        r#"<path d="M21 17v2a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-2"/><path d="M21 7V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v2"/><circle cx="12" cy="12" r="1"/><path d="M18.944 12.33a1 1 0 0 0 0-.66 7.5 7.5 0 0 0-13.888 0 1 1 0 0 0 0 .66 7.5 7.5 0 0 0 13.888 0"/>"#,
    ))
}

/// `virus` – pathogen, infection, disease, illness, contagion, outbreak, pandemic, epidemic
#[inline]
pub const fn virus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "virus",
        r#"<path d="M12 14.991h.01"/><path d="M12 22v-3"/><path d="M12 2v3"/><path d="M13 22h-2"/><path d="M13 2h-2"/><path d="M13.99 10H14"/><path d="m16.5 19.794-1-1.733"/><path d="m16.5 4.205-1 1.732"/><path d="m19.794 16.5-1.732-1"/><path d="m19.794 7.5-1.732 1"/><path d="M2 12h3"/><path d="M2 13v-2"/><path d="M22 12h-3"/><path d="M22 13v-2"/><path d="m4.206 16.5 1.732-1"/><path d="m4.206 7.5 1.732 1"/><path d="m7.5 19.794 1-1.733"/><path d="m7.5 4.205 1 1.732"/><path d="M9 12h.01"/><circle cx="12" cy="12" r="7"/>"#,
    ))
}

/// `virus-off` – pathogen, infection, disease, illness, contagion, outbreak, pandemic, epidemic
#[inline]
pub const fn virus_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "virus-off",
        r#"<path d="M10.01 10h.01"/><path d="M12 14.991h.01"/><path d="M12 22v-3"/><path d="M12 2v3"/><path d="M13 22h-2"/><path d="M13 2h-2"/><path d="m16.5 19.794-1-1.733"/><path d="m16.5 4.205-1 1.732"/><path d="M18.891 13.235a7 7 0 0 0-8.126-8.126"/><path d="m19.794 7.5-1.732 1"/><path d="M2 12h3"/><path d="M2 13v-2"/><path d="m2 2 20 20"/><path d="M22 12h-3"/><path d="M22 13v-2"/><path d="m4.206 16.5 1.732-1"/><path d="m4.206 7.5 1.732 1"/><path d="M7.05 7.05a7 7 0 0 0 9.9 9.9"/><path d="m7.5 19.794 1-1.733"/><path d="M9 12h.01"/>"#,
    ))
}

/// `voicemail` – phone, cassette, tape, reel, recording, audio
#[inline]
pub const fn voicemail() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "voicemail",
        r#"<circle cx="6" cy="12" r="4"/><circle cx="18" cy="12" r="4"/><line x1="6" x2="18" y1="16" y2="16"/>"#,
    ))
}

/// `volleyball` – beach, sand, net, holiday, vacation, summer, soccer, football
#[inline]
pub const fn volleyball() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "volleyball",
        r#"<path d="M11 7a16 16 20 0 1 10.98 4.362"/><path d="M12 12a13 13 0 0 1-8.66 5"/><path d="M16.83 13.634a16 16 0 0 1-9.267 7.328"/><path d="M20.66 17A13 13 0 0 0 12 12a13 13 0 0 1 0-10"/><path d="M8.17 15.366a16 16 0 0 1-1.713-11.69"/><circle cx="12" cy="12" r="10"/>"#,
    ))
}

/// `volume` – music, sound, mute, speaker
#[inline]
pub const fn volume() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "volume",
        r#"<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/>"#,
    ))
}

/// `volume-1` – music, sound, mute, speaker
#[inline]
pub const fn volume_1() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "volume-1",
        r#"<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><path d="M16 9a5 5 0 0 1 0 6"/>"#,
    ))
}

/// `volume-2` – music, sound, mute, speaker
#[inline]
pub const fn volume_2() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "volume-2",
        r#"<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><path d="M16 9a5 5 0 0 1 0 6"/><path d="M19.364 18.364a9 9 0 0 0 0-12.728"/>"#,
    ))
}

/// `volume-off` – music, sound, mute, speaker, off, disable, hide, restricted
#[inline]
pub const fn volume_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "volume-off",
        r#"<path d="M16 9a5 5 0 0 1 .95 2.293"/><path d="M19.364 5.636a9 9 0 0 1 1.889 9.96"/><path d="m2 2 20 20"/><path d="m7 7-.587.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298V11"/><path d="M9.828 4.172A.686.686 0 0 1 11 4.657v.686"/>"#,
    ))
}

/// `volume-x` – music, sound, mute, speaker
#[inline]
pub const fn volume_x() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "volume-x",
        r#"<path d="M11 4.702a.7.7 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.7.7 0 0 0 11 19.298z"/><path d="m16.5 14.5 5-5"/><path d="m16.5 9.5 5 5"/>"#,
    ))
}

/// `vote` – vote, poll, ballot, political, social, check, tick
#[inline]
pub const fn vote() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "vote",
        r#"<path d="m9 12 2 2 4-4"/><path d="M5 7c0-1.1.9-2 2-2h10a2 2 0 0 1 2 2v12H5z"/><path d="M22 19H2"/>"#,
    ))
}

/// `wallet` – money, finance, pocket, budget
#[inline]
pub const fn wallet() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wallet",
        r#"<path d="M19 7V4a1 1 0 0 0-1-1H5a2 2 0 0 0 0 4h15a1 1 0 0 1 1 1v4h-3a2 2 0 0 0 0 4h3a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1"/><path d="M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1v-4"/>"#,
    ))
}

/// `wallet-cards` – money, finance, pocket, budget, wallet, cards, banking, cash
#[inline]
pub const fn wallet_cards() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wallet-cards",
        r#"<path d="M3 11h3.75a2 2 0 0 1 1.6.8l.45.6a4 4 0 0 0 6.4 0l.45-.6a2 2 0 0 1 1.6-.8H21"/><path d="M3 7h18"/><rect x="3" y="3" width="18" height="18" rx="2"/>"#,
    ))
}

/// `wallet-minimal` – money, finance, pocket, budget
#[doc(alias = "wallet_2")]
#[inline]
pub const fn wallet_minimal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wallet-minimal",
        r#"<path d="M17 14h.01"/><path d="M7 7h12a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14"/>"#,
    ))
}

/// `wallpaper` – background, texture, image, art, design, visual, decor, pattern
#[inline]
pub const fn wallpaper() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wallpaper",
        r#"<path d="M12 17v4"/><path d="M8 21h8"/><path d="m9 17 6.1-6.1a2 2 0 0 1 2.81.01L22 15"/><circle cx="8" cy="9" r="2"/><rect x="2" y="3" width="20" height="14" rx="2"/>"#,
    ))
}

/// `wand` – sparkle, magic, ai, stars, glitter, shimmer, twinkle, shine
#[inline]
pub const fn wand() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wand",
        r#"<path d="M15 4V2"/><path d="M15 16v-2"/><path d="M8 9h2"/><path d="M20 9h2"/><path d="M17.8 11.8 19 13"/><path d="M15 9h.01"/><path d="M17.8 6.2 19 5"/><path d="m3 21 9-9"/><path d="M12.2 6.2 11 5"/>"#,
    ))
}

/// `wand-sparkles` – sparkle, magic, ai, stars, glitter, shimmer, twinkle, shine
#[doc(alias = "wand_2")]
#[inline]
pub const fn wand_sparkles() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wand-sparkles",
        r#"<path d="m21.64 3.64-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72"/><path d="m14 7 3 3"/><path d="M5 6v4"/><path d="M19 14v4"/><path d="M10 2v2"/><path d="M7 8H3"/><path d="M21 16h-4"/><path d="M11 3H9"/>"#,
    ))
}

/// `warehouse` – storage, storehouse, depot, depository, repository, stockroom, logistics, building
#[inline]
pub const fn warehouse() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "warehouse",
        r#"<path d="M18 21V10a1 1 0 0 0-1-1H7a1 1 0 0 0-1 1v11"/><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 1.132-1.803l7.95-3.974a2 2 0 0 1 1.837 0l7.948 3.974A2 2 0 0 1 22 8z"/><path d="M6 13h12"/><path d="M6 17h12"/>"#,
    ))
}

/// `warehouse-waves` – storage, storehouse, depot, depository, repository, stockroom, logistics, building
#[inline]
pub const fn warehouse_waves() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "warehouse-waves",
        r#"<path d="M2 11V8a2 2 0 0 1 1.132-1.803l7.95-3.974a2 2 0 0 1 1.837 0l7.948 3.974A2 2 0 0 1 22 8v3"/><path d="M6 11v-1a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1"/><path d="M2 16q2.5 2 5 0t5 0 5 0 5 0"/><path d="M2 21q2.5 2 5 0t5 0 5 0 5 0"/>"#,
    ))
}

/// `washing-machine` – tumble dryer, amenities, electronics, cycle, clothes, rinse, spin, drum
#[inline]
pub const fn washing_machine() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "washing-machine",
        r#"<path d="M3 6h3"/><path d="M17 6h.01"/><rect width="18" height="20" x="3" y="2" rx="2"/><circle cx="12" cy="13" r="5"/><path d="M12 18a2.5 2.5 0 0 0 0-5 2.5 2.5 0 0 1 0-5"/>"#,
    ))
}

/// `watch` – clock, time, hour, minute, second, timestamp, timer, duration
#[inline]
pub const fn watch() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "watch",
        r#"<path d="M12 10v2.2l1.6 1"/><path d="m16.13 7.66-.81-4.05a2 2 0 0 0-2-1.61h-2.68a2 2 0 0 0-2 1.61l-.78 4.05"/><path d="m7.88 16.36.8 4a2 2 0 0 0 2 1.61h2.72a2 2 0 0 0 2-1.61l.81-4.05"/><circle cx="12" cy="12" r="6"/>"#,
    ))
}

/// `waves-arrow-down` – direction, movement, vertical, downward, downwards, south, descend, page down
#[inline]
pub const fn waves_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "waves-arrow-down",
        r#"<path d="M12 3v6l3-3"/><path d="M2 14c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M2 20c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="m9 6 3 3"/>"#,
    ))
}

/// `waves-arrow-up` – direction, movement, vertical, upward, upwards, north, ascend, page up
#[inline]
pub const fn waves_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "waves-arrow-up",
        r#"<path d="M12 3v6"/><path d="M2 14c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M2 20c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="m9 6 3-3 3 3"/>"#,
    ))
}

/// `waves-horizontal` – water, sea, sound, hertz, wavelength, vibrate, ocean, swimming
#[doc(alias = "waves")]
#[inline]
pub const fn waves_horizontal() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "waves-horizontal",
        r#"<path d="M2 12q2.5 2 5 0t5 0 5 0 5 0"/><path d="M2 19q2.5 2 5 0t5 0 5 0 5 0"/><path d="M2 5q2.5 2 5 0t5 0 5 0 5 0"/>"#,
    ))
}

/// `waves-ladder` – swimming, water, pool, lifeguard, ocean, 🌊, 🏊‍♂️, 🏊‍♀️
#[inline]
pub const fn waves_ladder() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "waves-ladder",
        r#"<path d="M19 5a2 2 0 0 0-2 2v11"/><path d="M2 18c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1"/><path d="M7 13h10"/><path d="M7 9h10"/><path d="M9 5a2 2 0 0 0-2 2v11"/>"#,
    ))
}

/// `waves-vertical` – steam, warmth, temperature, burn, hot, boiling, heat, smoke
#[inline]
pub const fn waves_vertical() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "waves-vertical",
        r#"<path d="M12 2q2 2.5 0 5t0 5 0 5 0 5"/><path d="M19 2q2 2.5 0 5t0 5 0 5 0 5"/><path d="M5 2q2 2.5 0 5t0 5 0 5 0 5"/>"#,
    ))
}

/// `waypoints` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn waypoints() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "waypoints",
        r#"<path d="m10.586 5.414-5.172 5.172"/><path d="m18.586 13.414-5.172 5.172"/><path d="M6 12h12"/><circle cx="12" cy="20" r="2"/><circle cx="12" cy="4" r="2"/><circle cx="20" cy="12" r="2"/><circle cx="4" cy="12" r="2"/>"#,
    ))
}

/// `webcam` – camera, security
#[inline]
pub const fn webcam() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "webcam",
        r#"<circle cx="12" cy="10" r="8"/><circle cx="12" cy="10" r="3"/><path d="M7 22h10"/><path d="M12 22v-4"/>"#,
    ))
}

/// `webcam-off` – camera, security, off, disable, hide, restricted, turn off, block
#[inline]
pub const fn webcam_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "webcam-off",
        r#"<path d="M12 22v-4"/><path d="M12.754 7.096a3 3 0 0 1 2.15 2.15"/><path d="M12.863 12.873a3 3 0 0 1-3.736-3.735"/><path d="M16.566 16.57A8 8 0 0 1 5.43 5.433"/><path d="m2 2 20 20"/><path d="M7 22h10"/><path d="M8.478 2.817a8 8 0 0 1 10.705 10.705"/>"#,
    ))
}

/// `webhook` – push, api, interface, callback
#[inline]
pub const fn webhook() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "webhook",
        r#"<path d="M18 16.98h-5.99c-1.1 0-1.95.94-2.48 1.9A4 4 0 0 1 2 17c.01-.7.2-1.4.57-2"/><path d="m6 17 3.13-5.78c.53-.97.1-2.18-.5-3.1a4 4 0 1 1 6.89-4.06"/><path d="m12 6 3.13 5.73C15.66 12.7 16.9 13 18 13a4 4 0 0 1 0 8"/>"#,
    ))
}

/// `webhook-off` – push, api, interface, callback, off, disable, hide, restricted
#[inline]
pub const fn webhook_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "webhook-off",
        r#"<path d="M17 17h-5c-1.09-.02-1.94.92-2.5 1.9A3 3 0 1 1 2.57 15"/><path d="M9 3.4a4 4 0 0 1 6.52.66"/><path d="m6 17 3.1-5.8a2.5 2.5 0 0 0 .057-2.05"/><path d="M20.3 20.3a4 4 0 0 1-2.3.7"/><path d="M18.6 13a4 4 0 0 1 3.357 3.414"/><path d="m12 6 .6 1"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `weight` – mass, heavy, lead, metal, measure, geometry, scales, balance
#[inline]
pub const fn weight() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "weight",
        r#"<circle cx="12" cy="5" r="3"/><path d="M6.5 8a2 2 0 0 0-1.905 1.46L2.1 18.5A2 2 0 0 0 4 21h16a2 2 0 0 0 1.925-2.54L19.4 9.5A2 2 0 0 0 17.48 8Z"/>"#,
    ))
}

/// `weight-tilde` – measure, scale, estimate, load, balance, size, measurement, quantity
#[inline]
pub const fn weight_tilde() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "weight-tilde",
        r#"<path d="M6.5 8a2 2 0 0 0-1.906 1.46L2.1 18.5A2 2 0 0 0 4 21h16a2 2 0 0 0 1.925-2.54L19.4 9.5A2 2 0 0 0 17.48 8z"/><path d="M7.999 15a2.5 2.5 0 0 1 4 0 2.5 2.5 0 0 0 4 0"/><circle cx="12" cy="5" r="3"/>"#,
    ))
}

/// `wheat` – corn, cereal, grain, gluten
#[inline]
pub const fn wheat() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wheat",
        r#"<path d="M2 22 16 8"/><path d="M3.47 12.53 5 11l1.53 1.53a3.5 3.5 0 0 1 0 4.94L5 19l-1.53-1.53a3.5 3.5 0 0 1 0-4.94"/><path d="M7.47 8.53 9 7l1.53 1.53a3.5 3.5 0 0 1 0 4.94L9 15l-1.53-1.53a3.5 3.5 0 0 1 0-4.94"/><path d="M11.47 4.53 13 3l1.53 1.53a3.5 3.5 0 0 1 0 4.94L13 11l-1.53-1.53a3.5 3.5 0 0 1 0-4.94"/><path d="M20 2h2v2a4 4 0 0 1-4 4h-2V6a4 4 0 0 1 4-4"/><path d="M11.47 17.47 13 19l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L5 19l1.53-1.53a3.5 3.5 0 0 1 4.94 0"/><path d="M15.47 13.47 17 15l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L9 15l1.53-1.53a3.5 3.5 0 0 1 4.94 0"/><path d="M19.47 9.47 21 11l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L13 11l1.53-1.53a3.5 3.5 0 0 1 4.94 0"/>"#,
    ))
}

/// `wheat-off` – corn, cereal, grain, gluten, off, disable, hide, restricted
#[inline]
pub const fn wheat_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wheat-off",
        r#"<path d="m2 22 10-10"/><path d="m16 8-1.17 1.17"/><path d="M3.47 12.53 5 11l1.53 1.53a3.5 3.5 0 0 1 0 4.94L5 19l-1.53-1.53a3.5 3.5 0 0 1 0-4.94"/><path d="m8 8-.53.53a3.5 3.5 0 0 0 0 4.94L9 15l1.53-1.53c.55-.55.88-1.25.98-1.97"/><path d="M10.91 5.26c.15-.26.34-.51.56-.73L13 3l1.53 1.53a3.5 3.5 0 0 1 .28 4.62"/><path d="M20 2h2v2a4 4 0 0 1-4 4h-2V6a4 4 0 0 1 4-4"/><path d="M11.47 17.47 13 19l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L5 19l1.53-1.53a3.5 3.5 0 0 1 4.94 0"/><path d="m16 16-.53.53a3.5 3.5 0 0 1-4.94 0L9 15l1.53-1.53a3.5 3.5 0 0 1 1.97-.98"/><path d="M18.74 13.09c.26-.15.51-.34.73-.56L21 11l-1.53-1.53a3.5 3.5 0 0 0-4.62-.28"/><line x1="2" x2="22" y1="2" y2="22"/>"#,
    ))
}

/// `whistle` – alert, signal, sound, blow, noise, coach, trainer, referee
#[inline]
pub const fn whistle() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "whistle",
        r#"<path d="M10 6v4"/><path d="M21 6a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-5.675A7 7 0 1 1 9 6z"/>"#,
    ))
}

/// `whole-word` – alphabet, character, text, font, typography, selection, letters, characters
#[inline]
pub const fn whole_word() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "whole-word",
        r#"<circle cx="7" cy="12" r="3"/><path d="M10 9v6"/><circle cx="17" cy="12" r="3"/><path d="M14 7v8"/><path d="M22 17v1c0 .5-.5 1-1 1H3c-.5 0-1-.5-1-1v-1"/>"#,
    ))
}

/// `wifi` – connection, signal, wireless, network
#[inline]
pub const fn wifi() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wifi",
        r#"<path d="M12 20h.01"/><path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M5 12.859a10 10 0 0 1 14 0"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/>"#,
    ))
}

/// `wifi-cog` – connection, signal, wireless, network, cog, cogwheel, gear, pinion
#[inline]
pub const fn wifi_cog() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wifi-cog",
        r#"<path d="m14.305 19.53.923-.382"/><path d="m15.228 16.852-.923-.383"/><path d="m16.852 15.228-.383-.923"/><path d="m16.852 20.772-.383.924"/><path d="m19.148 15.228.383-.923"/><path d="m19.53 21.696-.382-.924"/><path d="M2 8.82a15 15 0 0 1 20 0"/><path d="m20.772 16.852.924-.383"/><path d="m20.772 19.148.924.383"/><path d="M5 12.859a10 10 0 0 1 10.18-2.342"/><path d="M8.5 16.429a5 5 0 0 1 1.998-1.2"/><circle cx="18" cy="18" r="3"/>"#,
    ))
}

/// `wifi-high` – connection, signal, wireless, network
#[inline]
pub const fn wifi_high() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wifi-high",
        r#"<path d="M12 20h.01"/><path d="M5 12.859a10 10 0 0 1 14 0"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/>"#,
    ))
}

/// `wifi-lock` – connection, signal, wireless, network, lock, padlock, private, privacy
#[inline]
pub const fn wifi_lock() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wifi-lock",
        r#"<path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M20 16v-2a2 2 0 0 0-4 0v2"/><path d="M5 12.859a10 10 0 0 1 8.436-2.756"/><path d="M8.5 16.429a5 5 0 0 1 1.794-1.13"/><rect x="14" y="16" width="8" height="5" rx="1"/>"#,
    ))
}

/// `wifi-low` – connection, signal, wireless, network
#[inline]
pub const fn wifi_low() -> Icon {
    Icon::Svg(SvgIcon::lucide("wifi-low", r#"<path d="M12 20h.01"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/>"#))
}

/// `wifi-off` – connection, signal, wireless, network, off, disable, hide, restricted
#[inline]
pub const fn wifi_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wifi-off",
        r#"<path d="M12 20h.01"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><path d="M5 12.859a10 10 0 0 1 5.17-2.69"/><path d="M19 12.859a10 10 0 0 0-2.007-1.523"/><path d="M2 8.82a15 15 0 0 1 4.177-2.643"/><path d="M22 8.82a15 15 0 0 0-11.288-3.764"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `wifi-pen` – connection, signal, wireless, network, edit, modify, update, revise
#[inline]
pub const fn wifi_pen() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wifi-pen",
        r#"<path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M21.378 16.626a1 1 0 0 0-3.004-3.004l-4.01 4.012a2 2 0 0 0-.506.854l-.837 2.87a.5.5 0 0 0 .62.62l2.87-.837a2 2 0 0 0 .854-.506z"/><path d="M5 12.859a10 10 0 0 1 10.5-2.222"/><path d="M8.5 16.429a5 5 0 0 1 3-1.406"/>"#,
    ))
}

/// `wifi-sync` – connection, signal, wireless, network, synchronize, synchronise, refresh, reload
#[inline]
pub const fn wifi_sync() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wifi-sync",
        r#"<path d="M11.965 10.105v4L13.5 12.5a5 5 0 0 1 8 1.5"/><path d="M11.965 14.105h4"/><path d="M17.965 18.105h4L20.43 19.71a5 5 0 0 1-8-1.5"/><path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M21.965 22.105v-4"/><path d="M5 12.86a10 10 0 0 1 3-2.032"/><path d="M8.5 16.429h.01"/>"#,
    ))
}

/// `wifi-zero` – connection, signal, wireless, network
#[inline]
pub const fn wifi_zero() -> Icon {
    Icon::Svg(SvgIcon::lucide("wifi-zero", r#"<path d="M12 20h.01"/>"#))
}

/// `wind` – weather, air, blow
#[inline]
pub const fn wind() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wind",
        r#"<path d="M12.8 19.6A2 2 0 1 0 14 16H2"/><path d="M17.5 8a2.5 2.5 0 1 1 2 4H2"/><path d="M9.8 4.4A2 2 0 1 1 11 8H2"/>"#,
    ))
}

/// `wind-arrow-down` – weather, air, blow, direction, movement, vertical, downward, downwards
#[inline]
pub const fn wind_arrow_down() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wind-arrow-down",
        r#"<path d="M11 3v6"/><path d="M12.8 20.6A2 2 0 1 0 14 17H2"/><path d="M17.5 9a2.5 2.5 0 1 1 2 4H2"/><path d="m8 6 3 3 3-3"/>"#,
    ))
}

/// `wind-arrow-up` – weather, air, blow, direction, movement, vertical, upward, upwards
#[inline]
pub const fn wind_arrow_up() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wind-arrow-up",
        r#"<path d="M11 3v6"/><path d="M12.8 20.6A2 2 0 1 0 14 17H2"/><path d="M17.5 9a2.5 2.5 0 1 1 2 4H2"/><path d="m8 6 3-3 3 3"/>"#,
    ))
}

/// `wine` – alcohol, beverage, bar, drink, glass, sommelier, vineyard, winery
#[inline]
pub const fn wine() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wine",
        r#"<path d="M8 22h8"/><path d="M7 10h10"/><path d="M12 15v7"/><path d="M12 15a5 5 0 0 0 5-5c0-2-.5-4-2-8H9c-1.5 4-2 6-2 8a5 5 0 0 0 5 5"/>"#,
    ))
}

/// `wine-off` – alcohol, beverage, bar, drink, glass, sommelier, vineyard, winery
#[inline]
pub const fn wine_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wine-off",
        r#"<path d="M8 22h8"/><path d="M7 10h3m7 0h-1.343"/><path d="M12 15v7"/><path d="M7.307 7.307A12.3 12.3 0 0 0 7 10a5 5 0 0 0 7.391 4.391M8.638 2.981Q8.807 2.511 9 2h6c1.5 4 2 6 2 8q-.001.613-.145 1.198"/><line x1="2" x2="22" y1="2" y2="22"/>"#,
    ))
}

/// `workflow` – network, nodes, edges, links, connections, relationships, structure, topology
#[inline]
pub const fn workflow() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "workflow",
        r#"<rect width="8" height="8" x="3" y="3" rx="2"/><path d="M7 11v4a2 2 0 0 0 2 2h4"/><rect width="8" height="8" x="13" y="13" rx="2"/>"#,
    ))
}

/// `worm` – invertebrate, grub, larva, snake, crawl, wiggle, slither, pest control
#[inline]
pub const fn worm() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "worm",
        r#"<path d="m19 12-1.5 3"/><path d="M19.63 18.81 22 20"/><path d="M6.47 8.23a1.68 1.68 0 0 1 2.44 1.93l-.64 2.08a6.76 6.76 0 0 0 10.16 7.67l.42-.27a1 1 0 1 0-2.73-4.21l-.42.27a1.76 1.76 0 0 1-2.63-1.99l.64-2.08A6.66 6.66 0 0 0 3.94 3.9l-.7.4a1 1 0 1 0 2.55 4.34z"/>"#,
    ))
}

/// `wrench` – account, settings, spanner, diy, toolbox, build, construction
#[inline]
pub const fn wrench() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wrench",
        r#"<path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.106-3.105c.32-.322.863-.22.983.218a6 6 0 0 1-8.259 7.057l-7.91 7.91a1 1 0 0 1-2.999-3l7.91-7.91a6 6 0 0 1 7.057-8.259c.438.12.54.662.219.984z"/>"#,
    ))
}

/// `wrench-off` – account, settings, spanner, diy, toolbox, build, construction, off
#[inline]
pub const fn wrench_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "wrench-off",
        r#"<path d="M10.747 5.093a6 6 0 0 1 6.841-2.882c.438.12.54.662.219.984L14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.106-3.105c.32-.322.863-.22.983.218a6 6 0 0 1-2.882 6.842"/><path d="m13.5 13.5-7.88 7.88a1 1 0 0 1-2.999-3l7.88-7.88"/><path d="m2 2 20 20"/>"#,
    ))
}

/// `x` – alphabet, character, text, font, typography, x, remove, delete
#[inline]
pub const fn x() -> Icon {
    Icon::Svg(SvgIcon::lucide("x", r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#))
}

/// `x-line-top` – alphabet, character, text, font, typography, x, remove, delete
#[inline]
pub const fn x_line_top() -> Icon {
    Icon::Svg(SvgIcon::lucide("x-line-top", r#"<path d="M18 4H6"/><path d="M18 8 6 20"/><path d="m6 8 12 12"/>"#))
}

/// `zap` – flash, camera, lightning, electricity, energy, power, quick, thunder
#[inline]
pub const fn zap() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zap",
        r#"<path d="M15.914 4a1.5 1.5 0 0 0-2.474-1.561l-9 9A1.5 1.5 0 0 0 5.5 14h4.002a.5.5 0 0 1 .471.666L8.086 20a1.5 1.5 0 0 0 2.475 1.56l9-9A1.5 1.5 0 0 0 18.5 10h-3.997a.5.5 0 0 1-.472-.667z"/>"#,
    ))
}

/// `zap-off` – flash, camera, lightning, electricity, energy, power, quick, thunder
#[inline]
pub const fn zap_off() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zap-off",
        r#"<path d="M10.768 5.111 13.44 2.44a1.5 1.5 0 0 1 2.474 1.561l-1.633 4.625"/><path d="m18.889 13.232.672-.672A1.5 1.5 0 0 0 18.5 10h-2.844"/><path d="m2 2 20 20"/><path d="m7.94 7.94-3.5 3.499A1.5 1.5 0 0 0 5.5 14h4.002a.5.5 0 0 1 .471.666L8.086 20a1.5 1.5 0 0 0 2.475 1.56l5.5-5.5"/>"#,
    ))
}

/// `zodiac-aquarius` – water bearer, waves, innovation, air, future, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_aquarius() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-aquarius",
        r#"<path d="m2 10 2.456-3.684a.7.7 0 0 1 1.106-.013l2.39 3.413a.7.7 0 0 0 1.096-.001l2.402-3.432a.7.7 0 0 1 1.098 0l2.402 3.432a.7.7 0 0 0 1.098 0l2.389-3.413a.7.7 0 0 1 1.106.013L22 10"/><path d="m2 18.002 2.456-3.684a.7.7 0 0 1 1.106-.013l2.39 3.413a.7.7 0 0 0 1.097 0l2.402-3.432a.7.7 0 0 1 1.098 0l2.402 3.432a.7.7 0 0 0 1.098 0l2.389-3.413a.7.7 0 0 1 1.106.013L22 18.002"/>"#,
    ))
}

/// `zodiac-aries` – ram, horns, fire, energy, initiative, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_aries() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-aries",
        r#"<path d="M12 7.5a4.5 4.5 0 1 1 5 4.5"/><path d="M7 12a4.5 4.5 0 1 1 5-4.5V21"/>"#,
    ))
}

/// `zodiac-cancer` – crab, shell, protection, water, intuition, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_cancer() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-cancer",
        r#"<path d="M21 14.5A9 6.5 0 0 1 5.5 19"/><path d="M3 9.5A9 6.5 0 0 1 18.5 5"/><circle cx="17.5" cy="14.5" r="3.5"/><circle cx="6.5" cy="9.5" r="3.5"/>"#,
    ))
}

/// `zodiac-capricorn` – goat, mountain, ambition, earth, discipline, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_capricorn() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-capricorn",
        r#"<path d="M11 21a3 3 0 0 0 3-3V6.5a1 1 0 0 0-7 0"/><path d="M7 19V6a3 3 0 0 0-3-3"/><circle cx="17" cy="17" r="3"/>"#,
    ))
}

/// `zodiac-gemini` – twins, duality, communication, air, adaptability, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_gemini() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-gemini",
        r#"<path d="M16 4.525v14.948"/><path d="M20 3A17 17 0 0 1 4 3"/><path d="M4 21a17 17 0 0 1 16 0"/><path d="M8 4.525v14.948"/>"#,
    ))
}

/// `zodiac-leo` – lion, crown, leadership, fire, confidence, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_leo() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-leo",
        r#"<path d="M10 16c0-4-3-4.5-3-8a5 5 0 0 1 10 0c0 3.466-3 6.196-3 10a3 3 0 0 0 6 0"/><circle cx="7" cy="16" r="3"/>"#,
    ))
}

/// `zodiac-libra` – scales, balance, justice, air, harmony, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_libra() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-libra",
        r#"<path d="M3 16h6.857c.162-.012.19-.323.038-.38a6 6 0 1 1 4.212 0c-.153.057-.125.368.038.38H21"/><path d="M3 20h18"/>"#,
    ))
}

/// `zodiac-ophiuchus` – serpent, snake holder, healing, knowledge, astronomy, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_ophiuchus() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-ophiuchus",
        r#"<path d="M3 10a6.06 6.06 0 0 1 9 0 6.06 6.06 0 0 0 9 0"/><path d="M6 3v12a6 6 0 0 0 12 0V3"/>"#,
    ))
}

/// `zodiac-pisces` – fish, duality, water, dreams, empathy, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_pisces() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-pisces",
        r#"<path d="M19 21a15 15 0 0 1 0-18"/><path d="M20 12H4"/><path d="M5 3a15 15 0 0 1 0 18"/>"#,
    ))
}

/// `zodiac-sagittarius` – archer, arrow, exploration, fire, philosophy, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_sagittarius() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-sagittarius",
        r#"<path d="M15 3h6v6"/><path d="M21 3 3 21"/><path d="m9 9 6 6"/>"#,
    ))
}

/// `zodiac-scorpio` – scorpion, stinger, intensity, water, transformation, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_scorpio() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-scorpio",
        r#"<path d="M10 19V5.5a1 1 0 0 1 5 0V17a2 2 0 0 0 2 2h5l-3-3"/><path d="m22 19-3 3"/><path d="M5 19V5.5a1 1 0 0 1 5 0"/><path d="M5 5.5A2.5 2.5 0 0 0 2.5 3"/>"#,
    ))
}

/// `zodiac-taurus` – bull, strength, stability, earth, endurance, astrology, star sign, horoscope
#[inline]
pub const fn zodiac_taurus() -> Icon {
    Icon::Svg(SvgIcon::lucide("zodiac-taurus", r#"<circle cx="12" cy="15" r="6"/><path d="M18 3A6 6 0 0 1 6 3"/>"#))
}

/// `zodiac-virgo` – virgin, maiden, harvest, precision, earth, analysis, astrology, star sign
#[inline]
pub const fn zodiac_virgo() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zodiac-virgo",
        r#"<path d="M11 5.5a1 1 0 0 1 5 0V16a5 5 0 0 0 5 5"/><path d="M16 11.5a1 1 0 0 1 5 0V16a5 5 0 0 1-5 5"/><path d="M6 19V6a3 3 0 0 0-3-3"/><path d="M6 5.5a1 1 0 0 1 5 0V19"/>"#,
    ))
}

/// `zoom-in` – plus, add, new, create, +, increase, increment, extra
#[inline]
pub const fn zoom_in() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zoom-in",
        r#"<circle cx="11" cy="11" r="8"/><line x1="21" x2="16.65" y1="21" y2="16.65"/><line x1="11" x2="11" y1="8" y2="14"/><line x1="8" x2="14" y1="11" y2="11"/>"#,
    ))
}

/// `zoom-out` – minus, remove, delete, cancel, erase, subtract, reduce, clear
#[inline]
pub const fn zoom_out() -> Icon {
    Icon::Svg(SvgIcon::lucide(
        "zoom-out",
        r#"<circle cx="11" cy="11" r="8"/><line x1="21" x2="16.65" y1="21" y2="16.65"/><line x1="8" x2="14" y1="11" y2="11"/>"#,
    ))
}

// --- Alte Namen ---

/// Alter Name von [`alarm_clock_check`].
#[doc(hidden)]
#[inline]
pub const fn alarm_check() -> Icon {
    alarm_clock_check()
}

/// Alter Name von [`alarm_clock_minus`].
#[doc(hidden)]
#[inline]
pub const fn alarm_minus() -> Icon {
    alarm_clock_minus()
}

/// Alter Name von [`alarm_clock_plus`].
#[doc(hidden)]
#[inline]
pub const fn alarm_plus() -> Icon {
    alarm_clock_plus()
}

/// Alter Name von [`archive_arrow_up`].
#[doc(hidden)]
#[inline]
pub const fn archive_restore() -> Icon {
    archive_arrow_up()
}

/// Alter Name von [`arrow_down_0_1`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_01() -> Icon {
    arrow_down_0_1()
}

/// Alter Name von [`arrow_down_1_0`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_10() -> Icon {
    arrow_down_1_0()
}

/// Alter Name von [`arrow_down_a_z`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_az() -> Icon {
    arrow_down_a_z()
}

/// Alter Name von [`arrow_down_wide_narrow`].
#[doc(hidden)]
#[inline]
pub const fn sort_desc() -> Icon {
    arrow_down_wide_narrow()
}

/// Alter Name von [`arrow_down_z_a`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_za() -> Icon {
    arrow_down_z_a()
}

/// Alter Name von [`arrow_up_0_1`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_01() -> Icon {
    arrow_up_0_1()
}

/// Alter Name von [`arrow_up_1_0`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_10() -> Icon {
    arrow_up_1_0()
}

/// Alter Name von [`arrow_up_a_z`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_az() -> Icon {
    arrow_up_a_z()
}

/// Alter Name von [`arrow_up_narrow_wide`].
#[doc(hidden)]
#[inline]
pub const fn sort_asc() -> Icon {
    arrow_up_narrow_wide()
}

/// Alter Name von [`arrow_up_z_a`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_za() -> Icon {
    arrow_up_z_a()
}

/// Alter Name von [`arrows_from_axis_dashed_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn unfold_vertical() -> Icon {
    arrows_from_axis_dashed_horizontal()
}

/// Alter Name von [`arrows_from_axis_dashed_vertical`].
#[doc(hidden)]
#[inline]
pub const fn unfold_horizontal() -> Icon {
    arrows_from_axis_dashed_vertical()
}

/// Alter Name von [`arrows_to_axis_dashed_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn fold_vertical() -> Icon {
    arrows_to_axis_dashed_horizontal()
}

/// Alter Name von [`arrows_to_axis_dashed_vertical`].
#[doc(hidden)]
#[inline]
pub const fn fold_horizontal() -> Icon {
    arrows_to_axis_dashed_vertical()
}

/// Alter Name von [`axis_3d`].
#[doc(hidden)]
#[inline]
pub const fn axis_3_d() -> Icon {
    axis_3d()
}

/// Alter Name von [`badge_check`].
#[doc(hidden)]
#[inline]
pub const fn verified() -> Icon {
    badge_check()
}

/// Alter Name von [`badge_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn badge_alert() -> Icon {
    badge_exclamation_point()
}

/// Alter Name von [`badge_question_mark`].
#[doc(hidden)]
#[inline]
pub const fn badge_help() -> Icon {
    badge_question_mark()
}

/// Alter Name von [`battery_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn battery_warning() -> Icon {
    battery_exclamation_point()
}

/// Alter Name von [`between_horizontal_end`].
#[doc(hidden)]
#[inline]
pub const fn between_horizonal_end() -> Icon {
    between_horizontal_end()
}

/// Alter Name von [`between_horizontal_start`].
#[doc(hidden)]
#[inline]
pub const fn between_horizonal_start() -> Icon {
    between_horizontal_start()
}

/// Alter Name von [`book_bookmark`].
#[doc(hidden)]
#[inline]
pub const fn book_marked() -> Icon {
    book_bookmark()
}

/// Alter Name von [`book_dashed`].
#[doc(hidden)]
#[inline]
pub const fn book_template() -> Icon {
    book_dashed()
}

/// Alter Name von [`book_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn book_alert() -> Icon {
    book_exclamation_point()
}

/// Alter Name von [`braces`].
#[doc(hidden)]
#[inline]
pub const fn curly_braces() -> Icon {
    braces()
}

/// Alter Name von [`building_complex`].
#[doc(hidden)]
#[inline]
pub const fn building_2() -> Icon {
    building_complex()
}

/// Alter Name von [`captions`].
#[doc(hidden)]
#[inline]
pub const fn subtitles() -> Icon {
    captions()
}

/// Alter Name von [`carets_to_axis_dashed_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn flip_horizontal_2() -> Icon {
    carets_to_axis_dashed_horizontal()
}

/// Alter Name von [`carets_to_axis_dashed_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn triangles_centerline_dashed_horizontal() -> Icon {
    carets_to_axis_dashed_horizontal()
}

/// Alter Name von [`carets_to_axis_dashed_vertical`].
#[doc(hidden)]
#[inline]
pub const fn flip_vertical_2() -> Icon {
    carets_to_axis_dashed_vertical()
}

/// Alter Name von [`carets_to_axis_dashed_vertical`].
#[doc(hidden)]
#[inline]
pub const fn triangles_centerline_dashed_vertical() -> Icon {
    carets_to_axis_dashed_vertical()
}

/// Alter Name von [`chart_area`].
#[doc(hidden)]
#[inline]
pub const fn area_chart() -> Icon {
    chart_area()
}

/// Alter Name von [`chart_bar`].
#[doc(hidden)]
#[inline]
pub const fn bar_chart_horizontal() -> Icon {
    chart_bar()
}

/// Alter Name von [`chart_bar_big`].
#[doc(hidden)]
#[inline]
pub const fn bar_chart_horizontal_big() -> Icon {
    chart_bar_big()
}

/// Alter Name von [`chart_candlestick`].
#[doc(hidden)]
#[inline]
pub const fn candlestick_chart() -> Icon {
    chart_candlestick()
}

/// Alter Name von [`chart_column`].
#[doc(hidden)]
#[inline]
pub const fn bar_chart_3() -> Icon {
    chart_column()
}

/// Alter Name von [`chart_column_big`].
#[doc(hidden)]
#[inline]
pub const fn bar_chart_big() -> Icon {
    chart_column_big()
}

/// Alter Name von [`chart_column_increasing`].
#[doc(hidden)]
#[inline]
pub const fn bar_chart_4() -> Icon {
    chart_column_increasing()
}

/// Alter Name von [`chart_line`].
#[doc(hidden)]
#[inline]
pub const fn line_chart() -> Icon {
    chart_line()
}

/// Alter Name von [`chart_no_axes_column`].
#[doc(hidden)]
#[inline]
pub const fn bar_chart_2() -> Icon {
    chart_no_axes_column()
}

/// Alter Name von [`chart_no_axes_column_increasing`].
#[doc(hidden)]
#[inline]
pub const fn bar_chart() -> Icon {
    chart_no_axes_column_increasing()
}

/// Alter Name von [`chart_no_axes_gantt`].
#[doc(hidden)]
#[inline]
pub const fn gantt_chart() -> Icon {
    chart_no_axes_gantt()
}

/// Alter Name von [`chart_pie`].
#[doc(hidden)]
#[inline]
pub const fn pie_chart() -> Icon {
    chart_pie()
}

/// Alter Name von [`chart_scatter`].
#[doc(hidden)]
#[inline]
pub const fn scatter_chart() -> Icon {
    chart_scatter()
}

/// Alter Name von [`circle_arrow_down`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_circle() -> Icon {
    circle_arrow_down()
}

/// Alter Name von [`circle_arrow_down_left_exit`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_left_from_circle() -> Icon {
    circle_arrow_down_left_exit()
}

/// Alter Name von [`circle_arrow_down_left_exit`].
#[doc(hidden)]
#[inline]
pub const fn circle_arrow_out_down_left() -> Icon {
    circle_arrow_down_left_exit()
}

/// Alter Name von [`circle_arrow_down_right_exit`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_right_from_circle() -> Icon {
    circle_arrow_down_right_exit()
}

/// Alter Name von [`circle_arrow_down_right_exit`].
#[doc(hidden)]
#[inline]
pub const fn circle_arrow_out_down_right() -> Icon {
    circle_arrow_down_right_exit()
}

/// Alter Name von [`circle_arrow_left`].
#[doc(hidden)]
#[inline]
pub const fn arrow_left_circle() -> Icon {
    circle_arrow_left()
}

/// Alter Name von [`circle_arrow_right`].
#[doc(hidden)]
#[inline]
pub const fn arrow_right_circle() -> Icon {
    circle_arrow_right()
}

/// Alter Name von [`circle_arrow_up`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_circle() -> Icon {
    circle_arrow_up()
}

/// Alter Name von [`circle_arrow_up_left_exit`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_left_from_circle() -> Icon {
    circle_arrow_up_left_exit()
}

/// Alter Name von [`circle_arrow_up_left_exit`].
#[doc(hidden)]
#[inline]
pub const fn circle_arrow_out_up_left() -> Icon {
    circle_arrow_up_left_exit()
}

/// Alter Name von [`circle_arrow_up_right_exit`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_right_from_circle() -> Icon {
    circle_arrow_up_right_exit()
}

/// Alter Name von [`circle_arrow_up_right_exit`].
#[doc(hidden)]
#[inline]
pub const fn circle_arrow_out_up_right() -> Icon {
    circle_arrow_up_right_exit()
}

/// Alter Name von [`circle_check`].
#[doc(hidden)]
#[inline]
pub const fn check_circle_2() -> Icon {
    circle_check()
}

/// Alter Name von [`circle_check_big`].
#[doc(hidden)]
#[inline]
pub const fn check_circle() -> Icon {
    circle_check_big()
}

/// Alter Name von [`circle_chevron_down`].
#[doc(hidden)]
#[inline]
pub const fn chevron_down_circle() -> Icon {
    circle_chevron_down()
}

/// Alter Name von [`circle_chevron_left`].
#[doc(hidden)]
#[inline]
pub const fn chevron_left_circle() -> Icon {
    circle_chevron_left()
}

/// Alter Name von [`circle_chevron_right`].
#[doc(hidden)]
#[inline]
pub const fn chevron_right_circle() -> Icon {
    circle_chevron_right()
}

/// Alter Name von [`circle_chevron_up`].
#[doc(hidden)]
#[inline]
pub const fn chevron_up_circle() -> Icon {
    circle_chevron_up()
}

/// Alter Name von [`circle_divide`].
#[doc(hidden)]
#[inline]
pub const fn divide_circle() -> Icon {
    circle_divide()
}

/// Alter Name von [`circle_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn alert_circle() -> Icon {
    circle_exclamation_point()
}

/// Alter Name von [`circle_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn circle_alert() -> Icon {
    circle_exclamation_point()
}

/// Alter Name von [`circle_gauge`].
#[doc(hidden)]
#[inline]
pub const fn gauge_circle() -> Icon {
    circle_gauge()
}

/// Alter Name von [`circle_letter_c`].
#[doc(hidden)]
#[inline]
pub const fn copyright() -> Icon {
    circle_letter_c()
}

/// Alter Name von [`circle_letter_p`].
#[doc(hidden)]
#[inline]
pub const fn circle_parking() -> Icon {
    circle_letter_p()
}

/// Alter Name von [`circle_letter_p`].
#[doc(hidden)]
#[inline]
pub const fn parking_circle() -> Icon {
    circle_letter_p()
}

/// Alter Name von [`circle_letter_p_off`].
#[doc(hidden)]
#[inline]
pub const fn circle_parking_off() -> Icon {
    circle_letter_p_off()
}

/// Alter Name von [`circle_letter_p_off`].
#[doc(hidden)]
#[inline]
pub const fn parking_circle_off() -> Icon {
    circle_letter_p_off()
}

/// Alter Name von [`circle_minus`].
#[doc(hidden)]
#[inline]
pub const fn minus_circle() -> Icon {
    circle_minus()
}

/// Alter Name von [`circle_pause`].
#[doc(hidden)]
#[inline]
pub const fn pause_circle() -> Icon {
    circle_pause()
}

/// Alter Name von [`circle_percent`].
#[doc(hidden)]
#[inline]
pub const fn percent_circle() -> Icon {
    circle_percent()
}

/// Alter Name von [`circle_play`].
#[doc(hidden)]
#[inline]
pub const fn play_circle() -> Icon {
    circle_play()
}

/// Alter Name von [`circle_plus`].
#[doc(hidden)]
#[inline]
pub const fn plus_circle() -> Icon {
    circle_plus()
}

/// Alter Name von [`circle_power`].
#[doc(hidden)]
#[inline]
pub const fn power_circle() -> Icon {
    circle_power()
}

/// Alter Name von [`circle_question_mark`].
#[doc(hidden)]
#[inline]
pub const fn circle_help() -> Icon {
    circle_question_mark()
}

/// Alter Name von [`circle_question_mark`].
#[doc(hidden)]
#[inline]
pub const fn help_circle() -> Icon {
    circle_question_mark()
}

/// Alter Name von [`circle_slash_2`].
#[doc(hidden)]
#[inline]
pub const fn circle_slashed() -> Icon {
    circle_slash_2()
}

/// Alter Name von [`circle_stop`].
#[doc(hidden)]
#[inline]
pub const fn stop_circle() -> Icon {
    circle_stop()
}

/// Alter Name von [`circle_user`].
#[doc(hidden)]
#[inline]
pub const fn user_circle() -> Icon {
    circle_user()
}

/// Alter Name von [`circle_user_round`].
#[doc(hidden)]
#[inline]
pub const fn user_circle_2() -> Icon {
    circle_user_round()
}

/// Alter Name von [`circle_x`].
#[doc(hidden)]
#[inline]
pub const fn x_circle() -> Icon {
    circle_x()
}

/// Alter Name von [`clipboard_pen`].
#[doc(hidden)]
#[inline]
pub const fn clipboard_edit() -> Icon {
    clipboard_pen()
}

/// Alter Name von [`clipboard_pen_line`].
#[doc(hidden)]
#[inline]
pub const fn clipboard_signature() -> Icon {
    clipboard_pen_line()
}

/// Alter Name von [`clock_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn clock_alert() -> Icon {
    clock_exclamation_point()
}

/// Alter Name von [`cloud_download`].
#[doc(hidden)]
#[inline]
pub const fn download_cloud() -> Icon {
    cloud_download()
}

/// Alter Name von [`cloud_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn cloud_alert() -> Icon {
    cloud_exclamation_point()
}

/// Alter Name von [`cloud_upload`].
#[doc(hidden)]
#[inline]
pub const fn upload_cloud() -> Icon {
    cloud_upload()
}

/// Alter Name von [`code_xml`].
#[doc(hidden)]
#[inline]
pub const fn code_2() -> Icon {
    code_xml()
}

/// Alter Name von [`columns_2`].
#[doc(hidden)]
#[inline]
pub const fn columns() -> Icon {
    columns_2()
}

/// Alter Name von [`columns_3`].
#[doc(hidden)]
#[inline]
pub const fn panels_left_right() -> Icon {
    columns_3()
}

/// Alter Name von [`columns_3_cog`].
#[doc(hidden)]
#[inline]
pub const fn columns_settings() -> Icon {
    columns_3_cog()
}

/// Alter Name von [`columns_3_cog`].
#[doc(hidden)]
#[inline]
pub const fn table_config() -> Icon {
    columns_3_cog()
}

/// Alter Name von [`contact_round`].
#[doc(hidden)]
#[inline]
pub const fn contact_2() -> Icon {
    contact_round()
}

/// Alter Name von [`diamond_percent`].
#[doc(hidden)]
#[inline]
pub const fn percent_diamond() -> Icon {
    diamond_percent()
}

/// Alter Name von [`earth`].
#[doc(hidden)]
#[inline]
pub const fn globe_2() -> Icon {
    earth()
}

/// Alter Name von [`eighth_note`].
#[doc(hidden)]
#[inline]
pub const fn music_2() -> Icon {
    eighth_note()
}

/// Alter Name von [`eighth_notes`].
#[doc(hidden)]
#[inline]
pub const fn music() -> Icon {
    eighth_notes()
}

/// Alter Name von [`ellipsis`].
#[doc(hidden)]
#[inline]
pub const fn more_horizontal() -> Icon {
    ellipsis()
}

/// Alter Name von [`ellipsis_vertical`].
#[doc(hidden)]
#[inline]
pub const fn more_vertical() -> Icon {
    ellipsis_vertical()
}

/// Alter Name von [`face_angry`].
#[doc(hidden)]
#[inline]
pub const fn angry() -> Icon {
    face_angry()
}

/// Alter Name von [`face_expressionless`].
#[doc(hidden)]
#[inline]
pub const fn annoyed() -> Icon {
    face_expressionless()
}

/// Alter Name von [`face_grinning`].
#[doc(hidden)]
#[inline]
pub const fn laugh() -> Icon {
    face_grinning()
}

/// Alter Name von [`face_neutral`].
#[doc(hidden)]
#[inline]
pub const fn meh() -> Icon {
    face_neutral()
}

/// Alter Name von [`face_slightly_frowning`].
#[doc(hidden)]
#[inline]
pub const fn frown() -> Icon {
    face_slightly_frowning()
}

/// Alter Name von [`face_slightly_smiling`].
#[doc(hidden)]
#[inline]
pub const fn smile() -> Icon {
    face_slightly_smiling()
}

/// Alter Name von [`face_slightly_smiling_plus`].
#[doc(hidden)]
#[inline]
pub const fn smile_plus() -> Icon {
    face_slightly_smiling_plus()
}

/// Alter Name von [`file_axis_3d`].
#[doc(hidden)]
#[inline]
pub const fn file_axis_3_d() -> Icon {
    file_axis_3d()
}

/// Alter Name von [`file_badge`].
#[doc(hidden)]
#[inline]
pub const fn file_badge_2() -> Icon {
    file_badge()
}

/// Alter Name von [`file_braces`].
#[doc(hidden)]
#[inline]
pub const fn file_json() -> Icon {
    file_braces()
}

/// Alter Name von [`file_braces_corner`].
#[doc(hidden)]
#[inline]
pub const fn file_json_2() -> Icon {
    file_braces_corner()
}

/// Alter Name von [`file_chart_column`].
#[doc(hidden)]
#[inline]
pub const fn file_bar_chart_2() -> Icon {
    file_chart_column()
}

/// Alter Name von [`file_chart_column_increasing`].
#[doc(hidden)]
#[inline]
pub const fn file_bar_chart() -> Icon {
    file_chart_column_increasing()
}

/// Alter Name von [`file_chart_line`].
#[doc(hidden)]
#[inline]
pub const fn file_line_chart() -> Icon {
    file_chart_line()
}

/// Alter Name von [`file_chart_pie`].
#[doc(hidden)]
#[inline]
pub const fn file_pie_chart() -> Icon {
    file_chart_pie()
}

/// Alter Name von [`file_check_corner`].
#[doc(hidden)]
#[inline]
pub const fn file_check_2() -> Icon {
    file_check_corner()
}

/// Alter Name von [`file_code_corner`].
#[doc(hidden)]
#[inline]
pub const fn file_code_2() -> Icon {
    file_code_corner()
}

/// Alter Name von [`file_cog`].
#[doc(hidden)]
#[inline]
pub const fn file_cog_2() -> Icon {
    file_cog()
}

/// Alter Name von [`file_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn file_warning() -> Icon {
    file_exclamation_point()
}

/// Alter Name von [`file_headphone`].
#[doc(hidden)]
#[inline]
pub const fn file_audio_2() -> Icon {
    file_headphone()
}

/// Alter Name von [`file_headphone`].
#[doc(hidden)]
#[inline]
pub const fn file_audio() -> Icon {
    file_headphone()
}

/// Alter Name von [`file_key`].
#[doc(hidden)]
#[inline]
pub const fn file_key_2() -> Icon {
    file_key()
}

/// Alter Name von [`file_lock`].
#[doc(hidden)]
#[inline]
pub const fn file_lock_2() -> Icon {
    file_lock()
}

/// Alter Name von [`file_minus_corner`].
#[doc(hidden)]
#[inline]
pub const fn file_minus_2() -> Icon {
    file_minus_corner()
}

/// Alter Name von [`file_pen`].
#[doc(hidden)]
#[inline]
pub const fn file_edit() -> Icon {
    file_pen()
}

/// Alter Name von [`file_pen_line`].
#[doc(hidden)]
#[inline]
pub const fn file_signature() -> Icon {
    file_pen_line()
}

/// Alter Name von [`file_play`].
#[doc(hidden)]
#[inline]
pub const fn file_video() -> Icon {
    file_play()
}

/// Alter Name von [`file_plus_corner`].
#[doc(hidden)]
#[inline]
pub const fn file_plus_2() -> Icon {
    file_plus_corner()
}

/// Alter Name von [`file_question_mark`].
#[doc(hidden)]
#[inline]
pub const fn file_question() -> Icon {
    file_question_mark()
}

/// Alter Name von [`file_search_corner`].
#[doc(hidden)]
#[inline]
pub const fn file_search_2() -> Icon {
    file_search_corner()
}

/// Alter Name von [`file_signal`].
#[doc(hidden)]
#[inline]
pub const fn file_volume_2() -> Icon {
    file_signal()
}

/// Alter Name von [`file_type_corner`].
#[doc(hidden)]
#[inline]
pub const fn file_type_2() -> Icon {
    file_type_corner()
}

/// Alter Name von [`file_video_camera`].
#[doc(hidden)]
#[inline]
pub const fn file_video_2() -> Icon {
    file_video_camera()
}

/// Alter Name von [`file_x_corner`].
#[doc(hidden)]
#[inline]
pub const fn file_x_2() -> Icon {
    file_x_corner()
}

/// Alter Name von [`fingerprint_pattern`].
#[doc(hidden)]
#[inline]
pub const fn fingerprint() -> Icon {
    fingerprint_pattern()
}

/// Alter Name von [`folder_cog`].
#[doc(hidden)]
#[inline]
pub const fn folder_cog_2() -> Icon {
    folder_cog()
}

/// Alter Name von [`folder_pen`].
#[doc(hidden)]
#[inline]
pub const fn folder_edit() -> Icon {
    folder_pen()
}

/// Alter Name von [`funnel`].
#[doc(hidden)]
#[inline]
pub const fn filter() -> Icon {
    funnel()
}

/// Alter Name von [`funnel_x`].
#[doc(hidden)]
#[inline]
pub const fn filter_x() -> Icon {
    funnel_x()
}

/// Alter Name von [`git_commit_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn git_commit() -> Icon {
    git_commit_horizontal()
}

/// Alter Name von [`grid_2x2`].
#[doc(hidden)]
#[inline]
pub const fn grid_2_x_2() -> Icon {
    grid_2x2()
}

/// Alter Name von [`grid_2x2_check`].
#[doc(hidden)]
#[inline]
pub const fn grid_2_x_2_check() -> Icon {
    grid_2x2_check()
}

/// Alter Name von [`grid_2x2_plus`].
#[doc(hidden)]
#[inline]
pub const fn grid_2_x_2_plus() -> Icon {
    grid_2x2_plus()
}

/// Alter Name von [`grid_2x2_x`].
#[doc(hidden)]
#[inline]
pub const fn grid_2_x_2_x() -> Icon {
    grid_2x2_x()
}

/// Alter Name von [`grid_3x2`].
#[doc(hidden)]
#[inline]
pub const fn grid_3_x_2() -> Icon {
    grid_3x2()
}

/// Alter Name von [`grid_3x3`].
#[doc(hidden)]
#[inline]
pub const fn grid_3_x_3() -> Icon {
    grid_3x3()
}

/// Alter Name von [`grid_3x3`].
#[doc(hidden)]
#[inline]
pub const fn grid() -> Icon {
    grid_3x3()
}

/// Alter Name von [`grid_3x3_off`].
#[doc(hidden)]
#[inline]
pub const fn grid_3_x_3_off() -> Icon {
    grid_3x3_off()
}

/// Alter Name von [`half_note`].
#[doc(hidden)]
#[inline]
pub const fn music_3() -> Icon {
    half_note()
}

/// Alter Name von [`hand_grab`].
#[doc(hidden)]
#[inline]
pub const fn grab() -> Icon {
    hand_grab()
}

/// Alter Name von [`hand_helping`].
#[doc(hidden)]
#[inline]
pub const fn helping_hand() -> Icon {
    hand_helping()
}

/// Alter Name von [`hockey_stick`].
#[doc(hidden)]
#[inline]
pub const fn ice_hockey() -> Icon {
    hockey_stick()
}

/// Alter Name von [`house`].
#[doc(hidden)]
#[inline]
pub const fn home() -> Icon {
    house()
}

/// Alter Name von [`ice_cream_bowl`].
#[doc(hidden)]
#[inline]
pub const fn ice_cream_2() -> Icon {
    ice_cream_bowl()
}

/// Alter Name von [`ice_cream_cone`].
#[doc(hidden)]
#[inline]
pub const fn ice_cream() -> Icon {
    ice_cream_cone()
}

/// Alter Name von [`laptop_minimal`].
#[doc(hidden)]
#[inline]
pub const fn laptop_2() -> Icon {
    laptop_minimal()
}

/// Alter Name von [`layers`].
#[doc(hidden)]
#[inline]
pub const fn layers_3() -> Icon {
    layers()
}

/// Alter Name von [`letter_b`].
#[doc(hidden)]
#[inline]
pub const fn bold() -> Icon {
    letter_b()
}

/// Alter Name von [`letter_h`].
#[doc(hidden)]
#[inline]
pub const fn heading() -> Icon {
    letter_h()
}

/// Alter Name von [`link_broken`].
#[doc(hidden)]
#[inline]
pub const fn unlink() -> Icon {
    link_broken()
}

/// Alter Name von [`link_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn link_2() -> Icon {
    link_horizontal()
}

/// Alter Name von [`link_horizontal_broken`].
#[doc(hidden)]
#[inline]
pub const fn unlink_2() -> Icon {
    link_horizontal_broken()
}

/// Alter Name von [`link_horizontal_off`].
#[doc(hidden)]
#[inline]
pub const fn link_2_off() -> Icon {
    link_horizontal_off()
}

/// Alter Name von [`list_indent_decrease`].
#[doc(hidden)]
#[inline]
pub const fn indent_decrease() -> Icon {
    list_indent_decrease()
}

/// Alter Name von [`list_indent_decrease`].
#[doc(hidden)]
#[inline]
pub const fn outdent() -> Icon {
    list_indent_decrease()
}

/// Alter Name von [`list_indent_increase`].
#[doc(hidden)]
#[inline]
pub const fn indent_increase() -> Icon {
    list_indent_increase()
}

/// Alter Name von [`list_indent_increase`].
#[doc(hidden)]
#[inline]
pub const fn indent() -> Icon {
    list_indent_increase()
}

/// Alter Name von [`loader_circle`].
#[doc(hidden)]
#[inline]
pub const fn loader_2() -> Icon {
    loader_circle()
}

/// Alter Name von [`lock_keyhole_open`].
#[doc(hidden)]
#[inline]
pub const fn unlock_keyhole() -> Icon {
    lock_keyhole_open()
}

/// Alter Name von [`lock_open`].
#[doc(hidden)]
#[inline]
pub const fn unlock() -> Icon {
    lock_open()
}

/// Alter Name von [`mail_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn mail_alert() -> Icon {
    mail_exclamation_point()
}

/// Alter Name von [`mail_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn mail_warning() -> Icon {
    mail_exclamation_point()
}

/// Alter Name von [`mail_question_mark`].
#[doc(hidden)]
#[inline]
pub const fn mail_question() -> Icon {
    mail_question_mark()
}

/// Alter Name von [`map_pin_pen`].
#[doc(hidden)]
#[inline]
pub const fn location_edit() -> Icon {
    map_pin_pen()
}

/// Alter Name von [`message_circle_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn message_circle_alert() -> Icon {
    message_circle_exclamation_point()
}

/// Alter Name von [`message_circle_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn message_circle_warning() -> Icon {
    message_circle_exclamation_point()
}

/// Alter Name von [`message_circle_question_mark`].
#[doc(hidden)]
#[inline]
pub const fn message_circle_question() -> Icon {
    message_circle_question_mark()
}

/// Alter Name von [`message_square_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn message_square_alert() -> Icon {
    message_square_exclamation_point()
}

/// Alter Name von [`message_square_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn message_square_warning() -> Icon {
    message_square_exclamation_point()
}

/// Alter Name von [`mic_signal`].
#[doc(hidden)]
#[inline]
pub const fn podcast() -> Icon {
    mic_signal()
}

/// Alter Name von [`mic_vocal`].
#[doc(hidden)]
#[inline]
pub const fn mic_2() -> Icon {
    mic_vocal()
}

/// Alter Name von [`move_3d`].
#[doc(hidden)]
#[inline]
pub const fn move_3_d() -> Icon {
    move_3d()
}

/// Alter Name von [`navigation_vertical`].
#[doc(hidden)]
#[inline]
pub const fn navigation_2() -> Icon {
    navigation_vertical()
}

/// Alter Name von [`navigation_vertical_off`].
#[doc(hidden)]
#[inline]
pub const fn navigation_2_off() -> Icon {
    navigation_vertical_off()
}

/// Alter Name von [`octagon_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn alert_octagon() -> Icon {
    octagon_exclamation_point()
}

/// Alter Name von [`octagon_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn octagon_alert() -> Icon {
    octagon_exclamation_point()
}

/// Alter Name von [`octagon_pause`].
#[doc(hidden)]
#[inline]
pub const fn pause_octagon() -> Icon {
    octagon_pause()
}

/// Alter Name von [`octagon_x`].
#[doc(hidden)]
#[inline]
pub const fn x_octagon() -> Icon {
    octagon_x()
}

/// Alter Name von [`paintbrush_vertical`].
#[doc(hidden)]
#[inline]
pub const fn paintbrush_2() -> Icon {
    paintbrush_vertical()
}

/// Alter Name von [`panel_bottom_dashed`].
#[doc(hidden)]
#[inline]
pub const fn panel_bottom_inactive() -> Icon {
    panel_bottom_dashed()
}

/// Alter Name von [`panel_left`].
#[doc(hidden)]
#[inline]
pub const fn sidebar() -> Icon {
    panel_left()
}

/// Alter Name von [`panel_left_close`].
#[doc(hidden)]
#[inline]
pub const fn sidebar_close() -> Icon {
    panel_left_close()
}

/// Alter Name von [`panel_left_dashed`].
#[doc(hidden)]
#[inline]
pub const fn panel_left_inactive() -> Icon {
    panel_left_dashed()
}

/// Alter Name von [`panel_left_open`].
#[doc(hidden)]
#[inline]
pub const fn sidebar_open() -> Icon {
    panel_left_open()
}

/// Alter Name von [`panel_right_dashed`].
#[doc(hidden)]
#[inline]
pub const fn panel_right_inactive() -> Icon {
    panel_right_dashed()
}

/// Alter Name von [`panel_top_dashed`].
#[doc(hidden)]
#[inline]
pub const fn panel_top_inactive() -> Icon {
    panel_top_dashed()
}

/// Alter Name von [`panels_top_left`].
#[doc(hidden)]
#[inline]
pub const fn layout() -> Icon {
    panels_top_left()
}

/// Alter Name von [`pen`].
#[doc(hidden)]
#[inline]
pub const fn edit_2() -> Icon {
    pen()
}

/// Alter Name von [`pen_line`].
#[doc(hidden)]
#[inline]
pub const fn edit_3() -> Icon {
    pen_line()
}

/// Alter Name von [`person_arms_spread`].
#[doc(hidden)]
#[inline]
pub const fn person_standing() -> Icon {
    person_arms_spread()
}

/// Alter Name von [`person_cycling`].
#[doc(hidden)]
#[inline]
pub const fn bike() -> Icon {
    person_cycling()
}

/// Alter Name von [`person_wheelchair_mobility`].
#[doc(hidden)]
#[inline]
pub const fn accessibility() -> Icon {
    person_wheelchair_mobility()
}

/// Alter Name von [`plug_zap`].
#[doc(hidden)]
#[inline]
pub const fn plug_zap_2() -> Icon {
    plug_zap()
}

/// Alter Name von [`printer_3d`].
#[doc(hidden)]
#[inline]
pub const fn printer_3_d() -> Icon {
    printer_3d()
}

/// Alter Name von [`rectangle_ellipsis`].
#[doc(hidden)]
#[inline]
pub const fn form_input() -> Icon {
    rectangle_ellipsis()
}

/// Alter Name von [`rectangle_horizontal_play`].
#[doc(hidden)]
#[inline]
pub const fn rectangle_landscape_play() -> Icon {
    rectangle_horizontal_play()
}

/// Alter Name von [`rotate_3d`].
#[doc(hidden)]
#[inline]
pub const fn rotate_3_d() -> Icon {
    rotate_3d()
}

/// Alter Name von [`rotate_ccw_clock`].
#[doc(hidden)]
#[inline]
pub const fn history() -> Icon {
    rotate_ccw_clock()
}

/// Alter Name von [`rows_2`].
#[doc(hidden)]
#[inline]
pub const fn rows() -> Icon {
    rows_2()
}

/// Alter Name von [`rows_3`].
#[doc(hidden)]
#[inline]
pub const fn panels_top_bottom() -> Icon {
    rows_3()
}

/// Alter Name von [`scale_3d`].
#[doc(hidden)]
#[inline]
pub const fn scale_3_d() -> Icon {
    scale_3d()
}

/// Alter Name von [`search_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn search_alert() -> Icon {
    search_exclamation_point()
}

/// Alter Name von [`send_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn send_horizonal() -> Icon {
    send_horizontal()
}

/// Alter Name von [`shield_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn shield_alert() -> Icon {
    shield_exclamation_point()
}

/// Alter Name von [`shield_question_mark`].
#[doc(hidden)]
#[inline]
pub const fn shield_question() -> Icon {
    shield_question_mark()
}

/// Alter Name von [`shield_x`].
#[doc(hidden)]
#[inline]
pub const fn shield_close() -> Icon {
    shield_x()
}

/// Alter Name von [`sixteenth_notes`].
#[doc(hidden)]
#[inline]
pub const fn music_4() -> Icon {
    sixteenth_notes()
}

/// Alter Name von [`sliders_vertical`].
#[doc(hidden)]
#[inline]
pub const fn sliders() -> Icon {
    sliders_vertical()
}

/// Alter Name von [`sparkles`].
#[doc(hidden)]
#[inline]
pub const fn stars() -> Icon {
    sparkles()
}

/// Alter Name von [`square_activity`].
#[doc(hidden)]
#[inline]
pub const fn activity_square() -> Icon {
    square_activity()
}

/// Alter Name von [`square_arrow_down`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_square() -> Icon {
    square_arrow_down()
}

/// Alter Name von [`square_arrow_down_left`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_left_square() -> Icon {
    square_arrow_down_left()
}

/// Alter Name von [`square_arrow_down_left_exit`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_left_from_square() -> Icon {
    square_arrow_down_left_exit()
}

/// Alter Name von [`square_arrow_down_left_exit`].
#[doc(hidden)]
#[inline]
pub const fn square_arrow_out_down_left() -> Icon {
    square_arrow_down_left_exit()
}

/// Alter Name von [`square_arrow_down_right`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_right_square() -> Icon {
    square_arrow_down_right()
}

/// Alter Name von [`square_arrow_down_right_exit`].
#[doc(hidden)]
#[inline]
pub const fn arrow_down_right_from_square() -> Icon {
    square_arrow_down_right_exit()
}

/// Alter Name von [`square_arrow_down_right_exit`].
#[doc(hidden)]
#[inline]
pub const fn square_arrow_out_down_right() -> Icon {
    square_arrow_down_right_exit()
}

/// Alter Name von [`square_arrow_left`].
#[doc(hidden)]
#[inline]
pub const fn arrow_left_square() -> Icon {
    square_arrow_left()
}

/// Alter Name von [`square_arrow_right`].
#[doc(hidden)]
#[inline]
pub const fn arrow_right_square() -> Icon {
    square_arrow_right()
}

/// Alter Name von [`square_arrow_up`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_square() -> Icon {
    square_arrow_up()
}

/// Alter Name von [`square_arrow_up_left`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_left_square() -> Icon {
    square_arrow_up_left()
}

/// Alter Name von [`square_arrow_up_left_exit`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_left_from_square() -> Icon {
    square_arrow_up_left_exit()
}

/// Alter Name von [`square_arrow_up_left_exit`].
#[doc(hidden)]
#[inline]
pub const fn square_arrow_out_up_left() -> Icon {
    square_arrow_up_left_exit()
}

/// Alter Name von [`square_arrow_up_right`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_right_square() -> Icon {
    square_arrow_up_right()
}

/// Alter Name von [`square_arrow_up_right_exit`].
#[doc(hidden)]
#[inline]
pub const fn arrow_up_right_from_square() -> Icon {
    square_arrow_up_right_exit()
}

/// Alter Name von [`square_arrow_up_right_exit`].
#[doc(hidden)]
#[inline]
pub const fn square_arrow_out_up_right() -> Icon {
    square_arrow_up_right_exit()
}

/// Alter Name von [`square_asterisk`].
#[doc(hidden)]
#[inline]
pub const fn asterisk_square() -> Icon {
    square_asterisk()
}

/// Alter Name von [`square_axis_dashed_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn flip_vertical() -> Icon {
    square_axis_dashed_horizontal()
}

/// Alter Name von [`square_axis_dashed_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn square_centerline_dashed_vertical() -> Icon {
    square_axis_dashed_horizontal()
}

/// Alter Name von [`square_axis_dashed_vertical`].
#[doc(hidden)]
#[inline]
pub const fn flip_horizontal() -> Icon {
    square_axis_dashed_vertical()
}

/// Alter Name von [`square_axis_dashed_vertical`].
#[doc(hidden)]
#[inline]
pub const fn square_centerline_dashed_horizontal() -> Icon {
    square_axis_dashed_vertical()
}

/// Alter Name von [`square_axis_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn split_square_vertical() -> Icon {
    square_axis_horizontal()
}

/// Alter Name von [`square_axis_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn square_split_vertical() -> Icon {
    square_axis_horizontal()
}

/// Alter Name von [`square_axis_vertical`].
#[doc(hidden)]
#[inline]
pub const fn split_square_horizontal() -> Icon {
    square_axis_vertical()
}

/// Alter Name von [`square_axis_vertical`].
#[doc(hidden)]
#[inline]
pub const fn square_split_horizontal() -> Icon {
    square_axis_vertical()
}

/// Alter Name von [`square_bookmark`].
#[doc(hidden)]
#[inline]
pub const fn album() -> Icon {
    square_bookmark()
}

/// Alter Name von [`square_bottom_dashed_scissors`].
#[doc(hidden)]
#[inline]
pub const fn scissors_square_dashed_bottom() -> Icon {
    square_bottom_dashed_scissors()
}

/// Alter Name von [`square_chart_gantt`].
#[doc(hidden)]
#[inline]
pub const fn gantt_chart_square() -> Icon {
    square_chart_gantt()
}

/// Alter Name von [`square_chart_gantt`].
#[doc(hidden)]
#[inline]
pub const fn square_gantt_chart() -> Icon {
    square_chart_gantt()
}

/// Alter Name von [`square_check`].
#[doc(hidden)]
#[inline]
pub const fn check_square_2() -> Icon {
    square_check()
}

/// Alter Name von [`square_check_big`].
#[doc(hidden)]
#[inline]
pub const fn check_square() -> Icon {
    square_check_big()
}

/// Alter Name von [`square_chevron_down`].
#[doc(hidden)]
#[inline]
pub const fn chevron_down_square() -> Icon {
    square_chevron_down()
}

/// Alter Name von [`square_chevron_left`].
#[doc(hidden)]
#[inline]
pub const fn chevron_left_square() -> Icon {
    square_chevron_left()
}

/// Alter Name von [`square_chevron_right`].
#[doc(hidden)]
#[inline]
pub const fn chevron_right_square() -> Icon {
    square_chevron_right()
}

/// Alter Name von [`square_chevron_up`].
#[doc(hidden)]
#[inline]
pub const fn chevron_up_square() -> Icon {
    square_chevron_up()
}

/// Alter Name von [`square_code`].
#[doc(hidden)]
#[inline]
pub const fn code_square() -> Icon {
    square_code()
}

/// Alter Name von [`square_dashed`].
#[doc(hidden)]
#[inline]
pub const fn box_select() -> Icon {
    square_dashed()
}

/// Alter Name von [`square_dashed_kanban`].
#[doc(hidden)]
#[inline]
pub const fn kanban_square_dashed() -> Icon {
    square_dashed_kanban()
}

/// Alter Name von [`square_dashed_mouse_pointer`].
#[doc(hidden)]
#[inline]
pub const fn mouse_pointer_square_dashed() -> Icon {
    square_dashed_mouse_pointer()
}

/// Alter Name von [`square_dashed_text`].
#[doc(hidden)]
#[inline]
pub const fn text_select() -> Icon {
    square_dashed_text()
}

/// Alter Name von [`square_dashed_text`].
#[doc(hidden)]
#[inline]
pub const fn text_selection() -> Icon {
    square_dashed_text()
}

/// Alter Name von [`square_divide`].
#[doc(hidden)]
#[inline]
pub const fn divide_square() -> Icon {
    square_divide()
}

/// Alter Name von [`square_dot`].
#[doc(hidden)]
#[inline]
pub const fn dot_square() -> Icon {
    square_dot()
}

/// Alter Name von [`square_equal`].
#[doc(hidden)]
#[inline]
pub const fn equal_square() -> Icon {
    square_equal()
}

/// Alter Name von [`square_function`].
#[doc(hidden)]
#[inline]
pub const fn function_square() -> Icon {
    square_function()
}

/// Alter Name von [`square_kanban`].
#[doc(hidden)]
#[inline]
pub const fn kanban_square() -> Icon {
    square_kanban()
}

/// Alter Name von [`square_letter_m`].
#[doc(hidden)]
#[inline]
pub const fn m_square() -> Icon {
    square_letter_m()
}

/// Alter Name von [`square_letter_m`].
#[doc(hidden)]
#[inline]
pub const fn square_m() -> Icon {
    square_letter_m()
}

/// Alter Name von [`square_letter_p`].
#[doc(hidden)]
#[inline]
pub const fn parking_square() -> Icon {
    square_letter_p()
}

/// Alter Name von [`square_letter_p`].
#[doc(hidden)]
#[inline]
pub const fn square_parking() -> Icon {
    square_letter_p()
}

/// Alter Name von [`square_letter_p_off`].
#[doc(hidden)]
#[inline]
pub const fn parking_square_off() -> Icon {
    square_letter_p_off()
}

/// Alter Name von [`square_letter_p_off`].
#[doc(hidden)]
#[inline]
pub const fn square_parking_off() -> Icon {
    square_letter_p_off()
}

/// Alter Name von [`square_library`].
#[doc(hidden)]
#[inline]
pub const fn library_square() -> Icon {
    square_library()
}

/// Alter Name von [`square_menu`].
#[doc(hidden)]
#[inline]
pub const fn menu_square() -> Icon {
    square_menu()
}

/// Alter Name von [`square_minus`].
#[doc(hidden)]
#[inline]
pub const fn minus_square() -> Icon {
    square_minus()
}

/// Alter Name von [`square_mouse_pointer`].
#[doc(hidden)]
#[inline]
pub const fn inspect() -> Icon {
    square_mouse_pointer()
}

/// Alter Name von [`square_pen`].
#[doc(hidden)]
#[inline]
pub const fn edit() -> Icon {
    square_pen()
}

/// Alter Name von [`square_pen`].
#[doc(hidden)]
#[inline]
pub const fn pen_box() -> Icon {
    square_pen()
}

/// Alter Name von [`square_pen`].
#[doc(hidden)]
#[inline]
pub const fn pen_square() -> Icon {
    square_pen()
}

/// Alter Name von [`square_percent`].
#[doc(hidden)]
#[inline]
pub const fn percent_square() -> Icon {
    square_percent()
}

/// Alter Name von [`square_pi`].
#[doc(hidden)]
#[inline]
pub const fn pi_square() -> Icon {
    square_pi()
}

/// Alter Name von [`square_pilcrow`].
#[doc(hidden)]
#[inline]
pub const fn pilcrow_square() -> Icon {
    square_pilcrow()
}

/// Alter Name von [`square_play`].
#[doc(hidden)]
#[inline]
pub const fn play_square() -> Icon {
    square_play()
}

/// Alter Name von [`square_plus`].
#[doc(hidden)]
#[inline]
pub const fn plus_square() -> Icon {
    square_plus()
}

/// Alter Name von [`square_power`].
#[doc(hidden)]
#[inline]
pub const fn power_square() -> Icon {
    square_power()
}

/// Alter Name von [`square_scissors`].
#[doc(hidden)]
#[inline]
pub const fn scissors_square() -> Icon {
    square_scissors()
}

/// Alter Name von [`square_sigma`].
#[doc(hidden)]
#[inline]
pub const fn sigma_square() -> Icon {
    square_sigma()
}

/// Alter Name von [`square_slash`].
#[doc(hidden)]
#[inline]
pub const fn slash_square() -> Icon {
    square_slash()
}

/// Alter Name von [`square_terminal`].
#[doc(hidden)]
#[inline]
pub const fn terminal_square() -> Icon {
    square_terminal()
}

/// Alter Name von [`square_user`].
#[doc(hidden)]
#[inline]
pub const fn user_square() -> Icon {
    square_user()
}

/// Alter Name von [`square_user_round`].
#[doc(hidden)]
#[inline]
pub const fn user_square_2() -> Icon {
    square_user_round()
}

/// Alter Name von [`square_x`].
#[doc(hidden)]
#[inline]
pub const fn x_square() -> Icon {
    square_x()
}

/// Alter Name von [`test_tube_diagonal`].
#[doc(hidden)]
#[inline]
pub const fn test_tube_2() -> Icon {
    test_tube_diagonal()
}

/// Alter Name von [`text_align_center`].
#[doc(hidden)]
#[inline]
pub const fn align_center() -> Icon {
    text_align_center()
}

/// Alter Name von [`text_align_end`].
#[doc(hidden)]
#[inline]
pub const fn align_right() -> Icon {
    text_align_end()
}

/// Alter Name von [`text_align_justify`].
#[doc(hidden)]
#[inline]
pub const fn align_justify() -> Icon {
    text_align_justify()
}

/// Alter Name von [`text_align_start`].
#[doc(hidden)]
#[inline]
pub const fn align_left() -> Icon {
    text_align_start()
}

/// Alter Name von [`text_align_start`].
#[doc(hidden)]
#[inline]
pub const fn text() -> Icon {
    text_align_start()
}

/// Alter Name von [`text_initial`].
#[doc(hidden)]
#[inline]
pub const fn letter_text() -> Icon {
    text_initial()
}

/// Alter Name von [`text_wrap`].
#[doc(hidden)]
#[inline]
pub const fn wrap_text() -> Icon {
    text_wrap()
}

/// Alter Name von [`tram_front`].
#[doc(hidden)]
#[inline]
pub const fn train() -> Icon {
    tram_front()
}

/// Alter Name von [`trash`].
#[doc(hidden)]
#[inline]
pub const fn trash_2() -> Icon {
    trash()
}

/// Alter Name von [`tree_palm`].
#[doc(hidden)]
#[inline]
pub const fn palmtree() -> Icon {
    tree_palm()
}

/// Alter Name von [`triangle_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn alert_triangle() -> Icon {
    triangle_exclamation_point()
}

/// Alter Name von [`triangle_exclamation_point`].
#[doc(hidden)]
#[inline]
pub const fn triangle_alert() -> Icon {
    triangle_exclamation_point()
}

/// Alter Name von [`tv_minimal`].
#[doc(hidden)]
#[inline]
pub const fn tv_2() -> Icon {
    tv_minimal()
}

/// Alter Name von [`university`].
#[doc(hidden)]
#[inline]
pub const fn school_2() -> Icon {
    university()
}

/// Alter Name von [`user_round`].
#[doc(hidden)]
#[inline]
pub const fn user_2() -> Icon {
    user_round()
}

/// Alter Name von [`user_round_check`].
#[doc(hidden)]
#[inline]
pub const fn user_check_2() -> Icon {
    user_round_check()
}

/// Alter Name von [`user_round_cog`].
#[doc(hidden)]
#[inline]
pub const fn user_cog_2() -> Icon {
    user_round_cog()
}

/// Alter Name von [`user_round_minus`].
#[doc(hidden)]
#[inline]
pub const fn user_minus_2() -> Icon {
    user_round_minus()
}

/// Alter Name von [`user_round_plus`].
#[doc(hidden)]
#[inline]
pub const fn user_plus_2() -> Icon {
    user_round_plus()
}

/// Alter Name von [`user_round_x`].
#[doc(hidden)]
#[inline]
pub const fn user_x_2() -> Icon {
    user_round_x()
}

/// Alter Name von [`users_round`].
#[doc(hidden)]
#[inline]
pub const fn users_2() -> Icon {
    users_round()
}

/// Alter Name von [`utensils`].
#[doc(hidden)]
#[inline]
pub const fn fork_knife() -> Icon {
    utensils()
}

/// Alter Name von [`utensils_crossed`].
#[doc(hidden)]
#[inline]
pub const fn fork_knife_crossed() -> Icon {
    utensils_crossed()
}

/// Alter Name von [`wallet_minimal`].
#[doc(hidden)]
#[inline]
pub const fn wallet_2() -> Icon {
    wallet_minimal()
}

/// Alter Name von [`wand_sparkles`].
#[doc(hidden)]
#[inline]
pub const fn wand_2() -> Icon {
    wand_sparkles()
}

/// Alter Name von [`waves_horizontal`].
#[doc(hidden)]
#[inline]
pub const fn waves() -> Icon {
    waves_horizontal()
}

/// Name und Konstruktor eines Icons.
#[cfg(test)]
pub(crate) type Entry = (&'static str, fn() -> Icon);

/// Alle Icons – nur für Tests, damit Releases nichts davon tragen.
#[cfg(test)]
pub(crate) const ALL: &[Entry] = &[
    ("a-arrow-down", a_arrow_down),
    ("a-arrow-up", a_arrow_up),
    ("a-large-small", a_large_small),
    ("activity", activity),
    ("ad", ad),
    ("air-vent", air_vent),
    ("airplay", airplay),
    ("alarm-clock", alarm_clock),
    ("alarm-clock-check", alarm_clock_check),
    ("alarm-clock-minus", alarm_clock_minus),
    ("alarm-clock-off", alarm_clock_off),
    ("alarm-clock-plus", alarm_clock_plus),
    ("alarm-smoke", alarm_smoke),
    ("align-center-horizontal", align_center_horizontal),
    ("align-center-vertical", align_center_vertical),
    ("align-end-horizontal", align_end_horizontal),
    ("align-end-vertical", align_end_vertical),
    ("align-horizontal-distribute-center", align_horizontal_distribute_center),
    ("align-horizontal-distribute-end", align_horizontal_distribute_end),
    ("align-horizontal-distribute-start", align_horizontal_distribute_start),
    ("align-horizontal-justify-center", align_horizontal_justify_center),
    ("align-horizontal-justify-end", align_horizontal_justify_end),
    ("align-horizontal-justify-start", align_horizontal_justify_start),
    ("align-horizontal-space-around", align_horizontal_space_around),
    ("align-horizontal-space-between", align_horizontal_space_between),
    ("align-start-horizontal", align_start_horizontal),
    ("align-start-vertical", align_start_vertical),
    ("align-vertical-distribute-center", align_vertical_distribute_center),
    ("align-vertical-distribute-end", align_vertical_distribute_end),
    ("align-vertical-distribute-start", align_vertical_distribute_start),
    ("align-vertical-justify-center", align_vertical_justify_center),
    ("align-vertical-justify-end", align_vertical_justify_end),
    ("align-vertical-justify-start", align_vertical_justify_start),
    ("align-vertical-space-around", align_vertical_space_around),
    ("align-vertical-space-between", align_vertical_space_between),
    ("ambulance", ambulance),
    ("ampersand", ampersand),
    ("ampersands", ampersands),
    ("amphora", amphora),
    ("anchor", anchor),
    ("angle", angle),
    ("antenna", antenna),
    ("anvil", anvil),
    ("aperture", aperture),
    ("app-window", app_window),
    ("app-window-mac", app_window_mac),
    ("app-window-mac-minus", app_window_mac_minus),
    ("app-window-mac-plus", app_window_mac_plus),
    ("app-window-mac-x", app_window_mac_x),
    ("app-window-minus", app_window_minus),
    ("app-window-plus", app_window_plus),
    ("app-window-x", app_window_x),
    ("apple", apple),
    ("archive", archive),
    ("archive-arrow-down", archive_arrow_down),
    ("archive-arrow-up", archive_arrow_up),
    ("archive-x", archive_x),
    ("armchair", armchair),
    ("armenian-dram", armenian_dram),
    ("arrow-big-down", arrow_big_down),
    ("arrow-big-down-dash", arrow_big_down_dash),
    ("arrow-big-left", arrow_big_left),
    ("arrow-big-left-dash", arrow_big_left_dash),
    ("arrow-big-right", arrow_big_right),
    ("arrow-big-right-dash", arrow_big_right_dash),
    ("arrow-big-up", arrow_big_up),
    ("arrow-big-up-dash", arrow_big_up_dash),
    ("arrow-down", arrow_down),
    ("arrow-down-0-1", arrow_down_0_1),
    ("arrow-down-1-0", arrow_down_1_0),
    ("arrow-down-a-z", arrow_down_a_z),
    ("arrow-down-from-line", arrow_down_from_line),
    ("arrow-down-left", arrow_down_left),
    ("arrow-down-narrow-wide", arrow_down_narrow_wide),
    ("arrow-down-right", arrow_down_right),
    ("arrow-down-to-dot", arrow_down_to_dot),
    ("arrow-down-to-line", arrow_down_to_line),
    ("arrow-down-up", arrow_down_up),
    ("arrow-down-wide-narrow", arrow_down_wide_narrow),
    ("arrow-down-z-a", arrow_down_z_a),
    ("arrow-left", arrow_left),
    ("arrow-left-from-line", arrow_left_from_line),
    ("arrow-left-right", arrow_left_right),
    ("arrow-left-to-line", arrow_left_to_line),
    ("arrow-right", arrow_right),
    ("arrow-right-from-line", arrow_right_from_line),
    ("arrow-right-left", arrow_right_left),
    ("arrow-right-to-line", arrow_right_to_line),
    ("arrow-up", arrow_up),
    ("arrow-up-0-1", arrow_up_0_1),
    ("arrow-up-1-0", arrow_up_1_0),
    ("arrow-up-a-z", arrow_up_a_z),
    ("arrow-up-down", arrow_up_down),
    ("arrow-up-from-dot", arrow_up_from_dot),
    ("arrow-up-from-line", arrow_up_from_line),
    ("arrow-up-left", arrow_up_left),
    ("arrow-up-narrow-wide", arrow_up_narrow_wide),
    ("arrow-up-right", arrow_up_right),
    ("arrow-up-to-line", arrow_up_to_line),
    ("arrow-up-wide-narrow", arrow_up_wide_narrow),
    ("arrow-up-z-a", arrow_up_z_a),
    ("arrows-from-axis-dashed-horizontal", arrows_from_axis_dashed_horizontal),
    ("arrows-from-axis-dashed-vertical", arrows_from_axis_dashed_vertical),
    ("arrows-from-axis-horizontal", arrows_from_axis_horizontal),
    ("arrows-from-axis-vertical", arrows_from_axis_vertical),
    ("arrows-to-axis-dashed-horizontal", arrows_to_axis_dashed_horizontal),
    ("arrows-to-axis-dashed-vertical", arrows_to_axis_dashed_vertical),
    ("arrows-to-axis-horizontal", arrows_to_axis_horizontal),
    ("arrows-to-axis-vertical", arrows_to_axis_vertical),
    ("arrows-up-from-line", arrows_up_from_line),
    ("asterisk", asterisk),
    ("asterism", asterism),
    ("astroid", astroid),
    ("at-sign", at_sign),
    ("atom", atom),
    ("audio-lines", audio_lines),
    ("audio-lines-off", audio_lines_off),
    ("audio-lines-x", audio_lines_x),
    ("audio-waveform", audio_waveform),
    ("avocado", avocado),
    ("award", award),
    ("axe", axe),
    ("axis-3d", axis_3d),
    ("azerbaijani-manat", azerbaijani_manat),
    ("baby", baby),
    ("backpack", backpack),
    ("bacon", bacon),
    ("badge", badge),
    ("badge-cent", badge_cent),
    ("badge-check", badge_check),
    ("badge-dollar-sign", badge_dollar_sign),
    ("badge-euro", badge_euro),
    ("badge-exclamation-point", badge_exclamation_point),
    ("badge-indian-rupee", badge_indian_rupee),
    ("badge-info", badge_info),
    ("badge-japanese-yen", badge_japanese_yen),
    ("badge-minus", badge_minus),
    ("badge-percent", badge_percent),
    ("badge-plus", badge_plus),
    ("badge-pound-sterling", badge_pound_sterling),
    ("badge-question-mark", badge_question_mark),
    ("badge-russian-ruble", badge_russian_ruble),
    ("badge-swiss-franc", badge_swiss_franc),
    ("badge-turkish-lira", badge_turkish_lira),
    ("badge-x", badge_x),
    ("baggage-claim", baggage_claim),
    ("balcony", balcony),
    ("ball-wave", ball_wave),
    ("balloon", balloon),
    ("ban", ban),
    ("banana", banana),
    ("bandage", bandage),
    ("bangladeshi-taka", bangladeshi_taka),
    ("banknote", banknote),
    ("banknote-arrow-down", banknote_arrow_down),
    ("banknote-arrow-up", banknote_arrow_up),
    ("banknote-check", banknote_check),
    ("banknote-x", banknote_x),
    ("barcode", barcode),
    ("barrel", barrel),
    ("baseball", baseball),
    ("baseline", baseline),
    ("basketball", basketball),
    ("bath", bath),
    ("battery", battery),
    ("battery-charging", battery_charging),
    ("battery-exclamation-point", battery_exclamation_point),
    ("battery-full", battery_full),
    ("battery-low", battery_low),
    ("battery-medium", battery_medium),
    ("battery-plus", battery_plus),
    ("beach-ball", beach_ball),
    ("beaker", beaker),
    ("bean", bean),
    ("bean-off", bean_off),
    ("bed", bed),
    ("bed-double", bed_double),
    ("bed-single", bed_single),
    ("beef", beef),
    ("beef-off", beef_off),
    ("beer", beer),
    ("beer-off", beer_off),
    ("belarusian-ruble", belarusian_ruble),
    ("bell", bell),
    ("bell-check", bell_check),
    ("bell-dot", bell_dot),
    ("bell-electric", bell_electric),
    ("bell-minus", bell_minus),
    ("bell-off", bell_off),
    ("bell-plus", bell_plus),
    ("bell-ring", bell_ring),
    ("between-horizontal-end", between_horizontal_end),
    ("between-horizontal-start", between_horizontal_start),
    ("between-vertical-end", between_vertical_end),
    ("between-vertical-start", between_vertical_start),
    ("biceps-flexed", biceps_flexed),
    ("binary", binary),
    ("binoculars", binoculars),
    ("biohazard", biohazard),
    ("bird", bird),
    ("birdhouse", birdhouse),
    ("bitcoin", bitcoin),
    ("blend", blend),
    ("blender", blender),
    ("blinds", blinds),
    ("blocks", blocks),
    ("bluetooth", bluetooth),
    ("bluetooth-connected", bluetooth_connected),
    ("bluetooth-off", bluetooth_off),
    ("bluetooth-searching", bluetooth_searching),
    ("bolt", bolt),
    ("bomb", bomb),
    ("bone", bone),
    ("bone-fracture", bone_fracture),
    ("book", book),
    ("book-a", book_a),
    ("book-audio", book_audio),
    ("book-bookmark", book_bookmark),
    ("book-check", book_check),
    ("book-copy", book_copy),
    ("book-dashed", book_dashed),
    ("book-down", book_down),
    ("book-exclamation-point", book_exclamation_point),
    ("book-headphones", book_headphones),
    ("book-heart", book_heart),
    ("book-image", book_image),
    ("book-key", book_key),
    ("book-lock", book_lock),
    ("book-minus", book_minus),
    ("book-open", book_open),
    ("book-open-check", book_open_check),
    ("book-open-text", book_open_text),
    ("book-plus", book_plus),
    ("book-search", book_search),
    ("book-text", book_text),
    ("book-type", book_type),
    ("book-up", book_up),
    ("book-up-2", book_up_2),
    ("book-user", book_user),
    ("book-x", book_x),
    ("bookmark", bookmark),
    ("bookmark-check", bookmark_check),
    ("bookmark-minus", bookmark_minus),
    ("bookmark-off", bookmark_off),
    ("bookmark-plus", bookmark_plus),
    ("bookmark-x", bookmark_x),
    ("boom-box", boom_box),
    ("bot", bot),
    ("bot-check", bot_check),
    ("bot-message-square", bot_message_square),
    ("bot-minus", bot_minus),
    ("bot-off", bot_off),
    ("bot-plus", bot_plus),
    ("bot-x", bot_x),
    ("bottle-wine", bottle_wine),
    ("bow-arrow", bow_arrow),
    ("bowl-chopsticks", bowl_chopsticks),
    ("bowling", bowling),
    ("box", box_),
    ("box-dashed", box_dashed),
    ("boxes", boxes),
    ("boxes-linked", boxes_linked),
    ("boxing-glove", boxing_glove),
    ("braces", braces),
    ("braces-sigma", braces_sigma),
    ("brackets", brackets),
    ("brain", brain),
    ("brain-circuit", brain_circuit),
    ("brain-cog", brain_cog),
    ("brain-off", brain_off),
    ("brick-wall", brick_wall),
    ("brick-wall-fire", brick_wall_fire),
    ("brick-wall-shield", brick_wall_shield),
    ("bridge", bridge),
    ("briefcase", briefcase),
    ("briefcase-business", briefcase_business),
    ("briefcase-conveyor-belt", briefcase_conveyor_belt),
    ("briefcase-medical", briefcase_medical),
    ("briefcase-plus", briefcase_plus),
    ("bring-to-front", bring_to_front),
    ("broccoli", broccoli),
    ("broom", broom),
    ("broom-sparkles", broom_sparkles),
    ("brush", brush),
    ("brush-cleaning", brush_cleaning),
    ("bubbles", bubbles),
    ("bug", bug),
    ("bug-off", bug_off),
    ("bug-play", bug_play),
    ("bug-stop", bug_stop),
    ("bug-x", bug_x),
    ("building", building),
    ("building-complex", building_complex),
    ("building-complex-plus", building_complex_plus),
    ("bus", bus),
    ("bus-front", bus_front),
    ("cable", cable),
    ("cable-car", cable_car),
    ("cake", cake),
    ("cake-slice", cake_slice),
    ("calculator", calculator),
    ("calendar", calendar),
    ("calendar-1", calendar_1),
    ("calendar-arrow-down", calendar_arrow_down),
    ("calendar-arrow-left", calendar_arrow_left),
    ("calendar-arrow-right", calendar_arrow_right),
    ("calendar-arrow-up", calendar_arrow_up),
    ("calendar-check", calendar_check),
    ("calendar-check-2", calendar_check_2),
    ("calendar-chevrons-left", calendar_chevrons_left),
    ("calendar-chevrons-right", calendar_chevrons_right),
    ("calendar-clock", calendar_clock),
    ("calendar-cog", calendar_cog),
    ("calendar-days", calendar_days),
    ("calendar-fold", calendar_fold),
    ("calendar-heart", calendar_heart),
    ("calendar-minus", calendar_minus),
    ("calendar-minus-2", calendar_minus_2),
    ("calendar-off", calendar_off),
    ("calendar-plus", calendar_plus),
    ("calendar-plus-2", calendar_plus_2),
    ("calendar-range", calendar_range),
    ("calendar-rss", calendar_rss),
    ("calendar-search", calendar_search),
    ("calendar-sync", calendar_sync),
    ("calendar-x", calendar_x),
    ("calendar-x-2", calendar_x_2),
    ("calendars", calendars),
    ("camcorder", camcorder),
    ("camcorder-off", camcorder_off),
    ("camera", camera),
    ("camera-off", camera_off),
    ("can", can),
    ("can-soda", can_soda),
    ("candy", candy),
    ("candy-cane", candy_cane),
    ("candy-off", candy_off),
    ("cannabis", cannabis),
    ("cannabis-off", cannabis_off),
    ("cap", cap),
    ("captions", captions),
    ("captions-off", captions_off),
    ("car", car),
    ("car-battery", car_battery),
    ("car-front", car_front),
    ("car-taxi-front", car_taxi_front),
    ("caravan", caravan),
    ("card-sim", card_sim),
    ("carets-from-axis-dashed-horizontal", carets_from_axis_dashed_horizontal),
    ("carets-from-axis-dashed-vertical", carets_from_axis_dashed_vertical),
    ("carets-from-axis-horizontal", carets_from_axis_horizontal),
    ("carets-from-axis-vertical", carets_from_axis_vertical),
    ("carets-to-axis-dashed-horizontal", carets_to_axis_dashed_horizontal),
    ("carets-to-axis-dashed-vertical", carets_to_axis_dashed_vertical),
    ("carets-to-axis-horizontal", carets_to_axis_horizontal),
    ("carets-to-axis-vertical", carets_to_axis_vertical),
    ("carrot", carrot),
    ("carton", carton),
    ("carton-off", carton_off),
    ("case-lower", case_lower),
    ("case-sensitive", case_sensitive),
    ("case-upper", case_upper),
    ("cassette-tape", cassette_tape),
    ("cast", cast),
    ("castle", castle),
    ("cat", cat),
    ("cctv", cctv),
    ("cctv-off", cctv_off),
    ("certificate", certificate),
    ("chart-area", chart_area),
    ("chart-bar", chart_bar),
    ("chart-bar-big", chart_bar_big),
    ("chart-bar-decreasing", chart_bar_decreasing),
    ("chart-bar-increasing", chart_bar_increasing),
    ("chart-bar-stacked", chart_bar_stacked),
    ("chart-bell-curve", chart_bell_curve),
    ("chart-candlestick", chart_candlestick),
    ("chart-column", chart_column),
    ("chart-column-big", chart_column_big),
    ("chart-column-decreasing", chart_column_decreasing),
    ("chart-column-increasing", chart_column_increasing),
    ("chart-column-stacked", chart_column_stacked),
    ("chart-gantt", chart_gantt),
    ("chart-line", chart_line),
    ("chart-network", chart_network),
    ("chart-no-axes-column", chart_no_axes_column),
    ("chart-no-axes-column-decreasing", chart_no_axes_column_decreasing),
    ("chart-no-axes-column-increasing", chart_no_axes_column_increasing),
    ("chart-no-axes-combined", chart_no_axes_combined),
    ("chart-no-axes-gantt", chart_no_axes_gantt),
    ("chart-pie", chart_pie),
    ("chart-quadrant", chart_quadrant),
    ("chart-radar", chart_radar),
    ("chart-scatter", chart_scatter),
    ("chart-spline", chart_spline),
    ("check", check),
    ("check-check", check_check),
    ("check-line", check_line),
    ("cheese", cheese),
    ("chef-hat", chef_hat),
    ("cherry", cherry),
    ("chess-bishop", chess_bishop),
    ("chess-king", chess_king),
    ("chess-knight", chess_knight),
    ("chess-pawn", chess_pawn),
    ("chess-queen", chess_queen),
    ("chess-rook", chess_rook),
    ("chevron-down", chevron_down),
    ("chevron-first", chevron_first),
    ("chevron-last", chevron_last),
    ("chevron-left", chevron_left),
    ("chevron-right", chevron_right),
    ("chevron-up", chevron_up),
    ("chevrons-down", chevrons_down),
    ("chevrons-down-up", chevrons_down_up),
    ("chevrons-down-up-offset", chevrons_down_up_offset),
    ("chevrons-from-axis-dashed-horizontal", chevrons_from_axis_dashed_horizontal),
    ("chevrons-from-axis-dashed-vertical", chevrons_from_axis_dashed_vertical),
    ("chevrons-from-axis-horizontal", chevrons_from_axis_horizontal),
    ("chevrons-from-axis-vertical", chevrons_from_axis_vertical),
    ("chevrons-left", chevrons_left),
    ("chevrons-left-right", chevrons_left_right),
    ("chevrons-left-right-ellipsis", chevrons_left_right_ellipsis),
    ("chevrons-right", chevrons_right),
    ("chevrons-right-left", chevrons_right_left),
    ("chevrons-right-left-offset", chevrons_right_left_offset),
    ("chevrons-to-axis-dashed-horizontal", chevrons_to_axis_dashed_horizontal),
    ("chevrons-to-axis-dashed-vertical", chevrons_to_axis_dashed_vertical),
    ("chevrons-to-axis-horizontal", chevrons_to_axis_horizontal),
    ("chevrons-to-axis-vertical", chevrons_to_axis_vertical),
    ("chevrons-up", chevrons_up),
    ("chevrons-up-down", chevrons_up_down),
    ("chocolate-bar", chocolate_bar),
    ("church", church),
    ("cigarette", cigarette),
    ("cigarette-off", cigarette_off),
    ("cinema", cinema),
    ("circle", circle),
    ("circle-arrow-down", circle_arrow_down),
    ("circle-arrow-down-left-exit", circle_arrow_down_left_exit),
    ("circle-arrow-down-right-exit", circle_arrow_down_right_exit),
    ("circle-arrow-left", circle_arrow_left),
    ("circle-arrow-right", circle_arrow_right),
    ("circle-arrow-up", circle_arrow_up),
    ("circle-arrow-up-left-exit", circle_arrow_up_left_exit),
    ("circle-arrow-up-right-exit", circle_arrow_up_right_exit),
    ("circle-bounce", circle_bounce),
    ("circle-check", circle_check),
    ("circle-check-big", circle_check_big),
    ("circle-chevron-down", circle_chevron_down),
    ("circle-chevron-left", circle_chevron_left),
    ("circle-chevron-right", circle_chevron_right),
    ("circle-chevron-up", circle_chevron_up),
    ("circle-chevrons-down", circle_chevrons_down),
    ("circle-chevrons-left", circle_chevrons_left),
    ("circle-chevrons-right", circle_chevrons_right),
    ("circle-chevrons-up", circle_chevrons_up),
    ("circle-dashed", circle_dashed),
    ("circle-dashed-check", circle_dashed_check),
    ("circle-divide", circle_divide),
    ("circle-dollar-sign", circle_dollar_sign),
    ("circle-dot", circle_dot),
    ("circle-dot-dashed", circle_dot_dashed),
    ("circle-ellipsis", circle_ellipsis),
    ("circle-equal", circle_equal),
    ("circle-euro", circle_euro),
    ("circle-exclamation-point", circle_exclamation_point),
    ("circle-fading-arrow-up", circle_fading_arrow_up),
    ("circle-fading-check", circle_fading_check),
    ("circle-fading-play", circle_fading_play),
    ("circle-fading-plus", circle_fading_plus),
    ("circle-gauge", circle_gauge),
    ("circle-letter-a", circle_letter_a),
    ("circle-letter-b", circle_letter_b),
    ("circle-letter-c", circle_letter_c),
    ("circle-letter-d", circle_letter_d),
    ("circle-letter-e", circle_letter_e),
    ("circle-letter-f", circle_letter_f),
    ("circle-letter-g", circle_letter_g),
    ("circle-letter-h", circle_letter_h),
    ("circle-letter-i", circle_letter_i),
    ("circle-letter-j", circle_letter_j),
    ("circle-letter-k", circle_letter_k),
    ("circle-letter-l", circle_letter_l),
    ("circle-letter-m", circle_letter_m),
    ("circle-letter-n", circle_letter_n),
    ("circle-letter-o", circle_letter_o),
    ("circle-letter-p", circle_letter_p),
    ("circle-letter-p-off", circle_letter_p_off),
    ("circle-letter-q", circle_letter_q),
    ("circle-letter-r", circle_letter_r),
    ("circle-letter-s", circle_letter_s),
    ("circle-letter-t", circle_letter_t),
    ("circle-letter-u", circle_letter_u),
    ("circle-letter-v", circle_letter_v),
    ("circle-letter-w", circle_letter_w),
    ("circle-letter-x", circle_letter_x),
    ("circle-letter-y", circle_letter_y),
    ("circle-letter-z", circle_letter_z),
    ("circle-list", circle_list),
    ("circle-minus", circle_minus),
    ("circle-off", circle_off),
    ("circle-pause", circle_pause),
    ("circle-percent", circle_percent),
    ("circle-person-arms-spread", circle_person_arms_spread),
    ("circle-pile", circle_pile),
    ("circle-play", circle_play),
    ("circle-plus", circle_plus),
    ("circle-pound-sterling", circle_pound_sterling),
    ("circle-power", circle_power),
    ("circle-question-mark", circle_question_mark),
    ("circle-slash", circle_slash),
    ("circle-slash-2", circle_slash_2),
    ("circle-small", circle_small),
    ("circle-speed-lines", circle_speed_lines),
    ("circle-star", circle_star),
    ("circle-stop", circle_stop),
    ("circle-user", circle_user),
    ("circle-user-round", circle_user_round),
    ("circle-x", circle_x),
    ("circuit-board", circuit_board),
    ("citrus", citrus),
    ("clapperboard", clapperboard),
    ("clef-alto", clef_alto),
    ("clef-bass", clef_bass),
    ("clef-treble", clef_treble),
    ("clipboard", clipboard),
    ("clipboard-check", clipboard_check),
    ("clipboard-clock", clipboard_clock),
    ("clipboard-copy", clipboard_copy),
    ("clipboard-list", clipboard_list),
    ("clipboard-minus", clipboard_minus),
    ("clipboard-paste", clipboard_paste),
    ("clipboard-pen", clipboard_pen),
    ("clipboard-pen-line", clipboard_pen_line),
    ("clipboard-plus", clipboard_plus),
    ("clipboard-type", clipboard_type),
    ("clipboard-x", clipboard_x),
    ("clock", clock),
    ("clock-1", clock_1),
    ("clock-10", clock_10),
    ("clock-11", clock_11),
    ("clock-12", clock_12),
    ("clock-2", clock_2),
    ("clock-3", clock_3),
    ("clock-4", clock_4),
    ("clock-5", clock_5),
    ("clock-6", clock_6),
    ("clock-7", clock_7),
    ("clock-8", clock_8),
    ("clock-9", clock_9),
    ("clock-arrow-down", clock_arrow_down),
    ("clock-arrow-left", clock_arrow_left),
    ("clock-arrow-right", clock_arrow_right),
    ("clock-arrow-up", clock_arrow_up),
    ("clock-check", clock_check),
    ("clock-exclamation-point", clock_exclamation_point),
    ("clock-fading", clock_fading),
    ("clock-plus", clock_plus),
    ("closed-caption", closed_caption),
    ("cloud", cloud),
    ("cloud-backup", cloud_backup),
    ("cloud-check", cloud_check),
    ("cloud-cog", cloud_cog),
    ("cloud-download", cloud_download),
    ("cloud-drizzle", cloud_drizzle),
    ("cloud-exclamation-point", cloud_exclamation_point),
    ("cloud-fog", cloud_fog),
    ("cloud-hail", cloud_hail),
    ("cloud-lightning", cloud_lightning),
    ("cloud-moon", cloud_moon),
    ("cloud-moon-rain", cloud_moon_rain),
    ("cloud-off", cloud_off),
    ("cloud-rain", cloud_rain),
    ("cloud-rain-wind", cloud_rain_wind),
    ("cloud-snow", cloud_snow),
    ("cloud-sun", cloud_sun),
    ("cloud-sun-rain", cloud_sun_rain),
    ("cloud-sync", cloud_sync),
    ("cloud-upload", cloud_upload),
    ("cloudy", cloudy),
    ("clover", clover),
    ("club", club),
    ("code", code),
    ("code-xml", code_xml),
    ("coffee", coffee),
    ("cog", cog),
    ("coins", coins),
    ("columns-2", columns_2),
    ("columns-2-plus-left", columns_2_plus_left),
    ("columns-2-plus-right", columns_2_plus_right),
    ("columns-3", columns_3),
    ("columns-3-cog", columns_3_cog),
    ("columns-4", columns_4),
    ("combine", combine),
    ("command", command),
    ("compass", compass),
    ("component", component),
    ("computer", computer),
    ("concierge-bell", concierge_bell),
    ("cone", cone),
    ("construction", construction),
    ("contact", contact),
    ("contact-round", contact_round),
    ("container", container),
    ("contrast", contrast),
    ("cookie", cookie),
    ("cooking-pot", cooking_pot),
    ("copy", copy),
    ("copy-check", copy_check),
    ("copy-minus", copy_minus),
    ("copy-plus", copy_plus),
    ("copy-slash", copy_slash),
    ("copy-x", copy_x),
    ("copyleft", copyleft),
    ("corner-down-left", corner_down_left),
    ("corner-down-right", corner_down_right),
    ("corner-left-down", corner_left_down),
    ("corner-left-up", corner_left_up),
    ("corner-right-down", corner_right_down),
    ("corner-right-up", corner_right_up),
    ("corner-up-left", corner_up_left),
    ("corner-up-right", corner_up_right),
    ("cpu", cpu),
    ("cpu-ai", cpu_ai),
    ("creative-commons", creative_commons),
    ("credit-card", credit_card),
    ("credit-card-check", credit_card_check),
    ("credit-card-minus", credit_card_minus),
    ("credit-card-plus", credit_card_plus),
    ("credit-card-reader", credit_card_reader),
    ("credit-card-x", credit_card_x),
    ("croissant", croissant),
    ("crop", crop),
    ("cross", cross),
    ("crosshair", crosshair),
    ("crown", crown),
    ("cuboid", cuboid),
    ("cup-soda", cup_soda),
    ("cupcake", cupcake),
    ("currency", currency),
    ("cylinder", cylinder),
    ("dam", dam),
    ("database", database),
    ("database-arrow-down", database_arrow_down),
    ("database-arrow-up", database_arrow_up),
    ("database-backup", database_backup),
    ("database-check", database_check),
    ("database-cog", database_cog),
    ("database-minus", database_minus),
    ("database-plus", database_plus),
    ("database-search", database_search),
    ("database-x", database_x),
    ("database-zap", database_zap),
    ("decimals-arrow-left", decimals_arrow_left),
    ("decimals-arrow-right", decimals_arrow_right),
    ("delete", delete),
    ("dessert", dessert),
    ("diagram-flow-horizontal", diagram_flow_horizontal),
    ("diagram-flow-vertical", diagram_flow_vertical),
    ("diagram-sankey", diagram_sankey),
    ("diameter", diameter),
    ("diamond", diamond),
    ("diamond-minus", diamond_minus),
    ("diamond-percent", diamond_percent),
    ("diamond-plus", diamond_plus),
    ("dice-1", dice_1),
    ("dice-2", dice_2),
    ("dice-3", dice_3),
    ("dice-4", dice_4),
    ("dice-5", dice_5),
    ("dice-6", dice_6),
    ("dices", dices),
    ("diff", diff),
    ("disc", disc),
    ("disc-2", disc_2),
    ("disc-3", disc_3),
    ("disc-album", disc_album),
    ("display-port", display_port),
    ("divide", divide),
    ("dna", dna),
    ("dna-off", dna_off),
    ("dock", dock),
    ("dog", dog),
    ("doghouse", doghouse),
    ("dollar-sign", dollar_sign),
    ("dome", dome),
    ("donut", donut),
    ("door-closed", door_closed),
    ("door-closed-cog", door_closed_cog),
    ("door-closed-locked", door_closed_locked),
    ("door-closed-package", door_closed_package),
    ("door-open", door_open),
    ("door-stairwell", door_stairwell),
    ("dot", dot),
    ("download", download),
    ("drafting-compass", drafting_compass),
    ("drama", drama),
    ("drill", drill),
    ("drone", drone),
    ("droplet", droplet),
    ("droplet-off", droplet_off),
    ("droplets", droplets),
    ("drum", drum),
    ("drumstick", drumstick),
    ("dumbbell", dumbbell),
    ("ear", ear),
    ("ear-off", ear_off),
    ("earbuds", earbuds),
    ("earbuds-off", earbuds_off),
    ("earth", earth),
    ("earth-lock", earth_lock),
    ("eclipse", eclipse),
    ("egg", egg),
    ("egg-fried", egg_fried),
    ("egg-off", egg_off),
    ("eighth-note", eighth_note),
    ("eighth-notes", eighth_notes),
    ("eject", eject),
    ("elevator", elevator),
    ("ellipse", ellipse),
    ("ellipsis", ellipsis),
    ("ellipsis-vertical", ellipsis_vertical),
    ("emirati-dirham", emirati_dirham),
    ("engine", engine),
    ("equal", equal),
    ("equal-approximately", equal_approximately),
    ("equal-approximately-not", equal_approximately_not),
    ("equal-not", equal_not),
    ("eraser", eraser),
    ("ethernet-port", ethernet_port),
    ("euro", euro),
    ("ev-charger", ev_charger),
    ("exclamation-mark", exclamation_mark),
    ("expand", expand),
    ("external-link", external_link),
    ("eye", eye),
    ("eye-closed", eye_closed),
    ("eye-dashed", eye_dashed),
    ("eye-off", eye_off),
    ("face-angry", face_angry),
    ("face-expressionless", face_expressionless),
    ("face-grinning", face_grinning),
    ("face-neutral", face_neutral),
    ("face-slightly-frowning", face_slightly_frowning),
    ("face-slightly-smiling", face_slightly_smiling),
    ("face-slightly-smiling-plus", face_slightly_smiling_plus),
    ("factory", factory),
    ("fan", fan),
    ("fast-forward", fast_forward),
    ("faucet", faucet),
    ("feather", feather),
    ("fence", fence),
    ("ferris-wheel", ferris_wheel),
    ("file", file),
    ("file-archive", file_archive),
    ("file-axis-3d", file_axis_3d),
    ("file-badge", file_badge),
    ("file-box", file_box),
    ("file-braces", file_braces),
    ("file-braces-corner", file_braces_corner),
    ("file-chart-column", file_chart_column),
    ("file-chart-column-increasing", file_chart_column_increasing),
    ("file-chart-line", file_chart_line),
    ("file-chart-pie", file_chart_pie),
    ("file-check", file_check),
    ("file-check-corner", file_check_corner),
    ("file-clock", file_clock),
    ("file-code", file_code),
    ("file-code-corner", file_code_corner),
    ("file-cog", file_cog),
    ("file-database", file_database),
    ("file-diff", file_diff),
    ("file-digit", file_digit),
    ("file-down", file_down),
    ("file-exclamation-point", file_exclamation_point),
    ("file-headphone", file_headphone),
    ("file-heart", file_heart),
    ("file-image", file_image),
    ("file-input", file_input),
    ("file-key", file_key),
    ("file-lock", file_lock),
    ("file-minus", file_minus),
    ("file-minus-corner", file_minus_corner),
    ("file-music", file_music),
    ("file-output", file_output),
    ("file-pen", file_pen),
    ("file-pen-line", file_pen_line),
    ("file-play", file_play),
    ("file-plus", file_plus),
    ("file-plus-corner", file_plus_corner),
    ("file-question-mark", file_question_mark),
    ("file-scan", file_scan),
    ("file-search", file_search),
    ("file-search-corner", file_search_corner),
    ("file-signal", file_signal),
    ("file-sliders", file_sliders),
    ("file-spreadsheet", file_spreadsheet),
    ("file-stack", file_stack),
    ("file-symlink", file_symlink),
    ("file-terminal", file_terminal),
    ("file-text", file_text),
    ("file-text-sparkles", file_text_sparkles),
    ("file-type", file_type),
    ("file-type-corner", file_type_corner),
    ("file-up", file_up),
    ("file-user", file_user),
    ("file-video-camera", file_video_camera),
    ("file-volume", file_volume),
    ("file-x", file_x),
    ("file-x-corner", file_x_corner),
    ("files", files),
    ("film", film),
    ("fingerprint-pattern", fingerprint_pattern),
    ("fire-extinguisher", fire_extinguisher),
    ("fish", fish),
    ("fish-off", fish_off),
    ("fish-symbol", fish_symbol),
    ("fishing-hook", fishing_hook),
    ("fishing-rod", fishing_rod),
    ("flag", flag),
    ("flag-off", flag_off),
    ("flag-triangle-left", flag_triangle_left),
    ("flag-triangle-right", flag_triangle_right),
    ("flame", flame),
    ("flame-kindling", flame_kindling),
    ("flashlight", flashlight),
    ("flashlight-off", flashlight_off),
    ("flask-conical", flask_conical),
    ("flask-conical-off", flask_conical_off),
    ("flask-round", flask_round),
    ("flower", flower),
    ("flower-2", flower_2),
    ("focus", focus),
    ("folder", folder),
    ("folder-archive", folder_archive),
    ("folder-bookmark", folder_bookmark),
    ("folder-check", folder_check),
    ("folder-clock", folder_clock),
    ("folder-closed", folder_closed),
    ("folder-code", folder_code),
    ("folder-cog", folder_cog),
    ("folder-dot", folder_dot),
    ("folder-down", folder_down),
    ("folder-git", folder_git),
    ("folder-git-2", folder_git_2),
    ("folder-heart", folder_heart),
    ("folder-input", folder_input),
    ("folder-kanban", folder_kanban),
    ("folder-key", folder_key),
    ("folder-lock", folder_lock),
    ("folder-minus", folder_minus),
    ("folder-network", folder_network),
    ("folder-open", folder_open),
    ("folder-open-dot", folder_open_dot),
    ("folder-output", folder_output),
    ("folder-pen", folder_pen),
    ("folder-plus", folder_plus),
    ("folder-plus-corner", folder_plus_corner),
    ("folder-root", folder_root),
    ("folder-search", folder_search),
    ("folder-search-2", folder_search_2),
    ("folder-symlink", folder_symlink),
    ("folder-sync", folder_sync),
    ("folder-tree", folder_tree),
    ("folder-up", folder_up),
    ("folder-user", folder_user),
    ("folder-users", folder_users),
    ("folder-x", folder_x),
    ("folders", folders),
    ("football", football),
    ("football-helmet", football_helmet),
    ("footprints", footprints),
    ("forklift", forklift),
    ("form", form),
    ("forward", forward),
    ("frame", frame),
    ("fuel", fuel),
    ("fullscreen", fullscreen),
    ("funnel", funnel),
    ("funnel-plus", funnel_plus),
    ("funnel-x", funnel_x),
    ("galaxy", galaxy),
    ("gallery-horizontal", gallery_horizontal),
    ("gallery-horizontal-end", gallery_horizontal_end),
    ("gallery-thumbnails", gallery_thumbnails),
    ("gallery-vertical", gallery_vertical),
    ("gallery-vertical-end", gallery_vertical_end),
    ("gamepad", gamepad),
    ("gamepad-2", gamepad_2),
    ("gamepad-directional", gamepad_directional),
    ("gap-horizontal", gap_horizontal),
    ("gap-vertical", gap_vertical),
    ("gauge", gauge),
    ("gavel", gavel),
    ("gem", gem),
    ("georgian-lari", georgian_lari),
    ("germ", germ),
    ("germ-off", germ_off),
    ("ghost", ghost),
    ("gift", gift),
    ("git-branch", git_branch),
    ("git-branch-minus", git_branch_minus),
    ("git-branch-plus", git_branch_plus),
    ("git-commit-horizontal", git_commit_horizontal),
    ("git-commit-vertical", git_commit_vertical),
    ("git-compare", git_compare),
    ("git-compare-arrows", git_compare_arrows),
    ("git-fork", git_fork),
    ("git-graph", git_graph),
    ("git-merge", git_merge),
    ("git-merge-conflict", git_merge_conflict),
    ("git-pull-request", git_pull_request),
    ("git-pull-request-arrow", git_pull_request_arrow),
    ("git-pull-request-closed", git_pull_request_closed),
    ("git-pull-request-create", git_pull_request_create),
    ("git-pull-request-create-arrow", git_pull_request_create_arrow),
    ("git-pull-request-draft", git_pull_request_draft),
    ("glass-water", glass_water),
    ("glasses", glasses),
    ("globe", globe),
    ("globe-ban", globe_ban),
    ("globe-check", globe_check),
    ("globe-clock", globe_clock),
    ("globe-code", globe_code),
    ("globe-lock", globe_lock),
    ("globe-off", globe_off),
    ("globe-plus", globe_plus),
    ("globe-x", globe_x),
    ("goal", goal),
    ("golf-ball", golf_ball),
    ("gpu", gpu),
    ("graduation-cap", graduation_cap),
    ("grape", grape),
    ("graph-hub", graph_hub),
    ("graph-path", graph_path),
    ("graph-ring", graph_ring),
    ("graph-star", graph_star),
    ("grid-2x2", grid_2x2),
    ("grid-2x2-check", grid_2x2_check),
    ("grid-2x2-plus", grid_2x2_plus),
    ("grid-2x2-x", grid_2x2_x),
    ("grid-3x2", grid_3x2),
    ("grid-3x3", grid_3x3),
    ("grid-3x3-off", grid_3x3_off),
    ("grid-lines", grid_lines),
    ("grid-lines-horizontal", grid_lines_horizontal),
    ("grid-lines-vertical", grid_lines_vertical),
    ("grip", grip),
    ("grip-horizontal", grip_horizontal),
    ("grip-vertical", grip_vertical),
    ("groceries", groceries),
    ("group", group),
    ("guitar", guitar),
    ("guitar-electric", guitar_electric),
    ("half-note", half_note),
    ("ham", ham),
    ("hamburger", hamburger),
    ("hammer", hammer),
    ("hand", hand),
    ("hand-coins", hand_coins),
    ("hand-fist", hand_fist),
    ("hand-grab", hand_grab),
    ("hand-heart", hand_heart),
    ("hand-helping", hand_helping),
    ("hand-metal", hand_metal),
    ("hand-platter", hand_platter),
    ("hand-truck", hand_truck),
    ("handbag", handbag),
    ("handle-bottom-right", handle_bottom_right),
    ("hands-folded", hands_folded),
    ("handshake", handshake),
    ("hard-drive", hard_drive),
    ("hard-drive-download", hard_drive_download),
    ("hard-drive-upload", hard_drive_upload),
    ("hard-hat", hard_hat),
    ("hash", hash),
    ("hat-glasses", hat_glasses),
    ("haze", haze),
    ("hd", hd),
    ("hdmi-port", hdmi_port),
    ("heading-1", heading_1),
    ("heading-2", heading_2),
    ("heading-3", heading_3),
    ("heading-4", heading_4),
    ("heading-5", heading_5),
    ("heading-6", heading_6),
    ("headphone-off", headphone_off),
    ("headphones", headphones),
    ("headset", headset),
    ("heart", heart),
    ("heart-crack", heart_crack),
    ("heart-handshake", heart_handshake),
    ("heart-minus", heart_minus),
    ("heart-off", heart_off),
    ("heart-plus", heart_plus),
    ("heart-pulse", heart_pulse),
    ("heart-x", heart_x),
    ("heater", heater),
    ("helicopter", helicopter),
    ("hexagon", hexagon),
    ("highlighter", highlighter),
    ("hiking-stick", hiking_stick),
    ("hockey-stick", hockey_stick),
    ("hole", hole),
    ("hop", hop),
    ("hop-off", hop_off),
    ("hospital", hospital),
    ("hot-air-balloon", hot_air_balloon),
    ("hotel", hotel),
    ("hourglass", hourglass),
    ("hourglass-cog", hourglass_cog),
    ("house", house),
    ("house-arrow-left", house_arrow_left),
    ("house-arrow-right", house_arrow_right),
    ("house-cog", house_cog),
    ("house-heart", house_heart),
    ("house-plug", house_plug),
    ("house-plus", house_plus),
    ("house-plus-center", house_plus_center),
    ("house-wifi", house_wifi),
    ("houses", houses),
    ("ice-cream-bowl", ice_cream_bowl),
    ("ice-cream-cone", ice_cream_cone),
    ("ice-skate", ice_skate),
    ("id-card", id_card),
    ("id-card-lanyard", id_card_lanyard),
    ("image", image),
    ("image-down", image_down),
    ("image-exclamation-point", image_exclamation_point),
    ("image-minus", image_minus),
    ("image-off", image_off),
    ("image-play", image_play),
    ("image-plus", image_plus),
    ("image-sparkles", image_sparkles),
    ("image-up", image_up),
    ("image-upscale", image_upscale),
    ("images", images),
    ("import", import),
    ("inbox", inbox),
    ("indian-rupee", indian_rupee),
    ("infinity", infinity),
    ("info", info),
    ("inspection-panel", inspection_panel),
    ("italic", italic),
    ("iteration-ccw", iteration_ccw),
    ("iteration-cw", iteration_cw),
    ("iv-bag", iv_bag),
    ("jacket", jacket),
    ("japanese-yen", japanese_yen),
    ("joystick", joystick),
    ("kanban", kanban),
    ("kayak", kayak),
    ("kazakh-tenge", kazakh_tenge),
    ("key", key),
    ("key-round", key_round),
    ("key-square", key_square),
    ("keyboard", keyboard),
    ("keyboard-music", keyboard_music),
    ("keyboard-off", keyboard_off),
    ("lambda", lambda),
    ("lamp", lamp),
    ("lamp-ceiling", lamp_ceiling),
    ("lamp-desk", lamp_desk),
    ("lamp-floor", lamp_floor),
    ("lamp-wall-down", lamp_wall_down),
    ("lamp-wall-up", lamp_wall_up),
    ("land-plot", land_plot),
    ("landmark", landmark),
    ("languages", languages),
    ("laptop", laptop),
    ("laptop-minimal", laptop_minimal),
    ("laptop-minimal-check", laptop_minimal_check),
    ("laser", laser),
    ("lasso", lasso),
    ("lasso-select", lasso_select),
    ("layer-arrow-down", layer_arrow_down),
    ("layer-arrow-up", layer_arrow_up),
    ("layers", layers),
    ("layers-2", layers_2),
    ("layers-arrow-down", layers_arrow_down),
    ("layers-arrow-up", layers_arrow_up),
    ("layers-minus", layers_minus),
    ("layers-plus", layers_plus),
    ("layout-arrow-down", layout_arrow_down),
    ("layout-arrow-right", layout_arrow_right),
    ("layout-dashboard", layout_dashboard),
    ("layout-freeform", layout_freeform),
    ("layout-grid", layout_grid),
    ("layout-grid-circles", layout_grid_circles),
    ("layout-grid-plus", layout_grid_plus),
    ("layout-list", layout_list),
    ("layout-panel-left", layout_panel_left),
    ("layout-panel-top", layout_panel_top),
    ("layout-template", layout_template),
    ("leaf", leaf),
    ("leafy-green", leafy_green),
    ("lectern", lectern),
    ("lens", lens),
    ("lens-concave", lens_concave),
    ("lens-convex", lens_convex),
    ("letter-a", letter_a),
    ("letter-b", letter_b),
    ("letter-c", letter_c),
    ("letter-d", letter_d),
    ("letter-e", letter_e),
    ("letter-f", letter_f),
    ("letter-g", letter_g),
    ("letter-h", letter_h),
    ("letter-i", letter_i),
    ("letter-j", letter_j),
    ("letter-k", letter_k),
    ("letter-l", letter_l),
    ("letter-m", letter_m),
    ("letter-n", letter_n),
    ("letter-o", letter_o),
    ("letter-p", letter_p),
    ("letter-q", letter_q),
    ("letter-r", letter_r),
    ("letter-s", letter_s),
    ("letter-spacing", letter_spacing),
    ("letter-t", letter_t),
    ("letter-u", letter_u),
    ("letter-v", letter_v),
    ("letter-w", letter_w),
    ("letter-x", letter_x),
    ("letter-y", letter_y),
    ("letter-z", letter_z),
    ("letters", letters),
    ("library", library),
    ("library-big", library_big),
    ("life-buoy", life_buoy),
    ("ligature", ligature),
    ("lightbulb", lightbulb),
    ("lightbulb-off", lightbulb_off),
    ("lighthouse", lighthouse),
    ("line-dot-bottom-vertical", line_dot_bottom_vertical),
    ("line-dot-left-horizontal", line_dot_left_horizontal),
    ("line-dot-right-horizontal", line_dot_right_horizontal),
    ("line-dot-top-vertical", line_dot_top_vertical),
    ("line-height", line_height),
    ("line-squiggle", line_squiggle),
    ("line-style", line_style),
    ("link", link),
    ("link-broken", link_broken),
    ("link-horizontal", link_horizontal),
    ("link-horizontal-broken", link_horizontal_broken),
    ("link-horizontal-off", link_horizontal_off),
    ("link-interlocked", link_interlocked),
    ("link-off", link_off),
    ("list", list),
    ("list-check", list_check),
    ("list-checks", list_checks),
    ("list-chevrons-down-up", list_chevrons_down_up),
    ("list-chevrons-up-down", list_chevrons_up_down),
    ("list-clock", list_clock),
    ("list-collapse", list_collapse),
    ("list-end", list_end),
    ("list-filter", list_filter),
    ("list-filter-plus", list_filter_plus),
    ("list-indent-decrease", list_indent_decrease),
    ("list-indent-increase", list_indent_increase),
    ("list-minus", list_minus),
    ("list-music", list_music),
    ("list-ordered", list_ordered),
    ("list-plus", list_plus),
    ("list-restart", list_restart),
    ("list-sort-ascending", list_sort_ascending),
    ("list-sort-descending", list_sort_descending),
    ("list-start", list_start),
    ("list-todo", list_todo),
    ("list-tree", list_tree),
    ("list-video", list_video),
    ("list-x", list_x),
    ("list-x-corner", list_x_corner),
    ("loader", loader),
    ("loader-circle", loader_circle),
    ("loader-pinwheel", loader_pinwheel),
    ("locate", locate),
    ("locate-fixed", locate_fixed),
    ("locate-off", locate_off),
    ("lock", lock),
    ("lock-keyhole", lock_keyhole),
    ("lock-keyhole-open", lock_keyhole_open),
    ("lock-open", lock_open),
    ("log-in", log_in),
    ("log-out", log_out),
    ("logs", logs),
    ("lollipop", lollipop),
    ("luggage", luggage),
    ("magnet", magnet),
    ("mail", mail),
    ("mail-badge", mail_badge),
    ("mail-check", mail_check),
    ("mail-clock", mail_clock),
    ("mail-dot", mail_dot),
    ("mail-exclamation-point", mail_exclamation_point),
    ("mail-minus", mail_minus),
    ("mail-open", mail_open),
    ("mail-pen", mail_pen),
    ("mail-plus", mail_plus),
    ("mail-question-mark", mail_question_mark),
    ("mail-search", mail_search),
    ("mail-send", mail_send),
    ("mail-x", mail_x),
    ("mailbox", mailbox),
    ("mails", mails),
    ("mango", mango),
    ("map", map),
    ("map-minus", map_minus),
    ("map-pin", map_pin),
    ("map-pin-check", map_pin_check),
    ("map-pin-check-inside", map_pin_check_inside),
    ("map-pin-house", map_pin_house),
    ("map-pin-minus", map_pin_minus),
    ("map-pin-minus-inside", map_pin_minus_inside),
    ("map-pin-off", map_pin_off),
    ("map-pin-pen", map_pin_pen),
    ("map-pin-plus", map_pin_plus),
    ("map-pin-plus-inside", map_pin_plus_inside),
    ("map-pin-search", map_pin_search),
    ("map-pin-x", map_pin_x),
    ("map-pin-x-inside", map_pin_x_inside),
    ("map-pinned", map_pinned),
    ("map-plus", map_plus),
    ("margin", margin),
    ("margin-bottom", margin_bottom),
    ("margin-horizontal", margin_horizontal),
    ("margin-left", margin_left),
    ("margin-right", margin_right),
    ("margin-top", margin_top),
    ("margin-vertical", margin_vertical),
    ("mars", mars),
    ("mars-stroke", mars_stroke),
    ("martini", martini),
    ("maximize", maximize),
    ("maximize-2", maximize_2),
    ("medal", medal),
    ("megaphone", megaphone),
    ("megaphone-off", megaphone_off),
    ("memory-stick", memory_stick),
    ("menu", menu),
    ("merge", merge),
    ("message-circle", message_circle),
    ("message-circle-check", message_circle_check),
    ("message-circle-code", message_circle_code),
    ("message-circle-dashed", message_circle_dashed),
    ("message-circle-dashed-check", message_circle_dashed_check),
    ("message-circle-exclamation-point", message_circle_exclamation_point),
    ("message-circle-heart", message_circle_heart),
    ("message-circle-more", message_circle_more),
    ("message-circle-off", message_circle_off),
    ("message-circle-plus", message_circle_plus),
    ("message-circle-question-mark", message_circle_question_mark),
    ("message-circle-reply", message_circle_reply),
    ("message-circle-text", message_circle_text),
    ("message-circle-x", message_circle_x),
    ("message-square", message_square),
    ("message-square-check", message_square_check),
    ("message-square-code", message_square_code),
    ("message-square-dashed", message_square_dashed),
    ("message-square-diff", message_square_diff),
    ("message-square-dot", message_square_dot),
    ("message-square-exclamation-point", message_square_exclamation_point),
    ("message-square-heart", message_square_heart),
    ("message-square-lock", message_square_lock),
    ("message-square-more", message_square_more),
    ("message-square-off", message_square_off),
    ("message-square-plus", message_square_plus),
    ("message-square-quote", message_square_quote),
    ("message-square-reply", message_square_reply),
    ("message-square-share", message_square_share),
    ("message-square-text", message_square_text),
    ("message-square-x", message_square_x),
    ("messages-circle", messages_circle),
    ("messages-square", messages_square),
    ("metronome", metronome),
    ("mic", mic),
    ("mic-audio-lines", mic_audio_lines),
    ("mic-off", mic_off),
    ("mic-signal", mic_signal),
    ("mic-vocal", mic_vocal),
    ("microchip", microchip),
    ("microscope", microscope),
    ("microwave", microwave),
    ("midi-port", midi_port),
    ("milestone", milestone),
    ("milk", milk),
    ("milk-off", milk_off),
    ("minimize", minimize),
    ("minimize-2", minimize_2),
    ("minus", minus),
    ("mirror-rectangular", mirror_rectangular),
    ("mirror-round", mirror_round),
    ("monitor", monitor),
    ("monitor-activity", monitor_activity),
    ("monitor-check", monitor_check),
    ("monitor-cloud", monitor_cloud),
    ("monitor-cog", monitor_cog),
    ("monitor-dot", monitor_dot),
    ("monitor-down", monitor_down),
    ("monitor-off", monitor_off),
    ("monitor-pause", monitor_pause),
    ("monitor-pc", monitor_pc),
    ("monitor-play", monitor_play),
    ("monitor-smartphone", monitor_smartphone),
    ("monitor-speaker", monitor_speaker),
    ("monitor-stop", monitor_stop),
    ("monitor-up", monitor_up),
    ("monitor-x", monitor_x),
    ("moon", moon),
    ("moon-star", moon_star),
    ("mop", mop),
    ("mop-sparkles", mop_sparkles),
    ("moped", moped),
    ("mosque", mosque),
    ("motorbike", motorbike),
    ("mound-shovel", mound_shovel),
    ("mountain", mountain),
    ("mountain-snow", mountain_snow),
    ("mouse", mouse),
    ("mouse-left", mouse_left),
    ("mouse-off", mouse_off),
    ("mouse-pointer", mouse_pointer),
    ("mouse-pointer-2", mouse_pointer_2),
    ("mouse-pointer-2-off", mouse_pointer_2_off),
    ("mouse-pointer-ban", mouse_pointer_ban),
    ("mouse-pointer-click", mouse_pointer_click),
    ("mouse-right", mouse_right),
    ("mouth", mouth),
    ("mouth-off", mouth_off),
    ("move", move_),
    ("move-3d", move_3d),
    ("move-diagonal", move_diagonal),
    ("move-diagonal-2", move_diagonal_2),
    ("move-down", move_down),
    ("move-down-left", move_down_left),
    ("move-down-right", move_down_right),
    ("move-horizontal", move_horizontal),
    ("move-left", move_left),
    ("move-right", move_right),
    ("move-up", move_up),
    ("move-up-left", move_up_left),
    ("move-up-right", move_up_right),
    ("move-vertical", move_vertical),
    ("navigation", navigation),
    ("navigation-off", navigation_off),
    ("navigation-vertical", navigation_vertical),
    ("navigation-vertical-off", navigation_vertical_off),
    ("nepali-rupee", nepali_rupee),
    ("network", network),
    ("newspaper", newspaper),
    ("nfc", nfc),
    ("nigerian-naira", nigerian_naira),
    ("non-binary", non_binary),
    ("notebook", notebook),
    ("notebook-dot", notebook_dot),
    ("notebook-pen", notebook_pen),
    ("notebook-tabs", notebook_tabs),
    ("notebook-text", notebook_text),
    ("notepad-text", notepad_text),
    ("notepad-text-dashed", notepad_text_dashed),
    ("numbers", numbers),
    ("nut", nut),
    ("nut-off", nut_off),
    ("octagon", octagon),
    ("octagon-exclamation-point", octagon_exclamation_point),
    ("octagon-minus", octagon_minus),
    ("octagon-pause", octagon_pause),
    ("octagon-x", octagon_x),
    ("omega", omega),
    ("opacity", opacity),
    ("option", option),
    ("orbit", orbit),
    ("origami", origami),
    ("package", package),
    ("package-2", package_2),
    ("package-arrow-bend-up-left", package_arrow_bend_up_left),
    ("package-check", package_check),
    ("package-minus", package_minus),
    ("package-open", package_open),
    ("package-pen", package_pen),
    ("package-plus", package_plus),
    ("package-question-mark", package_question_mark),
    ("package-search", package_search),
    ("package-x", package_x),
    ("paint-bucket", paint_bucket),
    ("paint-gun", paint_gun),
    ("paint-roller", paint_roller),
    ("paintbrush", paintbrush),
    ("paintbrush-vertical", paintbrush_vertical),
    ("palette", palette),
    ("panda", panda),
    ("panel-bottom", panel_bottom),
    ("panel-bottom-close", panel_bottom_close),
    ("panel-bottom-dashed", panel_bottom_dashed),
    ("panel-bottom-open", panel_bottom_open),
    ("panel-left", panel_left),
    ("panel-left-close", panel_left_close),
    ("panel-left-dashed", panel_left_dashed),
    ("panel-left-open", panel_left_open),
    ("panel-left-right-dashed", panel_left_right_dashed),
    ("panel-right", panel_right),
    ("panel-right-close", panel_right_close),
    ("panel-right-dashed", panel_right_dashed),
    ("panel-right-open", panel_right_open),
    ("panel-top", panel_top),
    ("panel-top-bottom-dashed", panel_top_bottom_dashed),
    ("panel-top-close", panel_top_close),
    ("panel-top-dashed", panel_top_dashed),
    ("panel-top-open", panel_top_open),
    ("panels-left-bottom", panels_left_bottom),
    ("panels-right-bottom", panels_right_bottom),
    ("panels-top-left", panels_top_left),
    ("paper-bag", paper_bag),
    ("paperclip", paperclip),
    ("parasol", parasol),
    ("parentheses", parentheses),
    ("park", park),
    ("parking-meter", parking_meter),
    ("party-popper", party_popper),
    ("pause", pause),
    ("paw-print", paw_print),
    ("pc-case", pc_case),
    ("pen", pen),
    ("pen-line", pen_line),
    ("pen-off", pen_off),
    ("pen-tool", pen_tool),
    ("pencil", pencil),
    ("pencil-line", pencil_line),
    ("pencil-off", pencil_off),
    ("pencil-ruler", pencil_ruler),
    ("pencil-sparkles", pencil_sparkles),
    ("pentagon", pentagon),
    ("percent", percent),
    ("perfume-bottle", perfume_bottle),
    ("person", person),
    ("person-arms-spread", person_arms_spread),
    ("person-cycling", person_cycling),
    ("person-ellipse", person_ellipse),
    ("person-height", person_height),
    ("person-running", person_running),
    ("person-sitting", person_sitting),
    ("person-swimming", person_swimming),
    ("person-walking", person_walking),
    ("person-walking-cane", person_walking_cane),
    ("person-walking-stick", person_walking_stick),
    ("person-wheelchair", person_wheelchair),
    ("person-wheelchair-mobility", person_wheelchair_mobility),
    ("persons-holding-hands", persons_holding_hands),
    ("phi", phi),
    ("philippine-peso", philippine_peso),
    ("phone", phone),
    ("phone-call", phone_call),
    ("phone-forwarded", phone_forwarded),
    ("phone-incoming", phone_incoming),
    ("phone-log", phone_log),
    ("phone-missed", phone_missed),
    ("phone-off", phone_off),
    ("phone-outgoing", phone_outgoing),
    ("pi", pi),
    ("piano", piano),
    ("pickaxe", pickaxe),
    ("picture-in-picture", picture_in_picture),
    ("picture-in-picture-2", picture_in_picture_2),
    ("piggy-bank", piggy_bank),
    ("pilcrow", pilcrow),
    ("pilcrow-left", pilcrow_left),
    ("pilcrow-right", pilcrow_right),
    ("pill", pill),
    ("pill-bottle", pill_bottle),
    ("pin", pin),
    ("pin-off", pin_off),
    ("pipette", pipette),
    ("pizza", pizza),
    ("plane", plane),
    ("plane-landing", plane_landing),
    ("plane-off", plane_off),
    ("plane-takeoff", plane_takeoff),
    ("plant-pot", plant_pot),
    ("play", play),
    ("play-off", play_off),
    ("playing-card", playing_card),
    ("playing-cards", playing_cards),
    ("playing-cards-fan", playing_cards_fan),
    ("plug", plug),
    ("plug-2", plug_2),
    ("plug-zap", plug_zap),
    ("plus", plus),
    ("pocket-knife", pocket_knife),
    ("podium", podium),
    ("pointer", pointer),
    ("pointer-off", pointer_off),
    ("popcorn", popcorn),
    ("popsicle", popsicle),
    ("pound-sterling", pound_sterling),
    ("power", power),
    ("power-off", power_off),
    ("presentation", presentation),
    ("printer", printer),
    ("printer-3d", printer_3d),
    ("printer-check", printer_check),
    ("printer-x", printer_x),
    ("projector", projector),
    ("proportions", proportions),
    ("puzzle", puzzle),
    ("pyramid", pyramid),
    ("qr-code", qr_code),
    ("question-mark", question_mark),
    ("quote", quote),
    ("rabbit", rabbit),
    ("radar", radar),
    ("radiation", radiation),
    ("radical", radical),
    ("radio", radio),
    ("radio-off", radio_off),
    ("radio-receiver", radio_receiver),
    ("radio-tower", radio_tower),
    ("radius", radius),
    ("rainbow", rainbow),
    ("rat", rat),
    ("ratio", ratio),
    ("receipt", receipt),
    ("receipt-cent", receipt_cent),
    ("receipt-euro", receipt_euro),
    ("receipt-indian-rupee", receipt_indian_rupee),
    ("receipt-japanese-yen", receipt_japanese_yen),
    ("receipt-pound-sterling", receipt_pound_sterling),
    ("receipt-russian-ruble", receipt_russian_ruble),
    ("receipt-swiss-franc", receipt_swiss_franc),
    ("receipt-text", receipt_text),
    ("receipt-turkish-lira", receipt_turkish_lira),
    ("rectangle-circle", rectangle_circle),
    ("rectangle-ellipsis", rectangle_ellipsis),
    ("rectangle-goggles", rectangle_goggles),
    ("rectangle-horizontal", rectangle_horizontal),
    ("rectangle-horizontal-play", rectangle_horizontal_play),
    ("rectangle-horizontal-plus", rectangle_horizontal_plus),
    ("rectangle-vertical", rectangle_vertical),
    ("rectangle-vertical-arrow-down", rectangle_vertical_arrow_down),
    ("recycle", recycle),
    ("redo", redo),
    ("redo-2", redo_2),
    ("redo-dot", redo_dot),
    ("refresh-ccw", refresh_ccw),
    ("refresh-ccw-dot", refresh_ccw_dot),
    ("refresh-cw", refresh_cw),
    ("refresh-cw-off", refresh_cw_off),
    ("refrigerator", refrigerator),
    ("regex", regex),
    ("remove-formatting", remove_formatting),
    ("repeat", repeat),
    ("repeat-1", repeat_1),
    ("repeat-2", repeat_2),
    ("repeat-off", repeat_off),
    ("replace", replace),
    ("replace-all", replace_all),
    ("reply", reply),
    ("reply-all", reply_all),
    ("rewind", rewind),
    ("ribbon", ribbon),
    ("road", road),
    ("robot-arm", robot_arm),
    ("robot-vacuum", robot_vacuum),
    ("rocket", rocket),
    ("rocking-chair", rocking_chair),
    ("roller-coaster", roller_coaster),
    ("rose", rose),
    ("rotate-3d", rotate_3d),
    ("rotate-ccw", rotate_ccw),
    ("rotate-ccw-clock", rotate_ccw_clock),
    ("rotate-ccw-key", rotate_ccw_key),
    ("rotate-ccw-square", rotate_ccw_square),
    ("rotate-cw", rotate_cw),
    ("rotate-cw-clock", rotate_cw_clock),
    ("rotate-cw-fading-clock", rotate_cw_fading_clock),
    ("rotate-cw-square", rotate_cw_square),
    ("route", route),
    ("route-arrow-right", route_arrow_right),
    ("route-off", route_off),
    ("router", router),
    ("rows-2", rows_2),
    ("rows-2-plus-bottom", rows_2_plus_bottom),
    ("rows-2-plus-top", rows_2_plus_top),
    ("rows-3", rows_3),
    ("rows-4", rows_4),
    ("rss", rss),
    ("rugby-ball", rugby_ball),
    ("ruler", ruler),
    ("ruler-dimension-line", ruler_dimension_line),
    ("russian-ruble", russian_ruble),
    ("sailboat", sailboat),
    ("salad", salad),
    ("sandwich", sandwich),
    ("satellite", satellite),
    ("satellite-dish", satellite_dish),
    ("saudi-riyal", saudi_riyal),
    ("save", save),
    ("save-all", save_all),
    ("save-check", save_check),
    ("save-off", save_off),
    ("save-pen", save_pen),
    ("save-plus", save_plus),
    ("scale", scale),
    ("scale-3d", scale_3d),
    ("scaling", scaling),
    ("scan", scan),
    ("scan-barcode", scan_barcode),
    ("scan-box", scan_box),
    ("scan-eye", scan_eye),
    ("scan-face", scan_face),
    ("scan-heart", scan_heart),
    ("scan-line", scan_line),
    ("scan-qr-code", scan_qr_code),
    ("scan-search", scan_search),
    ("scan-square", scan_square),
    ("scan-text", scan_text),
    ("school", school),
    ("scissors", scissors),
    ("scissors-line-dashed", scissors_line_dashed),
    ("scooter", scooter),
    ("scratch-blocks", scratch_blocks),
    ("screen-share", screen_share),
    ("screen-share-off", screen_share_off),
    ("screw", screw),
    ("screwdriver", screwdriver),
    ("scroll", scroll),
    ("scroll-text", scroll_text),
    ("search", search),
    ("search-check", search_check),
    ("search-code", search_code),
    ("search-exclamation-point", search_exclamation_point),
    ("search-slash", search_slash),
    ("search-sparkles", search_sparkles),
    ("search-x", search_x),
    ("section", section),
    ("send", send),
    ("send-horizontal", send_horizontal),
    ("send-to-back", send_to_back),
    ("separator-horizontal", separator_horizontal),
    ("separator-vertical", separator_vertical),
    ("server", server),
    ("server-cog", server_cog),
    ("server-crash", server_crash),
    ("server-nas", server_nas),
    ("server-off", server_off),
    ("server-plus", server_plus),
    ("settings", settings),
    ("settings-2", settings_2),
    ("shapes", shapes),
    ("share", share),
    ("share-2", share_2),
    ("sheet", sheet),
    ("shell", shell),
    ("shelving-unit", shelving_unit),
    ("shield", shield),
    ("shield-ban", shield_ban),
    ("shield-check", shield_check),
    ("shield-cog", shield_cog),
    ("shield-cog-corner", shield_cog_corner),
    ("shield-ellipsis", shield_ellipsis),
    ("shield-exclamation-point", shield_exclamation_point),
    ("shield-half", shield_half),
    ("shield-house", shield_house),
    ("shield-keyhole", shield_keyhole),
    ("shield-lock", shield_lock),
    ("shield-minus", shield_minus),
    ("shield-off", shield_off),
    ("shield-plus", shield_plus),
    ("shield-question-mark", shield_question_mark),
    ("shield-user", shield_user),
    ("shield-x", shield_x),
    ("ship", ship),
    ("ship-cargo", ship_cargo),
    ("ship-wheel", ship_wheel),
    ("shirt", shirt),
    ("shopping-bag", shopping_bag),
    ("shopping-basket", shopping_basket),
    ("shopping-cart", shopping_cart),
    ("shopping-cart-minus", shopping_cart_minus),
    ("shopping-cart-plus", shopping_cart_plus),
    ("shovel", shovel),
    ("shower-head", shower_head),
    ("shredder", shredder),
    ("shrimp", shrimp),
    ("shrimp-off", shrimp_off),
    ("shrink", shrink),
    ("shrub", shrub),
    ("shuffle", shuffle),
    ("shuttlecock", shuttlecock),
    ("sigma", sigma),
    ("signal", signal),
    ("signal-high", signal_high),
    ("signal-low", signal_low),
    ("signal-medium", signal_medium),
    ("signal-zero", signal_zero),
    ("signature", signature),
    ("signpost", signpost),
    ("signpost-big", signpost_big),
    ("siren", siren),
    ("siren-off", siren_off),
    ("sixteenth-notes", sixteenth_notes),
    ("skip-back", skip_back),
    ("skip-forward", skip_forward),
    ("skull", skull),
    ("slash", slash),
    ("slice", slice),
    ("sliders-horizontal", sliders_horizontal),
    ("sliders-vertical", sliders_vertical),
    ("smartphone", smartphone),
    ("smartphone-charging", smartphone_charging),
    ("smartphone-nfc", smartphone_nfc),
    ("smartphone-user-round", smartphone_user_round),
    ("snail", snail),
    ("snowflake", snowflake),
    ("soap-dispenser-droplet", soap_dispenser_droplet),
    ("sofa", sofa),
    ("solar-panel", solar_panel),
    ("soup", soup),
    ("space", space),
    ("spade", spade),
    ("sparkle", sparkle),
    ("sparkles", sparkles),
    ("speaker", speaker),
    ("speech", speech),
    ("spell-check", spell_check),
    ("spell-check-2", spell_check_2),
    ("spline", spline),
    ("spline-pointer", spline_pointer),
    ("split", split),
    ("spool", spool),
    ("sport-shoe", sport_shoe),
    ("spotlight", spotlight),
    ("spray-can", spray_can),
    ("sprout", sprout),
    ("square", square),
    ("square-activity", square_activity),
    ("square-arrow-down", square_arrow_down),
    ("square-arrow-down-enter", square_arrow_down_enter),
    ("square-arrow-down-exit", square_arrow_down_exit),
    ("square-arrow-down-left", square_arrow_down_left),
    ("square-arrow-down-left-enter", square_arrow_down_left_enter),
    ("square-arrow-down-left-exit", square_arrow_down_left_exit),
    ("square-arrow-down-right", square_arrow_down_right),
    ("square-arrow-down-right-enter", square_arrow_down_right_enter),
    ("square-arrow-down-right-exit", square_arrow_down_right_exit),
    ("square-arrow-left", square_arrow_left),
    ("square-arrow-left-enter", square_arrow_left_enter),
    ("square-arrow-left-exit", square_arrow_left_exit),
    ("square-arrow-right", square_arrow_right),
    ("square-arrow-right-enter", square_arrow_right_enter),
    ("square-arrow-right-exit", square_arrow_right_exit),
    ("square-arrow-up", square_arrow_up),
    ("square-arrow-up-enter", square_arrow_up_enter),
    ("square-arrow-up-exit", square_arrow_up_exit),
    ("square-arrow-up-left", square_arrow_up_left),
    ("square-arrow-up-left-enter", square_arrow_up_left_enter),
    ("square-arrow-up-left-exit", square_arrow_up_left_exit),
    ("square-arrow-up-right", square_arrow_up_right),
    ("square-arrow-up-right-enter", square_arrow_up_right_enter),
    ("square-arrow-up-right-exit", square_arrow_up_right_exit),
    ("square-asterisk", square_asterisk),
    ("square-axis-dashed-horizontal", square_axis_dashed_horizontal),
    ("square-axis-dashed-vertical", square_axis_dashed_vertical),
    ("square-axis-horizontal", square_axis_horizontal),
    ("square-axis-vertical", square_axis_vertical),
    ("square-bookmark", square_bookmark),
    ("square-bottom-dashed-scissors", square_bottom_dashed_scissors),
    ("square-chart-gantt", square_chart_gantt),
    ("square-check", square_check),
    ("square-check-big", square_check_big),
    ("square-chevron-down", square_chevron_down),
    ("square-chevron-left", square_chevron_left),
    ("square-chevron-right", square_chevron_right),
    ("square-chevron-up", square_chevron_up),
    ("square-chevrons-down", square_chevrons_down),
    ("square-chevrons-left", square_chevrons_left),
    ("square-chevrons-right", square_chevrons_right),
    ("square-chevrons-up", square_chevrons_up),
    ("square-code", square_code),
    ("square-dashed", square_dashed),
    ("square-dashed-bottom", square_dashed_bottom),
    ("square-dashed-bottom-code", square_dashed_bottom_code),
    ("square-dashed-kanban", square_dashed_kanban),
    ("square-dashed-mouse-pointer", square_dashed_mouse_pointer),
    ("square-dashed-plus", square_dashed_plus),
    ("square-dashed-search", square_dashed_search),
    ("square-dashed-text", square_dashed_text),
    ("square-dashed-top-solid", square_dashed_top_solid),
    ("square-dashed-x", square_dashed_x),
    ("square-dashed-x-corner", square_dashed_x_corner),
    ("square-dimensions", square_dimensions),
    ("square-divide", square_divide),
    ("square-dot", square_dot),
    ("square-equal", square_equal),
    ("square-exclamation-point", square_exclamation_point),
    ("square-function", square_function),
    ("square-kanban", square_kanban),
    ("square-kanban-plus", square_kanban_plus),
    ("square-letter-a", square_letter_a),
    ("square-letter-b", square_letter_b),
    ("square-letter-c", square_letter_c),
    ("square-letter-d", square_letter_d),
    ("square-letter-e", square_letter_e),
    ("square-letter-f", square_letter_f),
    ("square-letter-g", square_letter_g),
    ("square-letter-h", square_letter_h),
    ("square-letter-i", square_letter_i),
    ("square-letter-j", square_letter_j),
    ("square-letter-k", square_letter_k),
    ("square-letter-l", square_letter_l),
    ("square-letter-m", square_letter_m),
    ("square-letter-n", square_letter_n),
    ("square-letter-o", square_letter_o),
    ("square-letter-p", square_letter_p),
    ("square-letter-p-off", square_letter_p_off),
    ("square-letter-q", square_letter_q),
    ("square-letter-r", square_letter_r),
    ("square-letter-s", square_letter_s),
    ("square-letter-t", square_letter_t),
    ("square-letter-u", square_letter_u),
    ("square-letter-v", square_letter_v),
    ("square-letter-w", square_letter_w),
    ("square-letter-x", square_letter_x),
    ("square-letter-y", square_letter_y),
    ("square-letter-z", square_letter_z),
    ("square-library", square_library),
    ("square-list", square_list),
    ("square-menu", square_menu),
    ("square-minus", square_minus),
    ("square-mouse-pointer", square_mouse_pointer),
    ("square-off", square_off),
    ("square-padding", square_padding),
    ("square-padding-bottom", square_padding_bottom),
    ("square-padding-horizontal", square_padding_horizontal),
    ("square-padding-left", square_padding_left),
    ("square-padding-right", square_padding_right),
    ("square-padding-top", square_padding_top),
    ("square-padding-vertical", square_padding_vertical),
    ("square-pause", square_pause),
    ("square-pen", square_pen),
    ("square-percent", square_percent),
    ("square-pi", square_pi),
    ("square-pilcrow", square_pilcrow),
    ("square-play", square_play),
    ("square-plus", square_plus),
    ("square-plus-corner", square_plus_corner),
    ("square-power", square_power),
    ("square-radical", square_radical),
    ("square-round-corner", square_round_corner),
    ("square-scissors", square_scissors),
    ("square-sigma", square_sigma),
    ("square-slash", square_slash),
    ("square-sparkles", square_sparkles),
    ("square-square", square_square),
    ("square-stack", square_stack),
    ("square-star", square_star),
    ("square-stop", square_stop),
    ("square-terminal", square_terminal),
    ("square-text", square_text),
    ("square-text-align-bottom-center", square_text_align_bottom_center),
    ("square-text-align-bottom-left", square_text_align_bottom_left),
    ("square-text-align-bottom-right", square_text_align_bottom_right),
    ("square-text-align-middle-center", square_text_align_middle_center),
    ("square-text-align-middle-left", square_text_align_middle_left),
    ("square-text-align-middle-right", square_text_align_middle_right),
    ("square-text-align-top-center", square_text_align_top_center),
    ("square-text-align-top-left", square_text_align_top_left),
    ("square-text-align-top-right", square_text_align_top_right),
    ("square-user", square_user),
    ("square-user-round", square_user_round),
    ("square-x", square_x),
    ("squares-exclude", squares_exclude),
    ("squares-intersect", squares_intersect),
    ("squares-subtract", squares_subtract),
    ("squares-unite", squares_unite),
    ("squircle", squircle),
    ("squircle-dashed", squircle_dashed),
    ("squirrel", squirrel),
    ("stairs-arrow-down-left", stairs_arrow_down_left),
    ("stairs-arrow-up-right", stairs_arrow_up_right),
    ("stamp", stamp),
    ("star", star),
    ("star-check", star_check),
    ("star-half", star_half),
    ("star-minus", star_minus),
    ("star-off", star_off),
    ("star-plus", star_plus),
    ("star-x", star_x),
    ("steering-wheel", steering_wheel),
    ("step-back", step_back),
    ("step-forward", step_forward),
    ("stethoscope", stethoscope),
    ("sticker", sticker),
    ("sticky-note", sticky_note),
    ("sticky-note-check", sticky_note_check),
    ("sticky-note-minus", sticky_note_minus),
    ("sticky-note-off", sticky_note_off),
    ("sticky-note-plus", sticky_note_plus),
    ("sticky-note-x", sticky_note_x),
    ("sticky-notes", sticky_notes),
    ("stone", stone),
    ("store", store),
    ("stretch-horizontal", stretch_horizontal),
    ("stretch-vertical", stretch_vertical),
    ("strikethrough", strikethrough),
    ("stroke-line-cap-butt", stroke_line_cap_butt),
    ("stroke-line-cap-round", stroke_line_cap_round),
    ("stroke-line-cap-square", stroke_line_cap_square),
    ("stroke-line-join-bevel", stroke_line_join_bevel),
    ("stroke-line-join-miter", stroke_line_join_miter),
    ("stroke-line-join-round", stroke_line_join_round),
    ("stroke-width", stroke_width),
    ("subscript", subscript),
    ("summary", summary),
    ("sun", sun),
    ("sun-dim", sun_dim),
    ("sun-medium", sun_medium),
    ("sun-moon", sun_moon),
    ("sun-snow", sun_snow),
    ("sunrise", sunrise),
    ("sunset", sunset),
    ("superscript", superscript),
    ("swatch-book", swatch_book),
    ("swiss-franc", swiss_franc),
    ("switch-camera", switch_camera),
    ("sword", sword),
    ("swords", swords),
    ("syringe", syringe),
    ("table", table),
    ("table-2", table_2),
    ("table-cells-merge", table_cells_merge),
    ("table-cells-split", table_cells_split),
    ("table-columns-split", table_columns_split),
    ("table-of-contents", table_of_contents),
    ("table-properties", table_properties),
    ("table-rows-split", table_rows_split),
    ("table-tennis", table_tennis),
    ("tablet", tablet),
    ("tablet-smartphone", tablet_smartphone),
    ("tablets", tablets),
    ("tag", tag),
    ("tag-plus", tag_plus),
    ("tag-x", tag_x),
    ("tags", tags),
    ("tally-1", tally_1),
    ("tally-2", tally_2),
    ("tally-3", tally_3),
    ("tally-4", tally_4),
    ("tally-5", tally_5),
    ("tangent", tangent),
    ("target", target),
    ("telescope", telescope),
    ("tennis-ball", tennis_ball),
    ("tent", tent),
    ("tent-tree", tent_tree),
    ("terminal", terminal),
    ("test-tube", test_tube),
    ("test-tube-diagonal", test_tube_diagonal),
    ("test-tubes", test_tubes),
    ("text-align-center", text_align_center),
    ("text-align-end", text_align_end),
    ("text-align-justify", text_align_justify),
    ("text-align-justify-center", text_align_justify_center),
    ("text-align-justify-end", text_align_justify_end),
    ("text-align-justify-start", text_align_justify_start),
    ("text-align-start", text_align_start),
    ("text-cursor", text_cursor),
    ("text-cursor-input", text_cursor_input),
    ("text-initial", text_initial),
    ("text-pen", text_pen),
    ("text-quote", text_quote),
    ("text-search", text_search),
    ("text-wrap", text_wrap),
    ("theater", theater),
    ("thermometer", thermometer),
    ("thermometer-snowflake", thermometer_snowflake),
    ("thermometer-sun", thermometer_sun),
    ("thumbs-down", thumbs_down),
    ("thumbs-up", thumbs_up),
    ("tic-tac-toe", tic_tac_toe),
    ("ticket", ticket),
    ("ticket-check", ticket_check),
    ("ticket-minus", ticket_minus),
    ("ticket-percent", ticket_percent),
    ("ticket-plus", ticket_plus),
    ("ticket-slash", ticket_slash),
    ("ticket-x", ticket_x),
    ("tickets", tickets),
    ("tickets-plane", tickets_plane),
    ("timeline", timeline),
    ("timer", timer),
    ("timer-off", timer_off),
    ("timer-reset", timer_reset),
    ("toggle-left", toggle_left),
    ("toggle-right", toggle_right),
    ("toilet", toilet),
    ("tombstone", tombstone),
    ("tool-case", tool_case),
    ("toolbox", toolbox),
    ("toothbrush", toothbrush),
    ("toothbrush-sparkles", toothbrush_sparkles),
    ("tornado", tornado),
    ("torus", torus),
    ("touchpad", touchpad),
    ("touchpad-off", touchpad_off),
    ("towel-rack", towel_rack),
    ("tower-control", tower_control),
    ("toy-brick", toy_brick),
    ("tractor", tractor),
    ("traffic-cone", traffic_cone),
    ("trailer", trailer),
    ("train-front", train_front),
    ("train-front-tunnel", train_front_tunnel),
    ("train-high-speed", train_high_speed),
    ("train-track", train_track),
    ("tram-front", tram_front),
    ("transgender", transgender),
    ("trash", trash),
    ("trash-leaf", trash_leaf),
    ("trash-off", trash_off),
    ("tree-deciduous", tree_deciduous),
    ("tree-palm", tree_palm),
    ("tree-pine", tree_pine),
    ("trees", trees),
    ("trending-down", trending_down),
    ("trending-up", trending_up),
    ("trending-up-down", trending_up_down),
    ("triangle", triangle),
    ("triangle-dashed", triangle_dashed),
    ("triangle-exclamation-point", triangle_exclamation_point),
    ("triangle-right", triangle_right),
    ("trophy", trophy),
    ("truck", truck),
    ("truck-electric", truck_electric),
    ("tube-lotion", tube_lotion),
    ("turkish-lira", turkish_lira),
    ("turntable", turntable),
    ("turtle", turtle),
    ("tv", tv),
    ("tv-minimal", tv_minimal),
    ("tv-minimal-play", tv_minimal_play),
    ("type", type_),
    ("type-outline", type_outline),
    ("umbrella", umbrella),
    ("umbrella-off", umbrella_off),
    ("underline", underline),
    ("undo", undo),
    ("undo-2", undo_2),
    ("undo-dot", undo_dot),
    ("ungroup", ungroup),
    ("university", university),
    ("unplug", unplug),
    ("upload", upload),
    ("usb", usb),
    ("usb-c-port", usb_c_port),
    ("user", user),
    ("user-check", user_check),
    ("user-cog", user_cog),
    ("user-exclamation-point", user_exclamation_point),
    ("user-group", user_group),
    ("user-key", user_key),
    ("user-lock", user_lock),
    ("user-minus", user_minus),
    ("user-pen", user_pen),
    ("user-plus", user_plus),
    ("user-round", user_round),
    ("user-round-arrow-left", user_round_arrow_left),
    ("user-round-check", user_round_check),
    ("user-round-clock", user_round_clock),
    ("user-round-cog", user_round_cog),
    ("user-round-exclamation-point", user_round_exclamation_point),
    ("user-round-group", user_round_group),
    ("user-round-key", user_round_key),
    ("user-round-minus", user_round_minus),
    ("user-round-pen", user_round_pen),
    ("user-round-plus", user_round_plus),
    ("user-round-search", user_round_search),
    ("user-round-shield", user_round_shield),
    ("user-round-star", user_round_star),
    ("user-round-stethoscope", user_round_stethoscope),
    ("user-round-x", user_round_x),
    ("user-search", user_search),
    ("user-shield", user_shield),
    ("user-star", user_star),
    ("user-x", user_x),
    ("users", users),
    ("users-collaboration", users_collaboration),
    ("users-round", users_round),
    ("users-round-collaboration", users_round_collaboration),
    ("utensils", utensils),
    ("utensils-crossed", utensils_crossed),
    ("utility-pole", utility_pole),
    ("van", van),
    ("variable", variable),
    ("vault", vault),
    ("vector-polygon", vector_polygon),
    ("vector-square", vector_square),
    ("vegan", vegan),
    ("venetian-mask", venetian_mask),
    ("venus", venus),
    ("venus-and-mars", venus_and_mars),
    ("vibrate", vibrate),
    ("vibrate-off", vibrate_off),
    ("video", video),
    ("video-off", video_off),
    ("videotape", videotape),
    ("view", view),
    ("virus", virus),
    ("virus-off", virus_off),
    ("voicemail", voicemail),
    ("volleyball", volleyball),
    ("volume", volume),
    ("volume-1", volume_1),
    ("volume-2", volume_2),
    ("volume-off", volume_off),
    ("volume-x", volume_x),
    ("vote", vote),
    ("wallet", wallet),
    ("wallet-cards", wallet_cards),
    ("wallet-minimal", wallet_minimal),
    ("wallpaper", wallpaper),
    ("wand", wand),
    ("wand-sparkles", wand_sparkles),
    ("warehouse", warehouse),
    ("warehouse-waves", warehouse_waves),
    ("washing-machine", washing_machine),
    ("watch", watch),
    ("waves-arrow-down", waves_arrow_down),
    ("waves-arrow-up", waves_arrow_up),
    ("waves-horizontal", waves_horizontal),
    ("waves-ladder", waves_ladder),
    ("waves-vertical", waves_vertical),
    ("waypoints", waypoints),
    ("webcam", webcam),
    ("webcam-off", webcam_off),
    ("webhook", webhook),
    ("webhook-off", webhook_off),
    ("weight", weight),
    ("weight-tilde", weight_tilde),
    ("wheat", wheat),
    ("wheat-off", wheat_off),
    ("whistle", whistle),
    ("whole-word", whole_word),
    ("wifi", wifi),
    ("wifi-cog", wifi_cog),
    ("wifi-high", wifi_high),
    ("wifi-lock", wifi_lock),
    ("wifi-low", wifi_low),
    ("wifi-off", wifi_off),
    ("wifi-pen", wifi_pen),
    ("wifi-sync", wifi_sync),
    ("wifi-zero", wifi_zero),
    ("wind", wind),
    ("wind-arrow-down", wind_arrow_down),
    ("wind-arrow-up", wind_arrow_up),
    ("wine", wine),
    ("wine-off", wine_off),
    ("workflow", workflow),
    ("worm", worm),
    ("wrench", wrench),
    ("wrench-off", wrench_off),
    ("x", x),
    ("x-line-top", x_line_top),
    ("zap", zap),
    ("zap-off", zap_off),
    ("zodiac-aquarius", zodiac_aquarius),
    ("zodiac-aries", zodiac_aries),
    ("zodiac-cancer", zodiac_cancer),
    ("zodiac-capricorn", zodiac_capricorn),
    ("zodiac-gemini", zodiac_gemini),
    ("zodiac-leo", zodiac_leo),
    ("zodiac-libra", zodiac_libra),
    ("zodiac-ophiuchus", zodiac_ophiuchus),
    ("zodiac-pisces", zodiac_pisces),
    ("zodiac-sagittarius", zodiac_sagittarius),
    ("zodiac-scorpio", zodiac_scorpio),
    ("zodiac-taurus", zodiac_taurus),
    ("zodiac-virgo", zodiac_virgo),
    ("zoom-in", zoom_in),
    ("zoom-out", zoom_out),
];
