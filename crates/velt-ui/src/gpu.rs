//! Welche GPU zeichnet die App? Für Diagnose, Fehlerberichte und Support-Dialoge.
//!
//! Die Shell trägt die Werte ein, sobald das erste Fenster (oder ein Headless-Lauf) seine GPU hat.
//! Alle Fenster einer App teilen sich eine GPU und ein Pixelformat.

use std::sync::{Mutex, PoisonError};

/// Grafikkarte und Zeichenfläche, mit denen die App zeichnet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuInfo {
    /// Name des Adapters, z. B. `NVIDIA GeForce RTX 3060` oder `Apple M1`.
    pub adapter: String,
    /// Grafikschnittstelle: `Vulkan`, `Dx12`, `Metal` oder `Gl`.
    pub backend: String,
    /// `IntegratedGpu`, `DiscreteGpu`, `VirtualGpu`, `Cpu` (Software-Rendering) oder `Other`.
    pub device_type: String,
    /// Treibername, soweit der Treiber ihn nennt (sonst leer).
    pub driver: String,
    /// Treiberversion oder weitere Treiberangaben (sonst leer).
    pub driver_info: String,
    /// PCI-Herstellerkennung (0, wenn unbekannt).
    pub vendor_id: u32,
    /// PCI-Gerätekennung (0, wenn unbekannt).
    pub device_id: u32,
    /// Darstellungsmodus der Fenster-Swapchain, so wie wgpu `AutoVsync` aufgelöst hat (z. B.
    /// `Fifo`); ohne Fenster `Offscreen`.
    pub present_mode: String,
    /// Darstellungsmodi, die die Zeichenfläche des Fensters anbietet (headless leer).
    pub present_modes: Vec<String>,
    /// Pixelformat der Zeichenfläche bzw. des Offscreen-Ziels, z. B. `Bgra8Unorm`.
    pub surface_format: String,
}

static INFO: Mutex<Option<GpuInfo>> = Mutex::new(None);

/// GPU, mit der die App zeichnet – `None`, solange noch kein Fenster seine GPU hat.
///
/// ```ignore
/// if let Some(gpu) = gpu_info() {
///     println!("{} über {}", gpu.adapter, gpu.backend);
/// }
/// ```
pub fn gpu_info() -> Option<GpuInfo> {
    INFO.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Shell: GPU der App eintragen (Fenster oder headless).
#[doc(hidden)]
pub fn set_gpu_info(info: GpuInfo) {
    *INFO.lock().unwrap_or_else(PoisonError::into_inner) = Some(info);
}
