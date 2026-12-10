//! Schriftwahl je Betriebssystem: welche installierte Familie für Sans, Rounded, Serif, Mono und
//! Emoji steht – und die eingebaute Ersatzschrift für Systeme ganz ohne passende Schrift.

use cosmic_text::fontdb::{Database, FaceInfo, Family, ID, Source, Style};
use cosmic_text::skrifa::{FontRef, MetadataProvider};
use std::sync::atomic::{AtomicBool, Ordering};

/// Bekannte Familien je Rolle in Vorzugsreihenfolge – die erste installierte gewinnt.
pub(crate) struct Known<'a> {
    pub sans: &'a [&'a str],
    pub rounded: &'a [&'a str],
    pub serif: &'a [&'a str],
    pub mono: &'a [&'a str],
    pub emoji: &'a [&'a str],
}

/// Windows: Segoe UI, Georgia, Cascadia Mono/Consolas, Segoe UI Emoji. Linux: was die Distribution
/// mitbringt (Inter, Noto, DejaVu, Liberation …). Emoji nur echte Farbschriften – eine einfarbige
/// wie „Noto Emoji“ wäre genau der Fehler, den die Emoji-Läufe vermeiden sollen.
pub(crate) const KNOWN: Known<'static> = Known {
    sans: &[
        "Segoe UI",
        "Inter",
        "Noto Sans",
        "DejaVu Sans",
        "Liberation Sans",
        "Cantarell",
        "Ubuntu",
        "Roboto",
        "Arial",
        "FreeSans",
    ],
    rounded: &["Nunito"],
    serif: &["Georgia", "Noto Serif", "DejaVu Serif", "Liberation Serif", "Cambria", "Times New Roman", "FreeSerif"],
    mono: &[
        "Menlo",
        "Cascadia Mono",
        "Consolas",
        "DejaVu Sans Mono",
        "Noto Sans Mono",
        "Liberation Mono",
        "Ubuntu Mono",
        "Courier New",
        "FreeMono",
    ],
    emoji: &["Apple Color Emoji", "Segoe UI Emoji", "Noto Color Emoji", "Twemoji", "Twitter Color Emoji", "JoyPixels"],
};

/// macOS-Systemschriften tragen versteckte Familiennamen (`.SF NS` …) und werden über ihre Datei
/// gefunden – je Rolle Sans, Rounded, Serif, Mono.
const MAC_FILES: [&str; 4] = ["SFNS.ttf", "SFNSRounded.ttf", "NewYork.ttf", "SFNSMono.ttf"];

/// Schriftdateien für den Schnellstart ([`crate::TextSystem::new_fast`]): genau die Schriften, die
/// [`Families::resolve`] auch im vollen Bestand wählen würde, mit allen ihren Schnitten – der erste
/// Frame sieht so aus wie nach dem Nachladen des vollen Bestands. `None`: kein bekannter Satz
/// (Linux und andere), dann lädt der Start alle Systemschriften.
pub(crate) fn core_font_files() -> Option<Vec<std::path::PathBuf>> {
    #[cfg(target_os = "macos")]
    {
        let dir = std::path::Path::new("/System/Library/Fonts");
        let files: Vec<_> =
            MAC_FILES.iter().chain(&["Apple Color Emoji.ttc", "Apple Symbols.ttf"]).map(|f| dir.join(f)).collect();
        files.iter().all(|p| p.exists()).then_some(files)
    }
    #[cfg(windows)]
    {
        // Systemweit und je Nutzer installierte Schriften – dieselben Ordner, die fontdb durchsucht.
        let root = std::env::var_os("SYSTEMROOT").or_else(|| std::env::var_os("WINDIR"))?;
        let mut dirs = vec![std::path::PathBuf::from(root).join("Fonts")];
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(std::path::PathBuf::from(local).join("Microsoft").join("Windows").join("Fonts"));
        }
        let files = windows_core(
            dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().filter_map(|e| e.ok()).map(|e| e.path()),
        );
        // Ohne Segoe UI (sehr altes oder ausgedünntes System): lieber den vollen Bestand.
        files.iter().any(|p| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("segoeui.ttf"))).then_some(files)
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        None
    }
}

/// Windows: alle Dateien der Familien, die [`KNOWN`] dort wählt – Segoe UI (alle Gewichte, dazu
/// Emoji, Symbol, Variable), Cascadia/Consolas, Georgia – und Nunito, falls installiert (sonst
/// wechselte „Rounded“ nach dem Nachladen die Schrift). Groß-/Kleinschreibung egal.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn windows_core(paths: impl IntoIterator<Item = std::path::PathBuf>) -> Vec<std::path::PathBuf> {
    const PREFIXES: [&str; 6] = ["segoeui", "segui", "cascadia", "consola", "georgia", "nunito"];
    let font = |ext: &str| ["ttf", "ttc", "otf", "otc"].iter().any(|e| ext.eq_ignore_ascii_case(e));
    paths
        .into_iter()
        .filter(|p| {
            let name = p.file_stem().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
            p.extension().and_then(|e| e.to_str()).is_some_and(font) && PREFIXES.iter().any(|x| name.starts_with(x))
        })
        .collect()
}

/// Woher die Textschrift (Sans) kommt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextFont {
    System,
    /// Keine passende Systemschrift – die eingebaute Ersatzschrift springt ein.
    Builtin,
    /// Gar keine Textschrift: Text bleibt unsichtbar (oder Kästchen).
    Missing,
}

/// Aufgelöste Familien eines Schriftbestands.
#[derive(Clone, Debug)]
pub(crate) struct Families {
    /// Sans, Rounded, Serif, Mono (Index = `FontFamily as usize`).
    pub names: [String; 4],
    /// Farbige Emoji-Schrift mit ihrem Gewicht: Emoji-Läufe werden damit gesetzt.
    pub emoji: Option<(String, u16)>,
    pub text: TextFont,
}

impl Families {
    pub(crate) fn resolve(db: &Database) -> Self {
        Self::resolve_with(db, &KNOWN)
    }

    /// Reihenfolge je Rolle: macOS-Datei → bekannte Familie → generische Familie der Datenbank →
    /// irgendeine brauchbare Textschrift (nur Sans/Mono) → wie Sans. Sans selbst fällt zuletzt auf
    /// die eingebaute Ersatzschrift.
    pub(crate) fn resolve_with(db: &Database, known: &Known) -> Self {
        let sans = by_file(db, MAC_FILES[0])
            .or_else(|| by_name(db, known.sans))
            .or_else(|| by_generic(db, Family::SansSerif))
            .or_else(|| any_text_face(db, false));
        let (sans, text) = match sans {
            Some(name) => (name, TextFont::System),
            None => match builtin_family(db) {
                Some(name) => (name, TextFont::Builtin),
                None => ("sans-serif".to_string(), TextFont::Missing),
            },
        };
        let rounded = by_file(db, MAC_FILES[1]).or_else(|| by_name(db, known.rounded)).unwrap_or_else(|| sans.clone());
        let serif = by_file(db, MAC_FILES[2])
            .or_else(|| by_name(db, known.serif))
            .or_else(|| by_generic(db, Family::Serif))
            .unwrap_or_else(|| sans.clone());
        let mono = by_file(db, MAC_FILES[3])
            .or_else(|| by_name(db, known.mono))
            .or_else(|| by_generic(db, Family::Monospace))
            .or_else(|| any_text_face(db, true))
            .unwrap_or_else(|| sans.clone());
        let emoji = known
            .emoji
            .iter()
            .find_map(|name| system_faces(db).find(|f| has_family(f, name)).map(|f| (name.to_string(), f.weight.0)));
        Self { names: [sans, rounded, serif, mono], emoji, text }
    }
}

/// Schriften des Systems – ohne die eingebaute Ersatzschrift (die einzige aus dem Speicher).
fn system_faces(db: &Database) -> impl Iterator<Item = &FaceInfo> {
    db.faces().filter(|f| !matches!(f.source, Source::Binary(_)))
}

fn has_family(face: &FaceInfo, name: &str) -> bool {
    face.families.iter().any(|(n, _)| n == name)
}

fn first_family(face: &FaceInfo) -> Option<&str> {
    face.families.first().map(|(n, _)| n.as_str())
}

fn by_file(db: &Database, file: &str) -> Option<String> {
    system_faces(db)
        .find(|f| match &f.source {
            Source::File(p) | Source::SharedFile(p, _) => p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(file)),
            Source::Binary(_) => false,
        })
        .and_then(first_family)
        .map(str::to_string)
}

fn by_name(db: &Database, names: &[&str]) -> Option<String> {
    names.iter().find(|n| system_faces(db).any(|f| has_family(f, n))).map(|n| n.to_string())
}

/// Die generische Familie der Datenbank (`set_sans_serif_family` …), falls es Schriften dazu gibt –
/// so gilt ein eigener Schriftbestand (z. B. ein Testordner) für die ganze UI.
fn by_generic(db: &Database, generic: Family) -> Option<String> {
    let name = db.family_name(&generic);
    system_faces(db).any(|f| has_family(f, name)).then(|| name.to_string())
}

pub(crate) fn is_emoji_face(face: &FaceInfo) -> bool {
    let emoji = |s: &str| s.to_ascii_lowercase().contains("emoji");
    emoji(&face.post_script_name) || face.families.iter().any(|(n, _)| emoji(n))
}

/// Hat die Schrift eine Glyphe für `c`?
pub(crate) fn face_maps(db: &Database, id: ID, c: char) -> bool {
    db.with_face_data(id, |data, index| {
        FontRef::from_index(data, index).is_ok_and(|font| font.charmap().map(c).is_some())
    })
    .unwrap_or(false)
}

/// Irgendeine Textschrift, wenn keine bekannte Familie installiert ist: aufrecht, keine Emoji-
/// Schrift, kann „a“ darstellen; bevorzugt passende Breite (proportional bzw. Monospace) und
/// Gewicht 400. Nach Namen sortiert, damit die Wahl nicht von der Verzeichnisreihenfolge abhängt.
fn any_text_face(db: &Database, mono: bool) -> Option<String> {
    fn rank(f: &FaceInfo, mono: bool) -> (bool, u16, Option<&str>) {
        (f.monospaced != mono, f.weight.0.abs_diff(400), first_family(f))
    }
    let mut faces: Vec<&FaceInfo> =
        system_faces(db).filter(|f| f.style == Style::Normal && !is_emoji_face(f) && (!mono || f.monospaced)).collect();
    faces.sort_by(|a, b| rank(a, mono).cmp(&rank(b, mono)));
    faces.into_iter().find(|f| face_maps(db, f.id, 'a')).and_then(first_family).map(str::to_string)
}

fn builtin_family(db: &Database) -> Option<String> {
    db.faces().find(|f| matches!(f.source, Source::Binary(_))).and_then(first_family).map(str::to_string)
}

/// Eingebaute Ersatzschrift (Feature `fallback-font`): Inter Regular, SIL Open Font License 1.1
/// (`fonts/LICENSE-Inter.txt`). Latein, Griechisch, Kyrillisch – genug, damit Text auf Systemen
/// ohne Schriften (nackte Linux-Container) lesbar bleibt. Gewählt wird sie nur, wenn keine
/// Systemschrift passt; im Fallback steht sie hinter allen Systemschriften.
#[cfg(feature = "fallback-font")]
pub(crate) fn add_builtin(db: &mut Database) {
    static INTER: &[u8] = include_bytes!("../fonts/Inter-Regular.ttf");
    db.load_font_source(Source::Binary(std::sync::Arc::new(INTER)));
}

/// Einmal je Prozess melden, wenn Text nur mit der Ersatzschrift oder gar nicht erscheint.
pub(crate) fn warn_once(text: TextFont) {
    static WARNED: AtomicBool = AtomicBool::new(false);
    let msg = match text {
        TextFont::System => return,
        TextFont::Builtin => {
            "velt: keine passende Systemschrift gefunden – Text nutzt die eingebaute Ersatzschrift Inter \
             (Latein, Griechisch, Kyrillisch)"
        }
        TextFont::Missing => {
            "velt: keine Textschrift gefunden – Text bleibt unsichtbar; Schriften installieren \
             (z. B. fonts-dejavu-core) oder das Feature `fallback-font` einschalten"
        }
    };
    if !WARNED.swap(true, Ordering::Relaxed) {
        eprintln!("{msg}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_text::fontdb::{Language, Weight};
    use std::path::PathBuf;

    /// Platzhalter-Schrift aus einer (nicht vorhandenen) Systemdatei – genug für die Namenswahl.
    fn face(db: &mut Database, family: &str, weight: u16, monospaced: bool) {
        db.push_face_info(FaceInfo {
            id: ID::dummy(),
            source: Source::File(PathBuf::from(format!("/fonts/{}.ttf", family.replace(' ', "")))),
            index: 0,
            families: vec![(family.to_string(), Language::English_UnitedStates)],
            post_script_name: family.replace(' ', ""),
            style: Style::Normal,
            weight: Weight(weight),
            stretch: Default::default(),
            monospaced,
        });
    }

    fn db_of(faces: &[(&str, bool)]) -> Database {
        let mut db = Database::new();
        for &(family, mono) in faces {
            face(&mut db, family, 400, mono);
            face(&mut db, family, 700, mono);
        }
        db
    }

    #[test]
    fn windows_uses_segoe_georgia_cascadia_and_segoe_emoji() {
        let db = db_of(&[
            ("Arial", false),
            ("Consolas", true),
            ("Cascadia Mono", true),
            ("Georgia", false),
            ("Segoe UI Symbol", false),
            ("Segoe UI Emoji", false),
            ("Segoe UI", false),
        ]);
        let f = Families::resolve(&db);
        assert_eq!(f.names, ["Segoe UI", "Segoe UI", "Georgia", "Cascadia Mono"]);
        assert_eq!(f.emoji, Some(("Segoe UI Emoji".to_string(), 400)));
        assert_eq!(f.text, TextFont::System);
    }

    #[test]
    fn linux_uses_noto_and_dejavu() {
        let debian = db_of(&[
            ("DejaVu Sans", false),
            ("DejaVu Serif", false),
            ("DejaVu Sans Mono", true),
            ("Noto Sans", false),
            ("Noto Serif", false),
            ("Noto Sans Mono", true),
            ("Noto Sans Symbols2", false),
            ("Noto Color Emoji", false),
        ]);
        let f = Families::resolve(&debian);
        assert_eq!(f.names, ["Noto Sans", "Noto Sans", "Noto Serif", "DejaVu Sans Mono"]);
        assert_eq!(f.emoji.map(|e| e.0).as_deref(), Some("Noto Color Emoji"));
        // Nur DejaVu: alles da außer Emoji – die bleiben dann beim normalen Fallback.
        let dejavu = db_of(&[("DejaVu Sans", false), ("DejaVu Serif", false), ("DejaVu Sans Mono", true)]);
        let f = Families::resolve(&dejavu);
        assert_eq!(f.names, ["DejaVu Sans", "DejaVu Sans", "DejaVu Serif", "DejaVu Sans Mono"]);
        assert_eq!(f.emoji, None);
        // Eine einfarbige Emoji-Schrift ist keine Emoji-Schrift für Velt.
        let mono_emoji = db_of(&[("Noto Sans", false), ("Noto Emoji", false)]);
        assert_eq!(Families::resolve(&mono_emoji).emoji, None);
    }

    #[test]
    fn generic_families_of_the_database_win_over_any_face() {
        let mut db = db_of(&[("Alpha Sans", false), ("Zeta Sans", false), ("Zeta Mono", true)]);
        // Ohne eigene generische Familien (Vorgabe Arial …) gibt es hier keine Textschrift.
        assert_eq!(Families::resolve(&db).text, TextFont::Missing);
        db.set_sans_serif_family("Zeta Sans");
        db.set_serif_family("Zeta Sans");
        db.set_monospace_family("Zeta Mono");
        let f = Families::resolve(&db);
        assert_eq!(f.names, ["Zeta Sans", "Zeta Sans", "Zeta Sans", "Zeta Mono"]);
        assert_eq!(f.text, TextFont::System);
        // Bekannte Familien bleiben vorn.
        face(&mut db, "Noto Sans", 400, false);
        assert_eq!(Families::resolve(&db).names[0], "Noto Sans");
    }

    #[test]
    fn unknown_fonts_fall_back_to_a_real_text_face() {
        let inter = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fonts/Inter-Regular.ttf");
        let mut db = Database::new();
        face(&mut db, "Noto Color Emoji", 400, false);
        db.load_font_file(&inter).expect("Inter aus dem Repository");
        let none = Known { sans: &[], rounded: &[], serif: &[], mono: &[], emoji: &[] };
        let f = Families::resolve_with(&db, &none);
        // Keine bekannte Familie: die echte Textschrift gewinnt, nicht die Emoji-Schrift.
        assert_eq!(f.names, ["Inter", "Inter", "Inter", "Inter"]);
        assert_eq!(f.text, TextFont::System);
    }

    #[test]
    fn without_any_text_font_the_builtin_or_nothing_is_left() {
        let mut db = db_of(&[("Noto Color Emoji", false)]);
        let f = Families::resolve(&db);
        assert_eq!(f.text, TextFont::Missing);
        assert_eq!(f.emoji.map(|e| e.0).as_deref(), Some("Noto Color Emoji"));
        #[cfg(feature = "fallback-font")]
        {
            add_builtin(&mut db);
            let f = Families::resolve(&db);
            assert_eq!(f.text, TextFont::Builtin);
            assert_eq!(f.names, ["Inter", "Inter", "Inter", "Inter"]);
            // Die eingebaute Schrift verdrängt keine installierte gleichen Namens.
            face(&mut db, "Inter", 400, false);
            assert_eq!(Families::resolve(&db).text, TextFont::System);
        }
        db = Database::new();
        assert_eq!(Families::resolve(&db).text, TextFont::Missing);
    }

    #[test]
    fn windows_fast_start_takes_every_face_of_the_chosen_families() {
        let dir = PathBuf::from(r"C:\Windows\Fonts");
        let all = [
            "segoeui.ttf",
            "segoeuib.ttf",
            "segoeuil.ttf",
            "segoeuisl.ttf",
            "seguisb.ttf",
            "seguibl.ttf",
            "seguibli.ttf",
            "SegoeIcons.ttf",
            "seguiemj.ttf",
            "seguisym.ttf",
            "SegUIVar.ttf",
            "segoepr.ttf",
            "CascadiaMono.ttf",
            "consola.ttf",
            "consolaz.ttf",
            "georgia.ttf",
            "georgiai.ttf",
            "arial.ttf",
            "msyh.ttc",
            "SEGOEUII.TTF",
            "segoeui.fon",
            "Nunito-Regular.ttf",
        ];
        let got: Vec<String> = windows_core(all.iter().map(|f| dir.join(f)))
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        let want = [
            "segoeui.ttf",
            "segoeuib.ttf",
            "segoeuil.ttf",
            "segoeuisl.ttf",
            "seguisb.ttf",
            "seguibl.ttf",
            "seguibli.ttf",
            "seguiemj.ttf",
            "seguisym.ttf",
            "SegUIVar.ttf",
            "CascadiaMono.ttf",
            "consola.ttf",
            "consolaz.ttf",
            "georgia.ttf",
            "georgiai.ttf",
            "SEGOEUII.TTF",
            "Nunito-Regular.ttf",
        ];
        assert_eq!(got, want);
    }
}
