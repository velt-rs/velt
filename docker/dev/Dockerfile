# syntax=docker/dockerfile:1
#
# Velt-Dev-Image: bauen, testen, headless rendern und Screenshots machen – ohne GPU und ohne
# Bildschirm (Cloud-Agents, Codespaces, CI, Docker). Nichts weiter zu installieren.
#
#   docker build -f docker/dev/Dockerfile -t velt-dev .            # im Repo-Wurzelverzeichnis
#   docker run --rm -it -v "$PWD":/workspace velt-dev
#
# Inhalt
#   · Ubuntu 24.04, Rust stable mit rustfmt, clippy, rust-src
#   · Mesa-Software-Rendering: lavapipe (Vulkan) und llvmpipe (EGL „surfaceless“) – kein X11/Wayland
#   · Schriften: Inter, Noto (inkl. Emoji & CJK), DejaVu
#   · Linux-Build-Abhängigkeiten wie in der CI, die velt-CLI, mold als Linker (arm64)
#   · vorgewärmte Cargo-Registry + vorkompilierte Abhängigkeiten: der erste Build einer neuen
#     Velt-App kompiliert nur noch die App selbst (gemeinsames build-dir, siehe unten)
#
# Plattformen: linux/amd64, linux/arm64 (.github/workflows/docker.yml). Doku: docs/ai/cloud-agents.md

ARG UBUNTU_VERSION=24.04

# =========================================================================== base: System + Rust
FROM ubuntu:${UBUNTU_VERSION} AS base

ARG DEBIAN_FRONTEND=noninteractive
# `stable` oder eine feste Version (z. B. 1.95.0) für reproduzierbare Images.
ARG RUST_TOOLCHAIN=stable

ENV LANG=C.UTF-8 \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

# Systempakete aus derselben Liste wie das Cloud-Setup (scripts/cloud-setup.sh).
COPY scripts/cloud-setup.sh /usr/local/share/velt/cloud-setup.sh
RUN bash /usr/local/share/velt/cloud-setup.sh --only packages --strict --clean-apt \
    && apt-get update -qq \
    && apt-get install -y -qq --no-install-recommends sudo \
    && rm -rf /var/lib/apt/lists/*

# Rust über rustup – Toolchain für alle Benutzer beschreibbar (root in CI, `velt` in Dev Containers).
RUN set -eux; \
    case "$(dpkg --print-architecture)" in \
        amd64) triple=x86_64-unknown-linux-gnu ;; \
        arm64) triple=aarch64-unknown-linux-gnu ;; \
        *) echo "nicht unterstützte Architektur: $(dpkg --print-architecture)" >&2; exit 1 ;; \
    esac; \
    curl --proto '=https' --tlsv1.2 -fsSL "https://static.rust-lang.org/rustup/dist/$triple/rustup-init" -o /tmp/rustup-init; \
    chmod +x /tmp/rustup-init; \
    /tmp/rustup-init -y --no-modify-path --profile minimal --default-toolchain "$RUST_TOOLCHAIN" \
        --component rustfmt --component clippy --component rust-src; \
    rm /tmp/rustup-init; \
    rustc --version; cargo --version; cargo clippy --version; rustfmt --version; \
    chmod -R a+w "$RUSTUP_HOME" "$CARGO_HOME"

# Nicht-root-Benutzer für Dev Containers/Codespaces (uid 1000 statt `ubuntu`), sudo ohne Passwort.
# Git vertraut eingehängten Repos fremder Eigentümer (CI-Container, Bind-Mounts).
RUN set -eux; \
    if id ubuntu >/dev/null 2>&1; then userdel --remove ubuntu; fi; \
    groupadd --gid 1000 velt; \
    useradd --uid 1000 --gid 1000 --create-home --shell /bin/bash velt; \
    echo 'velt ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/velt; \
    chmod 0440 /etc/sudoers.d/velt; \
    git config --system --add safe.directory '*'

# ============================================================================ cli: velt-CLI bauen
# VELT_BUILD_CHECKOUT wie bei `install.sh --from-source`: `velt new` nimmt dann /opt/velt/crates/velt
# als velt-Quelle (Pfad-Abhängigkeit) – genau die Crates, die unten vorkompiliert werden.
FROM base AS cli
WORKDIR /opt/velt
COPY . .
RUN VELT_BUILD_CHECKOUT=/opt/velt cargo build --release --locked -p velt-cli \
    && install -m 0755 target/release/velt /usr/local/bin/velt

# =========================================================================== dev: das fertige Image
FROM base AS dev

# Quelltext unter demselben Pfad wie beim CLI-Build: `velt new` findet darüber `crates/velt`
# (VELT_BUILD_CHECKOUT, siehe oben; `--velt-version`/`--velt-git` oder VELT_SOURCE wählen anders).
COPY . /opt/velt
COPY --from=cli /usr/local/bin/velt /usr/local/bin/velt

# Cargo-Voreinstellungen für alle Projekte im Container:
# · build-dir: Zwischenartefakte aller Workspaces landen in EINEM Verzeichnis – fertige Binaries
#   bleiben im `target/` des Projekts. So nutzt jede neue App die vorkompilierten Abhängigkeiten.
# · auto-clean aus: sonst räumt Cargo die (alt datierte) Registry ab und baut alles neu.
# · arm64: mold statt GNU ld – ein App-Rebuild nach einer Änderung dauert ~1 s statt ~7 s
#   (x86_64 linkt seit Rust 1.90 ohnehin mit rust-lld). Als `linker`, nicht über rustflags, damit
#   RUSTFLAGS/build.rustflags eines Projekts weiter gelten. Muss vor dem Vorwärmen stehen: ein
#   anderer Linker übersetzt alle Abhängigkeiten neu.
ENV VELT_BUILD_DIR=/var/cache/velt/build
RUN set -eux; \
    printf '%s\n' \
        '# Velt-Dev-Image: geteilte Zwischenartefakte, siehe docs/ai/cloud-agents.md' \
        '[build]' \
        "build-dir = \"$VELT_BUILD_DIR\"" \
        '' \
        '[cache]' \
        'auto-clean-frequency = "never"' \
        > "$CARGO_HOME/config.toml"; \
    if [ "$(dpkg --print-architecture)" = arm64 ]; then \
        apt-get update -qq; \
        DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends mold; \
        rm -rf /var/lib/apt/lists/*; \
        printf '%s\n' '#!/bin/sh' 'exec cc -fuse-ld=mold "$@"' > /usr/local/bin/velt-cc-mold; \
        chmod 0755 /usr/local/bin/velt-cc-mold; \
        printf '%s\n' '' '[target.aarch64-unknown-linux-gnu]' 'linker = "/usr/local/bin/velt-cc-mold"' \
            >> "$CARGO_HOME/config.toml"; \
    fi; \
    cat "$CARGO_HOME/config.toml"

# Vorwärmen: Registry für dieses Repo und eine frische App (`velt new`) laden, die App bauen und
# prüfen (cargo build + clippy) – danach kompiliert der erste Build einer neuen App nur die App.
# Inkrementelle Caches der Abhängigkeiten werden nicht gebraucht (die ändern sich nie) und fliegen raus.
RUN set -eux; \
    host="$(rustc -vV | sed -n 's/^host: //p')"; \
    (cd /opt/velt && cargo fetch --locked --target "$host"); \
    cd /tmp; \
    velt new velt-prewarm; \
    cd velt-prewarm; \
    cargo build; \
    cargo clippy; \
    cd /; \
    rm -rf /tmp/velt-prewarm "$VELT_BUILD_DIR"/debug/incremental; \
    find "$VELT_BUILD_DIR" -name '*velt_prewarm*' -prune -exec rm -rf {} +; \
    find "$VELT_BUILD_DIR" -name '*velt-prewarm*' -prune -exec rm -rf {} +; \
    chmod -R a+rwX "$VELT_BUILD_DIR" "$CARGO_HOME/registry" "$CARGO_HOME/config.toml"; \
    chmod a+rw "$CARGO_HOME"/.global-cache* "$CARGO_HOME"/.package-cache* 2>/dev/null || true; \
    du -sh "$VELT_BUILD_DIR" "$CARGO_HOME/registry"

WORKDIR /workspace
CMD ["bash"]
