#!/usr/bin/env python3
"""Erzeugt crates/velt-ui/src/lucide/mod.rs (+ LICENSE) aus dem npm-Paket `lucide-static`.

Aufruf (Paket vorher in ein leeres Verzeichnis entpacken):

    npm pack lucide-static@<version>            # oder von registry.npmjs.org laden
    tar xzf lucide-static-<version>.tgz -C <leeres-verzeichnis>
    python3 -I scripts/gen-lucide.py <leeres-verzeichnis>/package

Je Icon eine `#[inline] pub const fn` – nur benutzte Icons landen im Binary. Alte Namen
(Aliase aus `icons/*.svg`, die nicht in `icon-nodes.json` stehen) zeigen auf das aktuelle Icon.
"""

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "velt-ui" / "src" / "lucide"
# Zeilenbreite wie in rustfmt.toml.
MAX_WIDTH = 120

KEYWORDS = set(
    "as async await box break const continue crate do dyn else enum extern false final fn for gen if impl "
    "in let loop macro match mod move mut override priv pub ref return self static struct super trait true "
    "try type typeof unsafe unsized use virtual where while yield abstract become".split()
)


def ident(name: str) -> str:
    s = name.replace("-", "_")
    assert re.fullmatch(r"[a-z][a-z0-9_]*", s), name
    return s + "_" if s in KEYWORDS else s


def esc(v: str) -> str:
    return v.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")


def body(nodes) -> str:
    out = []
    for node in nodes:
        assert len(node) == 2, node
        tag, attrs = node
        a = "".join(f' {k}="{esc(str(v))}"' for k, v in attrs.items() if k != "key")
        out.append(f"<{tag}{a}/>")
    return "".join(out)


def normalized(elements) -> tuple:
    return tuple((tag, tuple(sorted((k, str(v)) for k, v in attrs.items() if k != "key"))) for tag, attrs in elements)


def svg_elements(text: str):
    inner = text[text.index("<svg") :]
    inner = inner[inner.index(">") + 1 : inner.rindex("</svg>")]
    for m in re.finditer(r"<(\w+)((?:\s+[\w:-]+=\"[^\"]*\")*)\s*/>", inner):
        attrs = dict(re.findall(r"([\w:-]+)=\"([^\"]*)\"", m.group(2)))
        yield m.group(1), attrs


def main() -> None:
    pkg = pathlib.Path(sys.argv[1])
    nodes = json.loads((pkg / "icon-nodes.json").read_text())
    tags = json.loads((pkg / "tags.json").read_text())
    version = json.loads((pkg / "package.json").read_text())["version"]

    canonical = {normalized(n): name for name, n in nodes.items()}
    aliases: dict[str, list[str]] = {}
    for f in sorted((pkg / "icons").glob("*.svg")):
        name = f.stem
        if name in nodes:
            continue
        target = canonical.get(normalized(svg_elements(f.read_text())))
        if target and ident(name) != ident(target):
            aliases.setdefault(target, []).append(name)

    lines = [
        f"//! Lucide {version} – {len(nodes)} Icons (ISC-Lizenz, Teile MIT/Feather; siehe `LICENSE`).",
        "//!",
        "//! Erzeugt von `scripts/gen-lucide.py` aus dem npm-Paket `lucide-static` – nicht von Hand ändern.",
        "//! Namen wie auf <https://lucide.dev/icons> mit `_` statt `-` (`arrow-up-right` →",
        "//! `arrow_up_right()`); Rust-Schlüsselwörter mit `_` am Ende (`box_()`, `move_()`, `type_()`).",
        "//! Alte Namen (z. B. `home` für `house`) funktionieren weiter.",
        "//!",
        "//! ```ignore",
        "//! icon(lucide::house()).icon_size(20.0)",
        "//! button_icon(lucide::share_2(), \"Teilen\")",
        "//! ```",
        "//! Gezeichnet mit `currentColor` als Strich (Breite aus `.icon_stroke`, Vorgabe wie die",
        "//! eingebauten Icons) – folgt Textfarbe, Hover und Theme ohne neues Rastern.",
        "",
        "use crate::icons::{Icon, SvgIcon};",
        "",
    ]
    names = sorted(nodes)
    for name in names:
        b = body(nodes[name])
        assert '"#' not in b, name
        t = ", ".join(tags.get(name, [])[:8])
        lines.append(f"/// `{name}`" + (f" – {t}" if t else ""))
        for a in aliases.get(name, []):
            lines.append(f'#[doc(alias = "{ident(a)}")]')
        lines.append("#[inline]")
        lines.append(f"pub const fn {ident(name)}() -> Icon {{")
        one = f'    Icon::Svg(SvgIcon::lucide("{name}", r#"{b}"#))'
        if len(one) <= MAX_WIDTH:
            lines.append(one)
        else:
            # So wie rustfmt es umbricht (max_width aus rustfmt.toml) – `cargo fmt` ändert nichts.
            lines += ["    Icon::Svg(SvgIcon::lucide(", f'        "{name}",', f'        r#"{b}"#,', "    ))"]
        lines.append("}")
        lines.append("")
    lines.append("// --- Alte Namen ---")
    lines.append("")
    for target in sorted(aliases):
        for a in aliases[target]:
            lines.append(f"/// Alter Name von [`{ident(target)}`].")
            lines.append("#[doc(hidden)]")
            lines.append("#[inline]")
            lines.append(f"pub const fn {ident(a)}() -> Icon {{")
            lines.append(f"    {ident(target)}()")
            lines.append("}")
            lines.append("")
    lines.append("/// Name und Konstruktor eines Icons.")
    lines.append("#[cfg(test)]")
    lines.append("pub(crate) type Entry = (&'static str, fn() -> Icon);")
    lines.append("")
    lines.append("/// Alle Icons – nur für Tests, damit Releases nichts davon tragen.")
    lines.append("#[cfg(test)]")
    lines.append("pub(crate) const ALL: &[Entry] = &[")
    for name in names:
        lines.append(f'    ("{name}", {ident(name)}),')
    lines.append("];")
    lines.append("")

    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "mod.rs").write_text("\n".join(lines))
    (OUT / "LICENSE").write_text((pkg / "LICENSE").read_text())
    n_alias = sum(len(v) for v in aliases.values())
    print(f"lucide {version}: {len(names)} Icons, {n_alias} alte Namen → {OUT / 'mod.rs'}")


if __name__ == "__main__":
    main()
