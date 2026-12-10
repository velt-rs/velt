//! # velt-render
//!
//! Eigener GPU-Renderer auf wgpu (Metal / DirectX 12 / Vulkan):
//! - **Ein Uber-Shader**: Squircles, Rahmen, OKLab-Verläufe, Gauß-Schatten,
//!   Glyphen und Milchglas in *einem* instanzierten Draw-Call.
//! - **Analytische Schatten** (erf-Formel, O(1), kein Blur-Pass).
//! - **Dual-Kawase Backdrop-Blur** für Glas-Flächen.
//! - **Headless Capture** für Screenshots & visuelle Regressionstests.

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

mod atlas;
mod offscreen;
mod renderer;
mod scene;

pub use atlas::{AtlasEntry, COLOR_ATLAS_SIZE, GlyphAtlas, GlyphBitmap, MASK_ATLAS_SIZE};
pub use offscreen::{OffscreenGpu, offscreen_gpu};
pub use renderer::{RenderStats, RenderTarget, Renderer};
pub use scene::{Clip, Fill, Instance, Scene, SceneStats};
pub use wgpu;

/// Wie groß wgpu seine GPU-Speicherblöcke anlegt.
///
/// wgpus Vorgabe (`MemoryHints::Performance`) reserviert unter Vulkan und DirectX 12 gleich beim
/// ersten Puffer bzw. der ersten Textur Blöcke von 128 MB (GPU) und 64 MB (Host). Auf Grafik im
/// Prozessor (iGPU: AMD Radeon Graphics, Intel UHD/Iris) liegt dieser Speicher im Arbeitsspeicher
/// und zählt im Task-Manager zur App – gemessen ~220 MB „Shared GPU memory“ für eine Tray-App.
/// Eine UI braucht diese Blöcke nicht: Velt nimmt `MemoryHints::MemoryUsage` (Blöcke ab 8 bzw. 4 MB).
/// `VELT_GPU_MEMORY=performance` stellt wgpus Vorgabe wieder her (zum Vergleichen).
pub fn memory_hints() -> wgpu::MemoryHints {
    match std::env::var("VELT_GPU_MEMORY").as_deref().map(str::trim) {
        Ok("performance") => wgpu::MemoryHints::Performance,
        _ => wgpu::MemoryHints::MemoryUsage,
    }
}
