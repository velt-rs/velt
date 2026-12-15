//! `velt doctor` unter Windows: Welche Grafikschnittstelle nimmt eine Velt-App wirklich?
//!
//! velt-shell fragt unter Windows erst Vulkan allein, DirectX 12 nur ohne nutzbaren Vulkan-Treiber
//! (`backend_order` in velt-shell); `WGPU_BACKEND` legt die Schnittstelle fest. Damit `doctor` dasselbe
//! meldet, zählt `velt doctor --vulkan-probe` die Vulkan-Grafikkarten so auf, wie wgpu sie sieht –
//! in einem eigenen Prozess: stürzt ein Treiber dabei ab oder hängt er, bleibt der Bericht stehen
//! (und sagt genau das).

/// Gerätetyp wie `VkPhysicalDeviceType` (Reihenfolge = wgpus Wahl mit `PowerPreference::LowPower`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Integrated,
    Discrete,
    Other,
    Virtual,
    Cpu,
}

impl Kind {
    fn parse(s: &str) -> Kind {
        match s {
            "integrated" => Kind::Integrated,
            "discrete" => Kind::Discrete,
            "virtual" => Kind::Virtual,
            "cpu" => Kind::Cpu,
            _ => Kind::Other,
        }
    }

    // Nur die Probe unter Windows schreibt den Gerätetyp aus.
    #[cfg_attr(not(windows), allow(dead_code))]
    fn as_str(self) -> &'static str {
        match self {
            Kind::Integrated => "integrated",
            Kind::Discrete => "discrete",
            Kind::Other => "other",
            Kind::Virtual => "virtual",
            Kind::Cpu => "cpu",
        }
    }

    /// wgpu sortiert die Adapter so (`wgpu-core`, `request_adapters`); `high` = `VELT_GPU=high`.
    pub fn order(self, high: bool) -> u8 {
        match self {
            Kind::Integrated => 1 + u8::from(high),
            Kind::Discrete => 2 - u8::from(high),
            Kind::Other => 3,
            Kind::Virtual => 4,
            Kind::Cpu => 5,
        }
    }
}

/// Eine Grafikkarte laut Vulkan-Treiber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gpu {
    pub name: String,
    pub kind: Kind,
    /// Vulkan-Version des Geräts (major, minor).
    pub api: (u32, u32),
}

impl Gpu {
    /// Zeigt wgpu das Gerät? (Vulkan 1.0 nur mit Zusatz-Erweiterungen – hier als „zu alt“ gezählt.)
    pub fn usable(&self) -> bool {
        self.api >= (1, 1)
    }
}

/// Ergebnis der Vulkan-Abfrage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Vulkan {
    /// `vulkan-1.dll` fehlt: kein Vulkan-Loader installiert.
    NoLoader,
    /// Loader da, aber `vkCreateInstance` scheiterte (Fehlercode) – meist kein Treiber.
    NoInstance(i32),
    /// Alle Geräte (auch unbrauchbare – die Meldung nennt sie).
    Gpus(Vec<Gpu>),
    /// Die Abfrage selbst ging schief: Absturz, Zeitlimit, unlesbare Ausgabe.
    Failed(String),
    /// Nicht gefragt (kein eigener Prozess startbar).
    Unknown,
}

/// Ausgabe von `velt doctor --vulkan-probe` lesen (`None` = nicht gefragt).
pub fn parse(out: Option<&crate::doctor::CmdOut>) -> Vulkan {
    let Some(out) = out else {
        return Vulkan::Unknown;
    };
    if !out.success {
        let why = out.stderr.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("crash or timeout");
        return Vulkan::Failed(why.to_string());
    }
    let mut gpus = Vec::new();
    for line in out.stdout.lines() {
        let mut f = line.trim_end_matches('\r').split('\t');
        match (f.next(), f.next(), f.next(), f.next()) {
            (Some("loader"), Some("missing"), ..) => return Vulkan::NoLoader,
            (Some("instance"), Some(code), ..) => return Vulkan::NoInstance(code.trim().parse().unwrap_or(0)),
            (Some("gpu"), Some(kind), Some(api), Some(name)) => {
                let mut v = api.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
                let api = (v.next().unwrap_or(0), v.next().unwrap_or(0));
                gpus.push(Gpu { name: name.trim().to_string(), kind: Kind::parse(kind), api });
            }
            _ => {}
        }
    }
    if out.stdout.lines().any(|l| l.starts_with("done")) {
        Vulkan::Gpus(gpus)
    } else {
        Vulkan::Failed("incomplete output".into())
    }
}

/// `VELT_GPU=high`-Wahl wie velt-shell: brauchbare Geräte nach wgpus Reihenfolge, Software zuletzt.
pub fn pick(gpus: &[Gpu], high: bool) -> Option<&Gpu> {
    gpus.iter().filter(|g| g.usable()).min_by_key(|g| g.kind.order(high))
}

/// Läuft im Kindprozess (`velt doctor --vulkan-probe`): je Gerät eine Zeile
/// `gpu<TAB>integrated<TAB>1.3.260<TAB>AMD Radeon(TM) Graphics`, am Ende `done`.
#[cfg(windows)]
pub fn print_probe() {
    use std::ffi::{CStr, c_char, c_void};

    type Handle = *mut c_void;
    type RawFn = unsafe extern "system" fn();
    type GetInstanceProcAddr = unsafe extern "system" fn(Handle, *const c_char) -> Option<RawFn>;
    type EnumerateInstanceVersion = unsafe extern "system" fn(*mut u32) -> i32;
    type CreateInstance = unsafe extern "system" fn(*const InstanceInfo, *const c_void, *mut Handle) -> i32;
    type DestroyInstance = unsafe extern "system" fn(Handle, *const c_void);
    type EnumeratePhysicalDevices = unsafe extern "system" fn(Handle, *mut u32, *mut Handle) -> i32;
    type GetPhysicalDeviceProperties = unsafe extern "system" fn(Handle, *mut Properties);

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> Handle;
        fn GetProcAddress(module: Handle, name: *const c_char) -> Option<RawFn>;
    }

    #[repr(C)]
    struct AppInfo {
        s_type: i32,
        next: *const c_void,
        app_name: *const c_char,
        app_version: u32,
        engine_name: *const c_char,
        engine_version: u32,
        api_version: u32,
    }

    #[repr(C)]
    struct InstanceInfo {
        s_type: i32,
        next: *const c_void,
        flags: u32,
        app: *const AppInfo,
        layer_count: u32,
        layers: *const *const c_char,
        extension_count: u32,
        extensions: *const *const c_char,
    }

    /// `VkPhysicalDeviceProperties` (~824 Bytes): gelesen werden nur die Felder am Anfang, der Rest
    /// (Limits) ist großzügig Platz.
    #[repr(C, align(8))]
    struct Properties([u8; 2048]);

    let field = |p: &Properties, at: usize| u32::from_ne_bytes([p.0[at], p.0[at + 1], p.0[at + 2], p.0[at + 3]]);
    let version = |v: u32| format!("{}.{}.{}", (v >> 22) & 0x7f, (v >> 12) & 0x3ff, v & 0xfff);

    // SAFETY: Aufrufe nach Vulkan-Spezifikation; alle Zeiger zeigen auf lebende lokale Werte, die
    // Funktionszeiger stammen vom Loader und werden vor dem Aufruf auf `Some` geprüft.
    unsafe {
        let dll: Vec<u16> = "vulkan-1.dll\0".encode_utf16().collect();
        let lib = LoadLibraryW(dll.as_ptr());
        if lib.is_null() {
            println!("loader\tmissing");
            return;
        }
        let Some(gipa) = GetProcAddress(lib, c"vkGetInstanceProcAddr".as_ptr()) else {
            println!("loader\tmissing");
            return;
        };
        let gipa = std::mem::transmute::<RawFn, GetInstanceProcAddr>(gipa);
        let load = |instance: Handle, name: &CStr| gipa(instance, name.as_ptr());
        // Vulkan-1.0-Loader kennen `vkEnumerateInstanceVersion` nicht – dann 1.0 anfragen.
        let mut api = 1 << 22;
        if let Some(f) = load(std::ptr::null_mut(), c"vkEnumerateInstanceVersion") {
            let f = std::mem::transmute::<RawFn, EnumerateInstanceVersion>(f);
            let mut v = 0;
            if f(&mut v) == 0 {
                api = v.min((1 << 22) | (3 << 12));
            }
        }
        let Some(create) = load(std::ptr::null_mut(), c"vkCreateInstance") else {
            println!("loader\tmissing");
            return;
        };
        let create = std::mem::transmute::<RawFn, CreateInstance>(create);
        let app = AppInfo {
            s_type: 0,
            next: std::ptr::null(),
            app_name: c"velt doctor".as_ptr(),
            app_version: 0,
            engine_name: c"velt".as_ptr(),
            engine_version: 0,
            api_version: api,
        };
        let info = InstanceInfo {
            s_type: 1,
            next: std::ptr::null(),
            flags: 0,
            app: &app,
            layer_count: 0,
            layers: std::ptr::null(),
            extension_count: 0,
            extensions: std::ptr::null(),
        };
        let mut instance: Handle = std::ptr::null_mut();
        let res = create(&info, std::ptr::null(), &mut instance);
        if res != 0 || instance.is_null() {
            println!("instance\t{res}");
            return;
        }
        let (Some(enumerate), Some(props), Some(destroy)) = (
            load(instance, c"vkEnumeratePhysicalDevices"),
            load(instance, c"vkGetPhysicalDeviceProperties"),
            load(instance, c"vkDestroyInstance"),
        ) else {
            println!("instance\t-1");
            return;
        };
        let enumerate = std::mem::transmute::<RawFn, EnumeratePhysicalDevices>(enumerate);
        let props = std::mem::transmute::<RawFn, GetPhysicalDeviceProperties>(props);
        let destroy = std::mem::transmute::<RawFn, DestroyInstance>(destroy);
        let mut count = 0u32;
        enumerate(instance, &mut count, std::ptr::null_mut());
        let mut devices: Vec<Handle> = vec![std::ptr::null_mut(); count as usize];
        if count > 0 && enumerate(instance, &mut count, devices.as_mut_ptr()) >= 0 {
            devices.truncate(count as usize);
            for &d in &devices {
                let mut p = Properties([0; 2048]);
                props(d, &mut p);
                let kind = match field(&p, 16) {
                    1 => Kind::Integrated,
                    2 => Kind::Discrete,
                    3 => Kind::Virtual,
                    4 => Kind::Cpu,
                    _ => Kind::Other,
                };
                let name_bytes = &p.0[20..276];
                let len = name_bytes.iter().position(|&b| b == 0).unwrap_or(name_bytes.len());
                let name = String::from_utf8_lossy(&name_bytes[..len]).replace(['\t', '\n', '\r'], " ");
                println!("gpu\t{}\t{}\t{}", kind.as_str(), version(field(&p, 0)), name.trim());
            }
        }
        destroy(instance, std::ptr::null());
        println!("done");
    }
}

#[cfg(not(windows))]
pub fn print_probe() {
    println!("loader\tmissing");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doctor::CmdOut;

    fn out(stdout: &str) -> CmdOut {
        CmdOut { success: true, stdout: stdout.into(), stderr: String::new() }
    }

    #[test]
    fn probe_output_is_parsed() {
        let o = out(
            "gpu\tdiscrete\t1.3.277\tNVIDIA GeForce RTX 4070\r\ngpu\tintegrated\t1.3.260\tAMD Radeon(TM) Graphics\r\ndone\r\n",
        );
        let Vulkan::Gpus(g) = parse(Some(&o)) else { panic!() };
        assert_eq!(g.len(), 2);
        assert_eq!(g[1], Gpu { name: "AMD Radeon(TM) Graphics".into(), kind: Kind::Integrated, api: (1, 3) });
        // Wie wgpu mit LowPower: integriert vor dediziert; VELT_GPU=high umgekehrt.
        assert_eq!(pick(&g, false).unwrap().kind, Kind::Integrated);
        assert_eq!(pick(&g, true).unwrap().kind, Kind::Discrete);
        assert_eq!(parse(Some(&out("loader\tmissing\n"))), Vulkan::NoLoader);
        assert_eq!(parse(Some(&out("instance\t-9\n"))), Vulkan::NoInstance(-9));
        // Abgebrochen (Treiber abgestürzt) oder ohne Abschlusszeile.
        assert!(matches!(parse(Some(&out("gpu\tcpu\t1.3.0\tllvmpipe\n"))), Vulkan::Failed(_)));
        let crashed = CmdOut { success: false, stdout: String::new(), stderr: "timeout (15 s)".into() };
        assert_eq!(parse(Some(&crashed)), Vulkan::Failed("timeout (15 s)".into()));
        // Nur Software oder zu alt: nichts Brauchbares.
        let Vulkan::Gpus(g) =
            parse(Some(&out("gpu\tcpu\t1.3.0\tllvmpipe\ngpu\tintegrated\t1.0.61\tIntel HD 4000\ndone\n")))
        else {
            panic!()
        };
        assert_eq!(pick(&g, false).map(|g| g.kind), Some(Kind::Cpu));
    }
}
