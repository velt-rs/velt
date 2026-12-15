# Velt-Installer fuer Windows - installiert die `velt`-CLI.
#
#   irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1 | iex
#   $env:VELT_YES='1'; irm .../install.ps1 | iex    # ohne Rueckfragen (installiert bei Bedarf auch Rust)
#   .\install.ps1 -FromSource                       # aus diesem Checkout bauen (vor dem ersten Release)
#
# Ablauf: fertiges Binary (x86_64; auf ARM64 per Emulation) aus den GitHub Releases laden und per
# SHA-256 pruefen; gibt es keins, `cargo install velt-cli --locked` (aus einem Checkout gestartet:
# den Checkout bauen). Fehlt Rust, wird rustup angeboten; fehlen die MSVC Build Tools, nennt der
# Installer den winget-Befehl. Mehrfach ausfuehren ist unbedenklich.
#
# Parameter (bei `irm | iex` stattdessen die Umgebungsvariablen in Klammern):
#   -Yes (VELT_YES=1)  -Version 0.2.0 (VELT_VERSION)  -Dir <ordner> (VELT_INSTALL_DIR)
#   -FromSource [-SourceDir <ordner>]  -NoModifyPath (VELT_NO_MODIFY_PATH=1)  -NoRustup
# Weitere Umgebung: VELT_REPO=owner/name, VELT_INSTALL_BASE=<url> (Spiegel/Probe), VELT_NO_DOCTOR=1
#
# Laeuft mit Windows PowerShell 5.1 und PowerShell 7. Bewusst reines ASCII (5.1 liest Dateien ohne
# BOM als ANSI) und kein `exit` (bei `irm | iex` schloesse das die Konsole) - Fehler werden geworfen.

param(
    [switch]$Yes,
    [string]$Version = $env:VELT_VERSION,
    [string]$Dir = $env:VELT_INSTALL_DIR,
    [switch]$FromSource,
    [string]$SourceDir = '',
    [switch]$NoModifyPath,
    [switch]$NoRustup,
    [switch]$Help
)

function Install-Velt {
    param(
        [bool]$Yes, [string]$Version, [string]$Dir, [bool]$FromSource, [string]$SourceDir,
        [bool]$NoModifyPath, [bool]$NoRustup, [string]$ScriptRoot
    )
    # Muss zu `repository` in Cargo.toml passen - scripts/release.sh prueft das vor jedem Release.
    $defaultRepo = 'velt-rs/velt'
    # rust-version aus Cargo.toml
    $msrv = '1.89'

    # Nur in dieser Funktion - bei `irm | iex` nicht in die Sitzung des Nutzers durchschlagen.
    $ErrorActionPreference = 'Stop'
    $PSNativeCommandUseErrorActionPreference = $false
    $ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest ist mit Fortschrittsbalken sehr langsam
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    if ($PSVersionTable.PSVersion.Major -lt 5) { throw 'velt-installer: PowerShell 5.1 oder neuer noetig' }
    if ($env:VELT_YES) { $Yes = $true }
    if ($env:VELT_NO_MODIFY_PATH) { $NoModifyPath = $true }
    $repo = if ($env:VELT_REPO) { $env:VELT_REPO } else { $defaultRepo }
    if (-not $Version) { $Version = 'latest' }
    $Version = $Version.TrimStart('v')
    $base = $env:VELT_INSTALL_BASE
    if ($base) { $base = $base.TrimEnd('/') }
    elseif ($Version -eq 'latest') { $base = "https://github.com/$repo/releases/latest/download" }
    else { $base = "https://github.com/$repo/releases/download/v$Version" }
    if ($env:VELT_INSTALL_BASE) {
        $u = $null
        if (-not [uri]::TryCreate($base, [UriKind]::Absolute, [ref]$u)) { throw 'VELT_INSTALL_BASE ist keine gültige absolute URL' }
        $allowed = ($u.Scheme -eq 'https') -or ($u.Scheme -eq 'file') -or ($u.Scheme -eq 'http' -and $u.IsLoopback -and -not $u.UserInfo)
        if (-not $allowed) { throw 'VELT_INSTALL_BASE muss https:// sein (nur lokale Tests dürfen http://127.0.0.1 oder file://)' }
    }

    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
    if (-not $Dir) { $Dir = Join-Path $cargoHome 'bin' }
    # Relativ zum PowerShell-Ordner (nicht zum .NET-Arbeitsordner, der weicht oft ab).
    $Dir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Dir).TrimEnd('\')
    $target = 'x86_64-pc-windows-msvc'
    $hostArch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
    $checkout = ''
    if ($ScriptRoot -and (Test-Path (Join-Path $ScriptRoot 'crates\velt-cli\Cargo.toml'))) { $checkout = $ScriptRoot }
    # Ergebnis der Installation (Hashtable: von den inneren Funktionen aus beschreibbar).
    $state = @{ previous = ''; installed = '' }

    function Write-VeltLine([string]$m) { Write-Host $m }
    function Write-VeltInfo([string]$m) { Write-Host "-> $m" }
    function Write-VeltOk([string]$m) { Write-Host "OK $m" -ForegroundColor Green }
    function Write-VeltWarn([string]$m) { Write-Host "!  $m" -ForegroundColor Yellow }
    function Read-VeltYesNo([string]$question) {
        if ($Yes) { return $true }
        try { $answer = Read-Host "$question [J/n]" } catch { return $false }
        return ($answer -eq '' -or $answer -match '^[JjYy]')
    }
    function Test-VeltCommand([string]$cmd) { return [bool](Get-Command $cmd -ErrorAction SilentlyContinue) }
    # Ausgabe eines Programms (stderr verworfen) oder $null. Eigene Funktion, weil Windows
    # PowerShell 5.1 umgeleitetes stderr bei 'Stop' als Abbruch wertet.
    function Get-VeltOutput {
        param([string]$exe, [string[]]$argList = @())
        $ErrorActionPreference = 'Continue'
        try { $out = & $exe @argList 2>$null } catch { return $null }
        if ($LASTEXITCODE -ne 0) { return $null }
        return $out
    }
    function Save-VeltFile([string]$url, [string]$file) {
        Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $file -UserAgent 'velt-installer'
    }
    function Find-Cargo {
        if (Test-VeltCommand 'cargo') { return $true }
        $bin = Join-Path $cargoHome 'bin'
        if (Test-Path (Join-Path $bin 'cargo.exe')) { $env:Path = "$bin;$env:Path"; return $true }
        return $false
    }
    function Test-RustVersion {
        $line = "$(Get-VeltOutput 'rustc' @('--version'))"
        if (-not ($line -match '^rustc (\d+)\.(\d+)')) { return $false }
        $need = $msrv.Split('.')
        $major = [int]$Matches[1]; $minor = [int]$Matches[2]
        return ($major -gt [int]$need[0]) -or ($major -eq [int]$need[0] -and $minor -ge [int]$need[1])
    }
    function Test-Msvc {
        if (-not ${env:ProgramFiles(x86)}) { return $false }
        $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
        if (-not (Test-Path $vswhere)) { return $false }
        $component = if ($hostArch -eq 'ARM64') { 'Microsoft.VisualStudio.Component.VC.Tools.ARM64' } else { 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64' }
        $path = Get-VeltOutput $vswhere @('-latest', '-products', '*', '-requires', $component, '-property', 'installationPath')
        return [bool]$path
    }
    function Install-Rust {
        $rustTarget = if ($hostArch -eq 'ARM64') { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
        $url = if ($env:VELT_RUSTUP_URL) { $env:VELT_RUSTUP_URL } else { "https://static.rust-lang.org/rustup/dist/$rustTarget/rustup-init.exe" }
        Write-VeltInfo "Installiere Rust ueber rustup ($url) ..."
        $exe = Join-Path $tmp 'rustup-init.exe'
        Save-VeltFile $url $exe
        # | Out-Host: Ausgaben anzeigen statt sie in den Rueckgabewert von Confirm-Rust zu mischen.
        & $exe -y --default-toolchain stable --profile minimal -c rustfmt -c clippy | Out-Host
        if ($LASTEXITCODE -ne 0) { throw "velt-installer: rustup-Installation fehlgeschlagen ($LASTEXITCODE)" }
        $env:Path = "$(Join-Path $cargoHome 'bin');$env:Path"
        if (-not (Test-VeltCommand 'cargo')) { throw 'velt-installer: Rust installiert, aber cargo nicht gefunden' }
        Write-VeltOk "Rust installiert: $(Get-VeltOutput 'rustc' @('--version'))"
    }
    # $true = Rust da (oder jetzt installiert)
    function Confirm-Rust {
        if (Find-Cargo) {
            if (-not (Test-RustVersion)) {
                Write-VeltWarn "Rust ist zu alt - Velt braucht mindestens $msrv."
                if ((Test-VeltCommand 'rustup') -and (Read-VeltYesNo "Jetzt 'rustup update stable' ausfuehren?")) { & rustup update stable | Out-Host }
                else { Write-VeltWarn 'Bitte spaeter: rustup update stable' }
            }
            return $true
        }
        if ($NoRustup) { Write-VeltWarn 'Rust fehlt (-NoRustup). Velt-Apps bauen geht erst mit Rust: https://rustup.rs'; return $false }
        if (Read-VeltYesNo 'Velt-Apps brauchen Rust. Jetzt ueber rustup installieren (rund 250 MB)?') { Install-Rust; return $true }
        Write-VeltWarn 'Rust wird nicht installiert. Spaeter: winget install Rustlang.Rustup (oder https://rustup.rs)'
        return $false
    }
    function Confirm-Msvc {
        $rustHost = (Get-VeltOutput 'rustc' @('-vV') | Where-Object { $_ -like 'host:*' }) -replace '^host:\s*', ''
        if ($rustHost -and $rustHost -notlike '*-msvc') { return }
        if (Test-Msvc) { Write-VeltOk 'MSVC Build Tools gefunden'; return }
        $override = '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
        Write-VeltWarn 'Die MSVC Build Tools fehlen - ohne sie kann Rust unter Windows nichts linken.'
        # Nie unbeaufsichtigt (-Yes): mehrere GB und eine Admin-Abfrage.
        if ((-not $Yes) -and (Test-VeltCommand 'winget') -and (Read-VeltYesNo 'Jetzt mit winget installieren (einige GB, fragt nach Admin-Rechten)?')) {
            & winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override $override
        } else {
            Write-VeltWarn "Bitte installieren: winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override `"$override`""
        }
    }
    function Install-Binary([string]$source) {
        New-Item -ItemType Directory -Force -Path $Dir | Out-Null
        $dest = Join-Path $Dir 'velt.exe'
        $old = "$dest.old"
        if (Test-Path $dest) {
            $state.previous = "$(Get-VeltOutput $dest @('--version'))"
            # Eine laufende velt.exe (z. B. `velt self-update`) laesst sich nicht ueberschreiben, aber umbenennen.
            Remove-Item -Force $old -ErrorAction SilentlyContinue
            Move-Item -Force $dest $old
        }
        Copy-Item -Force $source $dest
        Remove-Item -Force $old -ErrorAction SilentlyContinue
        $state.installed = "$(Get-VeltOutput $dest @('--version'))"
    }
    # $true = installiert, $false = kein (passendes) fertiges Binary
    function Install-Prebuilt {
        $archive = "velt-$target.zip"
        Write-VeltInfo "Lade $base/$archive"
        $zip = Join-Path $tmp $archive
        try { Save-VeltFile "$base/$archive" $zip } catch {
            Write-VeltWarn "Kein fertiges Binary unter $base/$archive (noch kein Release?)."
            return $false
        }
        $sums = Join-Path $tmp 'SHA256SUMS'
        try { Save-VeltFile "$base/SHA256SUMS" $sums } catch { throw "velt-installer: SHA256SUMS fehlt unter $base - Binary nicht pruefbar, Abbruch" }
        $expected = ''
        foreach ($line in Get-Content $sums) {
            $parts = $line.Trim() -split '\s+'
            if ($parts.Count -ge 2 -and $parts[1].TrimStart('*') -eq $archive) { $expected = $parts[0].ToLower(); break }
        }
        if (-not $expected) { throw "velt-installer: $archive fehlt in SHA256SUMS - Abbruch" }
        $actual = (Get-FileHash -Algorithm SHA256 -Path $zip).Hash.ToLower()
        if ($expected -ne $actual) { throw "velt-installer: SHA-256 stimmt nicht fuer $archive (erwartet $expected, erhalten $actual) - Abbruch" }
        Write-VeltOk "SHA-256 geprueft ($archive)"
        $unpack = Join-Path $tmp 'unpacked'
        Expand-Archive -Path $zip -DestinationPath $unpack -Force
        $exe = Join-Path $unpack 'velt.exe'
        if (-not (Test-Path $exe)) { throw 'velt-installer: Im Archiv fehlt velt.exe' }
        $got = "$(Get-VeltOutput $exe @('--version'))"
        if (-not $got) { Write-VeltWarn 'Das fertige Binary startet auf diesem System nicht.'; return $false }
        if ($Version -ne 'latest' -and $got -ne "velt $Version") { throw "velt-installer: Erwartet velt $Version, das Binary meldet '$got' - Abbruch" }
        Install-Binary $exe
        return $true
    }
    function Install-WithCargo {
        $root = Join-Path $tmp 'cargo-root'
        $cargoArgs = @('install', 'velt-cli', '--locked', '--force', '--root', $root)
        if ($Version -ne 'latest') { $cargoArgs += @('--version', $Version) }
        Write-VeltInfo 'Baue velt aus den Quellen: cargo install velt-cli --locked (1-3 Minuten) ...'
        & cargo @cargoArgs
        if ($LASTEXITCODE -ne 0) {
            throw 'velt-installer: cargo install velt-cli fehlgeschlagen (siehe oben). Vor dem ersten Release: Repo klonen und .\install.ps1 -FromSource'
        }
        Install-Binary (Join-Path $root 'bin\velt.exe')
    }
    function Install-FromSource {
        $src = $SourceDir
        if (-not $src) { $src = if ($checkout) { $checkout } else { (Get-Location).Path } }
        if (-not (Test-Path (Join-Path $src 'crates\velt-cli\Cargo.toml'))) {
            throw "velt-installer: Kein Velt-Checkout unter $src (crates\velt-cli fehlt) - .\install.ps1 -FromSource -SourceDir <ordner>"
        }
        $src = (Resolve-Path $src).ProviderPath
        Write-VeltInfo "Baue velt aus $src (Release, 1-2 Minuten) ..."
        # VELT_BUILD_CHECKOUT: `velt new` nimmt dann diesen Checkout als velt-Quelle.
        $env:VELT_BUILD_CHECKOUT = $src
        Push-Location $src
        try { & cargo build --release -p velt-cli; $code = $LASTEXITCODE }
        finally { Pop-Location; Remove-Item Env:\VELT_BUILD_CHECKOUT -ErrorAction SilentlyContinue }
        if ($code -ne 0) { throw 'velt-installer: Build fehlgeschlagen' }
        $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $src 'target' }
        if (-not [IO.Path]::IsPathRooted($targetDir)) { $targetDir = Join-Path $src $targetDir }
        Install-Binary (Join-Path $targetDir 'release\velt.exe')
    }
    function Get-NormPath([string]$p) { return [Environment]::ExpandEnvironmentVariables($p).TrimEnd('\').ToLowerInvariant() }
    # $true = Benutzer-PATH geaendert
    function Add-UserPath([string]$entry) {
        $want = Get-NormPath $entry
        $inSession = @($env:Path -split ';' | Where-Object { $_ -and ((Get-NormPath $_) -eq $want) })
        if ($inSession.Count -eq 0) { $env:Path = "$entry;$env:Path" }
        if ($NoModifyPath) { return $false }
        # Direkt in der Registry, damit %USERPROFILE%-Eintraege (REG_EXPAND_SZ) erhalten bleiben.
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
        try {
            $current = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
            $entries = @($current -split ';' | Where-Object { $_ })
            if (@($entries | Where-Object { (Get-NormPath $_) -eq $want }).Count -gt 0) { return $false }
            $kind = [Microsoft.Win32.RegistryValueKind]::ExpandString
            if ($current) { $kind = $key.GetValueKind('Path') }
            $key.SetValue('Path', ((@($entry) + $entries) -join ';'), $kind)
        } finally { $key.Close() }
        # Neue Konsolen sehen den PATH sofort (WM_SETTINGCHANGE ueber eine Hilfsvariable ausloesen).
        [Environment]::SetEnvironmentVariable('VELT_INSTALLER_REFRESH', '1', 'User')
        [Environment]::SetEnvironmentVariable('VELT_INSTALLER_REFRESH', $null, 'User')
        return $true
    }

    $tmp = Join-Path ([IO.Path]::GetTempPath()) ('velt-installer-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Force -Path $tmp | Out-Null
    try {
        $shown = if ($Version -eq 'latest') { '(neueste Version)' } else { $Version }
        Write-VeltLine "Velt-Installer - velt $shown fuer Windows ($hostArch)"
        if ($hostArch -eq 'ARM64') { Write-VeltInfo 'ARM64: velt selbst laeuft per x64-Emulation; deine Apps baut Rust nativ.' }

        if ($FromSource) {
            if (-not (Confirm-Rust)) { throw 'velt-installer: Zum Bauen aus den Quellen braucht es Rust' }
            Confirm-Msvc
            Install-FromSource
        } else {
            $haveRust = Confirm-Rust
            if ($haveRust) { Confirm-Msvc }
            if (-not (Install-Prebuilt)) {
                if (-not $haveRust) { throw 'velt-installer: Kein fertiges Binary und kein Rust - erst Rust installieren (https://rustup.rs) oder mit VELT_YES=1 starten' }
                if ($checkout -and $Version -eq 'latest') {
                    # .\install.ps1 aus einem Checkout, aber (noch) kein Release: den Checkout bauen.
                    Write-VeltInfo 'Nehme stattdessen diesen Checkout - wie .\install.ps1 -FromSource'
                    Install-FromSource
                } else {
                    Install-WithCargo
                }
            }
        }
        $exePath = Join-Path $Dir 'velt.exe'
        if ($state.previous -and $state.previous -ne $state.installed) { Write-VeltOk "$($state.installed) installiert (vorher $($state.previous)): $exePath" }
        else { Write-VeltOk "$($state.installed) installiert: $exePath" }

        if (Add-UserPath $Dir) { Write-VeltOk "PATH (Benutzer) ergaenzt: $Dir - neue Konsolen finden velt sofort" }
        $first = Get-Command velt -CommandType Application -All -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($first -and ((Get-NormPath ([IO.Path]::GetDirectoryName($first.Path))) -ne (Get-NormPath $Dir))) {
            Write-VeltWarn "Achtung: $($first.Path) steht im PATH vor $Dir und wuerde gestartet - bitte entfernen."
        }
        if (-not $env:VELT_NO_DOCTOR -and (Test-VeltCommand 'cargo')) {
            Write-VeltLine ''
            & $exePath doctor
        }
        Write-VeltLine ''
        Write-VeltLine "Los geht's:"
        Write-VeltLine '  velt new meine-app'
        Write-VeltLine '  cd meine-app'
        Write-VeltLine '  cargo run      # der erste Build laedt und kompiliert rund 150 Crates (ein paar Minuten)'
    } finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}

if ($Help) {
    Get-Content $PSCommandPath -TotalCount 19 -ErrorAction SilentlyContinue | ForEach-Object { $_ -replace '^# ?', '' }
} else {
    Install-Velt -Yes $Yes.IsPresent -Version $Version -Dir $Dir -FromSource $FromSource.IsPresent `
        -SourceDir $SourceDir -NoModifyPath $NoModifyPath.IsPresent -NoRustup $NoRustup.IsPresent -ScriptRoot $PSScriptRoot
}
