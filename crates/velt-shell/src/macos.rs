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
    // Foundation meldet zur Laufzeit `{?=qqq}` (wie in objc2-foundation selbst) – ein anderer
    // Strukturname lässt den Debug-Signaturcheck von objc2 beim Messen abstürzen.
    const ENCODING: objc2::Encoding =
        objc2::Encoding::Struct("?", &[isize::ENCODING, isize::ENCODING, isize::ENCODING]);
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
        let Some(cls) = objc2::runtime::AnyClass::get(c"NSProcessInfo") else { return 15 };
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

    let buttons = [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton];
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut found = false;

    for kind in buttons {
        let Some(btn): Option<Retained<NSButton>> = win.standardWindowButton(kind) else { continue };
        let hidden = btn.isHidden();
        if hidden {
            continue;
        }
        let Some(superview) = (unsafe { btn.superview() }) else { continue };
        let frame_in_super: NSRect = btn.frame();
        let rect_in_view: NSRect = view.convertRect_fromView(frame_in_super, Some(&superview));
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

/// Bevorzugt das macOS-System gerade Dark Mode?
pub(crate) fn system_is_dark() -> bool {
    let Some(mtm) = MainThreadMarker::new() else { return true };
    let app = NSApplication::sharedApplication(mtm);
    let appearance = app.effectiveAppearance();
    let name = appearance.name();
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
        let Some(cls) = objc2::runtime::AnyClass::get(c"NSWorkspace") else { return false };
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
        maximized: !fullscreen && window.is_maximized(),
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

/// Findet die `CAMetalLayer` des Content-Views (von wgpu angelegt) und optimiert sie für
/// flackerfreies, flüssiges Live-Resizing: `contentsGravity = topLeft` auf allen Ebenen, damit der
/// WindowServer alte Bilder beim Größenändern beschneidet statt sie zu strecken.
///
/// Bewusst **ohne** `presentsWithTransaction`: wgpu wartet dann in `present()` auf
/// `waitUntilScheduled()` und zeigt erst im nächsten CoreAnimation-Transaction-Commit. Während
/// AppKits Live-Resize-Schleife wird die Transaktion aber erst beim Loslassen der Maus committet –
/// das Fenster wächst dann mit eingefrorenem, altem Inhalt und springt erst am Ende auf die neue
/// Größe. Ohne die Transaktion presentiert jedes neu gezeichnete Bild sofort und der Inhalt folgt
/// dem Fensterrahmen live.
pub(crate) fn sync_metal_layer_resize(window: &Window) {
    let Some((view, _)) = ns_view_and_window(window) else { return };
    unsafe {
        let layer: *mut AnyObject = msg_send![&*view, layer];
        if layer.is_null() {
            return;
        }
        // Alle Ebenen (auch die CAMetalLayer als Sublayer): oben links verankern, damit der
        // WindowServer alte Bilder beim Größenändern beschneidet statt sie zu strecken.
        let gravity = NSString::from_str("topLeft");
        let mut stack = vec![layer];
        while let Some(layer) = stack.pop() {
            if layer.is_null() {
                continue;
            }
            let _: () = msg_send![layer, setContentsGravity: &*gravity];
            // Falls eine andere Stelle die Transaktion eingeschaltet hat, wieder aus: sie hielte
            // das Bild während AppKits Live-Resize-Schleife bis zum Loslassen der Maus fest.
            let ok: Bool = msg_send![layer, respondsToSelector: sel!(setPresentsWithTransaction:)];
            if ok.as_bool() {
                let _: () = msg_send![layer, setPresentsWithTransaction: Bool::new(false)];
            }
            let sublayers: *mut AnyObject = msg_send![layer, sublayers];
            if !sublayers.is_null() {
                let count: usize = msg_send![sublayers, count];
                for i in 0..count {
                    stack.push(msg_send![sublayers, objectAtIndex: i]);
                }
            }
        }
    }
}

/// Macht das Zoomen (Doppelklick auf die Titelleiste, grüner Knopf) sofort statt animiert.
///
/// macOS animiert das Fenster-Zoomen über `animationResizeTime`, das `NSWindowResizeTime` aus den
/// Standard-Defaults liest (~0,2 s pro 150 pt). Während dieser Animation skaliert der WindowServer
/// das alte Fensterbild – Schrift und Oberfläche sehen kurz gestreckt/unscharf aus, und Velt
/// bekommt die neuen Fenstermaße erst häppchenweise. Ein sehr kleiner Wert lässt das Fenster in
/// einem Schritt auf die Zielgröße springen; Velt zeichnet im selben Durchgang scharf neu – wie
/// das Maximieren im Browser. Als Vorgabe registriert, damit eine ausdrückliche Nutzer-Einstellung
/// (`defaults write <app> NSWindowResizeTime …`) weiter gilt.
pub(crate) fn tame_window_zoom_animation() {
    use objc2::runtime::AnyClass;
    unsafe {
        let (Some(defaults_cls), Some(dict_cls), Some(num_cls)) =
            (AnyClass::get(c"NSUserDefaults"), AnyClass::get(c"NSMutableDictionary"), AnyClass::get(c"NSNumber"))
        else {
            return;
        };
        let defaults: *mut AnyObject = msg_send![defaults_cls, standardUserDefaults];
        if defaults.is_null() {
            return;
        }
        let dict: *mut AnyObject = msg_send![dict_cls, dictionary];
        if dict.is_null() {
            return;
        }
        let number: *mut AnyObject = msg_send![num_cls, numberWithFloat: 0.001_f32];
        let key = NSString::from_str("NSWindowResizeTime");
        let _: () = msg_send![dict, setObject: number, forKey: &*key];
        let _: () = msg_send![defaults, registerDefaults: dict];
    }
}

/// Schaltet natives macOS-Vollbild (Spaces-Übergang) um.
pub(crate) fn toggle_fullscreen(window: &Window) {
    let Some((_, win)) = ns_view_and_window(window) else { return };
    win.toggleFullScreen(None);
}

/// Text der Menüleiste in der UI-Sprache (Englisch/Deutsch eingebaut, überschreibbar mit
/// `i18n::add_translations`); `{app}` wird durch den App-Namen ersetzt.
fn menu_text(key: &str, app: &str) -> String {
    thread_local! {
        static LOADED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !LOADED.with(|l| l.replace(true)) {
        let _ = velt_ui::i18n::load_default_translations(
            "en",
            "os.menu.about = About {app}\n\
             os.menu.hide = Hide {app}\n\
             os.menu.hide_others = Hide Others\n\
             os.menu.show_all = Show All\n\
             os.menu.quit = Quit {app}\n\
             os.menu.edit = Edit\n\
             os.menu.cut = Cut\n\
             os.menu.copy = Copy\n\
             os.menu.paste = Paste\n\
             os.menu.select_all = Select All\n\
             os.menu.window = Window\n\
             os.menu.minimize = Minimize\n\
             os.menu.zoom = Zoom\n\
             os.menu.fullscreen = Toggle Full Screen\n\
             os.menu.close = Close",
        );
        let _ = velt_ui::i18n::load_default_translations(
            "de",
            "os.menu.about = Über {app}\n\
             os.menu.hide = {app} ausblenden\n\
             os.menu.hide_others = Andere ausblenden\n\
             os.menu.show_all = Alle einblenden\n\
             os.menu.quit = {app} beenden\n\
             os.menu.edit = Bearbeiten\n\
             os.menu.cut = Ausschneiden\n\
             os.menu.copy = Kopieren\n\
             os.menu.paste = Einfügen\n\
             os.menu.select_all = Alles auswählen\n\
             os.menu.window = Fenster\n\
             os.menu.minimize = Minimieren\n\
             os.menu.zoom = Zoomen\n\
             os.menu.fullscreen = Vollbild ein/aus\n\
             os.menu.close = Schließen",
        );
    }
    velt_ui::i18n::tr_args(key, &[("app", app.to_string())])
}

/// Richtet eine echte native macOS-Menüleiste ein (App, Bearbeiten, Fenster).
pub(crate) fn install_menu_bar(app_title: &str) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    let t = |key: &str| menu_text(key, app_title);
    unsafe {
        let main_menu = NSMenu::new(mtm);

        // --- App-Menü ---
        let app_item = NSMenuItem::new(mtm);
        let app_menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str(app_title));
        let about_title = t("os.menu.about");
        add_item(
            &app_menu,
            mtm,
            &about_title,
            Some(sel!(orderFrontStandardAboutPanel:)),
            "",
            NSEventModifierFlags::empty(),
        );
        app_menu.addItem(&NSMenuItem::separatorItem(mtm));
        let hide_title = t("os.menu.hide");
        add_item(&app_menu, mtm, &hide_title, Some(sel!(hide:)), "h", NSEventModifierFlags::Command);
        add_item(
            &app_menu,
            mtm,
            &t("os.menu.hide_others"),
            Some(sel!(hideOtherApplications:)),
            "h",
            NSEventModifierFlags::Command | NSEventModifierFlags::Option,
        );
        add_item(
            &app_menu,
            mtm,
            &t("os.menu.show_all"),
            Some(sel!(unhideAllApplications:)),
            "",
            NSEventModifierFlags::empty(),
        );
        app_menu.addItem(&NSMenuItem::separatorItem(mtm));
        let quit_title = t("os.menu.quit");
        add_item(&app_menu, mtm, &quit_title, Some(sel!(terminate:)), "q", NSEventModifierFlags::Command);
        app_item.setSubmenu(Some(&app_menu));
        main_menu.addItem(&app_item);

        // --- Bearbeiten ---
        let edit_item = NSMenuItem::new(mtm);
        let edit_menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str(&t("os.menu.edit")));
        add_item(&edit_menu, mtm, &t("os.menu.cut"), Some(sel!(cut:)), "x", NSEventModifierFlags::Command);
        add_item(&edit_menu, mtm, &t("os.menu.copy"), Some(sel!(copy:)), "c", NSEventModifierFlags::Command);
        add_item(&edit_menu, mtm, &t("os.menu.paste"), Some(sel!(paste:)), "v", NSEventModifierFlags::Command);
        add_item(&edit_menu, mtm, &t("os.menu.select_all"), Some(sel!(selectAll:)), "a", NSEventModifierFlags::Command);
        edit_item.setSubmenu(Some(&edit_menu));
        main_menu.addItem(&edit_item);

        // --- Fenster ---
        let win_item = NSMenuItem::new(mtm);
        let win_menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str(&t("os.menu.window")));
        add_item(
            &win_menu,
            mtm,
            &t("os.menu.minimize"),
            Some(sel!(performMiniaturize:)),
            "m",
            NSEventModifierFlags::Command,
        );
        add_item(&win_menu, mtm, &t("os.menu.zoom"), Some(sel!(performZoom:)), "", NSEventModifierFlags::empty());
        add_item(
            &win_menu,
            mtm,
            &t("os.menu.fullscreen"),
            Some(sel!(toggleFullScreen:)),
            "f",
            NSEventModifierFlags::Command | NSEventModifierFlags::Control,
        );
        win_menu.addItem(&NSMenuItem::separatorItem(mtm));
        add_item(&win_menu, mtm, &t("os.menu.close"), Some(sel!(performClose:)), "w", NSEventModifierFlags::Command);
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

/// Nativer macOS-Speichern-Dialog (`NSSavePanel`).
#[cfg_attr(feature = "dialogs", allow(dead_code))]
pub(crate) fn save_panel(title: Option<&str>, default_name: Option<&str>) -> Option<std::path::PathBuf> {
    let mtm = MainThreadMarker::new()?;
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

/// Subtiles taktiles Trackpad-Feedback (MacBook Force-Touch-Haptik).
pub(crate) fn haptic_tap() {
    // AppKit verlangt den Main-Thread; von Arbeitsthreads aufgerufen lieber wirkungslos lassen
    // als undefiniertes Verhalten riskieren.
    let Some(_mtm) = MainThreadMarker::new() else { return };
    unsafe {
        let Some(cls) = objc2::runtime::AnyClass::get(c"NSHapticFeedbackManager") else { return };
        let performer: *mut AnyObject = msg_send![cls, defaultPerformer];
        if performer.is_null() {
            return;
        }
        // NSHapticFeedbackPatternAlignment = 1, NSHapticFeedbackPerformanceTimeDefault = 0
        let _: () = msg_send![performer, performFeedbackPattern: 1isize, performanceTime: 0usize];
    }
}

/// `App::icon`: Dock-Symbol aus PNG-/JPEG-Bytes (`NSApplication.applicationIconImage`). Ein
/// `.app`-Bundle hat sein Symbol schon – das hier zählt vor allem bei `cargo run`.
pub(crate) fn set_dock_icon(png: &[u8]) -> Result<(), String> {
    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    // SAFETY: Main-Thread; NSData kopiert die Bytes, NSImage hält die Daten selbst. Beide sind
    // nach `alloc`/`init` mit +1 gezählt und werden unten freigegeben, die App behält das Bild.
    unsafe {
        let data_cls = objc2::runtime::AnyClass::get(c"NSData").ok_or("NSData missing")?;
        let image_cls = objc2::runtime::AnyClass::get(c"NSImage").ok_or("NSImage missing")?;
        let data: *mut AnyObject =
            msg_send![data_cls, dataWithBytes: png.as_ptr().cast::<std::ffi::c_void>(), length: png.len()];
        if data.is_null() {
            return Err("no data".into());
        }
        let image: *mut AnyObject = msg_send![image_cls, alloc];
        let image: *mut AnyObject = msg_send![image, initWithData: data];
        if image.is_null() {
            return Err("not a readable image".into());
        }
        let app = NSApplication::sharedApplication(mtm);
        let _: () = msg_send![&*app, setApplicationIconImage: image];
        let _: () = msg_send![image, release];
    }
    Ok(())
}

#[cfg(test)]
mod macos_tests {
    use super::*;

    #[test]
    fn zoom_default_is_registered() {
        tame_window_zoom_animation();
        unsafe {
            let cls = objc2::runtime::AnyClass::get(c"NSUserDefaults").unwrap();
            let defaults: *mut AnyObject = msg_send![cls, standardUserDefaults];
            let key = NSString::from_str("NSWindowResizeTime");
            let val: *mut AnyObject = msg_send![defaults, objectForKey: &*key];
            assert!(!val.is_null(), "NSWindowResizeTime fehlt in den Defaults");
            let f: f32 = msg_send![val, floatValue];
            println!("registered NSWindowResizeTime = {f}");
            assert!((f - 0.001).abs() < 1e-5, "wert {f}");
        }
    }
}
