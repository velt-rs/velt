//! GitHub Releases für `velt publish` – über die REST-API mit `curl` (auf macOS, Linux und
//! Windows 10+ vorhanden, in GitHub Actions sowieso), Token aus `GITHUB_TOKEN`/`GH_TOKEN` oder
//! `gh auth token`. Daneben [`Mirror`]: derselbe Ablauf in einem lokalen Ordner mit dem Aufbau
//! von GitHub (`releases/download/<tag>/<datei>`, `releases/latest/download/<datei>`) – für Tests
//! und Proben ohne Netz (`velt publish --mirror <ordner>`).
//!
//! Hier steht nur die Übertragung; was hochgeladen wird, entscheidet `publish.rs`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// Ein Release (auch Entwurf).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub id: u64,
    pub tag: String,
    pub draft: bool,
    pub prerelease: bool,
    pub body: String,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }
}

/// Eine Datei eines Releases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub id: u64,
    pub name: String,
    pub size: u64,
}

/// Wohin `velt publish` veröffentlicht: GitHub oder der lokale [`Mirror`].
pub trait Host {
    /// Für Meldungen, z. B. `acme/notes`.
    fn label(&self) -> String;
    /// Basis der Download-URLs eines Tags (`https://github.com/o/r/releases/download/v1.1.0`).
    fn download_base(&self, tag: &str) -> String;
    /// Releases, neueste zuerst; Entwürfe nur mit Token.
    fn releases(&self) -> Result<Vec<Release>, String>;
    /// Neuer Entwurf für `tag`.
    fn create_release(&self, tag: &str, name: &str, body: &str, prerelease: bool) -> Result<Release, String>;
    fn upload(&self, rel: &Release, name: &str, file: &Path) -> Result<(), String>;
    fn delete_asset(&self, rel: &Release, asset: &Asset) -> Result<(), String>;
    fn download(&self, rel: &Release, asset: &Asset) -> Result<Vec<u8>, String>;
    /// Entwurf veröffentlichen (danach „latest“, außer Vorabversion).
    fn publish(&self, rel: &Release) -> Result<(), String>;
    /// Beliebige Datei laden (alte Dateien der Vorversion für die Patches).
    fn fetch(&self, url: &str) -> Result<Vec<u8>, String>;
}

// ====================================================================== GitHub über curl

pub struct GitHub {
    pub owner: String,
    pub repo: String,
    token: Option<String>,
    api: String,
    uploads: String,
}

impl GitHub {
    /// `token`: zum Hochladen Pflicht; ohne geht nur Lesen öffentlicher Releases.
    pub fn new(owner: &str, repo: &str, token: Option<String>) -> GitHub {
        // GitHub Enterprise oder ein Stellvertreter: `VELT_GITHUB_API`, `VELT_GITHUB_UPLOADS`.
        let api = std::env::var("VELT_GITHUB_API").unwrap_or_else(|_| "https://api.github.com".into());
        let uploads = std::env::var("VELT_GITHUB_UPLOADS").unwrap_or_else(|_| "https://uploads.github.com".into());
        GitHub { owner: owner.into(), repo: repo.into(), token, api, uploads }
    }

    fn repo_path(&self) -> String {
        format!("/repos/{}/{}", self.owner, self.repo)
    }

    /// Ein API-Aufruf; liefert (Status, Antwort). `body`: JSON oder Datei (Upload).
    fn call(&self, method: &str, url: &str, body: Option<Body>) -> Result<(u16, Vec<u8>), String> {
        let accept = match body {
            Some(Body::Download) => "application/octet-stream",
            _ => "application/vnd.github+json",
        };
        let mut headers = vec![format!("Accept: {accept}"), "X-GitHub-Api-Version: 2022-11-28".to_string()];
        if let Some(t) = &self.token {
            headers.push(format!("Authorization: Bearer {t}"));
        }
        let (data, retry) = match &body {
            Some(Body::Json(v)) => {
                headers.push("Content-Type: application/json".into());
                (Some(Data::Bytes(v.to_string().into_bytes())), false)
            }
            Some(Body::File(p)) => {
                headers.push("Content-Type: application/octet-stream".into());
                (Some(Data::File(p.to_path_buf())), false)
            }
            Some(Body::Download) | None => (None, method == "GET"),
        };
        curl(method, url, &headers, data, retry)
    }

    fn json(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let url = format!("{}{path}", self.api);
        let (status, out) = self.call(method, &url, body.map(Body::Json))?;
        if !(200..300).contains(&status) {
            return Err(api_error(method, path, status, &out));
        }
        if out.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&out).map_err(|e| format!("GitHub {method} {path}: Antwort unlesbar ({e})"))
    }
}

enum Body {
    Json(Value),
    File(PathBuf),
    Download,
}

fn api_error(method: &str, path: &str, status: u16, out: &[u8]) -> String {
    let msg = serde_json::from_slice::<Value>(out)
        .ok()
        .and_then(|v| v["message"].as_str().map(String::from))
        .unwrap_or_else(|| String::from_utf8_lossy(out).chars().take(200).collect());
    let hint = match status {
        401 => " – Token ungültig (GITHUB_TOKEN / GH_TOKEN)",
        403 | 404 => {
            " – kein Zugriff: Token braucht Schreibrecht auf Inhalte (Actions: `permissions: contents: write`)"
        }
        _ => "",
    };
    format!("GitHub {method} {path}: HTTP {status} {msg}{hint}")
}

fn parse_release(v: &Value) -> Release {
    Release {
        id: v["id"].as_u64().unwrap_or(0),
        tag: v["tag_name"].as_str().unwrap_or_default().to_string(),
        draft: v["draft"].as_bool().unwrap_or(false),
        prerelease: v["prerelease"].as_bool().unwrap_or(false),
        body: v["body"].as_str().unwrap_or_default().to_string(),
        assets: v["assets"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|x| Asset {
                        id: x["id"].as_u64().unwrap_or(0),
                        name: x["name"].as_str().unwrap_or_default().to_string(),
                        size: x["size"].as_u64().unwrap_or(0),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

impl Host for GitHub {
    fn label(&self) -> String {
        format!("github.com/{}/{}", self.owner, self.repo)
    }

    fn download_base(&self, tag: &str) -> String {
        format!("https://github.com/{}/{}/releases/download/{tag}", self.owner, self.repo)
    }

    fn releases(&self) -> Result<Vec<Release>, String> {
        let v = self.json("GET", &format!("{}/releases?per_page=100", self.repo_path()), None)?;
        Ok(v.as_array().map(|a| a.iter().map(parse_release).collect()).unwrap_or_default())
    }

    fn create_release(&self, tag: &str, name: &str, body: &str, prerelease: bool) -> Result<Release, String> {
        let req = json!({ "tag_name": tag, "name": name, "body": body, "draft": true, "prerelease": prerelease });
        Ok(parse_release(&self.json("POST", &format!("{}/releases", self.repo_path()), Some(req))?))
    }

    fn upload(&self, rel: &Release, name: &str, file: &Path) -> Result<(), String> {
        let url = format!("{}{}/releases/{}/assets?name={name}", self.uploads, self.repo_path(), rel.id);
        let (status, out) = self.call("POST", &url, Some(Body::File(file.to_path_buf())))?;
        if !(200..300).contains(&status) {
            return Err(api_error("POST", &format!("…/assets?name={name}"), status, &out));
        }
        Ok(())
    }

    fn delete_asset(&self, _rel: &Release, asset: &Asset) -> Result<(), String> {
        self.json("DELETE", &format!("{}/releases/assets/{}", self.repo_path(), asset.id), None).map(|_| ())
    }

    fn download(&self, _rel: &Release, asset: &Asset) -> Result<Vec<u8>, String> {
        let path = format!("{}/releases/assets/{}", self.repo_path(), asset.id);
        let (status, out) = self.call("GET", &format!("{}{path}", self.api), Some(Body::Download))?;
        if !(200..300).contains(&status) {
            return Err(api_error("GET", &path, status, &out));
        }
        Ok(out)
    }

    fn publish(&self, rel: &Release) -> Result<(), String> {
        self.json("PATCH", &format!("{}/releases/{}", self.repo_path(), rel.id), Some(json!({ "draft": false })))
            .map(|_| ())
    }

    fn fetch(&self, url: &str) -> Result<Vec<u8>, String> {
        http_get(url)?.ok_or_else(|| format!("{url}: nicht gefunden (404)"))
    }
}

/// Token für die API: `GITHUB_TOKEN`, `GH_TOKEN`, sonst `gh auth token` (GitHub CLI).
pub fn token() -> Option<String> {
    for k in ["GITHUB_TOKEN", "GH_TOKEN"] {
        if let Ok(t) = std::env::var(k)
            && !t.trim().is_empty()
        {
            return Some(t.trim().to_string());
        }
    }
    let out = Command::new("gh").args(["auth", "token"]).stderr(Stdio::null()).output().ok()?;
    let t = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !t.is_empty()).then_some(t)
}

// ====================================================================== curl

enum Data {
    Bytes(Vec<u8>),
    File(PathBuf),
}

/// Text für eine curl-Konfigurationsdatei (`-K`): in Anführungszeichen, `\` und `"` maskiert.
fn curl_quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Ein Aufruf mit `curl`. Header (auch das Token) gehen über die Standardeingabe als
/// Konfiguration, nicht über die Kommandozeile – dort sähe sie jeder Prozess.
fn curl(
    method: &str,
    url: &str,
    headers: &[String],
    data: Option<Data>,
    retry: bool,
) -> Result<(u16, Vec<u8>), String> {
    let tmp = std::env::temp_dir().join(format!(
        "velt-curl-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
    ));
    let body_file = tmp.with_extension("body");
    let out_file = tmp.with_extension("out");
    let mut cfg = String::new();
    cfg.push_str(&format!("url = {}\n", curl_quote(url)));
    cfg.push_str(&format!("request = {}\n", curl_quote(method)));
    for h in headers {
        cfg.push_str(&format!("header = {}\n", curl_quote(h)));
    }
    match &data {
        Some(Data::Bytes(b)) => {
            fs::write(&body_file, b).map_err(|e| format!("{}: {e}", body_file.display()))?;
            cfg.push_str(&format!("data-binary = {}\n", curl_quote(&format!("@{}", body_file.display()))));
        }
        Some(Data::File(p)) => {
            cfg.push_str(&format!("data-binary = {}\n", curl_quote(&format!("@{}", p.display()))));
        }
        None => {}
    }
    cfg.push_str(&format!("output = {}\n", curl_quote(&out_file.display().to_string())));
    cfg.push_str("write-out = \"%{http_code}\"\nlocation\nsilent\nshow-error\nconnect-timeout = 30\n");
    if retry {
        cfg.push_str("retry = 3\n");
    }
    let run = || -> Result<(u16, Vec<u8>), String> {
        let mut child = Command::new("curl")
            .args(["-K", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("curl nicht gefunden ({e}) – curl installieren"))?;
        child.stdin.take().expect("stdin").write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
        let res = child.wait_with_output().map_err(|e| format!("curl: {e}"))?;
        let code: u16 = String::from_utf8_lossy(&res.stdout).trim().parse().unwrap_or(0);
        if !res.status.success() || code == 0 {
            return Err(format!("{url}: {}", String::from_utf8_lossy(&res.stderr).trim()));
        }
        Ok((code, fs::read(&out_file).unwrap_or_default()))
    };
    let res = run();
    let _ = fs::remove_file(&body_file);
    let _ = fs::remove_file(&out_file);
    res
}

/// GET ohne Anmeldung: `https://`, `http://` (curl) oder `file://`. `Ok(None)` bei 404 bzw.
/// fehlender Datei – „gibt es (noch) nicht“ ist kein Fehler.
pub fn http_get(url: &str) -> Result<Option<Vec<u8>>, String> {
    if let Some(path) = file_url_path(url) {
        return match fs::read(&path) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", path.display())),
        };
    }
    let (status, body) = curl("GET", url, &[], None, true)?;
    match status {
        200..=299 => Ok(Some(body)),
        404 => Ok(None),
        s => Err(format!("{url}: HTTP {s}")),
    }
}

/// `file:///pfad/a%20b` → `/pfad/a b` (Windows: `file:///C:/x` → `C:/x`); `None` für andere Schemata.
pub fn file_url_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let rest = match rest.as_bytes() {
        [b'/', d, b':', ..] if cfg!(windows) && d.is_ascii_alphabetic() => &rest[1..],
        _ => rest,
    };
    let mut out = Vec::with_capacity(rest.len());
    let b = rest.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz"), 16)
        {
            out.push(v);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    Some(PathBuf::from(String::from_utf8_lossy(&out).into_owned()))
}

/// Pfad → `file://`-URL (ohne Prozent-Kodierung; Windows: `file:///C:/…`). Das Präfix `\\?\`,
/// das `fs::canonicalize` unter Windows voranstellt, fällt weg – es gehört in keine URL.
pub fn path_to_file_url(p: &Path) -> String {
    let s = p.to_string_lossy();
    let s = if let Some(unc) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else {
        s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
    };
    let s = s.replace('\\', "/");
    if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
}

// ====================================================================== lokaler Spiegel

/// Ein Ordner, aufgebaut wie GitHub Releases: `releases/download/<tag>/<datei>`, und
/// `releases/latest/download/` mit den Dateien des neuesten veröffentlichten Releases (bei GitHub
/// eine Weiterleitung). Entwürfe und Notizen stehen in `.velt-releases/<tag>.json`.
pub struct Mirror {
    pub root: PathBuf,
}

impl Mirror {
    pub fn new(root: &Path) -> Result<Mirror, String> {
        fs::create_dir_all(root).map_err(|e| format!("{}: {e}", root.display()))?;
        let root = fs::canonicalize(root).map_err(|e| format!("{}: {e}", root.display()))?;
        Ok(Mirror { root })
    }

    fn dir(&self, tag: &str) -> PathBuf {
        self.root.join("releases/download").join(tag)
    }

    fn info_path(&self, tag: &str) -> PathBuf {
        self.root.join(".velt-releases").join(format!("{tag}.json"))
    }

    fn write_info(&self, r: &Release) -> Result<(), String> {
        let p = self.info_path(&r.tag);
        fs::create_dir_all(p.parent().expect("Elternordner")).map_err(|e| e.to_string())?;
        let v = json!({ "id": r.id, "tag": r.tag, "draft": r.draft, "prerelease": r.prerelease, "body": r.body });
        fs::write(&p, v.to_string()).map_err(|e| format!("{}: {e}", p.display()))
    }

    fn read(&self, tag: &str) -> Option<Release> {
        let v: Value = serde_json::from_slice(&fs::read(self.info_path(tag)).ok()?).ok()?;
        let mut assets: Vec<Asset> = fs::read_dir(self.dir(tag))
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| {
                        let name = e.file_name().into_string().ok()?;
                        Some(Asset { id: 0, size: e.metadata().ok()?.len(), name })
                    })
                    .collect()
            })
            .unwrap_or_default();
        assets.sort_by(|a, b| a.name.cmp(&b.name));
        Some(Release {
            id: v["id"].as_u64().unwrap_or(0),
            tag: tag.to_string(),
            draft: v["draft"].as_bool().unwrap_or(true),
            prerelease: v["prerelease"].as_bool().unwrap_or(false),
            body: v["body"].as_str().unwrap_or_default().to_string(),
            assets,
        })
    }

    /// `releases/latest/download/` = Kopie des neuesten veröffentlichten, nicht vorläufigen Releases.
    fn refresh_latest(&self) -> Result<(), String> {
        let rels = self.releases()?;
        let latest = rels
            .iter()
            .filter(|r| !r.draft && !r.prerelease)
            .max_by(|a, b| velt_update::compare_versions(a.tag.trim_start_matches('v'), b.tag.trim_start_matches('v')));
        let dst = self.root.join("releases/latest/download");
        let _ = fs::remove_dir_all(&dst);
        if let Some(r) = latest {
            fs::create_dir_all(&dst).map_err(|e| e.to_string())?;
            for a in &r.assets {
                fs::copy(self.dir(&r.tag).join(&a.name), dst.join(&a.name)).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}

impl Host for Mirror {
    fn label(&self) -> String {
        format!("Spiegel {}", self.root.display())
    }

    fn download_base(&self, tag: &str) -> String {
        path_to_file_url(&self.dir(tag))
    }

    fn releases(&self) -> Result<Vec<Release>, String> {
        let mut out: Vec<Release> = fs::read_dir(self.root.join(".velt-releases"))
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| e.file_name().into_string().ok())
                    .filter_map(|n| n.strip_suffix(".json").map(String::from))
                    .filter_map(|tag| self.read(&tag))
                    .collect()
            })
            .unwrap_or_default();
        out.sort_by_key(|r| std::cmp::Reverse(r.id));
        Ok(out)
    }

    fn create_release(&self, tag: &str, _name: &str, body: &str, prerelease: bool) -> Result<Release, String> {
        let id = self.releases()?.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        let r = Release { id, tag: tag.into(), draft: true, prerelease, body: body.into(), assets: Vec::new() };
        fs::create_dir_all(self.dir(tag)).map_err(|e| e.to_string())?;
        self.write_info(&r)?;
        Ok(r)
    }

    fn upload(&self, rel: &Release, name: &str, file: &Path) -> Result<(), String> {
        let dst = self.dir(&rel.tag).join(name);
        if dst.exists() {
            return Err(format!("{name} gibt es in {} schon (erst löschen)", rel.tag));
        }
        fs::copy(file, &dst).map(|_| ()).map_err(|e| format!("{}: {e}", dst.display()))?;
        if !rel.draft { self.refresh_latest() } else { Ok(()) }
    }

    fn delete_asset(&self, rel: &Release, asset: &Asset) -> Result<(), String> {
        fs::remove_file(self.dir(&rel.tag).join(&asset.name)).map_err(|e| e.to_string())
    }

    fn download(&self, rel: &Release, asset: &Asset) -> Result<Vec<u8>, String> {
        fs::read(self.dir(&rel.tag).join(&asset.name)).map_err(|e| e.to_string())
    }

    fn publish(&self, rel: &Release) -> Result<(), String> {
        let mut r = self.read(&rel.tag).ok_or_else(|| format!("Release {} fehlt", rel.tag))?;
        r.draft = false;
        self.write_info(&r)?;
        self.refresh_latest()
    }

    fn fetch(&self, url: &str) -> Result<Vec<u8>, String> {
        http_get(url)?.ok_or_else(|| format!("{url}: nicht gefunden"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_without_the_windows_verbatim_prefix() {
        assert_eq!(path_to_file_url(Path::new("/tmp/a b/m.json")), "file:///tmp/a b/m.json");
        assert_eq!(path_to_file_url(Path::new(r"C:\Temp\m.json")), "file:///C:/Temp/m.json");
        assert_eq!(path_to_file_url(Path::new(r"\\?\C:\Temp\m.json")), "file:///C:/Temp/m.json");
        assert_eq!(path_to_file_url(Path::new(r"\\?\UNC\srv\share\m.json")), "file:////srv/share/m.json");
    }

    #[test]
    fn curl_config_quoting() {
        assert_eq!(curl_quote(r#"C:\Temp\a "b""#), r#""C:\\Temp\\a \"b\"""#);
    }

    #[test]
    fn file_urls() {
        let p = std::env::temp_dir().join("velt gh test");
        let url = path_to_file_url(&p);
        assert!(url.starts_with("file:///"), "{url}");
        assert_eq!(file_url_path(&url).unwrap(), PathBuf::from(p.to_string_lossy().replace('\\', "/")));
        assert_eq!(file_url_path("file:///tmp/a%20b").unwrap(), PathBuf::from("/tmp/a b"));
        assert_eq!(file_url_path("https://x"), None);
        assert_eq!(http_get(&path_to_file_url(&p.join("fehlt"))).unwrap(), None);
    }

    #[test]
    fn github_release_json() {
        let v = json!({ "id": 7, "tag_name": "v1.1.0", "draft": true, "prerelease": false, "body": "Neu",
            "assets": [ { "id": 9, "name": "manifest.json", "size": 120 } ] });
        let r = parse_release(&v);
        assert_eq!((r.id, r.tag.as_str(), r.draft, r.body.as_str()), (7, "v1.1.0", true, "Neu"));
        assert_eq!(r.asset("manifest.json").map(|a| (a.id, a.size)), Some((9, 120)));
        let gh = GitHub::new("acme", "notes", None);
        assert_eq!(gh.download_base("v1.1.0"), "https://github.com/acme/notes/releases/download/v1.1.0");
        let e = api_error("POST", "/repos/acme/notes/releases", 403, br#"{"message":"Resource not accessible"}"#);
        assert!(e.contains("403") && e.contains("Resource not accessible") && e.contains("contents: write"), "{e}");
    }

    #[test]
    fn mirror_behaves_like_github_latest() {
        let root = std::env::temp_dir().join(format!("velt-mirror-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let m = Mirror::new(&root).unwrap();
        let f = root.join("x.txt");
        fs::write(&f, "eins").unwrap();
        let r1 = m.create_release("v1.0.0", "X 1.0.0", "", false).unwrap();
        m.upload(&r1, "manifest.json", &f).unwrap();
        assert!(!m.root.join("releases/latest/download/manifest.json").exists(), "Entwurf ist nicht latest");
        m.publish(&r1).unwrap();
        assert_eq!(fs::read_to_string(m.root.join("releases/latest/download/manifest.json")).unwrap(), "eins");
        // Ein neuerer Entwurf ändert latest nicht; veröffentlicht schon.
        fs::write(&f, "zwei").unwrap();
        let r2 = m.create_release("v1.1.0", "X 1.1.0", "", false).unwrap();
        m.upload(&r2, "manifest.json", &f).unwrap();
        assert_eq!(fs::read_to_string(m.root.join("releases/latest/download/manifest.json")).unwrap(), "eins");
        m.publish(&r2).unwrap();
        assert_eq!(fs::read_to_string(m.root.join("releases/latest/download/manifest.json")).unwrap(), "zwei");
        let rels = m.releases().unwrap();
        assert_eq!(rels.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v1.1.0", "v1.0.0"]);
        assert!(m.upload(&rels[0], "manifest.json", &f).is_err(), "vorhandene Datei erst löschen");
        fs::remove_dir_all(&root).unwrap();
    }
}
