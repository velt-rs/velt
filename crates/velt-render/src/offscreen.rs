//! GPU für Offscreen-Rendering wählen – Headless-Screenshots, Tests, CI und Container ohne GPU.
//!
//! Ohne Vorgaben gilt: echte GPU (integriert vor dediziert, wie im Fenster) → sonstige →
//! virtuelle → Software. Auf Maschinen ohne GPU (Cloud-Agents, Codespaces, GitHub Actions,
//! Docker) rendert Velt damit automatisch per Mesa auf der CPU – lavapipe (Vulkan) vor llvmpipe
//! (OpenGL ES über EGL „surfaceless“). Ein Fenster, X11 oder Wayland braucht es nicht.
//! OpenGL wird nur gestartet, wenn Vulkan/Metal/DX12 keinen brauchbaren Adapter liefern.
//!
//! Umgebungsvariablen:
//! - `VELT_GPU=software` – nur Software-Adapter (lavapipe, llvmpipe, WARP): Screenshots werden auf
//!   jeder Maschine gleich. `VELT_GPU=high` – dedizierte GPU zuerst.
//! - `WGPU_BACKEND=vulkan|gl|metal|dx12` – Backends einschränken (Komma-Liste).
//! - `WGPU_ADAPTER_NAME=llvmpipe` – Adapter über einen Teil seines Namens wählen.
//! - `WGPU_POWER_PREF=high|low` – wie `VELT_GPU=high` bzw. der Standard.

/// Renderziel-Formate in Wunschreihenfolge: BGRA wie die Swapchain auf macOS/Windows, sonst RGBA.
const TARGET_FORMATS: [wgpu::TextureFormat; 2] = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm];

/// Format der Blur-Zwischenziele für Glas (wie `BLUR_FORMAT` in `renderer.rs`).
const BLUR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// Ein geöffnetes Device samt Adapter für Rendern ohne Fenster.
pub struct OffscreenGpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// Format fürs Renderziel und für [`crate::Renderer::new`].
    pub format: wgpu::TextureFormat,
}

impl OffscreenGpu {
    /// Rendert der Adapter auf der CPU (lavapipe, llvmpipe, WARP)?
    pub fn is_software(&self) -> bool {
        self.adapter.get_info().device_type == wgpu::DeviceType::Cpu
    }

    /// Eine Zeile für Logs, z. B. `llvmpipe (LLVM 20.1.2, 128 bits) · vulkan · Software-Rendering (CPU)`.
    pub fn describe(&self) -> String {
        describe(&self.adapter.get_info())
    }
}

/// Wunsch an die Adapter-Auswahl (aus `VELT_GPU` / `WGPU_POWER_PREF`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Preference {
    LowPower,
    HighPerformance,
    Software,
}

impl Preference {
    fn from_env() -> Preference {
        Preference::parse(std::env::var("VELT_GPU").ok().as_deref(), wgpu::PowerPreference::from_env())
    }

    fn parse(velt_gpu: Option<&str>, power: Option<wgpu::PowerPreference>) -> Preference {
        match velt_gpu.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
            Some("software" | "cpu") => Preference::Software,
            Some("high") => Preference::HighPerformance,
            _ if power == Some(wgpu::PowerPreference::HighPerformance) => Preference::HighPerformance,
            _ => Preference::LowPower,
        }
    }
}

/// Kleiner = bevorzugt. `None` = passt nicht zum Wunsch.
fn rank(kind: wgpu::DeviceType, pref: Preference) -> Option<u8> {
    use wgpu::DeviceType::*;
    Some(match (pref, kind) {
        (Preference::Software, Cpu) => 0,
        (Preference::Software, _) => return None,
        (Preference::LowPower, IntegratedGpu) | (Preference::HighPerformance, DiscreteGpu) => 0,
        (_, IntegratedGpu | DiscreteGpu) => 1,
        (_, Other) => 2,
        (_, VirtualGpu) => 3,
        (_, Cpu) => 4,
    })
}

fn describe(info: &wgpu::AdapterInfo) -> String {
    let kind = match info.device_type {
        wgpu::DeviceType::IntegratedGpu => "integrierte GPU",
        wgpu::DeviceType::DiscreteGpu => "dedizierte GPU",
        wgpu::DeviceType::VirtualGpu => "virtuelle GPU",
        wgpu::DeviceType::Cpu => "Software-Rendering (CPU)",
        wgpu::DeviceType::Other => "GPU",
    };
    format!("{} · {} · {kind}", info.name, info.backend)
}

/// Bestes Renderziel-Format, das gezeichnet, gesampelt und zurückgelesen werden kann.
fn target_format(adapter: &wgpu::Adapter) -> Option<wgpu::TextureFormat> {
    let need =
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::TEXTURE_BINDING;
    TARGET_FORMATS.into_iter().find(|f| adapter.get_texture_format_features(*f).allowed_usages.contains(need))
}

/// Warum Velt auf diesem Adapter nicht zeichnen kann – `None`, wenn alles da ist.
fn unsupported(adapter: &wgpu::Adapter) -> Option<&'static str> {
    // Die Instanzdaten liegen in einem Storage-Buffer, den Vertex- und Fragment-Shader lesen.
    let need = wgpu::DownlevelFlags::VERTEX_STORAGE | wgpu::DownlevelFlags::FRAGMENT_STORAGE;
    if !adapter.get_downlevel_capabilities().flags.contains(need) {
        return Some("keine Storage-Buffer in Vertex-/Fragment-Shadern");
    }
    if target_format(adapter).is_none() {
        return Some("kein 8-Bit-Renderziel mit Rücklesen");
    }
    let blur = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    if !adapter.get_texture_format_features(BLUR_FORMAT).allowed_usages.contains(blur) {
        return Some("kein Rgba16Float-Renderziel (Glas-Blur)");
    }
    None
}

/// Wählt einen Adapter für Offscreen-Rendering und öffnet ein Device darauf.
///
/// Erst Vulkan/Metal/DX12, nur wenn dort nichts Brauchbares ist OpenGL. Die Fehlermeldung nennt
/// jeden gefundenen Adapter mit dem Grund, warum er nicht genommen wurde, und wie man unter Linux
/// ohne GPU zu Software-Rendering kommt.
pub async fn offscreen_gpu() -> Result<OffscreenGpu, String> {
    let allowed = wgpu::Backends::from_env().unwrap_or(wgpu::Backends::all());
    let pref = Preference::from_env();
    let wanted_name =
        std::env::var("WGPU_ADAPTER_NAME").ok().map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty());
    let mut rejected = Vec::new();

    for backends in [allowed & wgpu::Backends::PRIMARY, allowed & wgpu::Backends::SECONDARY] {
        if backends.is_empty() {
            continue;
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle_from_env()
        });
        let mut candidates = Vec::new();
        for adapter in instance.enumerate_adapters(backends).await {
            let info = adapter.get_info();
            let rank = rank(info.device_type, pref);
            let reason = if info.backend == wgpu::Backend::Noop {
                Some("Noop-Backend zeichnet nichts")
            } else if wanted_name.as_ref().is_some_and(|n| !info.name.to_lowercase().contains(n)) {
                Some("Name passt nicht zu WGPU_ADAPTER_NAME")
            } else if rank.is_none() {
                Some("keine Software-GPU (VELT_GPU=software)")
            } else {
                unsupported(&adapter)
            };
            match (reason, rank) {
                (None, Some(rank)) => candidates.push((rank, adapter)),
                (reason, _) => rejected.push(format!("{} – {}", describe(&info), reason.unwrap_or("?"))),
            }
        }
        // Stabil sortieren: bei gleichem Rang bleibt die Backend-Reihenfolge (Vulkan vor GL).
        candidates.sort_by_key(|(rank, _)| *rank);
        for (_, adapter) in candidates {
            let Some(format) = target_format(&adapter) else { continue };
            // Velt braucht nur WebGPU-Standardgrenzen; schwächere Adapter (GLES) bekommen ihre eigenen.
            let desc = wgpu::DeviceDescriptor {
                label: Some("velt-offscreen"),
                required_limits: wgpu::Limits::default().or_worse_values_from(&adapter.limits()),
                memory_hints: crate::memory_hints(),
                ..Default::default()
            };
            match adapter.request_device(&desc).await {
                Ok((device, queue)) => return Ok(OffscreenGpu { instance, adapter, device, queue, format }),
                Err(e) => rejected.push(format!("{} – Device nicht erstellbar: {e}", describe(&adapter.get_info()))),
            }
        }
    }
    Err(no_gpu_message(allowed, &rejected))
}

fn no_gpu_message(allowed: wgpu::Backends, rejected: &[String]) -> String {
    let mut msg = String::from("Keine nutzbare GPU für Offscreen-Rendering gefunden");
    if rejected.is_empty() {
        msg.push_str(&format!(" (kein Adapter für {allowed:?})."));
    } else {
        msg.push_str(". Gefunden, aber nicht genutzt:");
        for r in rejected {
            msg.push_str("\n  · ");
            msg.push_str(r);
        }
    }
    msg.push_str(
        "\nOhne GPU (Container, CI, Cloud-Agents) rendert Velt per Mesa auf der CPU – unter Ubuntu/Debian: \
         `apt-get install mesa-vulkan-drivers libegl-mesa0 libgl1-mesa-dri`, `scripts/cloud-setup.sh` oder das \
         Velt-Dev-Image (docs/ai/cloud-agents.md). Filter prüfen: VELT_GPU, WGPU_BACKEND, WGPU_ADAPTER_NAME.",
    );
    msg
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::DeviceType::*;

    #[test]
    fn preference_from_env_values() {
        assert_eq!(Preference::parse(None, None), Preference::LowPower);
        assert_eq!(Preference::parse(Some("software"), None), Preference::Software);
        assert_eq!(Preference::parse(Some(" CPU "), None), Preference::Software);
        assert_eq!(Preference::parse(Some("high"), None), Preference::HighPerformance);
        assert_eq!(Preference::parse(None, Some(wgpu::PowerPreference::HighPerformance)), Preference::HighPerformance);
        // VELT_GPU gewinnt gegen WGPU_POWER_PREF.
        assert_eq!(
            Preference::parse(Some("software"), Some(wgpu::PowerPreference::HighPerformance)),
            Preference::Software
        );
        assert_eq!(Preference::parse(Some("quatsch"), None), Preference::LowPower);
    }

    #[test]
    fn real_gpus_before_software() {
        let order = |pref| {
            let mut kinds = [Cpu, VirtualGpu, Other, DiscreteGpu, IntegratedGpu];
            kinds.sort_by_key(|k| rank(*k, pref));
            kinds
        };
        assert_eq!(order(Preference::LowPower), [IntegratedGpu, DiscreteGpu, Other, VirtualGpu, Cpu]);
        assert_eq!(order(Preference::HighPerformance), [DiscreteGpu, IntegratedGpu, Other, VirtualGpu, Cpu]);
        // Software: nur CPU-Adapter sind überhaupt Kandidaten.
        assert_eq!(rank(Cpu, Preference::Software), Some(0));
        assert_eq!(rank(IntegratedGpu, Preference::Software), None);
        assert_eq!(rank(Cpu, Preference::LowPower), Some(4));
    }

    #[test]
    fn error_message_explains_software_rendering() {
        let msg = no_gpu_message(wgpu::Backends::VULKAN, &[]);
        assert!(msg.contains("mesa-vulkan-drivers"), "{msg}");
        let msg = no_gpu_message(wgpu::Backends::all(), &["llvmpipe · gl · Software-Rendering (CPU) – x".into()]);
        assert!(msg.contains("\n  · llvmpipe"), "{msg}");
    }
}
