//! `velt docs` – der Velt-Guide im Terminal: offline und passend zur installierten CLI.
//!
//! Die Kapitel sind bereinigte Kopien von `crates/velt/src/guide/*.md` (ohne versteckte
//! Doctest-Zeilen, Links als docs.rs-URLs), erzeugt von `scripts/build-llms.sh` und hier beim
//! Bauen eingebettet. `velt docs --llms` gibt exakt `website/llms-full.txt` aus.
//!
//! Die Ausgabe ist Englisch wie der Guide selbst; sie richtet sich an Menschen und KI-Agents.
//! Dieselbe Suche steckt hinter dem MCP-Werkzeug `velt_docs` ([`index_text`], [`search_text`],
//! [`chapter_text`]).

use std::io::Write;

/// Ein Kapitel des Guides (Dateiname wie in `crates/velt/src/guide/`).
struct Chapter {
    file: &'static str,
    text: &'static str,
}

macro_rules! chapters {
    ($($file:literal),* $(,)?) => {
        &[$(Chapter { file: $file, text: include_str!(concat!("../guide/", $file)) }),*]
    };
}

/// Reihenfolge = Kapitelnummern. Neue Kapitel hier eintragen (`scripts/build-llms.sh --check` prüft das).
const CHAPTERS: &[Chapter] = chapters![
    "01-quickstart.md",
    "02-mental-model.md",
    "03-layout-and-styling.md",
    "04-components.md",
    "05-widgets-catalog.md",
    "06-state-and-data.md",
    "07-routing-forms-i18n.md",
    "08-theming-and-motion.md",
    "09-text-input-and-accessibility.md",
    "10-testing-and-headless.md",
    "11-cli.md",
    "12-packaging-and-updates.md",
    "13-recipes.md",
    "14-troubleshooting.md",
    "15-api-index.md",
    "16-desktop-integration.md",
    "17-images-and-vector.md",
    "18-multiple-windows.md",
];

/// Kopf von `llms-full.txt` (Einleitung + Kapitelliste), ebenfalls vom Skript erzeugt.
const HEADER: &str = include_str!("../guide/llms-header.txt");

const ONLINE: &str = "https://docs.rs/velt/latest/velt/guide/index.html";
const LLMS_FULL_URL: &str = "https://velt.edgarkessler.de/llms-full.txt";

impl Chapter {
    fn number(&self) -> usize {
        self.file.get(..2).and_then(|n| n.parse().ok()).unwrap_or(0)
    }

    /// `03-layout-and-styling.md` → `layout-and-styling`
    fn slug(&self) -> &'static str {
        let stem = self.file.strip_suffix(".md").unwrap_or(self.file);
        stem.get(3..).unwrap_or(stem)
    }

    fn title(&self) -> &'static str {
        self.text.lines().next().and_then(|l| l.strip_prefix("# ")).unwrap_or(self.file)
    }

    fn summary(&self) -> &'static str {
        self.text.lines().nth(2).and_then(|l| l.strip_prefix("> ")).unwrap_or("")
    }
}

/// Einstieg aus `main.rs`: `velt docs [kapitel] | --search <begriffe> | --llms | --quick [thema]`.
pub fn cmd_docs(args: &[String]) -> Result<(), String> {
    let Some(first) = args.first() else {
        emit(&index_text(Via::Cli));
        return Ok(());
    };
    match first.as_str() {
        "--list" => emit(&index_text(Via::Cli)),
        "--llms" | "--all" => emit(&llms_full()),
        "--search" | "-s" => {
            let query = args[1..].join(" ");
            if query.trim().is_empty() {
                return Err("Bitte Suchbegriffe angeben, z. B. `velt docs --search \"modal form\"`".into());
            }
            emit(&search_text(&query, Via::Cli));
        }
        // Die alten, kurzen Spickzettel (deutsch) bleiben erreichbar.
        "--quick" => return crate::registry::cmd_docs_quick(&args[1..]),
        flag if flag.starts_with('-') => {
            return Err(format!(
                "Unbekannte Option '{flag}' für `velt docs` (erlaubt: --search <begriffe>, --llms, --quick [thema], --list)"
            ));
        }
        _ => {
            let query = args.join(" ");
            match chapter_text(&query) {
                Some(text) => emit(text),
                None => emit(&format!(
                    "No chapter named \"{}\" – best matching sections:\n\n{}",
                    query.trim(),
                    search_text(&query, Via::Cli)
                )),
            }
        }
    }
    Ok(())
}

/// Hilfe für `velt docs --help`.
pub fn print_help() {
    println!(
        r#"velt docs – der Velt-Guide offline, passend zu dieser CLI-Version (Inhalt auf Englisch)

AUFRUF:
  velt docs                       Kapitel auflisten
  velt docs <nummer|name>         ein Kapitel ausgeben, z. B. `velt docs 13` oder `velt docs recipes`
  velt docs --search <begriffe>   die passendsten Abschnitte, z. B. `velt docs --search "modal form"`
  velt docs --llms                der ganze Guide als eine Markdown-Datei (= llms-full.txt)
  velt docs --quick [thema]       kurze Spickzettel (deutsch): layout, theme, chart, modal, updater, cloud, ai

Wörter, die kein Kapitelname sind, werden gesucht. KI-Agents mit `velt mcp` nutzen dieselbe
Suche über das Werkzeug velt_docs. Online: {ONLINE}"#
    );
}

/// Schreibt auf stdout; ein geschlossenes Rohr (`velt docs --llms | head`) ist kein Fehler.
fn emit(s: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(s.as_bytes()).and_then(|()| out.flush());
}

/// Genau der Inhalt von `website/llms-full.txt`.
fn llms_full() -> String {
    let mut s = String::from(HEADER);
    for ch in CHAPTERS {
        s.push_str("\n---\n\n");
        s.push_str(ch.text);
    }
    s
}

/// Wer liest: das Terminal (`velt docs recipes`) oder ein KI-Agent über MCP (`velt_docs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Via {
    Cli,
    Mcp,
}

impl Via {
    /// So liest man auf diesem Weg ein Kapitel (`slug` = Name oder `<number|name>`).
    fn read(self, slug: &str) -> String {
        match self {
            Via::Cli => format!("velt docs {slug}"),
            Via::Mcp => format!("velt_docs {{\"chapter\": \"{slug}\"}}"),
        }
    }
}

/// Kapitelliste mit Zusammenfassungen und dem Hinweis, wie man weiterliest.
pub fn index_text(via: Via) -> String {
    let mut s = format!("Velt guide – {} chapters. Read one with `{}`.\n\n", CHAPTERS.len(), via.read("<number|name>"));
    for ch in CHAPTERS {
        s.push_str(&format!("  {:>2}  {:<30} {}\n", ch.number(), ch.slug(), shorten(ch.summary(), 96)));
    }
    match via {
        Via::Cli => s.push_str(&format!(
            "\nSearch:        velt docs --search \"modal form\"\
             \nEverything:    velt docs --llms   (one Markdown file, same as {LLMS_FULL_URL})\
             \nCheat sheets:  velt docs --quick [layout|theme|chart|modal|updater|cloud|ai]\
             \nOnline:        {ONLINE}\n"
        )),
        Via::Mcp => s.push_str(&format!(
            "\nSearch:        velt_docs {{\"query\": \"modal form\"}}\
             \nEverything:    {LLMS_FULL_URL} (or `velt docs --llms` in a shell)\
             \nOnline:        {ONLINE}\n"
        )),
    }
    s
}

/// Ein ganzes Kapitel per Nummer, Name oder eindeutigem Namensanfang.
pub fn chapter_text(query: &str) -> Option<&'static str> {
    find_chapter(query).map(|c| c.text)
}

fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

/// Kapitel per Nummer (`3`, `03`), Name (`layout-and-styling`, `layout_and_styling`, Titel) oder
/// eindeutigem Anfang (`layout`).
fn find_chapter(query: &str) -> Option<&'static Chapter> {
    let q = query.trim().to_lowercase().replace(['_', ' '], "-");
    if q.is_empty() {
        return None;
    }
    if let Ok(n) = q.parse::<usize>() {
        return CHAPTERS.iter().find(|c| c.number() == n);
    }
    let stem = |c: &Chapter| c.file.strip_suffix(".md").unwrap_or(c.file);
    let title = |c: &Chapter| c.title().to_lowercase().replace([' ', ','], "-").replace("--", "-");
    if let Some(c) = CHAPTERS.iter().find(|c| c.slug() == q || stem(c) == q || title(c) == q) {
        return Some(c);
    }
    let mut prefixed = CHAPTERS.iter().filter(|c| c.slug().starts_with(&q));
    match (prefixed.next(), prefixed.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    }
}

// ------------------------------------------------------------------ Suche

/// Ein Abschnitt (`##` bzw. `###`) eines Kapitels, mit Überschrift-Pfad.
struct Section {
    chapter: &'static Chapter,
    path: String,
    text: String,
}

fn sections() -> Vec<Section> {
    let mut out = Vec::new();
    for ch in CHAPTERS {
        let title = ch.title();
        let mut h2: Option<&str> = None;
        let mut path = title.to_string();
        let mut buf = String::new();
        let mut in_code = false;
        for line in ch.text.lines() {
            if line.starts_with("```") {
                in_code = !in_code;
            }
            let heading = if in_code {
                None
            } else if let Some(h) = line.strip_prefix("## ") {
                Some((2, h))
            } else {
                line.strip_prefix("### ").map(|h| (3, h))
            };
            if let Some((level, h)) = heading {
                flush_section(&mut out, ch, &path, &mut buf);
                if level == 2 {
                    h2 = Some(h);
                    path = format!("{title} › {h}");
                } else {
                    path = match h2 {
                        Some(parent) => format!("{title} › {parent} › {h}"),
                        None => format!("{title} › {h}"),
                    };
                }
            }
            buf.push_str(line);
            buf.push('\n');
        }
        flush_section(&mut out, ch, &path, &mut buf);
    }
    out
}

fn flush_section(out: &mut Vec<Section>, chapter: &'static Chapter, path: &str, buf: &mut String) {
    let text = std::mem::take(buf);
    if !text.trim().is_empty() {
        out.push(Section { chapter, path: path.to_string(), text });
    }
}

/// Suchbegriffe: klein geschrieben, an Leer- und Satzzeichen getrennt (`on_click`, `dump-tree`
/// bleiben ganz), Plural-`s` ab vier Buchstaben weg (Teilstring-Suche findet beide Formen).
fn terms(query: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in query.to_lowercase().split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-')) {
        let t = raw.trim_matches('-');
        if t.chars().count() < 2 {
            continue;
        }
        let t = match t.strip_suffix('s') {
            Some(stem) if stem.chars().count() >= 3 => stem,
            _ => t,
        };
        if !out.iter().any(|o| o == t) {
            out.push(t.to_string());
        }
    }
    out
}

/// Bewertung: (Anzahl getroffener Begriffe, Punkte). Treffer in Überschriften zählen viel,
/// im Text gedeckelt, damit lange Abschnitte nicht alles überstimmen.
fn score(section: &Section, terms: &[String], phrase: &str) -> (usize, usize) {
    let heading = section.path.to_lowercase();
    let body = section.text.to_lowercase();
    let (mut matched, mut points) = (0, 0);
    for t in terms {
        let h = heading.matches(t.as_str()).count();
        let b = body.matches(t.as_str()).count();
        if h + b > 0 {
            matched += 1;
            points += h * 12 + b.min(12) + 3;
        }
    }
    if terms.len() > 1 && body.contains(phrase) {
        points += 10;
    }
    (matched, points)
}

fn search(query: &str) -> Vec<Section> {
    let terms = terms(query);
    if terms.is_empty() {
        return Vec::new();
    }
    let phrase = query.trim().to_lowercase();
    let mut hits: Vec<((usize, usize), Section)> = sections()
        .into_iter()
        .map(|s| (score(&s, &terms, &phrase), s))
        .filter(|((matched, _), _)| *matched > 0)
        .collect();
    // Stabil sortiert: bei Gleichstand gewinnt die frühere Stelle im Guide.
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    hits.into_iter().map(|(_, s)| s).collect()
}

const SHOW_FULL: usize = 3;
const SHOW_MORE: usize = 6;

/// Die besten Abschnitte ganz, die nächsten als Verweis (`velt docs --search`, MCP `velt_docs`).
pub fn search_text(query: &str, via: Via) -> String {
    let hits = search(query);
    if hits.is_empty() {
        let list = match via {
            Via::Cli => "velt docs",
            Via::Mcp => "velt_docs {}",
        };
        return format!("Nothing found for \"{}\". List the chapters with `{list}`.\n", query.trim());
    }
    let mut s = String::new();
    for sec in hits.iter().take(SHOW_FULL) {
        s.push_str(&format!(
            "──── {:02} · {}   ({})\n\n",
            sec.chapter.number(),
            sec.path,
            via.read(sec.chapter.slug())
        ));
        s.push_str(sec.text.trim_end());
        s.push_str("\n\n");
    }
    let more: Vec<&Section> = hits.iter().skip(SHOW_FULL).take(SHOW_MORE).collect();
    if !more.is_empty() {
        s.push_str("More matches:\n");
        for sec in more {
            s.push_str(&format!("  {:02} · {}   ({})\n", sec.chapter.number(), sec.path, via.read(sec.chapter.slug())));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_are_numbered_and_complete() {
        for (i, ch) in CHAPTERS.iter().enumerate() {
            // Lückenlos 1, 2, 3 … – `velt docs 7` und die Kapitelliste in llms-full.txt zählen so.
            assert_eq!(ch.number(), i + 1, "{}: Kapitelnummer passt nicht zur Position", ch.file);
            assert!(!ch.title().is_empty() && ch.title() != ch.file, "{}: Titelzeile fehlt", ch.file);
            assert!(!ch.summary().is_empty(), "{}: Zusammenfassung fehlt", ch.file);
            assert!(ch.text.ends_with('\n'), "{}", ch.file);
        }
    }

    #[test]
    fn chapters_resolve_by_number_name_and_prefix() {
        assert_eq!(find_chapter("13").map(|c| c.slug()), Some("recipes"));
        assert_eq!(find_chapter("03").map(|c| c.slug()), Some("layout-and-styling"));
        assert_eq!(find_chapter("recipes").map(|c| c.slug()), Some("recipes"));
        assert_eq!(find_chapter("layout_and_styling").map(|c| c.slug()), Some("layout-and-styling"));
        assert_eq!(find_chapter("layout").map(|c| c.slug()), Some("layout-and-styling"));
        assert_eq!(find_chapter("Testing and headless").map(|c| c.slug()), Some("testing-and-headless"));
        assert_eq!(find_chapter("api").map(|c| c.slug()), Some("api-index"));
        assert!(find_chapter("toast").is_none());
        assert!(find_chapter("99").is_none());
    }

    #[test]
    fn search_finds_the_right_sections() {
        let top = |q: &str| search(q).into_iter().take(SHOW_FULL).map(|s| s.path).collect::<Vec<_>>();
        assert!(top("button click").iter().any(|p| p.contains("Buttons")), "{:?}", top("button click"));
        assert!(top("command palette").iter().any(|p| p.contains("Command palette")), "{:?}", top("command palette"));
        assert!(top("dump-tree").iter().any(|p| p.contains("Testing and headless")), "{:?}", top("dump-tree"));
        assert!(search("zzzz-nothing").is_empty());
    }

    #[test]
    fn headings_inside_code_blocks_are_not_sections() {
        // "# tests/smoke.txt" steht in einem Codeblock und darf keinen Abschnitt beginnen.
        assert!(sections().iter().all(|s| !s.path.contains("smoke.txt")));
    }

    #[test]
    fn llms_full_is_header_plus_chapters() {
        let full = llms_full();
        assert!(full.starts_with(HEADER));
        // Ohne Zeilenende am Schluss: auf Windows-Checkouts mit autocrlf steht dort "\r\n".
        assert!(full.contains("\n---\n\n# Quickstart"));
        assert!(CHAPTERS.last().is_some_and(|c| full.ends_with(c.text)));
        assert!(!full.contains("crate::guide"), "Intra-Doc-Links müssen bereinigt sein");
    }

    #[test]
    fn texts_for_terminal_and_mcp() {
        let cli = index_text(Via::Cli);
        assert!(cli.contains("velt docs --search") && cli.contains("recipes"), "{cli}");
        let mcp = index_text(Via::Mcp);
        assert!(mcp.contains("velt_docs {\"query\"") && !mcp.contains("velt docs --quick"), "{mcp}");
        let hit = search_text("modal form", Via::Mcp);
        assert!(hit.contains("velt_docs {\"chapter\": \"") && hit.contains("```"), "{hit}");
        assert!(search_text("zzzz-nothing", Via::Mcp).starts_with("Nothing found"));
        assert!(chapter_text("recipes").is_some_and(|t| t.starts_with("# Recipes")));
        assert!(chapter_text("gibt-es-nicht").is_none());
    }

    /// Der Schnellstart nennt die MSRV aus `rust-version` (cosmic-text braucht sie).
    #[test]
    fn quickstart_names_the_msrv() {
        let msrv = env!("CARGO_PKG_RUST_VERSION");
        assert!(CHAPTERS[0].text.contains(&format!("Rust {msrv} or newer")), "Kapitel 01 nennt nicht Rust {msrv}");
    }

    #[test]
    fn terms_split_and_stem() {
        assert_eq!(terms("Buttons, on_click!"), ["button", "on_click"]);
        assert_eq!(terms("--dump-tree a"), ["dump-tree"]);
    }
}
