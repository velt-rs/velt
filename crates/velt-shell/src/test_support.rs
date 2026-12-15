//! Brücke für `velt-testing` (`velt::testing`) – **kein stabiles API**, nur für Velts eigenes
//! Test-Werkzeug: der Befehls-Ausführer der Devtools und eine App einsammeln statt ein Fenster
//! zu öffnen.

use std::cell::RefCell;
use std::rc::Rc;

use velt_ui::{BaseColor, Cx, Element, Theme, ThemeMode};

use crate::App;
pub use crate::devtools_exec::{
    CmdError, Command, Exec, Host, Outcome, Poll, ScriptError, ScriptRun, Step, WindowInfo, parse_script, pick_window,
};

/// Was `App::new(..)` und die Builder-Methoden festgelegt haben.
pub struct AppParts {
    pub title: String,
    pub size: (f32, f32),
    pub min_size: (f32, f32),
    pub theme: Option<StartTheme>,
    pub locale: Option<String>,
    /// `App::on_open`.
    pub on_open: Option<Rc<dyn Fn(velt_ui::WindowHandle)>>,
    pub view: Box<dyn FnMut(&mut Cx) -> Element>,
}

/// Start-Theme aus `App::theme` bzw. `App::theme_recipe`.
#[derive(Clone)]
pub struct StartTheme {
    /// Theme für hell (`false`) und dunkel (`true`).
    pub recipe: Rc<dyn Fn(bool) -> Theme>,
    /// `App::theme(t)`: fester Modus (`t.dark`); `None` folgt dem System.
    pub pinned_dark: Option<bool>,
}

impl StartTheme {
    /// `App::theme(t)`: genau `t` für seinen Modus, im anderen das Standard-Theme.
    pub fn fixed(t: Theme) -> StartTheme {
        StartTheme {
            recipe: Rc::new(move |dark| if dark == t.dark { t } else { Theme::shadcn(BaseColor::Zinc, dark) }),
            pinned_dark: Some(t.dark),
        }
    }

    /// `App::theme_recipe(f)`.
    pub fn recipe(f: impl Fn(bool) -> Theme + 'static) -> StartTheme {
        StartTheme { recipe: Rc::new(f), pinned_dark: None }
    }
}

/// Start-Theme einrichten, bevor der erste Frame läuft (Fenster, headless und `velt::testing`).
///
/// Auch ein festes Theme wird als Rezept installiert – sonst baut der erste Hell/Dunkel-Abgleich
/// mit dem System das Standard-Theme neu und überschreibt es. Es legt außerdem den Modus fest,
/// damit das System-Erscheinungsbild es nicht umschaltet.
pub fn apply_start_theme(theme: Option<&StartTheme>) {
    let Some(theme) = theme else { return };
    if let Some(dark) = theme.pinned_dark {
        velt_ui::set_theme_mode(if dark { ThemeMode::Dark } else { ThemeMode::Light });
    }
    let recipe = theme.recipe.clone();
    velt_ui::set_theme_recipe(move |dark| recipe(dark));
    velt_ui::set_theme_instant(velt_ui::target_theme());
}

/// Gedachte Bildschirme für `os::monitors()` auf diesem Thread (`TestApp::monitors`); `None` =
/// wieder die echten. Der erste gilt als Hauptbildschirm.
pub fn set_virtual_monitors(list: Option<Vec<crate::os::Monitor>>) {
    crate::monitors::set_virtual(list);
}

/// Der gedachte Standard-Bildschirm (1920 × 1080 pt) in dieser Skalierung.
pub fn virtual_monitor(scale: f32) -> crate::os::Monitor {
    crate::monitors::virtual_default(scale)
}

/// Zerlegt eine App in ihre Teile (Updater-Einstellungen fallen weg – Tests prüfen keine Updates).
pub fn into_parts(app: App) -> AppParts {
    let App { title, size, min_size, theme, locale, view, window, .. } = app;
    let on_open = window.parts().on_open.cloned();
    AppParts { title, size, min_size, theme, locale, on_open, view }
}

thread_local! {
    /// `Some(None)`: es wird eingesammelt, noch keine App; `Some(Some(app))`: eingesammelt.
    static CAPTURE: RefCell<Option<Option<App>>> = const { RefCell::new(None) };
}

/// Führt `f` aus (z. B. das `main()` einer App) und sammelt die App ein, die darin `App::run()`
/// aufruft – ohne Fenster, Event-Loop, GPU und ohne die Kommandozeile zu lesen. `None`, wenn `f`
/// keine App gestartet hat. Gilt nur für den aufrufenden Thread.
pub fn capture(f: impl FnOnce()) -> Option<App> {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            CAPTURE.with(|c| c.borrow_mut().take());
        }
    }
    CAPTURE.with(|c| *c.borrow_mut() = Some(None));
    let _reset = Reset;
    f();
    CAPTURE.with(|c| c.borrow_mut().take().flatten())
}

/// Läuft gerade [`capture`] auf diesem Thread? (Abfrage am Anfang von `App::run`.)
pub(crate) fn capturing() -> bool {
    CAPTURE.with(|c| c.borrow().is_some())
}

/// Von `App::run` im Einsammel-Modus: App ablegen statt starten.
pub(crate) fn store(app: App) {
    CAPTURE.with(|c| {
        if let Some(slot) = c.borrow_mut().as_mut() {
            *slot = Some(app);
        }
    });
}
