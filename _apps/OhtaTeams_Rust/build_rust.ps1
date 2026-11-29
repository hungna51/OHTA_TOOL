param(
    [switch]$InstallToolchain,
    [switch]$CadCraft,
    [switch]$TestOnly
)

$ErrorActionPreference = "Stop"
$RustRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent (Split-Path -Parent $RustRoot)
$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if (Test-Path $CargoBin) {
    $env:PATH = "$CargoBin;$env:PATH"
}

function Get-CDriveFreeGB {
    $c = [IO.DriveInfo]::GetDrives() | Where-Object { $_.IsReady -and $_.Name -eq "C:\" } | Select-Object -First 1
    if ($null -eq $c) { return 0.0 }
    return [math]::Round($c.AvailableFreeSpace / 1GB, 2)
}

function Find-MsvcVCTools {
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere)) { return $null }
    $path = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($path)) { return $null }
    return $path.Trim()
}

$rustupExe = Join-Path $CargoBin "rustup.exe"
$cargoExe  = Join-Path $CargoBin "cargo.exe"
$dxExe     = Join-Path $CargoBin "dx.exe"

if ($InstallToolchain) {
    Write-Host "=== [1/3] Kiem tra & cai dat bo cong cu Rust (MSVC + Dioxus) ===" -ForegroundColor Cyan
    $freeGB = Get-CDriveFreeGB
    if ($freeGB -lt 8.0) {
        throw "O dia C:\ chi con trong $freeGB GB (can toi thieu ~8-12 GB de cai bo cong cu Rust + VS C++ Build Tools). Hay don bot o C:\ roi chay lai lenh nay."
    }

    if (-not (Test-Path $rustupExe)) {
        Write-Host "Dang cai Rustup..." -ForegroundColor Yellow
        winget install --id Rustlang.Rustup --exact --silent --accept-package-agreements --accept-source-agreements
        if ($LASTEXITCODE -ne 0) { throw "Cai Rustup that bai!" }
    } else {
        Write-Host "  [OK] Da co rustup.exe" -ForegroundColor Green
    }

    Write-Host "Dang kiem tra va cai toolchain stable-x86_64-pc-windows-msvc + rustfmt + clippy + rust-analyzer..." -ForegroundColor Yellow
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    & $rustupExe run stable-x86_64-pc-windows-msvc rustc --version 2>&1 | Out-Null
    $rcExit = $LASTEXITCODE
    if ($rcExit -ne 0) {
        & $rustupExe toolchain uninstall stable-x86_64-pc-windows-msvc 2>&1 | Out-Null
        $tcDir = Join-Path $env:USERPROFILE ".rustup\toolchains\stable-x86_64-pc-windows-msvc"
        if (Test-Path $tcDir) { Remove-Item $tcDir -Recurse -Force -ErrorAction SilentlyContinue }
        & $rustupExe toolchain install stable-x86_64-pc-windows-msvc
        $rcExit = $LASTEXITCODE
    } else {
        Write-Host "  [OK] Da co toolchain stable-x86_64-pc-windows-msvc" -ForegroundColor Green
    }
    $ErrorActionPreference = $prevEap
    if ($rcExit -ne 0) { throw "Khong cai duoc toolchain stable-x86_64-pc-windows-msvc!" }
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    & $rustupExe default stable-x86_64-pc-windows-msvc
    $defExit = $LASTEXITCODE
    if ($defExit -eq 0) {
        & $rustupExe component add rustfmt clippy rust-analyzer
        $compExit = $LASTEXITCODE
    } else { $compExit = $defExit }
    $ErrorActionPreference = $prevEap
    if ($defExit -ne 0) { throw "Khong dat duoc toolchain mac dinh!" }
    if ($compExit -ne 0) { throw "Khong cai duoc component rustfmt/clippy/rust-analyzer!" }

    if (-not (Test-Path $dxExe)) {
        $binstallExe = Join-Path $CargoBin "cargo-binstall.exe"
        if (-not (Test-Path $binstallExe)) {
            $zipTmp = Join-Path $env:TEMP "cargo-binstall-msvc.zip"
            Write-Host "Dang tai cargo-binstall..." -ForegroundColor Yellow
            Invoke-WebRequest -Uri "https://github.com/cargo-bins/cargo-binstall/releases/latest/download/cargo-binstall-x86_64-pc-windows-msvc.zip" -OutFile $zipTmp -UseBasicParsing
            Expand-Archive -Path $zipTmp -DestinationPath $CargoBin -Force
            Remove-Item $zipTmp -Force -ErrorAction SilentlyContinue
        }
        Write-Host "Dang cai dioxus-cli..." -ForegroundColor Yellow
        & $binstallExe dioxus-cli -y
        if ($LASTEXITCODE -ne 0) {
            & $cargoExe install dioxus-cli --locked
            if ($LASTEXITCODE -ne 0) { throw "Cai dioxus-cli that bai!" }
        }
    } else {
        Write-Host "  [OK] Da co dx.exe" -ForegroundColor Green
    }

    Write-Host "Dang tai san cac thu vien crates (cargo fetch)..." -ForegroundColor Yellow
    & $cargoExe fetch --manifest-path (Join-Path $RustRoot "Cargo.toml")
    if ($LASTEXITCODE -ne 0) { throw "cargo fetch that bai!" }

    $vsPath = Find-MsvcVCTools
    if (-not $vsPath) {
        Write-Host "Dang cai Visual Studio 2022 Build Tools (Desktop C++ + Windows SDK) — bam Yes neu Windows hoi UAC..." -ForegroundColor Yellow
        winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --accept-package-agreements --accept-source-agreements --override "--passive --wait --norestart --nocache --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
        $wgExit = $LASTEXITCODE
        if ($wgExit -ne 0 -and $wgExit -ne 3010) {
            if ($wgExit -eq -1978335226 -or $wgExit -eq 1602) {
                Write-Host "  [CHO QUYEN ADMIN] Da cai xong 100% Rust (rustc, cargo), dioxus-cli (dx) va thu vien crates!" -ForegroundColor Green
                Write-Host "  Buoc Visual Studio C++ Build Tools can quyen Admin (UAC bi huy / het 30s cho)." -ForegroundColor Yellow
                Write-Host "  Hay mo PowerShell (Run as Administrator) tai OHTA_TOOL va chay 1 lenh sau de hoan tat link.exe + build .exe:" -ForegroundColor Cyan
                Write-Host "    powershell -ExecutionPolicy Bypass -File _apps\OhtaTeams_Rust\build_rust.ps1 -InstallToolchain" -ForegroundColor White
                exit 2
            }
            throw "Cai Visual Studio Build Tools that bai (ma thoat: $wgExit)."
        }
        $vsPath = Find-MsvcVCTools
        if (-not $vsPath) {
            throw "Chua tim thay VC.Tools.x86.x64 sau khi cai VS Build Tools."
        }
    } else {
        Write-Host "  [OK] Da co VS C++ Build Tools: $vsPath" -ForegroundColor Green
    }
}

if (-not (Test-Path $cargoExe)) {
    throw "Chua tim thay cargo.exe tai $cargoExe. Chay lai voi tham so -InstallToolchain."
}
$vsCheck = Find-MsvcVCTools
if (-not $vsCheck) {
    $freeGB = Get-CDriveFreeGB
    throw "Chua co Visual Studio C++ Build Tools (o C:\ hien con trong $freeGB GB). Giai phong toi thieu ~8-12 GB tren C:\ roi chay: powershell -ExecutionPolicy Bypass -File _apps\OhtaTeams_Rust\build_rust.ps1 -InstallToolchain"
}

# Day thu muc nhap target/ ra %LOCALAPPDATA% de OneDrive khong bi khoa file khi bien dich
$TargetDir = Join-Path $env:LOCALAPPDATA "OHTA_TOOL\rust-target"
if (-not (Test-Path $TargetDir)) { New-Item -ItemType Directory -Path $TargetDir -Force | Out-Null }
$env:CARGO_TARGET_DIR = $TargetDir

Push-Location $RustRoot
try {
    Write-Host "=== [2/3] Chay Unit Test Rust (cargo test --workspace) ===" -ForegroundColor Cyan
    & $cargoExe test --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test THAT BAI!" }
    if ($TestOnly) { return }

    Write-Host "=== [3/3] Bien dich Release & chep .exe ve OneDrive ===" -ForegroundColor Cyan
    & $cargoExe build --release --bins -p ohta-teams-app
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release THAT BAI!" }
    # MCP CadCraft co rao chan cho agent (.mcp.json o goc OHTA_TOOL, ADR 0012)
    & $cargoExe build --release -p ohta-teams-cad --bin ohta-cad-mcp
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release THAT BAI!" }

    $BinDir = Join-Path $RustRoot "bin"
    if (-not (Test-Path $BinDir)) { New-Item -ItemType Directory -Path $BinDir -Force | Out-Null }
    foreach ($exeName in @("OhtaTeams_Rust.exe", "cli-anything-ohta-teams.exe", "ohta-cad-mcp.exe")) {
        $SrcExe = Join-Path $TargetDir "release\$exeName"
        if (-not (Test-Path $SrcExe)) { throw "Thieu thanh pham sau build: $SrcExe" }
        $DestExe = Join-Path $BinDir $exeName
        Copy-Item -Path $SrcExe -Destination $DestExe -Force
        Write-Host "  [OK] Da xuat thanh pham ve OneDrive: $DestExe" -ForegroundColor Green
    }
    # App CadCraft cho nut "Mo trong CadCraft" (ADR 0012): build tu dung commit ghim trong crates\ohta-teams-cad (lau, chi khi -CadCraft)
    $CcRoot = Join-Path $env:LOCALAPPDATA "OHTA_TOOL\cadcraft"
    $CcExe = Join-Path $CcRoot "bin\cadcraft.exe"
    if ($CadCraft) {
        $rev = [regex]::Match((Get-Content (Join-Path $RustRoot "crates\ohta-teams-cad\Cargo.toml") -Raw), 'rev = "([0-9a-f]{40})"').Groups[1].Value
        if (-not $rev) { throw "Khong doc duoc rev CadCraft trong crates\ohta-teams-cad\Cargo.toml" }
        Write-Host "=== Build app CadCraft @ $rev ===" -ForegroundColor Cyan
        $env:CARGO_TARGET_DIR = Join-Path $TargetDir "cadcraft"
        & $cargoExe install --git https://github.com/storytold/cadcraft --rev $rev --locked cadcraft --root $CcRoot
        $env:CARGO_TARGET_DIR = $TargetDir
        if ($LASTEXITCODE -ne 0) { throw "Build CadCraft THAT BAI!" }
    }
    if (Test-Path $CcExe) {
        $CcBin = Join-Path $BinDir "cadcraft"
        New-Item -ItemType Directory -Path $CcBin -Force | Out-Null
        Copy-Item $CcExe (Join-Path $CcBin "cadcraft.exe") -Force
        Copy-Item (Join-Path $RustRoot "THIRD_PARTY_NOTICES.md"), (Join-Path $RustRoot "third_party\cadcraft\*") $CcBin -Force
        Write-Host "  [OK] Da chep app CadCraft: $CcBin" -ForegroundColor Green
    }
    Write-Host "  [OK] Thu muc tam Cargo giu ngoai OneDrive: $TargetDir" -ForegroundColor Gray
}
finally {
    Pop-Location
}
