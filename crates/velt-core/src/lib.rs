//! # velt-core
//!
//! Das Fundament von Velt – bewusst ohne eine einzige Dependency:
//! Geometrie, OKLCH-Farben, reaktive Signals und Feder-Physik.

pub mod color;
pub mod devtools;
pub mod geom;
pub mod hash;
pub mod hot;
pub mod motion;
pub mod signal;

pub use color::Color;
pub use geom::{Corners, Edges, Point, Rect, Size, Transform};
pub use hash::{FxHashMap, combine, hash_of};
pub use motion::{Animatable, Animated, Spring};
pub use signal::{
    Signal, begin_track, deps_changed, end_track, is_dirty, mark_dirty, record_deps, signal_count, take_dirty,
};
