//! # velt-core
//!
//! Das Fundament von Velt – bewusst ohne eine einzige Dependency:
//! Geometrie, OKLCH-Farben, reaktive Signals, Feder-Physik und das Wecken des UI-Threads.

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

pub mod clock;
pub mod color;
pub mod devtools;
pub mod geom;
pub mod hash;
pub mod hot;
pub mod motion;
pub mod paths;
pub mod signal;
pub mod wake;

pub use color::Color;
pub use geom::{Corners, Edges, Point, Rect, Size, Transform};
pub use hash::{FxHashMap, combine, hash_of};
pub use motion::{Animatable, Animated, Spring};
pub use signal::{
    Signal, begin_track, deps_changed, end_track, is_dirty, mark_dirty, record_deps, signal_count, take_dirty,
};
