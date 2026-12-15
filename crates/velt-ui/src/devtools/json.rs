//! Kleines JSON ohne Dependencies – für das Devtools-Zeilenprotokoll, strukturierte Logs
//! (`VELT_LOG=json`) und den Baum-Export. Objekte behalten ihre Reihenfolge.

use std::fmt;

/// Ein JSON-Wert.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    /// Schlüssel in Einfügereihenfolge (deterministische Ausgabe).
    Obj(Vec<(String, Json)>),
}

/// Höchste Verschachtelung beim Parsen (Schutz vor Stack-Überlauf durch präparierte Eingaben).
const MAX_DEPTH: usize = 128;
/// Höchste Feldzahl eines Objekts (begrenzt Speicher und Parse-Arbeit pro Anfrage).
const MAX_OBJECT_FIELDS: usize = 256;

impl Json {
    /// Leeres Objekt.
    pub fn obj() -> Json {
        Json::Obj(Vec::new())
    }

    /// Feld anhängen (Builder-Stil): `Json::obj().with("ok", true)`.
    pub fn with(mut self, key: &str, value: impl Into<Json>) -> Json {
        self.set(key, value);
        self
    }

    /// Feld setzen/ersetzen (nur für Objekte).
    pub fn set(&mut self, key: &str, value: impl Into<Json>) {
        if let Json::Obj(fields) = self {
            let value = value.into();
            match fields.iter_mut().find(|(k, _)| k == key) {
                Some(slot) => slot.1 = value,
                None => fields.push((key.to_string(), value)),
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }

    /// Ganze Zahl ≥ 0 (auch aus `"12"`, damit Kommandozeilen-Werte durchgehen).
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Json::Num(n) if *n >= 0.0 && n.fract() == 0.0 && *n <= 9_007_199_254_740_992.0 => Some(*n as u64),
            Json::Str(s) => s.trim().parse().ok(),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Obj(o) => Some(o),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }

    /// Parst genau einen JSON-Wert (Leerraum davor/danach erlaubt).
    pub fn parse(src: &str) -> Result<Json, String> {
        let mut p = Parser { s: src.as_bytes(), i: 0 };
        p.ws();
        let v = p.value(0)?;
        p.ws();
        if p.i != p.s.len() {
            return Err(format!("unerwartetes Zeichen an Position {}", p.i));
        }
        Ok(v)
    }

    /// Kompakte Ausgabe in eine Zeile (für das Zeilenprotokoll).
    pub fn to_line(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        write_json(self, &mut out);
        f.write_str(&out)
    }
}

fn write_json(v: &Json, out: &mut String) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Num(n) => write_num(*n, out),
        Json::Str(s) => escape_into(s, out),
        Json::Arr(items) => {
            out.push('[');
            for (i, it) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(it, out);
            }
            out.push(']');
        }
        Json::Obj(fields) => {
            out.push('{');
            for (i, (k, it)) in fields.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                escape_into(k, out);
                out.push(':');
                write_json(it, out);
            }
            out.push('}');
        }
    }
}

fn write_num(n: f64, out: &mut String) {
    use std::fmt::Write as _;
    if !n.is_finite() {
        out.push_str("null");
    } else if n.fract() == 0.0 && n.abs() < 9.0e15 {
        let _ = write!(out, "{}", n as i64);
    } else {
        let _ = write!(out, "{n}");
    }
}

/// Schreibt `s` als JSON-String (mit Anführungszeichen) nach `out`.
pub fn escape_into(s: &str, out: &mut String) {
    use std::fmt::Write as _;
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn err<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("{what} an Position {}", self.i))
    }

    fn eat(&mut self, lit: &str) -> bool {
        if self.s[self.i..].starts_with(lit.as_bytes()) {
            self.i += lit.len();
            true
        } else {
            false
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > MAX_DEPTH {
            return self.err("zu tief verschachtelt");
        }
        match self.s.get(self.i) {
            None => self.err("Wert erwartet, Eingabe zu Ende"),
            Some(b'{') => {
                self.i += 1;
                let mut fields: Vec<(String, Json)> = Vec::new();
                // Ab 32 Feldern ein Index, damit große Objekte linear statt quadratisch parsen.
                let mut index: Option<std::collections::HashMap<String, usize>> = None;
                self.ws();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Obj(fields));
                }
                loop {
                    self.ws();
                    if self.s.get(self.i) != Some(&b'"') {
                        return self.err("Schlüssel in Anführungszeichen erwartet");
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.s.get(self.i) != Some(&b':') {
                        return self.err("':' erwartet");
                    }
                    self.i += 1;
                    self.ws();
                    let v = self.value(depth + 1)?;
                    // Doppelte Schlüssel: der letzte gewinnt (wie bei den meisten Parsern).
                    let existing = if let Some(map) = &index {
                        map.get(&k).copied()
                    } else if fields.len() >= 32 {
                        let mut map: std::collections::HashMap<String, usize> =
                            std::collections::HashMap::with_capacity(fields.len() * 2);
                        for (i, (fk, _)) in fields.iter().enumerate() {
                            map.insert(fk.clone(), i);
                        }
                        let found = map.get(&k).copied();
                        index = Some(map);
                        found
                    } else {
                        fields.iter().position(|(fk, _)| *fk == k)
                    };
                    match existing {
                        Some(i) => fields[i].1 = v,
                        None => {
                            if fields.len() >= MAX_OBJECT_FIELDS {
                                return self.err("zu viele Felder im Objekt");
                            }
                            if let Some(map) = &mut index {
                                map.insert(k.clone(), fields.len());
                            }
                            fields.push((k, v));
                        }
                    }
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(Json::Obj(fields));
                        }
                        _ => return self.err("',' oder '}' erwartet"),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Arr(items));
                }
                loop {
                    self.ws();
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    match self.s.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(Json::Arr(items));
                        }
                        _ => return self.err("',' oder ']' erwartet"),
                    }
                }
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') if self.eat("true") => Ok(Json::Bool(true)),
            Some(b'f') if self.eat("false") => Ok(Json::Bool(false)),
            Some(b'n') if self.eat("null") => Ok(Json::Null),
            Some(c) if *c == b'-' || c.is_ascii_digit() => self.number(),
            Some(_) => self.err("ungültiger Wert"),
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.i;
        if self.s.get(self.i) == Some(&b'-') {
            self.i += 1;
        }
        let digits = |p: &mut Self| {
            let d0 = p.i;
            while p.i < p.s.len() && p.s[p.i].is_ascii_digit() {
                p.i += 1;
            }
            p.i > d0
        };
        if !digits(self) {
            return self.err("Ziffer erwartet");
        }
        if self.s.get(self.i) == Some(&b'.') {
            self.i += 1;
            if !digits(self) {
                return self.err("Ziffer nach '.' erwartet");
            }
        }
        if matches!(self.s.get(self.i), Some(b'e' | b'E')) {
            self.i += 1;
            if matches!(self.s.get(self.i), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if !digits(self) {
                return self.err("Exponent erwartet");
            }
        }
        let text = std::str::from_utf8(&self.s[start..self.i]).map_err(|e| e.to_string())?;
        text.parse::<f64>().map(Json::Num).map_err(|_| format!("ungültige Zahl '{text}'"))
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let Some(h) = self.s.get(self.i..self.i + 4) else {
            return self.err("4 Hex-Ziffern erwartet");
        };
        let h = std::str::from_utf8(h).map_err(|e| e.to_string())?;
        let v = u32::from_str_radix(h, 16).map_err(|_| format!("ungültiges \\u{h}"))?;
        self.i += 4;
        Ok(v)
    }

    fn string(&mut self) -> Result<String, String> {
        self.i += 1; // "
        let mut out = String::new();
        loop {
            let start = self.i;
            while self.i < self.s.len() && !matches!(self.s[self.i], b'"' | b'\\') && self.s[self.i] >= 0x20 {
                self.i += 1;
            }
            out.push_str(std::str::from_utf8(&self.s[start..self.i]).map_err(|_| "ungültiges UTF-8".to_string())?);
            match self.s.get(self.i) {
                None => return self.err("Zeichenkette nicht beendet"),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.i += 1;
                    let Some(&e) = self.s.get(self.i) else { return self.err("Escape unvollständig") };
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&hi) {
                                if !self.eat("\\u") {
                                    return self.err("zweite Hälfte des Surrogatpaars fehlt");
                                }
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return self.err("ungültiges Surrogatpaar");
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else {
                                hi
                            };
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                        }
                        _ => return self.err("unbekanntes Escape"),
                    }
                }
                Some(_) => return self.err("Steuerzeichen in Zeichenkette"),
            }
        }
    }
}

macro_rules! from_num {
    ($($t:ty),*) => {$(
        impl From<$t> for Json {
            fn from(v: $t) -> Json {
                Json::Num(v as f64)
            }
        }
    )*};
}
from_num!(f32, f64, i32, i64, u8, u16, u32, u64, usize, isize);

impl From<bool> for Json {
    fn from(v: bool) -> Json {
        Json::Bool(v)
    }
}

impl From<&str> for Json {
    fn from(v: &str) -> Json {
        Json::Str(v.to_string())
    }
}

impl From<String> for Json {
    fn from(v: String) -> Json {
        Json::Str(v)
    }
}

impl From<&String> for Json {
    fn from(v: &String) -> Json {
        Json::Str(v.clone())
    }
}

impl From<Vec<Json>> for Json {
    fn from(v: Vec<Json>) -> Json {
        Json::Arr(v)
    }
}

impl<T: Into<Json>> From<Option<T>> for Json {
    fn from(v: Option<T>) -> Json {
        v.map_or(Json::Null, Into::into)
    }
}

/// `[x, y, w, h]` mit einer Nachkommastelle.
pub fn rect(r: velt_core::Rect) -> Json {
    let r1 = |v: f32| (f64::from(v) * 10.0).round() / 10.0;
    Json::Arr(vec![Json::Num(r1(r.x)), Json::Num(r1(r.y)), Json::Num(r1(r.w)), Json::Num(r1(r.h))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_order() {
        let src = r#"{"cmd":"click","id":"save","n":3,"f":-1.5e2,"ok":true,"none":null,"list":[1,"a",{"x":[]}]}"#;
        let v = Json::parse(src).unwrap();
        assert_eq!(v.get("cmd").and_then(Json::as_str), Some("click"));
        assert_eq!(v.get("n").and_then(Json::as_u64), Some(3));
        assert_eq!(v.get("f").and_then(Json::as_f64), Some(-150.0));
        assert_eq!(v.to_string(), src.replace("-1.5e2", "-150"));
    }

    #[test]
    fn strings_and_escapes() {
        let v = Json::parse(r#""a\"b\\c\n\u00e4\ud83d\ude00/\/""#).unwrap();
        assert_eq!(v.as_str(), Some("a\"b\\c\nä😀//"));
        let back = Json::Str("Zeile\nTab\t\"q\" \u{1}".into()).to_string();
        assert_eq!(back, r#""Zeile\nTab\t\"q\" \u0001""#);
        assert_eq!(Json::parse(&back).unwrap().as_str(), Some("Zeile\nTab\t\"q\" \u{1}"));
    }

    #[test]
    fn numbers() {
        assert_eq!(Json::from(2.5f32).to_string(), "2.5");
        assert_eq!(Json::from(7u64).to_string(), "7");
        assert_eq!(Json::Num(f64::NAN).to_string(), "null");
        assert_eq!(Json::parse("0.1").unwrap(), Json::Num(0.1));
        assert_eq!(Json::Str("12".into()).as_u64(), Some(12));
        assert_eq!(Json::Num(-1.0).as_u64(), None);
    }

    #[test]
    fn rejects_garbage() {
        for bad in
            ["", "{", "[1,]", "{\"a\" 1}", "tru", "\"x", "01x", "{\"a\":1}x", "\"\\q\"", "-", "1.", "[\"\u{1}\"]"]
        {
            assert!(Json::parse(bad).is_err(), "{bad:?} hätte abgelehnt werden müssen");
        }
        let deep = "[".repeat(200) + &"]".repeat(200);
        assert!(Json::parse(&deep).is_err(), "zu tiefe Verschachtelung");
    }

    #[test]
    fn rejects_objects_with_too_many_fields() {
        let mut s = String::from("{");
        for i in 0..=MAX_OBJECT_FIELDS {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!("\"k{i}\":0"));
        }
        s.push('}');
        assert!(Json::parse(&s).is_err(), "zu viele Felder müssen abgelehnt werden");
        // Große, aber erlaubte Objekte bleiben schnell und behalten die Reihenfolge.
        let mut ok = String::from("{");
        for i in 0..MAX_OBJECT_FIELDS {
            if i > 0 {
                ok.push(',');
            }
            ok.push_str(&format!("\"k{i}\":{i}"));
        }
        ok.push('}');
        let v = Json::parse(&ok).unwrap();
        assert_eq!(v.get("k255"), Some(&Json::Num(255.0)));
        assert_eq!(Json::parse(r#"{"a":1,"a":2}"#).unwrap().get("a"), Some(&Json::Num(2.0)));
    }

    #[test]
    fn builder() {
        let mut o = Json::obj().with("a", 1).with("b", "x").with("c", Some(true)).with("d", None::<bool>);
        o.set("a", 2);
        assert_eq!(o.to_string(), r#"{"a":2,"b":"x","c":true,"d":null}"#);
    }
}
