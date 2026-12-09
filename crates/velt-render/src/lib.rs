//! # velt-render
//!
//! Eigener GPU-Renderer auf wgpu (Metal / DirectX 12 / Vulkan):
//! - **Ein Uber-Shader**: Squircles, Rahmen, OKLab-Verläufe, Gauß-Schatten,
//!   Glyphen und Milchglas in *einem* instanzierten Draw-Call.
//! - **Analytische Schatten** (erf-Formel, O(1), kein Blur-Pass).
//! - **Dual-Kawase Backdrop-Blur** für Glas-Flächen.
//! - **Headless Capture** für Screenshots & visuelle Regressionstests.

mod atlas;
mod offscreen;
mod renderer;
mod scene;

pub use atlas::{AtlasEntry, COLOR_ATLAS_SIZE, GlyphAtlas, GlyphBitmap, MASK_ATLAS_SIZE};
pub use offscreen::{OffscreenGpu, offscreen_gpu};
pub use renderer::{RenderStats, RenderTarget, Renderer};
pub use scene::{Clip, Fill, Instance, Scene, SceneStats};
pub use wgpu;
