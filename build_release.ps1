# 1. Build release binary
Write-Host "Building Rust Printer Server (Release Mode)..." -ForegroundColor Yellow
cargo build --release

Get-FileHash -Path $destMsi -Algorithm SHA256

if ($LASTEXITCODE -ne 0) {
    Write-Host "`n[ERROR] Cargo build failed." -ForegroundColor Red
    exit 1
}

# 2. Ensure application folder exists
$outputDir = "application"
if (!(Test-Path -Path $outputDir)) {
    New-Item -ItemType Directory -Path $outputDir | Out-Null
}

# 3. Build MSI Installer using cargo-wix (auto-detect WiX v3.14 bin path)
Write-Host "`nBuilding MSI Installer..." -ForegroundColor Yellow
$wixBin = "C:\Program Files (x86)\WiX Toolset v3.14\bin"

if (Test-Path "$wixBin\candle.exe") {
    cargo wix --no-build --nocapture -b "$wixBin"
} else {
    cargo wix --no-build --nocapture
}

if ($LASTEXITCODE -eq 0) {
    $msiFile = Get-ChildItem -Path "target\wix\*.msi" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($msiFile) {
        $timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
        $destMsi = Join-Path $outputDir "RustPrinterServer_v1.4.0_$timestamp.msi"
        Copy-Item -Path $msiFile.FullName -Destination $destMsi -Force
        Write-Host "`n[OK] MSI Installer created: $destMsi" -ForegroundColor Green
    }
} else {
    Write-Host "`n[ERROR] MSI build failed." -ForegroundColor Red
    exit 1
}