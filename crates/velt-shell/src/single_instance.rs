//! Nur eine Instanz (`App::single_instance(|args| …)`, Feature `single-instance`): Ein zweiter
//! Start reicht seine Argumente an die laufende Instanz weiter, holt deren Fenster nach vorn
//! und beendet sich mit Exit-Code 0, bevor er ein Fenster öffnet.
//!
//! - macOS/Linux: `flock` auf eine Sperrdatei entscheidet, wer zuerst da war; die erste
//!   Instanz lauscht auf einem Unix-Socket im privaten Laufzeitordner des Nutzers
//!   (`$XDG_RUNTIME_DIR`, in Flatpak `$XDG_RUNTIME_DIR/app/<id>`, macOS `$TMPDIR`). Die Sperre
//!   fällt mit dem Prozess, auch nach Absturz.
//! - Windows: ein benannter Mutex (pro Anmeldesitzung) entscheidet; die erste Instanz besitzt
//!   ein unsichtbares Nachrichtenfenster (angelegt erst nach `EventLoop::build`, siehe
//!   [`listen`]), der zweite Start schickt `WM_COPYDATA` und erlaubt ihr vorher
//!   `SetForegroundWindow`.
//!
//! Endet die erste Instanz gerade, während eine zweite startet, versucht die zweite es bis zu drei
//! Sekunden lang erneut und wird dann selbst die erste.
//!
//! Deep Links unter Windows/Linux laufen über denselben Weg: das System startet die App mit
//! der URL als Argument, die neue Instanz reicht sie weiter (`deep_link.rs`).

use std::cell::RefCell;
use std::rc::Rc;

/// Kennung am Anfang jeder Nachricht (Version 1); danach jedes Argument mit `\0` abgeschlossen.
const MAGIC: &[u8] = b"velt-si1\0";
/// Mehr nimmt die laufende Instanz nicht an (Schutz vor Unsinn auf dem Socket).
const MAX_PAYLOAD: usize = 1 << 20;

type ArgsHandler = Rc<dyn Fn(Vec<String>)>;

thread_local! {
    static HANDLER: RefCell<Option<ArgsHandler>> = const { RefCell::new(None) };
}

impl crate::App {
    /// Nur eine Instanz: Ein zweiter Start reicht seine Kommandozeilen-Argumente (ohne
    /// Programmnamen) an diese App weiter und beendet sich sofort. `f` läuft auf dem UI-Thread,
    /// das Fenster kommt vorher automatisch nach vorn.
    ///
    /// ```ignore
    /// App::new(view).single_instance(|args| println!("zweiter Start mit {args:?}")).run();
    /// ```
    pub fn single_instance(mut self, f: impl Fn(Vec<String>) + 'static) -> Self {
        self.desktop.on_second_instance = Some(Rc::new(f));
        self
    }
}

enum Claim {
    /// Diese Instanz ist die erste und nimmt ab jetzt Starts entgegen.
    Primary,
    /// Eine laufende Instanz hat die Argumente bekommen – diese hier endet.
    Forwarded,
    Failed(String),
}

/// Vor dem Fenster: erste Instanz werden oder weiterreichen und beenden.
pub(crate) fn claim(app_id: &str, handler: Option<ArgsHandler>) {
    HANDLER.with(|h| *h.borrow_mut() = handler);
    let args = own_args();
    match imp::claim(app_id, &args) {
        Claim::Primary => {}
        Claim::Forwarded => std::process::exit(0),
        Claim::Failed(e) => eprintln!("velt: Single-Instance nicht verfügbar ({e}) – diese Instanz läuft eigenständig"),
    }
}

/// Argumente dieses Prozesses ohne Programmnamen (ungültiges UTF-8 wird ersetzt, nie Panic).
pub(crate) fn own_args() -> Vec<String> {
    std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect()
}

/// UI-Thread: Fenster nach vorn, Deep Links ausliefern, Handler der App aufrufen.
pub(crate) fn dispatch(args: Vec<String>) {
    crate::desktop::show_window();
    #[cfg(feature = "deep-link")]
    for url in crate::deep_link::urls_in(&args) {
        crate::deep_link::dispatch(url);
    }
    if let Some(f) = HANDLER.with(|h| h.borrow().clone()) {
        crate::desktop::call("Single-Instance-Handler", || f(args));
    }
}

/// Nach `EventLoop::build` auf dem UI-Thread: Windows legt jetzt das Nachrichtenfenster an. Früher
/// geht nicht – winit legt in `EventLoop::new` die DPI-Behandlung des Prozesses fest, und davor
/// darf es kein Fenster geben.
pub(crate) fn listen() {
    imp::listen();
}

/// Beim Beenden (oder vor dem Neustart nach einem Update): Platz für die nächste Instanz machen –
/// Socket bzw. Nachrichtenfenster weg, Sperre frei.
pub(crate) fn release() {
    imp::release();
}

fn encode(args: &[String]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    for a in args {
        out.extend(a.bytes().filter(|&b| b != 0));
        out.push(0);
    }
    out
}

fn decode(bytes: &[u8]) -> Option<Vec<String>> {
    let rest = bytes.strip_prefix(MAGIC)?;
    if rest.is_empty() {
        return Some(Vec::new());
    }
    let rest = rest.strip_suffix(&[0])?;
    Some(rest.split(|&b| b == 0).map(|a| String::from_utf8_lossy(a).into_owned()).collect())
}

// ====================================================================== macOS und Linux

#[cfg(unix)]
mod imp {
    use super::{Claim, MAX_PAYLOAD, decode, encode};
    use crate::desktop::{Event, post};
    use std::fs::{File, OpenOptions, Permissions};
    use std::io::{Read, Write};
    use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt};
    use std::os::unix::io::AsRawFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    static SOCKET: OnceLock<PathBuf> = OnceLock::new();
    static LOCK: OnceLock<File> = OnceLock::new();

    pub(super) fn claim(app_id: &str, args: &[String]) -> Claim {
        match paths(app_id) {
            Ok((lock, sock)) => claim_at(&lock, &sock, args),
            Err(e) => Claim::Failed(e),
        }
    }

    /// Erst die Sperre versuchen, sonst an die laufende Instanz senden – so lange, bis eins
    /// klappt (die erste Instanz kann gerade starten oder gerade enden).
    pub(super) fn claim_at(lock_path: &Path, sock_path: &Path, args: &[String]) -> Claim {
        // O_NOFOLLOW: eine vorbereitete Symlink-Sperre darf nicht auf eine fremde Datei zeigen.
        let lock = match OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(lock_path)
        {
            Ok(f) => f,
            Err(e) => return Claim::Failed(format!("Sperrdatei {}: {e}", lock_path.display())),
        };
        // Sicherstellen, dass es eine reguläre, nur für uns lesbare Datei ist.
        // SAFETY: getuid hat keine Vorbedingungen.
        let uid = unsafe { libc::getuid() };
        let ok_meta = lock.metadata().is_ok_and(|m| m.is_file() && m.uid() == uid);
        if !ok_meta || lock.set_permissions(Permissions::from_mode(0o600)).is_err() {
            return Claim::Failed(format!("Sperrdatei {} ist keine private reguläre Datei", lock_path.display()));
        }
        let payload = encode(args);
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            // SAFETY: gültiger Dateideskriptor, solange `lock` lebt.
            if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
                return become_primary(lock, sock_path);
            }
            match send(sock_path, &payload) {
                Ok(()) => return Claim::Forwarded,
                Err(e) if Instant::now() >= deadline => {
                    return Claim::Failed(format!("laufende Instanz antwortet nicht: {e}"));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(50)),
            }
        }
    }

    fn become_primary(lock: File, sock_path: &Path) -> Claim {
        // Nur einen echten alten Socket entfernen – niemals einen Symlink oder eine fremde Datei.
        if let Ok(meta) = std::fs::symlink_metadata(sock_path) {
            if !meta.file_type().is_socket() {
                return Claim::Failed(format!(
                    "Socket-Pfad {} existiert, ist aber kein Socket – wird nicht angefasst",
                    sock_path.display()
                ));
            }
            if std::fs::remove_file(sock_path).is_err() {
                return Claim::Failed(format!("alter Socket {} lässt sich nicht entfernen", sock_path.display()));
            }
        }
        match UnixListener::bind(sock_path) {
            Ok(listener) => {
                let _ = std::fs::set_permissions(sock_path, Permissions::from_mode(0o600));
                let _ = LOCK.set(lock); // Sperre halten, bis der Prozess endet
                let _ = SOCKET.set(sock_path.to_path_buf());
                let spawned =
                    std::thread::Builder::new().name("velt-single-instance".into()).spawn(move || serve(listener));
                if let Err(e) = spawned {
                    let _ = std::fs::remove_file(sock_path);
                    return Claim::Failed(format!("Thread: {e}"));
                }
                Claim::Primary
            }
            Err(e) => Claim::Failed(format!("Socket {}: {e}", sock_path.display())),
        }
    }

    fn send(path: &Path, payload: &[u8]) -> std::io::Result<()> {
        let mut s = UnixStream::connect(path)?;
        s.set_write_timeout(Some(Duration::from_secs(2)))?;
        s.set_read_timeout(Some(Duration::from_secs(2)))?;
        s.write_all(payload)?;
        s.shutdown(std::net::Shutdown::Write)?;
        let mut ack = [0u8; 2];
        s.read_exact(&mut ack)?;
        if &ack == b"ok" { Ok(()) } else { Err(std::io::Error::other("keine Bestätigung")) }
    }

    fn serve(listener: UnixListener) {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = Vec::new();
            let read = (&mut s).take(MAX_PAYLOAD as u64 + 1).read_to_end(&mut buf);
            if read.is_err() || buf.len() > MAX_PAYLOAD {
                continue;
            }
            if let Some(args) = decode(&buf) {
                // Erst einreihen, dann bestätigen: danach darf der zweite Prozess enden.
                post(Event::SecondInstance(args));
                let _ = s.write_all(b"ok");
            }
        }
    }

    /// Der Listener-Thread läuft schon seit `claim`.
    pub(super) fn listen() {}

    pub(super) fn release() {
        // Erst den Socket entfernen, dann die Sperre freigeben – sonst könnte eine neue erste
        // Instanz ihren frisch angelegten Socket verlieren.
        if let Some(p) = SOCKET.get()
            && std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_socket())
        {
            let _ = std::fs::remove_file(p);
        }
        if let Some(lock) = LOCK.get() {
            // SAFETY: gültiger Dateideskriptor; `LOCK` lebt bis zum Prozessende.
            unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_UN) };
        }
    }

    /// Sperrdatei und Socket im privaten Laufzeitordner; lange Pfade (Socket-Grenze ~104 Byte)
    /// bekommen einen Hash statt der App-ID.
    fn paths(app_id: &str) -> Result<(PathBuf, PathBuf), String> {
        let dir = runtime_dir()?;
        let mut name = format!("{app_id}.velt");
        if dir.join(format!("{name}.sock")).as_os_str().len() > 100 {
            name = format!("velt-{:016x}", fnv1a(app_id.as_bytes()));
        }
        Ok((dir.join(format!("{name}.lock")), dir.join(format!("{name}.sock"))))
    }

    fn runtime_dir() -> Result<PathBuf, String> {
        // SAFETY: getuid hat keine Vorbedingungen.
        let uid = unsafe { libc::getuid() };
        let private = |p: &Path| {
            p.is_absolute()
                && std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir() && m.uid() == uid && m.mode() & 0o077 == 0)
        };
        #[cfg(target_os = "macos")]
        let candidates = [std::env::var_os("TMPDIR").map(PathBuf::from), darwin_user_temp_dir()];
        #[cfg(not(target_os = "macos"))]
        let candidates = [flatpak_dir(), std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)];
        if let Some(dir) = candidates.into_iter().flatten().find(|p| private(p)) {
            return Ok(dir);
        }
        // Rückfall: eigener Ordner unter /tmp, nur für diesen Nutzer.
        let dir = PathBuf::from(format!("/tmp/velt-{uid}"));
        if let Err(e) = std::fs::DirBuilder::new().mode(0o700).create(&dir)
            && e.kind() != std::io::ErrorKind::AlreadyExists
        {
            return Err(format!("{}: {e}", dir.display()));
        }
        let meta = std::fs::symlink_metadata(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        if !meta.is_dir() || meta.uid() != uid || meta.mode() & 0o077 != 0 {
            return Err(format!("{} gehört nicht diesem Nutzer oder ist für andere offen", dir.display()));
        }
        Ok(dir)
    }

    /// Flatpak: Jede Instanz hat ihr eigenes `$XDG_RUNTIME_DIR`; geteilt ist nur `app/<Flatpak-ID>`.
    #[cfg(not(target_os = "macos"))]
    fn flatpak_dir() -> Option<PathBuf> {
        let id = std::env::var_os("FLATPAK_ID").filter(|id| !id.is_empty())?;
        Some(PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("app").join(id))
    }

    #[cfg(target_os = "macos")]
    fn darwin_user_temp_dir() -> Option<PathBuf> {
        let mut buf = [0u8; 1024];
        // SAFETY: Puffer und Länge passen zusammen; confstr schreibt höchstens `len` Bytes.
        let n = unsafe { libc::confstr(libc::_CS_DARWIN_USER_TEMP_DIR, buf.as_mut_ptr().cast(), buf.len()) };
        if n == 0 || n > buf.len() {
            return None;
        }
        let s = std::str::from_utf8(&buf[..n - 1]).ok()?;
        Some(PathBuf::from(s))
    }

    fn fnv1a(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
    }
}

// ====================================================================== Windows

#[cfg(windows)]
mod imp {
    use super::{Claim, MAX_PAYLOAD, decode, encode};
    use crate::desktop::{Event, post};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
    };
    use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowExW,
        GetWindowThreadProcessId, HWND_MESSAGE, PostMessageW, RegisterClassW, SMTO_ABORTIFHUNG, SendMessageTimeoutW,
        WM_CLOSE, WM_COPYDATA, WNDCLASSW,
    };

    /// `dwData` unserer `WM_COPYDATA`-Nachrichten ("velt").
    const COPYDATA_ID: usize = 0x7665_6c74;

    /// Diese Instanz ist die erste: Mutex (offen bis zum Ende), Fensterklasse und – ab [`listen`] –
    /// das Nachrichtenfenster.
    struct Primary {
        mutex: HANDLE,
        class: Vec<u16>,
        hwnd: HWND,
    }

    static PRIMARY: Mutex<Option<Primary>> = Mutex::new(None);
    /// Beim Beenden gesetzt: der Fenster-Prozedur jede Bestätigung verweigern, damit ein
    /// gleichzeitig startender zweiter Prozess nicht bei einer sterbenden Instanz „anhängt".
    static CLOSING: AtomicBool = AtomicBool::new(false);

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// Mutex anlegen: neu = erste Instanz. Sonst ans Fenster der laufenden Instanz senden. Die kann
    /// gerade starten (Fenster fehlt noch) oder gerade enden (Fenster weg, Mutex noch da) – deshalb
    /// bis zu drei Sekunden lang erneut, mit jedes Mal neuem Mutex-Versuch.
    pub(super) fn claim(app_id: &str, args: &[String]) -> Claim {
        let mutex_name = wide(&format!("Local\\velt-single-instance-{app_id}"));
        let class = wide(&format!("VeltSingleInstance.{app_id}"));
        let payload = encode(args);
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            // SAFETY: nullterminiertes UTF-16.
            let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr()) };
            if mutex == 0 {
                return Claim::Failed("CreateMutexW fehlgeschlagen".into());
            }
            // SAFETY: liest nur den Fehlercode dieses Threads, direkt nach CreateMutexW.
            if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
                // Das Nachrichtenfenster folgt in `listen`, nach `EventLoop::build`.
                CLOSING.store(false, Ordering::Release);
                if let Ok(mut p) = PRIMARY.lock() {
                    *p = Some(Primary { mutex, class, hwnd: 0 });
                }
                return Claim::Primary;
            }
            // SAFETY: Klassenname nullterminiert; HWND_MESSAGE sucht nur Nachrichtenfenster.
            let sent = match unsafe { FindWindowExW(HWND_MESSAGE, 0, class.as_ptr(), std::ptr::null()) } {
                0 => Err("Fenster der laufenden Instanz nicht gefunden".to_string()),
                hwnd => forward(hwnd, &payload),
            };
            // SAFETY: eigenes Handle, danach nicht mehr benutzt. Offen bliebe der Mutex sonst
            // bestehen, auch wenn die erste Instanz längst beendet ist.
            unsafe { CloseHandle(mutex) };
            match sent {
                Ok(()) => return Claim::Forwarded,
                Err(e) if Instant::now() >= deadline => return Claim::Failed(e),
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }

    fn forward(hwnd: HWND, payload: &[u8]) -> Result<(), String> {
        let mut pid = 0u32;
        // SAFETY: gültiges Fenster-Handle; `pid` ist ein gültiger Ausgabezeiger.
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
            // Nur der Prozess mit der letzten Eingabe darf ein Fenster nach vorn holen – das sind wir.
            AllowSetForegroundWindow(pid);
        }
        let cds =
            COPYDATASTRUCT { dwData: COPYDATA_ID, cbData: payload.len() as u32, lpData: payload.as_ptr() as *mut _ };
        let mut result = 0usize;
        // SAFETY: `cds` und `payload` leben bis zum Ende des synchronen Aufrufs.
        let ok = unsafe {
            SendMessageTimeoutW(hwnd, WM_COPYDATA, 0, &cds as *const _ as LPARAM, SMTO_ABORTIFHUNG, 3000, &mut result)
        };
        if ok != 0 && result == 1 { Ok(()) } else { Err("laufende Instanz antwortet nicht".into()) }
    }

    pub(super) fn listen() {
        let Ok(mut guard) = PRIMARY.lock() else { return };
        let Some(p) = guard.as_mut().filter(|p| p.hwnd == 0) else { return };
        match create_listener(&p.class) {
            Ok(hwnd) => p.hwnd = hwnd,
            Err(e) => {
                // Ohne Fenster wäre der Mutex für andere Starts eine Sackgasse: Anspruch freigeben.
                let dead = guard.take();
                drop(guard);
                if let Some(p) = dead {
                    // SAFETY: eigenes Handle; wird danach nicht mehr benutzt.
                    unsafe { CloseHandle(p.mutex) };
                }
                eprintln!("velt: Single-Instance: {e} – ein zweiter Start läuft eigenständig");
            }
        }
    }

    /// Unsichtbares Nachrichtenfenster auf dem UI-Thread; winits Nachrichtenschleife bedient es mit.
    fn create_listener(class: &[u16]) -> Result<HWND, String> {
        // SAFETY: Struktur vollständig (Rest genullt); Windows kopiert den Klassennamen beim Registrieren.
        unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(wndproc);
            wc.hInstance = hinstance;
            wc.lpszClassName = class.as_ptr();
            if RegisterClassW(&wc) == 0 {
                return Err("RegisterClassW fehlgeschlagen".into());
            }
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                0,
                hinstance,
                std::ptr::null(),
            );
            if hwnd == 0 {
                return Err("CreateWindowExW fehlgeschlagen".into());
            }
            Ok(hwnd)
        }
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if msg == WM_CLOSE {
            // DestroyWindow muss auf dem Thread laufen, der das Fenster angelegt hat.
            // SAFETY: gültiges Fenster-Handle, das gerade diese Nachricht empfängt.
            unsafe { DestroyWindow(hwnd) };
            return 0;
        }
        if msg == WM_COPYDATA && lparam != 0 {
            if CLOSING.load(Ordering::Acquire) {
                return 0;
            }
            // SAFETY: Windows übergibt bei WM_COPYDATA einen gültigen COPYDATASTRUCT-Zeiger,
            // dessen Daten bis zur Rückkehr gelten.
            let cds = unsafe { &*(lparam as *const COPYDATASTRUCT) };
            if cds.dwData == COPYDATA_ID && !cds.lpData.is_null() && (cds.cbData as usize) <= MAX_PAYLOAD {
                let bytes = unsafe { std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize) };
                if let Some(args) = decode(bytes) {
                    post(Event::SecondInstance(args));
                    return 1;
                }
            }
            return 0;
        }
        // SAFETY: Standardbehandlung mit unveränderten Parametern.
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    pub(super) fn release() {
        CLOSING.store(true, Ordering::Release);
        let Some(p) = PRIMARY.lock().ok().and_then(|mut p| p.take()) else { return };
        // SAFETY: eigene Handles. Das Fenster wird per WM_CLOSE auf seinem eigenen Thread zerstört
        // (DestroyWindow darf nicht aus einem fremden Thread kommen); bis dahin verweigert die
        // Fenster-Prozedur Bestätigungen, damit keine Argumente verloren gehen.
        unsafe {
            if p.hwnd != 0 && PostMessageW(p.hwnd, WM_CLOSE, 0, 0) == 0 {
                // Fallback: Prozessende räumt das Fenster ohnehin ab.
            }
            CloseHandle(p.mutex);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_roundtrip() {
        for args in [vec![], vec![String::new()], vec!["--open".into(), "a b.txt".into(), "myapp://x?y=1".into()]] {
            assert_eq!(decode(&encode(&args)), Some(args));
        }
        assert_eq!(decode(&encode(&["a\0b".into()])), Some(vec!["ab".to_string()]));
        assert_eq!(decode(b"fremd"), None);
        assert_eq!(decode(b"velt-si1\0ohne-ende"), None);
    }

    /// Echte Sperre und echter Socket: die zweite „Instanz“ reicht ihre Argumente weiter.
    #[cfg(unix)]
    #[test]
    fn second_claim_forwards_args_to_the_first() {
        let dir = std::env::temp_dir().join(format!("velt-si-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (lock, sock) = (dir.join("t.lock"), dir.join("t.sock"));
        assert!(matches!(imp::claim_at(&lock, &sock, &[]), Claim::Primary));
        let args = vec!["--file".to_string(), "/tmp/ä.txt".to_string()];
        assert!(matches!(imp::claim_at(&lock, &sock, &args), Claim::Forwarded));
        let got = crate::desktop::take_events_for_test().into_iter().find_map(|e| match e {
            crate::desktop::Event::SecondInstance(a) => Some(a),
            _ => None,
        });
        assert_eq!(got, Some(args));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
