# Velt installer for Windows - installs the `velt` CLI.
#
#   irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1 | iex
#
# With options (the scriptblock form passes parameters through the pipe):
#   & ([scriptblock]::Create((irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1))) -Yes -Version 0.2.0
#   $env:VELT_YES = '1'; irm .../install.ps1 | iex     # the same with environment variables
#   .\install.ps1 -FromSource                         # build this checkout instead of downloading
#   .\install.ps1 -Uninstall                          # remove velt again
#
# What it does: downloads the prebuilt binary (x86_64; runs on ARM64 through emulation) from the
# GitHub release and checks its SHA-256. Without a prebuilt binary it falls back to
# `cargo install velt-cli --locked` (or builds the checkout it was started from). If Rust is missing
# it offers rustup; if the MSVC Build Tools are missing it shows the winget command and offers to run
# it. Running it again is safe.
#
# Parameters (environment variable in brackets, for `irm | iex`):
#   -Yes (VELT_YES=1)                 never ask; installs Rust if it is missing
#   -Version 0.2.0 (VELT_VERSION)     a specific version instead of the latest
#   -Dir <folder> (VELT_INSTALL_DIR)  install folder, default %USERPROFILE%\.cargo\bin
#   -NoModifyPath (VELT_NO_MODIFY_PATH=1)  leave the user PATH alone
#   -NoRustup (VELT_NO_RUSTUP=1)      never install Rust
#   -InstallBuildTools (VELT_INSTALL_BUILD_TOOLS=1)  install missing MSVC Build Tools without asking
#   -FromSource [-SourceDir <folder>] build from a Velt checkout instead of downloading
#   -Uninstall (VELT_UNINSTALL=1)     remove velt (and its PATH entry, if the folder is then empty)
# More: VELT_REPO=owner/name, VELT_INSTALL_BASE=<url> (mirror/rehearsal), VELT_RUSTUP_URL=<url>,
#       VELT_NO_DOCTOR=1, VELT_ASCII=1 (plain ASCII output), NO_COLOR=1
#
# Works with Windows PowerShell 5.1 and PowerShell 7. Deliberately pure ASCII (5.1 reads files
# without a BOM as ANSI) and no `exit` in an interactive session (with `irm | iex` it would close the
# console window).

param(
    [switch]$Yes,
    [string]$Version = $env:VELT_VERSION,
    [string]$Dir = $env:VELT_INSTALL_DIR,
    [switch]$FromSource,
    [string]$SourceDir = '',
    [switch]$NoModifyPath,
    [switch]$NoRustup,
    [switch]$InstallBuildTools,
    [switch]$Uninstall,
    [switch]$Help
)

function Install-Velt {
    # The installer talks to a person: Write-Host is the point. Parameters are used by the nested functions.
    [Diagnostics.CodeAnalysis.SuppressMessageAttribute('PSAvoidUsingWriteHost', '')]
    [Diagnostics.CodeAnalysis.SuppressMessageAttribute('PSReviewUnusedParameter', '')]
    param(
        [bool]$Yes, [string]$Version, [string]$Dir, [bool]$FromSource, [string]$SourceDir,
        [bool]$NoModifyPath, [bool]$NoRustup, [bool]$InstallBuildTools, [bool]$Uninstall,
        [string]$ScriptRoot, [hashtable]$Result
    )
    # Must match `repository` in Cargo.toml - scripts/release.sh checks this before every release.
    $defaultRepo = 'velt-rs/velt'
    # rust-version from Cargo.toml
    $msrv = '1.89'
    $docsUrl = 'https://velt.edgarkessler.de'
    $buildToolsId = 'Microsoft.VisualStudio.2022.BuildTools'
    $buildToolsOverride = '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'

    # Only inside this function - with `irm | iex` nothing leaks into the user's session.
    $ErrorActionPreference = 'Stop'
    $PSNativeCommandUseErrorActionPreference = $false
    $ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest's own progress bar is very slow
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $inv = [Globalization.CultureInfo]::InvariantCulture
    $clock = [Diagnostics.Stopwatch]::StartNew()

    if ($env:VELT_YES) { $Yes = $true }
    if ($env:VELT_NO_MODIFY_PATH) { $NoModifyPath = $true }
    if ($env:VELT_NO_RUSTUP) { $NoRustup = $true }
    if ($env:VELT_INSTALL_BUILD_TOOLS) { $InstallBuildTools = $true }
    if ($env:VELT_UNINSTALL) { $Uninstall = $true }
    $repo = if ($env:VELT_REPO) { $env:VELT_REPO } else { $defaultRepo }
    if (-not $Version) { $Version = 'latest' }
    $Version = $Version.TrimStart('v')
    $base = $env:VELT_INSTALL_BASE
    if ($base) { $base = $base.TrimEnd('/') }
    elseif ($Version -eq 'latest') { $base = "https://github.com/$repo/releases/latest/download" }
    else { $base = "https://github.com/$repo/releases/download/v$Version" }
    if ($env:VELT_INSTALL_BASE) {
        $u = $null
        if (-not [uri]::TryCreate($base, [UriKind]::Absolute, [ref]$u)) { throw 'VELT_INSTALL_BASE is not a valid absolute URL' }
        $allowed = ($u.Scheme -eq 'https') -or ($u.Scheme -eq 'file') -or ($u.Scheme -eq 'http' -and $u.IsLoopback -and -not $u.UserInfo)
        if (-not $allowed) { throw 'VELT_INSTALL_BASE must be https:// (only local tests may use http://127.0.0.1 or file://)' }
    }

    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
    $cargoBin = Join-Path $cargoHome 'bin'
    if (-not $Dir) { $Dir = $cargoBin }
    $exePath = ''   # set in the main block, once $Dir is resolved
    $target = 'x86_64-pc-windows-msvc'
    $hostArch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
    $archLabel = switch ($hostArch) { 'AMD64' { 'x64' } 'ARM64' { 'ARM64' } default { $hostArch } }
    # Started as `powershell -File`/`-Command` (a process of its own) rather than in the user's window?
    $cmdLineArgs = [Environment]::GetCommandLineArgs()
    $ownProcess = [bool](@($cmdLineArgs | Where-Object { $_ -match '^[-/](c|com\w*|f|fi\w*|e|ec|enc\w*)$' }).Count) -and
        -not [bool](@($cmdLineArgs | Where-Object { $_ -match '^[-/]noe\w*$' }).Count)
    $Result.ownProcess = $ownProcess
    $checkout = ''
    if ($ScriptRoot -and (Test-Path (Join-Path $ScriptRoot 'crates\velt-cli\Cargo.toml'))) { $checkout = $ScriptRoot }
    # Installation state (a hashtable, so the nested functions can write to it).
    $state = @{ previous = ''; installed = ''; pathAdded = $false; pathOk = $true; rust = $false; doctor = '' }

    # ------------------------------------------------------------------ output

    $outRedirected = $false
    $inRedirected = $false
    try { $outRedirected = [Console]::IsOutputRedirected; $inRedirected = [Console]::IsInputRedirected } catch { $outRedirected = $true }
    # Unicode marks only where they render: Windows Terminal, VS Code, ConEmu, SSH clients and the
    # Windows 11 console; an old console font or a redirected OEM code page gets ASCII.
    $unicode = $false
    if (-not $env:VELT_ASCII) {
        if ($outRedirected) {
            try { $unicode = [Console]::OutputEncoding.CodePage -eq 65001 } catch { $unicode = $false }
        } elseif ($Host.Name -ne 'ConsoleHost') {
            $unicode = $true
        } else {
            $unicode = [bool]($env:WT_SESSION -or $env:TERM_PROGRAM -or $env:ConEmuANSI -eq 'ON' -or $env:SSH_CONNECTION -or
                ([Environment]::OSVersion.Version.Build -ge 22000))
        }
    }
    $color = -not $env:NO_COLOR
    $live = (-not $outRedirected) -and ($Host.Name -eq 'ConsoleHost') -and (-not $env:CI)
    if ($unicode) {
        $mark = @{ ok = [string][char]0x2713; warn = '!'; fail = [string][char]0x2717; run = [string][char]0x203A; ask = '?' }
        $dot = [string][char]0x00B7; $arrow = [string][char]0x2192; $full = [char]0x2588; $empty = [char]0x2591
    } else {
        $mark = @{ ok = '+'; warn = '!'; fail = 'x'; run = '>'; ask = '?' }
        $dot = '-'; $arrow = '->'; $full = '#'; $empty = '.'
    }
    $markColor = @{ ok = 'Green'; warn = 'Yellow'; fail = 'Red'; run = 'Cyan'; ask = 'Cyan' }

    function Write-VeltPart([string]$text, [string]$fg = '') {
        if ($color -and $fg) { Write-Host -NoNewline $text -ForegroundColor $fg } else { Write-Host -NoNewline $text }
    }
    # One step line:  "  <mark> <text>  <detail>"
    function Write-VeltStep([string]$kind, [string]$text, [string]$detail = '') {
        Write-VeltPart '  '
        Write-VeltPart $mark[$kind] $markColor[$kind]
        Write-VeltPart " $text"
        if ($detail) { Write-VeltPart "  $detail" 'DarkGray' }
        Write-Host ''
    }
    # Hint below a step: a command to copy (cyan) or an explanation (gray).
    function Write-VeltHint([string]$text, [switch]$Command) {
        if ($Command) { Write-VeltPart '      '; Write-VeltPart $text 'Cyan'; Write-Host '' }
        else { Write-VeltPart "      $text" 'DarkGray'; Write-Host '' }
    }
    function Clear-VeltLine {
        if (-not $live) { return }
        $w = 79
        try { $w = [Math]::Max(20, [Console]::WindowWidth - 1) } catch { $w = 79 }
        Write-Host -NoNewline ("`r" + (' ' * $w) + "`r")
    }
    function Format-VeltSize([long]$bytes) {
        if ($bytes -ge 1MB) { return [string]::Format($inv, '{0:0.0} MB', $bytes / 1MB) }
        return [string]::Format($inv, '{0:0} KB', [Math]::Max(1, $bytes / 1KB))
    }
    function Format-VeltTime([double]$seconds) {
        if ($seconds -ge 60) { return [string]::Format($inv, '{0}m {1:00}s', [Math]::Floor($seconds / 60), $seconds % 60) }
        return [string]::Format($inv, '{0:0.0}s', $seconds)
    }
    function Read-VeltYesNo([string]$question) {
        if ($Yes) { return $true }
        if ($inRedirected) { return $false }   # nobody can answer - never hang (CI, ssh without a terminal)
        Write-VeltPart '  '
        Write-VeltPart $mark.ask $markColor.ask
        Write-VeltPart " $question "
        Write-VeltPart '[Y/n] ' 'DarkGray'
        try { $answer = Read-Host } catch { Write-Host ''; return $false }
        return ($answer -eq '' -or $answer -match '^\s*[YyJj]')
    }
    # A failure with a one-line reason and a one-line fix; caught at the end of Install-Velt.
    function Exit-VeltInstall([string]$message, [string]$hint = '') {
        $ex = New-Object System.Exception $message
        $ex.Data['VeltHint'] = $hint
        throw $ex
    }

    # ------------------------------------------------------------------ helpers

    function Test-VeltCommand([string]$cmd) { return [bool](Get-Command $cmd -CommandType Application -ErrorAction SilentlyContinue) }
    # Run a program and capture stdout as UTF-8 (velt and rustc print UTF-8; PowerShell would decode
    # it with the OEM code page). Returns @{ code; out } or $null if it does not start.
    function Invoke-VeltCapture {
        param([string]$exe, [string[]]$argList = @(), [int]$timeoutMs = 120000)
        $path = $exe
        if (-not [IO.Path]::IsPathRooted($exe)) {
            $cmd = Get-Command $exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
            if (-not $cmd) { return $null }
            $path = $cmd.Source
        }
        $psi = New-Object Diagnostics.ProcessStartInfo
        $psi.FileName = $path
        $psi.Arguments = (@($argList | ForEach-Object { if ($_ -match '[\s"]') { '"' + ($_ -replace '"', '\"') + '"' } else { $_ } }) -join ' ')
        $psi.UseShellExecute = $false
        $psi.CreateNoWindow = $true
        $psi.RedirectStandardOutput = $true
        $psi.RedirectStandardError = $true
        $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
        $psi.StandardErrorEncoding = [Text.Encoding]::UTF8
        try { $p = [Diagnostics.Process]::Start($psi) } catch { return $null }
        $errTask = $p.StandardError.ReadToEndAsync()
        $outTask = $p.StandardOutput.ReadToEndAsync()
        if (-not $p.WaitForExit($timeoutMs)) {
            try { $p.Kill() } catch { $null = $_ }
            return $null
        }
        $p.WaitForExit()
        $null = $errTask.Wait(5000)
        return @{ code = $p.ExitCode; out = $outTask.Result.Trim() }
    }
    # First line of a program's output if it exits with 0, else ''.
    function Get-VeltLine([string]$exe, [string[]]$argList = @()) {
        $r = Invoke-VeltCapture $exe $argList 30000
        if (-not $r -or $r.code -ne 0 -or -not $r.out) { return '' }
        return ($r.out -split "`r?`n")[0].Trim()
    }
    # Run a program in this console (its own output and progress bars stay as they are).
    function Invoke-VeltLive([string]$exe, [string]$argLine, [string]$workDir = '') {
        $opts = @{ FilePath = $exe; NoNewWindow = $true; Wait = $true; PassThru = $true }
        if ($argLine) { $opts.ArgumentList = $argLine }
        if ($workDir) { $opts.WorkingDirectory = $workDir }
        $p = Start-Process @opts
        return $p.ExitCode
    }
    function Show-VeltProgress([string]$label, [long]$done, [long]$total) {
        if ($total -gt 0) {
            $width = 24
            $filled = [int][Math]::Floor($width * [Math]::Min(1, $done / $total))
            $bar = ([string]$full * $filled) + ([string]$empty * ($width - $filled))
            $text = "  $($mark.run) $label  $bar  $(Format-VeltSize $done) / $(Format-VeltSize $total)"
        } else {
            $text = "  $($mark.run) $label  $(Format-VeltSize $done)"
        }
        Write-Host -NoNewline "`r$text"
    }
    # Download with a compact one-line progress bar (only on a real console). Returns the size.
    function Save-VeltFile([string]$url, [string]$file, [string]$label = '') {
        try {
            $req = [Net.HttpWebRequest]::Create($url)
            $req.UserAgent = 'velt-installer'
            $req.Timeout = 30000
            $req.ReadWriteTimeout = 60000
            $proxy = [Net.WebRequest]::GetSystemWebProxy()
            $proxy.Credentials = [Net.CredentialCache]::DefaultCredentials
            $req.Proxy = $proxy
            $resp = $req.GetResponse()
            try {
                $total = $resp.ContentLength
                $in = $resp.GetResponseStream()
                $out = [IO.File]::Create($file)
                $done = 0L
                $tick = [Diagnostics.Stopwatch]::StartNew()
                try {
                    $buf = New-Object byte[] 65536
                    while (($n = $in.Read($buf, 0, $buf.Length)) -gt 0) {
                        $out.Write($buf, 0, $n)
                        $done += $n
                        if ($live -and $label -and $tick.ElapsedMilliseconds -ge 80) { Show-VeltProgress $label $done $total; $tick.Restart() }
                    }
                } finally { $out.Dispose(); $in.Dispose() }
            } finally { $resp.Close() }
            if ($live -and $label) { Clear-VeltLine }
            return $done
        } catch {
            if ($live -and $label) { Clear-VeltLine }
            $first = $_
            $status = 0
            $we = $first.Exception
            while ($we -and -not ($we -is [Net.WebException])) { $we = $we.InnerException }
            if ($we -and $we.Response) { try { $status = [int]$we.Response.StatusCode } catch { $status = 0 } }
            if ($status -ge 400) {
                $ex = New-Object System.Exception "HTTP $status for $url"
                $ex.Data['VeltStatus'] = $status
                throw $ex
            }
            # Second try the plain way (some proxies only work with Invoke-WebRequest's defaults).
            try { Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $file -UserAgent 'velt-installer' } catch { throw $first }
            return (Get-Item $file).Length
        }
    }
    function Get-VeltErrorText($err) {
        $e = $err.Exception
        while ($e.InnerException -and ($e -is [Management.Automation.MethodInvocationException] -or $e.Message -match '^Exception calling')) { $e = $e.InnerException }
        return $e.Message.Trim()
    }
    function Get-NormPath([string]$p) { return [Environment]::ExpandEnvironmentVariables($p).TrimEnd('\').ToLowerInvariant() }

    # ------------------------------------------------------------------ Rust and MSVC

    function Find-Cargo {
        if (Test-VeltCommand 'cargo') { return $true }
        if (Test-Path (Join-Path $cargoBin 'cargo.exe')) { $env:Path = "$cargoBin;$env:Path"; return $true }
        return $false
    }
    function Get-RustVersion {
        $line = Get-VeltLine 'rustc' @('--version')
        if ($line -match '^rustc (\d+\.\d+\.\d+\S*)') { return $Matches[1] }
        return ''
    }
    function Test-RustVersion([string]$v) {
        if (-not ($v -match '^(\d+)\.(\d+)')) { return $false }
        $need = $msrv.Split('.')
        $major = [int]$Matches[1]; $minor = [int]$Matches[2]
        return ($major -gt [int]$need[0]) -or ($major -eq [int]$need[0] -and $minor -ge [int]$need[1])
    }
    # Display name of an installed Visual Studio / Build Tools with the C++ tools, or ''.
    function Find-Msvc {
        if (-not ${env:ProgramFiles(x86)}) { return '' }
        $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
        if (-not (Test-Path $vswhere)) { return '' }
        $component = if ($hostArch -eq 'ARM64') { 'Microsoft.VisualStudio.Component.VC.Tools.ARM64' } else { 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64' }
        $r = Invoke-VeltCapture $vswhere @('-latest', '-products', '*', '-requires', $component, '-property', 'displayName') 30000
        if (-not $r -or $r.code -ne 0 -or -not $r.out) { return '' }
        return ($r.out -split "`r?`n")[0].Trim()
    }
    function Install-Rust {
        $rustTarget = if ($hostArch -eq 'ARM64') { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
        $url = if ($env:VELT_RUSTUP_URL) { $env:VELT_RUSTUP_URL } else { "https://static.rust-lang.org/rustup/dist/$rustTarget/rustup-init.exe" }
        $exe = Join-Path $tmp 'rustup-init.exe'
        try { $null = Save-VeltFile $url $exe 'Downloading rustup-init.exe' }
        catch { Exit-VeltInstall "Could not download rustup ($(Get-VeltErrorText $_))" 'Install Rust yourself: winget install Rustlang.Rustup  (or https://rustup.rs)' }
        Write-VeltStep 'run' 'Installing Rust with rustup' '(stable, minimal profile - a few minutes)'
        Write-Host ''
        $code = Invoke-VeltLive $exe '-y --default-toolchain stable --profile minimal -c rustfmt -c clippy'
        Write-Host ''
        if ($code -ne 0) { Exit-VeltInstall "rustup failed (exit code $code)" 'Install Rust yourself: winget install Rustlang.Rustup  (or https://rustup.rs)' }
        $env:Path = "$cargoBin;$env:Path"
        if (-not (Test-VeltCommand 'cargo')) { Exit-VeltInstall 'Rust was installed, but cargo is not on PATH' 'Open a new terminal and run the installer again.' }
        Write-VeltStep 'ok' "Rust $(Get-RustVersion) installed"
    }
    # $true = Rust is there (or now installed)
    function Confirm-Rust {
        if (Find-Cargo) {
            $v = Get-RustVersion
            if (Test-RustVersion $v) {
                Write-VeltStep 'ok' "Rust $v"
            } else {
                $shown = if ($v) { "Rust $v is older than $msrv" } else { 'Could not read the Rust version' }
                Write-VeltStep 'warn' $shown "(Velt needs Rust $msrv or newer)"
                if ((Test-VeltCommand 'rustup') -and (Read-VeltYesNo "Run 'rustup update stable' now?")) {
                    $null = Invoke-VeltLive 'rustup' 'update stable'
                    $v = Get-RustVersion
                    if (Test-RustVersion $v) { Write-VeltStep 'ok' "Rust $v" } else { Write-VeltHint 'Update later:'; Write-VeltHint 'rustup update stable' -Command }
                } else {
                    Write-VeltHint 'Update later:'
                    Write-VeltHint 'rustup update stable' -Command
                }
            }
            return $true
        }
        if ($NoRustup) {
            Write-VeltStep 'warn' 'Rust not found' '(not installing it: -NoRustup)'
            Write-VeltHint 'Velt apps are Rust programs. Install Rust later:'
            Write-VeltHint 'winget install Rustlang.Rustup' -Command
            return $false
        }
        Write-VeltStep 'warn' 'Rust not found' '(Velt apps are Rust programs)'
        if (Read-VeltYesNo 'Install Rust now with rustup? (about 250 MB)') { Install-Rust; return $true }
        Write-VeltHint 'Install Rust later (or run this installer with VELT_YES=1):'
        Write-VeltHint 'winget install Rustlang.Rustup' -Command
        return $false
    }
    function Confirm-Msvc {
        $rustHost = ''
        $vv = Invoke-VeltCapture 'rustc' @('-vV') 30000
        if ($vv -and $vv.code -eq 0) { $rustHost = (($vv.out -split "`r?`n") | Where-Object { $_ -like 'host:*' }) -replace '^host:\s*', '' }
        if ($rustHost -and $rustHost -notlike '*-msvc') { return }
        $found = Find-Msvc
        if ($found) { Write-VeltStep 'ok' 'MSVC Build Tools' "($found)"; return }
        $cmdLine = "winget install --id $buildToolsId -e --override `"$buildToolsOverride`""
        Write-VeltStep 'warn' 'MSVC Build Tools not found' '(Rust needs their linker on Windows)'
        $canWinget = Test-VeltCommand 'winget'
        # Never unattended unless asked for (-InstallBuildTools): several GB and an admin prompt.
        $run = $false
        if ($canWinget -and $InstallBuildTools) { $run = $true }
        elseif ($canWinget -and -not $Yes) {
            Write-VeltHint 'Install them with:'
            Write-VeltHint $cmdLine -Command
            $run = Read-VeltYesNo 'Run this now? (2-3 GB download, asks for admin rights)'
        }
        if ($run) {
            Write-VeltStep 'run' 'Installing the MSVC Build Tools with winget' '(a Visual Studio Installer window shows the progress)'
            Write-Host ''
            $code = Invoke-VeltLive 'winget' "install --id $buildToolsId -e --accept-package-agreements --accept-source-agreements --override `"$buildToolsOverride`""
            Write-Host ''
            $found = Find-Msvc
            if ($found) { Write-VeltStep 'ok' 'MSVC Build Tools installed' "($found)"; return }
            Write-VeltStep 'warn' "The Build Tools installation did not finish (winget exit code $code)"
            Write-VeltHint 'Try again in a terminal, then check with velt doctor:'
            Write-VeltHint $cmdLine -Command
            return
        }
        if ($Yes -or -not $canWinget) {
            Write-VeltHint 'Install them with:'
            Write-VeltHint $cmdLine -Command
            if ($Yes -and $canWinget) { Write-VeltHint '(or run this installer with -InstallBuildTools / VELT_INSTALL_BUILD_TOOLS=1)' }
            if (-not $canWinget) { Write-VeltHint '(winget is missing: https://visualstudio.microsoft.com/visual-cpp-build-tools/)' }
        } else {
            Write-VeltHint 'Run the command above later, then: velt doctor'
        }
    }

    # ------------------------------------------------------------------ install velt

    function Install-Binary([string]$source) {
        try { New-Item -ItemType Directory -Force -Path $Dir | Out-Null }
        catch { Exit-VeltInstall "Cannot create $Dir ($(Get-VeltErrorText $_))" 'Choose another folder: -Dir <folder> (or VELT_INSTALL_DIR)' }
        $old = "$exePath.old"
        try {
            if (Test-Path $exePath) {
                $state.previous = (Get-VeltLine $exePath @('--version')) -replace '^velt\s+', ''
                # A running velt.exe (e.g. `velt self-update`) cannot be overwritten, but renamed.
                Remove-Item -Force $old -ErrorAction SilentlyContinue
                Move-Item -Force $exePath $old
            }
            Copy-Item -Force $source $exePath
        } catch {
            Exit-VeltInstall "Cannot write $exePath ($(Get-VeltErrorText $_))" 'Close running velt processes (velt dev) and try again, or choose another folder with -Dir.'
        }
        Remove-Item -Force $old -ErrorAction SilentlyContinue
        $state.installed = (Get-VeltLine $exePath @('--version')) -replace '^velt\s+', ''
    }
    # $true = installed, $false = no (usable) prebuilt binary
    function Install-Prebuilt {
        $archive = "velt-$target.zip"
        $zip = Join-Path $tmp $archive
        $watch = [Diagnostics.Stopwatch]::StartNew()
        try { $size = Save-VeltFile "$base/$archive" $zip "Downloading $archive" } catch {
            if ($_.Exception.Data['VeltStatus'] -eq 404) { Write-VeltStep 'warn' 'No prebuilt binary for this version' "(not found: $base/$archive)" }
            else { Write-VeltStep 'warn' 'Could not download the prebuilt binary' "($(Get-VeltErrorText $_))" }
            return $false
        }
        Write-VeltStep 'ok' "Downloaded $archive" "($(Format-VeltSize $size) in $(Format-VeltTime $watch.Elapsed.TotalSeconds))"
        $sums = Join-Path $tmp 'SHA256SUMS'
        try { $null = Save-VeltFile "$base/SHA256SUMS" $sums } catch {
            Exit-VeltInstall "SHA256SUMS is missing at $base - cannot verify the download" 'Try again later, or report it: https://github.com/velt-rs/velt/issues'
        }
        $expected = ''
        foreach ($line in Get-Content $sums) {
            $parts = $line.Trim() -split '\s+'
            if ($parts.Count -ge 2 -and $parts[1].TrimStart('*') -eq $archive) { $expected = $parts[0].ToLower(); break }
        }
        if (-not $expected) { Exit-VeltInstall "$archive is not listed in SHA256SUMS - cannot verify the download" 'Try again later, or report it: https://github.com/velt-rs/velt/issues' }
        $actual = (Get-FileHash -Algorithm SHA256 -Path $zip).Hash.ToLower()
        if ($expected -ne $actual) {
            Exit-VeltInstall "Checksum mismatch for $archive (expected $expected, got $actual)" 'The download was damaged or altered on the way (proxy?). Try again on another network.'
        }
        Write-VeltStep 'ok' 'Verified SHA-256 checksum'
        $unpack = Join-Path $tmp 'unpacked'
        try { Expand-Archive -Path $zip -DestinationPath $unpack -Force } catch { Exit-VeltInstall "Cannot unpack $archive ($(Get-VeltErrorText $_))" 'Try again; if it keeps failing, report it: https://github.com/velt-rs/velt/issues' }
        $exe = Join-Path $unpack 'velt.exe'
        if (-not (Test-Path $exe)) { Exit-VeltInstall "velt.exe is missing in $archive" 'Report it: https://github.com/velt-rs/velt/issues' }
        $got = Get-VeltLine $exe @('--version')
        if (-not $got) { Write-VeltStep 'warn' 'The prebuilt binary does not start on this system'; return $false }
        if ($Version -ne 'latest' -and $got -ne "velt $Version") { Exit-VeltInstall "Expected velt $Version, but the binary says '$got'" "Check the version, or install the latest: leave out -Version / VELT_VERSION." }
        Install-Binary $exe
        return $true
    }
    function Install-WithCargo {
        $root = Join-Path $tmp 'cargo-root'
        $cargoArgs = "install velt-cli --locked --force --root `"$root`""
        if ($Version -ne 'latest') { $cargoArgs += " --version $Version" }
        Write-VeltStep 'run' 'Building velt from source' '(cargo install velt-cli --locked, 1-3 minutes)'
        Write-Host ''
        $code = Invoke-VeltLive 'cargo' $cargoArgs
        Write-Host ''
        if ($code -ne 0) { Exit-VeltInstall 'cargo install velt-cli failed (see the output above)' 'Fix the error shown by cargo, or clone the repository and run .\install.ps1 -FromSource' }
        Install-Binary (Join-Path $root 'bin\velt.exe')
    }
    function Install-FromSource {
        $src = $SourceDir
        if (-not $src) { $src = if ($checkout) { $checkout } else { (Get-Location).Path } }
        if (-not (Test-Path (Join-Path $src 'crates\velt-cli\Cargo.toml'))) {
            Exit-VeltInstall "No Velt checkout at $src (crates\velt-cli is missing)" '.\install.ps1 -FromSource -SourceDir <folder>'
        }
        $src = (Resolve-Path $src).ProviderPath
        Write-VeltStep 'run' "Building velt from $src" '(release build, 1-2 minutes)'
        Write-Host ''
        # VELT_BUILD_CHECKOUT: `velt new` then uses this checkout as the velt source.
        $env:VELT_BUILD_CHECKOUT = $src
        try { $code = Invoke-VeltLive 'cargo' 'build --release -p velt-cli' $src }
        finally { Remove-Item Env:\VELT_BUILD_CHECKOUT -ErrorAction SilentlyContinue }
        Write-Host ''
        if ($code -ne 0) { Exit-VeltInstall 'Building velt failed (see the output above)' 'Fix the error shown by cargo, then run the installer again.' }
        $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $src 'target' }
        if (-not [IO.Path]::IsPathRooted($targetDir)) { $targetDir = Join-Path $src $targetDir }
        Install-Binary (Join-Path $targetDir 'release\velt.exe')
    }

    # ------------------------------------------------------------------ PATH

    function Open-VeltEnvKey { return [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true) }
    # Tell running programs (Explorer, new terminals) that the environment changed.
    function Send-VeltEnvChange {
        [Environment]::SetEnvironmentVariable('VELT_INSTALLER_REFRESH', '1', 'User')
        [Environment]::SetEnvironmentVariable('VELT_INSTALLER_REFRESH', $null, 'User')
    }
    # $true = user PATH changed
    function Register-VeltUserPath([string]$entry) {
        $want = Get-NormPath $entry
        $inSession = @($env:Path -split ';' | Where-Object { $_ -and ((Get-NormPath $_) -eq $want) })
        if ($inSession.Count -eq 0) { $env:Path = "$entry;$env:Path" }
        if ($NoModifyPath) { return $false }
        # Directly in the registry, so %USERPROFILE% entries (REG_EXPAND_SZ) stay as they are.
        $key = Open-VeltEnvKey
        try {
            $current = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
            $entries = @($current -split ';' | Where-Object { $_ })
            if (@($entries | Where-Object { (Get-NormPath $_) -eq $want }).Count -gt 0) { return $false }
            $kind = [Microsoft.Win32.RegistryValueKind]::ExpandString
            if ($current) { $kind = $key.GetValueKind('Path') }
            $key.SetValue('Path', ((@($entry) + $entries) -join ';'), $kind)
        } finally { $key.Close() }
        Send-VeltEnvChange
        return $true
    }
    # $true = removed from the user PATH
    function Unregister-VeltUserPath([string]$entry) {
        $want = Get-NormPath $entry
        $env:Path = (@($env:Path -split ';' | Where-Object { $_ -and ((Get-NormPath $_) -ne $want) }) -join ';')
        $key = Open-VeltEnvKey
        try {
            $current = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
            $entries = @($current -split ';' | Where-Object { $_ })
            $keep = @($entries | Where-Object { (Get-NormPath $_) -ne $want })
            if ($keep.Count -eq $entries.Count) { return $false }
            $key.SetValue('Path', ($keep -join ';'), $key.GetValueKind('Path'))
        } finally { $key.Close() }
        Send-VeltEnvChange
        return $true
    }
    function Test-VeltUserPath([string]$entry) {
        $want = Get-NormPath $entry
        $user = [string][Environment]::GetEnvironmentVariable('Path', 'User')
        $machine = [string][Environment]::GetEnvironmentVariable('Path', 'Machine')
        return [bool](@("$user;$machine" -split ';' | Where-Object { $_ -and ((Get-NormPath $_) -eq $want) }).Count)
    }

    # ------------------------------------------------------------------ velt doctor

    function Invoke-VeltDoctor {
        $r = Invoke-VeltCapture $exePath @('doctor', '--json') 120000
        $report = $null
        if ($r -and $r.out) { try { $report = $r.out | ConvertFrom-Json } catch { $report = $null } }
        if (-not $report -or $null -eq $report.checks) {
            Write-VeltStep 'warn' 'velt doctor did not run' '(check your setup with: velt doctor)'
            $state.doctor = 'unknown'
            return
        }
        $checks = @($report.checks)
        $bad = @($checks | Where-Object { $_.status -eq 'error' })
        $warn = @($checks | Where-Object { $_.status -eq 'warn' })
        $passed = $checks.Count - $bad.Count - $warn.Count
        if ($bad.Count -gt 0) {
            $what = if ($bad.Count -eq 1) { '1 problem blocks' } else { "$($bad.Count) problems block" }
            Write-VeltStep 'fail' "velt doctor: $what building apps" "($passed of $($checks.Count) checks passed)"
            $state.doctor = 'blocked'
        } elseif ($warn.Count -gt 0) {
            $what = if ($warn.Count -eq 1) { '1 warning' } else { "$($warn.Count) warnings" }
            Write-VeltStep 'warn' "velt doctor: ready, $what" "($passed of $($checks.Count) checks passed)"
            $state.doctor = 'warn'
        } else {
            Write-VeltStep 'ok' 'velt doctor: ready to build apps' "(all $($checks.Count) checks passed)"
            $state.doctor = 'ok'
        }
        foreach ($c in @($bad) + @($warn)) {
            $kind = if ($c.status -eq 'error') { 'fail' } else { 'warn' }
            Write-VeltPart '      '
            Write-VeltPart $mark[$kind] $markColor[$kind]
            Write-VeltPart " $($c.title)"
            if ($c.detail) { Write-VeltPart "  $($c.detail)" 'DarkGray' }
            Write-Host ''
            if ($c.fix) { Write-VeltPart "        $arrow "  'DarkGray'; Write-VeltPart "$($c.fix)" 'Cyan'; Write-Host '' }
        }
    }

    # ------------------------------------------------------------------ uninstall

    function Uninstall-Velt {
        Write-Host ''
        Write-VeltPart '  Velt' 'Cyan'; Write-VeltPart ' uninstaller'; Write-VeltPart "  $dot  $Dir" 'DarkGray'; Write-Host ''
        Write-Host ''
        if (-not (Test-Path $exePath)) {
            Write-VeltStep 'warn' "velt is not installed in $Dir"
            $other = Get-Command velt -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($other) {
                Write-VeltHint "There is one at $($other.Source). To remove that one:"
                Write-VeltHint "& ([scriptblock]::Create((irm https://github.com/$repo/releases/latest/download/install.ps1))) -Uninstall -Dir '$([IO.Path]::GetDirectoryName($other.Source))'" -Command
            }
            Write-Host ''
            return
        }
        $was = (Get-VeltLine $exePath @('--version')) -replace '^velt\s+', ''
        try { Remove-Item -Force $exePath } catch {
            Exit-VeltInstall "Cannot remove $exePath ($(Get-VeltErrorText $_))" 'Close running velt processes (velt dev, velt mcp) and try again.'
        }
        Remove-Item -Force "$exePath.old" -ErrorAction SilentlyContinue
        $shown = if ($was) { "velt $was" } else { 'velt' }
        Write-VeltStep 'ok' "Removed $shown" "($exePath)"
        # The PATH entry only goes if the folder is now empty - ~/.cargo/bin also holds cargo itself.
        $left = @(Get-ChildItem -Force -Path $Dir -ErrorAction SilentlyContinue)
        if ($left.Count -eq 0) {
            if (Unregister-VeltUserPath $Dir) { Write-VeltStep 'ok' "Removed $Dir from your user PATH" }
            Remove-Item -Force $Dir -ErrorAction SilentlyContinue
        } elseif ((Get-NormPath $Dir) -eq (Get-NormPath $cargoBin)) {
            Write-VeltStep 'ok' "Kept $Dir on PATH" '(cargo and your other Rust tools live there)'
        }
        Write-Host ''
        Write-VeltPart '  Velt is uninstalled.' 'Green'
        if ((Test-VeltCommand 'rustup') -or (Test-Path (Join-Path $cargoBin 'rustup.exe'))) {
            Write-VeltPart '  Rust stays installed; to remove it too: ' 'DarkGray'; Write-VeltPart 'rustup self uninstall' 'Cyan'
        }
        Write-Host ''
        Write-Host ''
    }

    # ------------------------------------------------------------------ main

    $tmp = Join-Path ([IO.Path]::GetTempPath()) ('velt-installer-' + [Guid]::NewGuid().ToString('N'))
    try {
        if ($PSVersionTable.PSVersion.Major -lt 5) { Exit-VeltInstall 'PowerShell 5.1 or newer is required' 'Update Windows PowerShell, or install PowerShell 7: winget install Microsoft.PowerShell' }
        # `velt self-update` passes its own folder as \\?\C:\... - PowerShell cannot handle that prefix.
        if ($Dir.StartsWith('\\?\UNC\')) { $Dir = '\\' + $Dir.Substring(8) }
        elseif ($Dir.StartsWith('\\?\')) { $Dir = $Dir.Substring(4) }
        # Relative to the PowerShell location (the .NET working directory often differs).
        try { $Dir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Dir).TrimEnd('\') }
        catch { Exit-VeltInstall "Invalid install folder: $Dir" 'Pass a normal folder path with -Dir (or VELT_INSTALL_DIR).' }
        $exePath = Join-Path $Dir 'velt.exe'
        if ($Uninstall) { Uninstall-Velt; return }
        New-Item -ItemType Directory -Force -Path $tmp | Out-Null

        # The version for the header: pinned, or what the release says it is (tiny file, best effort).
        $shownVersion = $Version
        if ($Version -eq 'latest' -and -not $FromSource) {
            $vf = Join-Path $tmp 'VERSION'
            try { $null = Save-VeltFile "$base/VERSION" $vf; $shownVersion = ((Get-Content $vf -TotalCount 1) -replace '^v', '').Trim() } catch { $shownVersion = 'latest' }
            if (-not ($shownVersion -match '^\d+\.\d+')) { $shownVersion = 'latest' }
        }
        if ($FromSource) { $shownVersion = 'from source' }
        Write-Host ''
        Write-VeltPart '  Velt' 'Cyan'
        Write-VeltPart ' installer'
        $sub = if ($shownVersion -match '^\d') { "velt $shownVersion" } else { "velt ($shownVersion)" }
        Write-VeltPart "  $dot  $sub $dot Windows $archLabel" 'DarkGray'
        Write-Host ''
        Write-Host ''
        if ($hostArch -eq 'ARM64') { Write-VeltStep 'ok' 'Windows on ARM' '(velt runs through x64 emulation; Rust builds your apps natively)' }

        if ($FromSource) {
            if (-not (Confirm-Rust)) { Exit-VeltInstall 'Building from source needs Rust' 'Install Rust (winget install Rustlang.Rustup), then run the installer again.' }
            $state.rust = $true
            Confirm-Msvc
            Install-FromSource
        } else {
            $state.rust = Confirm-Rust
            if ($state.rust) { Confirm-Msvc }
            if (-not (Install-Prebuilt)) {
                if (-not $state.rust) { Exit-VeltInstall 'No prebuilt binary and no Rust to build one' 'Install Rust first (winget install Rustlang.Rustup), or run the installer with VELT_YES=1.' }
                if ($checkout -and $Version -eq 'latest') {
                    # .\install.ps1 from a checkout, but no release (yet): build the checkout.
                    Write-VeltStep 'run' 'Using this checkout instead' '(like .\install.ps1 -FromSource)'
                    Install-FromSource
                } else {
                    Install-WithCargo
                }
            }
        }
        $note = ''
        if ($state.previous -and $state.previous -ne $state.installed) { $note = "(updated from $($state.previous))" }
        elseif ($state.previous) { $note = '(reinstalled)' }
        Write-VeltStep 'ok' "Installed velt $($state.installed)" ("$exePath  $note".TrimEnd())

        $state.pathAdded = Register-VeltUserPath $Dir
        if ($state.pathAdded) { Write-VeltStep 'ok' "Added $Dir to your user PATH" }
        elseif (Test-VeltUserPath $Dir) { Write-VeltStep 'ok' "$Dir is on your PATH" }
        else {
            $state.pathOk = $false
            Write-VeltStep 'warn' "$Dir is not on your PATH" '(-NoModifyPath)'
            Write-VeltHint 'Add it to PATH yourself, or call velt with its full path.'
        }
        $first = Get-Command velt -CommandType Application -All -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($first -and ((Get-NormPath ([IO.Path]::GetDirectoryName($first.Source))) -ne (Get-NormPath $Dir))) {
            Write-VeltStep 'warn' "Another velt comes first on PATH: $($first.Source)"
            Write-VeltHint 'Delete it, or move the new folder to the front of PATH - otherwise `velt` starts the old one.'
        }
        if (-not $env:VELT_NO_DOCTOR -and (Test-VeltCommand 'cargo')) { Invoke-VeltDoctor }

        # ---- finish
        Write-Host ''
        $elapsed = Format-VeltTime $clock.Elapsed.TotalSeconds
        if ($state.doctor -eq 'blocked') {
            Write-VeltPart "  velt $($state.installed) is installed" 'Yellow'
            Write-VeltPart " $dot fix the problems marked $($mark.fail) above, then run: " 'DarkGray'; Write-VeltPart 'velt doctor' 'Cyan'
        } elseif (-not $state.rust) {
            Write-VeltPart "  velt $($state.installed) is installed" 'Yellow'
            Write-VeltPart " $dot install Rust to build apps (below)" 'DarkGray'
        } else {
            Write-VeltPart "  velt $($state.installed) is ready" 'Green'
            Write-VeltPart " $dot installed in $elapsed" 'DarkGray'
        }
        Write-Host ''
        Write-Host ''
        Write-VeltPart '  Next steps' ; Write-Host ''
        $steps = @()
        if (-not $state.rust) { $steps += , @('winget install Rustlang.Rustup', 'install Rust') }
        $steps += , @('velt new my-app', 'create a project')
        $steps += , @('cd my-app', '')
        $steps += , @('velt dev', 'run it with live reload (first build: a few minutes)')
        foreach ($s in $steps) {
            # Short commands share one comment column; long ones just get two spaces.
            Write-VeltPart ('    ' + $s[0].PadRight([Math]::Max(18, $s[0].Length + 2))) 'Cyan'
            if ($s[1]) { Write-VeltPart $s[1] 'DarkGray' }
            Write-Host ''
        }
        Write-Host ''
        Write-VeltPart '  Docs  '; Write-VeltPart $docsUrl 'Cyan'; Write-VeltPart "  $dot  offline: " 'DarkGray'; Write-VeltPart 'velt docs' 'Cyan'
        Write-Host ''
        if ($state.pathAdded) {
            Write-Host ''
            if ($ownProcess) { Write-VeltPart '  Open a new terminal to use velt (the PATH changed).' 'Yellow' }
            else { Write-VeltPart '  velt works in this window; terminals that were already open need a restart (the PATH changed).' 'DarkGray' }
            Write-Host ''
        }
        Write-Host ''
    } catch {
        if ($live) { Clear-VeltLine }
        $msg = Get-VeltErrorText $_
        $hint = ''
        if ($_.Exception.Data -and $_.Exception.Data.Contains('VeltHint')) { $hint = [string]$_.Exception.Data['VeltHint'] }
        Write-Host ''
        Write-VeltPart '  '
        Write-VeltPart $mark.fail 'Red'
        Write-VeltPart ' error: ' 'Red'
        Write-VeltPart $msg
        Write-Host ''
        if ($hint) { Write-VeltPart "    $arrow $hint" 'DarkGray'; Write-Host '' }
        Write-Host ''
        $Result.code = 1
        $Result.error = $msg
    } finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}

if ($Help) {
    Write-Output @'
Velt installer for Windows

  irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1 | iex
  & ([scriptblock]::Create((irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1))) -Yes

Options (environment variable in brackets):
  -Yes                  never ask; installs Rust if it is missing        (VELT_YES=1)
  -Version <v>          a specific version instead of the latest         (VELT_VERSION)
  -Dir <folder>         install folder, default %USERPROFILE%\.cargo\bin (VELT_INSTALL_DIR)
  -NoModifyPath         leave the user PATH alone                        (VELT_NO_MODIFY_PATH=1)
  -NoRustup             never install Rust                               (VELT_NO_RUSTUP=1)
  -InstallBuildTools    install missing MSVC Build Tools without asking  (VELT_INSTALL_BUILD_TOOLS=1)
  -FromSource [-SourceDir <folder>]   build from a Velt checkout instead of downloading
  -Uninstall            remove velt again                                (VELT_UNINSTALL=1)

More: VELT_REPO=owner/name, VELT_INSTALL_BASE=<url>, VELT_RUSTUP_URL=<url>, VELT_NO_DOCTOR=1,
      VELT_ASCII=1, NO_COLOR=1
Docs: https://velt.edgarkessler.de/docs/start/installation/
'@
} else {
    $veltResult = @{ code = 0; error = ''; ownProcess = $false }
    Install-Velt -Yes $Yes.IsPresent -Version $Version -Dir $Dir -FromSource $FromSource.IsPresent `
        -SourceDir $SourceDir -NoModifyPath $NoModifyPath.IsPresent -NoRustup $NoRustup.IsPresent `
        -InstallBuildTools $InstallBuildTools.IsPresent -Uninstall $Uninstall.IsPresent `
        -ScriptRoot $PSScriptRoot -Result $veltResult | Out-Null
    if ($veltResult.code -ne 0) {
        # A failed install must fail scripts and CI. `exit` is safe when this runs as a file or in a
        # `powershell -c "..."` process of its own - never in an interactive window (it would close it).
        # Run as the file itself (.\install.ps1)? Inside `iex` $MyInvocation is the caller's - their
        # script must not end just because the installer failed.
        $veltAsFile = $MyInvocation.MyCommand.Path -and ([string]$MyInvocation.MyCommand.ScriptBlock -match 'function Install-Velt \{')
        if ($veltAsFile -or $veltResult.ownProcess) { exit $veltResult.code }
        $global:LASTEXITCODE = $veltResult.code
    }
}
