//! Native macOS-Integration über AppKit (`objc2`):
//! - Exakte Erkennung der Traffic-Lights (Rot/Gelb/Grün) im Content-View
//! - Echter nativer Fenster-Eckenradius (passt sich macOS 15, 26/27 & Vollbild an)
//! - Echte `safeAreaInsets` (inkl. MacBook-Notch im Vollbild)
//! - Synchronisation von `NSAppearance` (Dark/Light) & Fenster-Hintergrundfarbe (0 Flackern)
//! - Native macOS-Menüleiste (`App`, `Bearbeiten`, `Fenster` mit ⌘H, ⌘M, ⌘Q, ⌘W, ^⌘F)

#![cfg(target_os = "macos")]

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{msg_send, sel};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSButton,
    NSColor, NSEventModifierFlags, NSMenu, NSMenuItem, NSView, NSWindow, NSWindowButton, NSWindowStyleMask,
};
use objc2_foundation::{MainThreadMarker, NSRect, NSString};
use velt_core::{Color, Edges, Rect};
use velt_ui::{ControlsSide, WindowMetrics};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NSEdgeInsets {
    top: f64,
    left: f64,
    bottom: f64,
    right: f64,
}

unsafe impl objc2::Encode for NSEdgeInsets {
    const ENCODING: objc2::Encoding =
        objc2::Encoding::Struct("NSEdgeInsets", &[f64::ENCODING, f64::ENCODING, f64::ENCODING, f64::ENCODING]);
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NSOperatingSystemVersion {
    major: isize,
    minor: isize,
    patch: isize,
}

unsafe impl objc2::Encode for NSOperatingSystemVersion {
    const ENCODING: objc2::Encoding =
        objc2::Encoding::Struct("NSOperatingSystemVersion", &[isize::ENCODING, isize::ENCODING, isize::ENCODING]);
}

fn ns_view_and_window(window: &Window) -> Option<(Retained<NSView>, Retained<NSWindow>)> {
    let handle = window.window_handle().ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else { return None };
    let view_ptr = appkit.ns_view.as_ptr().cast::<NSView>();
    // SAFETY: winit garantiert einen gültigen NSView-Zeiger auf dem Main-Thread.
    let view: Retained<NSView> = unsafe { Retained::retain(view_ptr)? };
    let win: Retained<NSWindow> = view.window()?;
    Some((view, win))
}

/// Liest die macOS-Major-Version (z. B. 15 = Sequoia, 26/27 = Tahoe/Liquid Glass).
fn macos_major_version() -> isize {
    unsafe {
        let Some(cls) = objc2::runtime::AnyClass::get("NSProcessInfo") else { return 15 };
        let info: *mut AnyObject = msg_send![cls, processInfo];
        if info.is_null() {
            return 15;
        }
        let ver: NSOperatingSystemVersion = msg_send![info, operatingSystemVersion];
        ver.major
    }
}

/// Liest den echten Eckenradius des nativen Fensters (Layer oder macOS-Standard).
fn detect_corner_radius(view: &NSView, win: &NSWindow, fullscreen: bool) -> f32 {
    if fullscreen {
        return 0.0;
    }
    unsafe {
        // 1) Direkt auf NSThemeFrame (Superview des Content-Views) bzw. dessen CALayer prüfen.
        let theme_frame: *mut AnyObject = msg_send![view, superview];
        if !theme_frame.is_null() {
            let layer: *mut AnyObject = msg_send![theme_frame, layer];
            if !layer.is_null() {
                let r: f64 = msg_send![layer, cornerRadius];
                if r > 1.0 && r < 64.0 {
                    return r as f32;
                }
            }
            // Einige macOS-Versionen setzen den Radius auf dem ersten Rahmen-Layer / Masken-Layer.
            let has_cr: Bool = msg_send![theme_frame, respondsToSelector: sel!(_cornerRadius)];
            if has_cr.as_bool() {
                let r: f64 = msg_send![theme_frame, _cornerRadius];
                if r > 1.0 && r < 64.0 {
                    return r as f32;
                }
            }
        }
        let win_obj: *const NSWindow = win;
        let has_win_cr: Bool = msg_send![win_obj, respondsToSelector: sel!(cornerRadius)];
        if has_win_cr.as_bool() {
            let r: f64 = msg_send![win_obj, cornerRadius];
            if r > 1.0 && r < 64.0 {
                return r as f32;
            }
        }
    }
    // 2) Exakter Fallback nach macOS-Version (Tahoe / 26+ nutzt größere Liquid-Glass-Ecken).
    if macos_major_version() >= 26 { 20.0 } else { 10.0 }
}

/// Misst die exakte Position & Größe der macOS-Ampeln (Rot/Gelb/Grün) im Content-View (Top-Left-Koordinaten).
fn detect_traffic_lights(view: &NSView, win: &NSWindow, fullscreen: bool) -> Rect {
    if fullscreen {
        return Rect::ZERO;
    }
    let bounds: NSRect = view.bounds();
    let view_h = bounds.size.height;
    let is_flipped = view.isFlipped();

    let buttons = [
        NSWindowButton::NSWindowCloseButton,
        NSWindowButton::NSWindowMiniaturizeButton,
        NSWindowButton::NSWindowZoomButton,
    ];
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut found = false;

    for kind in buttons {
        let Some(btn): Option<Retained<NSButton>> = win.standardWindowButton(kind) else { continue };
        let hidden = unsafe { btn.isHidden() };
        if hidden {
            continue;
        }
        let Some(superview) = (unsafe { btn.superview() }) else { continue };
        let frame_in_super: NSRect = btn.frame();
        let rect_in_view: NSRect = unsafe { view.convertRect_fromView(frame_in_super, Some(&superview)) };
        let top_y = if is_flipped {
            rect_in_view.origin.y
        } else {
            view_h - (rect_in_view.origin.y + rect_in_view.size.height)
        };
        min_x = min_x.min(rect_in_view.origin.x);
        min_y = min_y.min(top_y);
        max_x = max_x.max(rect_in_view.origin.x + rect_in_view.size.width);
        max_y = max_y.max(top_y + rect_in_view.size.height);
        found = true;
    }

    if !found || max_x <= min_x || max_y <= min_y {
        return Rect::ZERO;
    }
    Rect::new(min_x.max(0.0) as f32, min_y.max(0.0) as f32, (max_x - min_x) as f32, (max_y - min_y) as f32)
}

/// Liest die nativen `safeAreaInsets` des Content-Views (z. B. MacBook-Notch im Vollbild).
fn detect_safe_area_insets(view: &NSView) -> Edges {
    unsafe {
        let ok: Bool = msg_send![view, respondsToSelector: sel!(safeAreaInsets)];
        if !ok.as_bool() {
            return Edges::ZERO;
        }
        let ins: NSEdgeInsets = msg_send![view, safeAreaInsets];
        Edges::new(
            ins.top.max(0.0) as f32,
            ins.right.max(0.0) as f32,
            ins.bottom.max(0.0) as f32,
            ins.left.max(0.0) as f32,
        )
    }
}

/// Frameworks, die AppKit beim Start erst bei Bedarf aus dem Haupt-Thread nachlädt (`dlopen`):
/// AppIntents beim Anlegen von `NSApplication`, SwiftUI (Fensterknöpfe), UIKitServices,
/// CoreSpotlight, ViewBridge und WritingToolsUI (Texteingabe) beim ersten Fenster – zusammen
/// mehrere Hundert Bibliotheken (gemessen unter macOS 27 mit `DYLD_PRINT_APIS`).
const LAZY_FRAMEWORKS: [&std::ffi::CStr; 7] = [
    c"/System/Library/Frameworks/AppIntents.framework/AppIntents",
    c"/System/Library/Frameworks/_AppIntents_AppKit.framework/_AppIntents_AppKit",
    c"/System/Library/Frameworks/SwiftUI.framework/SwiftUI",
    c"/System/Library/PrivateFrameworks/UIKitServices.framework/UIKitServices",
    c"/System/Library/Frameworks/CoreSpotlight.framework/CoreSpotlight",
    c"/System/Library/PrivateFrameworks/ViewBridge.framework/ViewBridge",
    c"/System/Library/PrivateFrameworks/WritingToolsUI.framework/WritingToolsUI",
];

unsafe extern "C" {
    fn dlopen(path: *const std::ffi::c_char, mode: std::ffi::c_int) -> *mut std::ffi::c_void;
}

/// Lädt [`LAZY_FRAMEWORKS`] in einem Hintergrund-Thread vor, solange der Haupt-Thread
/// `NSApplication` und das Fenster anlegt – der findet sie dann schon geladen vor. dyld lädt unter
/// einer Sperre, `EventLoop::build` wird dadurch etwas langsamer, `create_window` deutlich
/// schneller: Start von Hello −2…−5 ms im Median (docs/perf.md). Nur Laden: keine Klasse wird
/// angefasst, nichts initialisiert, was AppKit nicht ohnehin gleich lädt. Erst ab macOS 26: ältere
/// Versionen laden andere Frameworks, dort kostete das Vorladen nur Speicher.
/// `VELT_NO_PREWARM=1` schaltet es ab.
pub(crate) fn prewarm_frameworks() {
    if std::env::var_os("VELT_NO_PREWARM").is_some() {
        return;
    }
    let _ = std::thread::Builder::new().name("velt-prewarm".into()).spawn(|| {
        const RTLD_LAZY: std::ffi::c_int = 0x1;
        const RTLD_LOCAL: std::ffi::c_int = 0x4;
        if macos_major_version() < 26 {
            return;
        }
        for path in LAZY_FRAMEWORKS {
            // SAFETY: Nullterminierte Pfade; das Handle bleibt bewusst offen (AppKit braucht die
            // Frameworks gleich selbst), `dlclose` gibt es daher nicht.
            unsafe { dlopen(path.as_ptr(), RTLD_LAZY | RTLD_LOCAL) };
        }
    });
}

/// Bevorzugt das macOS-System gerade Dark Mode?
pub(crate) fn system_is_dark() -> bool {
    let Some(mtm) = MainThreadMarker::new() else { return true };
    let app = NSApplication::sharedApplication(mtm);
    let appearance = app.effectiveAppearance();
    let name = unsafe { appearance.name() };
    name.to_string().contains("Dark")
}

/// Liest die Bildschirm-Refresh-Rate (60 Hz / 120 Hz ProMotion) vom aktuellen `NSScreen`.
fn detect_refresh_rate(win: &NSWindow) -> u32 {
    unsafe {
        let screen: *mut AnyObject = msg_send![win, screen];
        if !screen.is_null() {
            let ok: Bool = msg_send![screen, respondsToSelector: sel!(maximumFramesPerSecond)];
            if ok.as_bool() {
                let hz: isize = msg_send![screen, maximumFramesPerSecond];
                if (30..=480).contains(&hz) {
                    return hz as u32;
                }
            }
        }
    }
    60
}

/// Liest die echte macOS-System-Akzentfarbe (`NSColor.controlAccentColor`).
fn detect_system_accent() -> Color {
    unsafe {
        let accent = NSColor::controlAccentColor();
        if let Some(srgb) = accent.colorUsingColorSpace(&objc2_app_kit::NSColorSpace::sRGBColorSpace()) {
            let mut r: f64 = 0.0;
            let mut g: f64 = 0.0;
            let mut b: f64 = 0.0;
            let mut a: f64 = 1.0;
            srgb.getRed_green_blue_alpha(&mut r, &mut g, &mut b, &mut a);
            return Color::rgba(r as f32, g as f32, b as f32, a as f32);
        }
    }
    Color::oklch(0.62, 0.20, 255.0)
}

/// Prüft macOS-Bedienungshilfe „Bewegung reduzieren“ (`accessibilityDisplayShouldReduceMotion`).
fn detect_reduce_motion() -> bool {
    unsafe {
        let Some(cls) = objc2::runtime::AnyClass::get("NSWorkspace") else { return false };
        let ws: *mut AnyObject = msg_send![cls, sharedWorkspace];
        if ws.is_null() {
            return false;
        }
        let ok: Bool = msg_send![ws, respondsToSelector: sel!(accessibilityDisplayShouldReduceMotion)];
        if !ok.as_bool() {
            return false;
        }
        let reduced: Bool = msg_send![ws, accessibilityDisplayShouldReduceMotion];
        reduced.as_bool()
    }
}

/// Liest alle echten macOS-Fenstermetriken in einem Rutsch (Ampeln, Eckenradius, SafeArea, Vollbild, Fokus, Display-Hz, Akzent).
pub(crate) fn measure_window(window: &Window, focused: bool, system_dark: bool) -> WindowMetrics {
    let Some((view, win)) = ns_view_and_window(window) else {
        return WindowMetrics { focused, system_dark, ..WindowMetrics::macos_default(system_dark) };
    };
    let style = win.styleMask();
    let fullscreen = style.contains(NSWindowStyleMask::FullScreen) || window.fullscreen().is_some();
    let controls = detect_traffic_lights(&view, &win, fullscreen);
    let corner_radius = detect_corner_radius(&view, &win, fullscreen);
    let os_safe = detect_safe_area_insets(&view);
    let refresh_rate_hz = detect_refresh_rate(&win);
    let system_accent = detect_system_accent();
    let reduce_motion = detect_reduce_motion();

    // Symmetrische Titelleisten-Höhe, damit die Ampeln vertikal perfekt mittig sitzen.
    let titlebar_height =
        if controls.w > 0.5 { (controls.y * 2.0 + controls.h).max(controls.bottom() + 8.0) } else { os_safe.top };

    let safe_top = if fullscreen { os_safe.top } else { os_safe.top.max(titlebar_height) };
    let safe_area = Edges::new(safe_top, os_safe.right, os_safe.bottom, os_safe.left);

    WindowMetrics {
        safe_area,
        window_controls: controls,
        controls_side: if controls.w > 0.5 { ControlsSide::Left } else { ControlsSide::None },
        corner_radius,
        titlebar_height,
        fullscreen,
        focused,
        system_dark,
        refresh_rate_hz,
        system_accent,
        reduce_motion,
    }
}

/// Synchronisiert natives `NSWindow`-Erscheinungsbild (Dark/Light-Chrom, Schatten, Ampeln)
/// und Fenster-Hintergrundfarbe mit dem Velt-Theme (verhindert weißes/schwarzes Blitzen).
pub(crate) fn sync_window_appearance(window: &Window, dark: bool, bg: Color) {
    let Some((_, win)) = ns_view_and_window(window) else { return };
    unsafe {
        let name = if dark { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua };
        if let Some(app) = NSAppearance::appearanceNamed(name) {
            win.setAppearance(Some(&app));
        }
        let color = NSColor::colorWithSRGBRed_green_blue_alpha(bg.r as f64, bg.g as f64, bg.b as f64, 1.0);
        win.setBackgroundColor(Some(&color));
        // Aktiviert nativen modernen Vollbild-Button und flüssige Spaces-Animationen.
        win.setMovableByWindowBackground(false);
    }
}

/// Prüft, ob der Nutzer das Fenster gerade aktiv an einer Ecke/Kante zieht (`inLiveResize`).
pub(crate) fn in_live_resize(window: &Window) -> bool {
    let Some((_, win)) = ns_view_and_window(window) else { return false };
    unsafe {
        let res: Bool = msg_send![&*win, inLiveResize];
        res.as_bool()
    }
}

/// Findet den `CAMetalLayer` des Content-Views (von wgpu angelegt) und optimiert ihn für
/// flackerfreies, flüssiges Live-Resizing (Top-Left-Gravity + `presentsWithTransaction` nur beim Ziehen).
pub(crate) fn sync_metal_layer_resize(window: &Window, live_resize: bool) {
    let Some((view, _)) = ns_view_and_window(window) else { return };
    unsafe {
        let layer: *mut AnyObject = msg_send![&*view, layer];
        if layer.is_null() {
            return;
        }
        // Verhindert, dass Inhalte während schneller Fenster-Drags gestaucht oder gezerrt werden.
        let gravity = NSString::from_str("topLeft");
        let _: () = msg_send![layer, setContentsGravity: &*gravity];

        // Sublayer oder Haupt-Layer auf CAMetalLayer prüfen:
        let set_tx = |l: *mut AnyObject| {
            if !l.is_null() {
                let ok: Bool = msg_send![l, respondsToSelector: sel!(setPresentsWithTransaction:)];
                if ok.as_bool() {
                    let _: () = msg_send![l, setPresentsWithTransaction: Bool::new(live_resize)];
                }
            }
        };
        set_tx(layer);
        let sublayers: *mut AnyObject = msg_send![layer, sublayers];
        if !sublayers.is_null() {
            let count: usize = msg_send![sublayers, count];
            for i in 0..count {
                let sub: *mut AnyObject = msg_send![sublayers, objectAtIndex: i];
                set_tx(sub);
            }
        }
    }
}

/// Schaltet natives macOS-Vollbild (Spaces-Übergang) um.
pub(crate) fn toggle_fullscreen(window: &Window) {
    let Some((_, win)) = ns_view_and_window(window) else { return };
    win.toggleFullScreen(None);
}

/// Richtet eine echte native macOS-Menüleiste ein (App, Bearbeiten, Fenster).
pub(crate) fn install_menu_bar(app_title: &str) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    unsafe {
        let main_menu = NSMenu::new(mtm);

        // --- App-Menü ---
        let app_item = NSMenuItem::new(mtm);
        let app_menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str(app_title));
        let about_title = format!("Über {app_title}");
        add_item(
            &app_menu,
            mtm,
            &about_title,
            Some(sel!(orderFrontStandardAboutPanel:)),
            "",
            NSEventModifierFlags::empty(),
        );
        app_menu.addItem(&NSMenuItem::separatorItem(mtm));
        let hide_title = format!("{app_title} ausblenden");
        add_item(&app_menu, mtm, &hide_title, Some(sel!(hide:)), "h", NSEventModifierFlags::NSEventModifierFlagCommand);
        add_item(
            &app_menu,
            mtm,
            "Andere ausblenden",
            Some(sel!(hideOtherApplications:)),
            "h",
            NSEventModifierFlags::NSEventModifierFlagCommand | NSEventModifierFlags::NSEventModifierFlagOption,
        );
        add_item(
            &app_menu,
            mtm,
            "Alle einblenden",
            Some(sel!(unhideAllApplications:)),
            "",
            NSEventModifierFlags::empty(),
        );
        app_menu.addItem(&NSMenuItem::separatorItem(mtm));
        let quit_title = format!("{app_title} beenden");
        add_item(
            &app_menu,
            mtm,
            &quit_title,
            Some(sel!(terminate:)),
            "q",
            NSEventModifierFlags::NSEventModifierFlagCommand,
        );
        app_item.setSubmenu(Some(&app_menu));
        main_menu.addItem(&app_item);

        // --- Bearbeiten ---
        let edit_item = NSMenuItem::new(mtm);
        let edit_menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str("Bearbeiten"));
        add_item(
            &edit_menu,
            mtm,
            "Ausschneiden",
            Some(sel!(cut:)),
            "x",
            NSEventModifierFlags::NSEventModifierFlagCommand,
        );
        add_item(&edit_menu, mtm, "Kopieren", Some(sel!(copy:)), "c", NSEventModifierFlags::NSEventModifierFlagCommand);
        add_item(
            &edit_menu,
            mtm,
            "Einfügen",
            Some(sel!(paste:)),
            "v",
            NSEventModifierFlags::NSEventModifierFlagCommand,
        );
        add_item(
            &edit_menu,
            mtm,
            "Alles auswählen",
            Some(sel!(selectAll:)),
            "a",
            NSEventModifierFlags::NSEventModifierFlagCommand,
        );
        edit_item.setSubmenu(Some(&edit_menu));
        main_menu.addItem(&edit_item);

        // --- Fenster ---
        let win_item = NSMenuItem::new(mtm);
        let win_menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str("Fenster"));
        add_item(
            &win_menu,
            mtm,
            "Minimieren",
            Some(sel!(performMiniaturize:)),
            "m",
            NSEventModifierFlags::NSEventModifierFlagCommand,
        );
        add_item(&win_menu, mtm, "Zoomen", Some(sel!(performZoom:)), "", NSEventModifierFlags::empty());
        add_item(
            &win_menu,
            mtm,
            "Vollbild ein/aus",
            Some(sel!(toggleFullScreen:)),
            "f",
            NSEventModifierFlags::NSEventModifierFlagCommand | NSEventModifierFlags::NSEventModifierFlagControl,
        );
        win_menu.addItem(&NSMenuItem::separatorItem(mtm));
        add_item(
            &win_menu,
            mtm,
            "Schließen",
            Some(sel!(performClose:)),
            "w",
            NSEventModifierFlags::NSEventModifierFlagCommand,
        );
        win_item.setSubmenu(Some(&win_menu));
        main_menu.addItem(&win_item);

        app.setMainMenu(Some(&main_menu));
        app.setWindowsMenu(Some(&win_menu));
    }
}

unsafe fn add_item(
    menu: &NSMenu,
    mtm: MainThreadMarker,
    title: &str,
    action: Option<objc2::runtime::Sel>,
    key: &str,
    mods: NSEventModifierFlags,
) {
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            mtm.alloc(),
            &NSString::from_str(title),
            action,
            &NSString::from_str(key),
        )
    };
    if !mods.is_empty() {
        item.setKeyEquivalentModifierMask(mods);
    }
    menu.addItem(&item);
}

// ====================================================================== Native OS-Dialoge & Haptik

/// Nativer macOS-Öffnen-Dialog (`NSOpenPanel`) für Dateien oder Ordner.
/// (Mit Feature `dialogs` übernimmt `dialogs.rs` samt Filtern und Mehrfachauswahl.)
#[cfg_attr(feature = "dialogs", allow(dead_code))]
pub(crate) fn open_panel(choose_dirs: bool, title: Option<&str>) -> Option<std::path::PathBuf> {
    let mtm = MainThreadMarker::new()?;
    unsafe {
        let panel = objc2_app_kit::NSOpenPanel::openPanel(mtm);
        panel.setCanChooseFiles(!choose_dirs);
        panel.setCanChooseDirectories(choose_dirs);
        panel.setAllowsMultipleSelection(false);
        if let Some(t) = title {
            panel.setTitle(Some(&NSString::from_str(t)));
        }
        let resp = panel.runModal();
        // NSModalResponseOK = 1
        if resp != 1 {
            return None;
        }
        let url = panel.URL()?;
        let path = url.path()?;
        Some(std::path::PathBuf::from(path.to_string()))
    }
}

/// Nativer macOS-Speichern-Dialog (`NSSavePanel`).
#[cfg_attr(feature = "dialogs", allow(dead_code))]
pub(crate) fn save_panel(title: Option<&str>, default_name: Option<&str>) -> Option<std::path::PathBuf> {
    let mtm = MainThreadMarker::new()?;
    unsafe {
        let panel = objc2_app_kit::NSSavePanel::savePanel(mtm);
        if let Some(t) = title {
            panel.setTitle(Some(&NSString::from_str(t)));
        }
        if let Some(name) = default_name {
            panel.setNameFieldStringValue(&NSString::from_str(name));
        }
        let resp = panel.runModal();
        if resp != 1 {
            return None;
        }
        let url = panel.URL()?;
        let path = url.path()?;
        Some(std::path::PathBuf::from(path.to_string()))
    }
}

/// Subtiles taktiles Trackpad-Feedback (MacBook Force-Touch-Haptik).
pub(crate) fn haptic_tap() {
    unsafe {
        let Some(cls) = objc2::runtime::AnyClass::get("NSHapticFeedbackManager") else { return };
        let performer: *mut AnyObject = msg_send![cls, defaultPerformer];
        if performer.is_null() {
            return;
        }
        // NSHapticFeedbackPatternAlignment = 1, NSHapticFeedbackPerformanceTimeDefault = 0
        let _: () = msg_send![performer, performFeedbackPattern: 1isize, performanceTime: 0usize];
    }
}
