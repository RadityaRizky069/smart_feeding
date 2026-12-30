$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)

function Get-AquaSetting($name, $fallback) {
    $value = [Environment]::GetEnvironmentVariable($name)
    if ($null -ne $value) { return $value }
    foreach ($line in Get-Content -LiteralPath '.env' -Encoding UTF8) {
        if ($line -match "^\s*$name\s*=\s*(.*?)\s*(?:\s+#.*)?$") {
            return $Matches[1].Trim('"', "'")
        }
    }
    return $fallback
}

function Test-AquaReady {
    try {
        $health = Invoke-RestMethod -Uri "$url/api/health" -TimeoutSec 2 -MaximumRedirection 0
        if ($health.status -ne 'ok' -or $health.mode -ne 'thingspeak') { return $false }
        $page = Invoke-WebRequest -UseBasicParsing -Uri "$url/" -TimeoutSec 2 -MaximumRedirection 0
        return $page.Content -match '<title>\s*AquaSense'
    } catch { return $false }
}

function Open-AquaDashboard {
    Write-Host "AquaSense siap di $url/" -ForegroundColor Green
    try { Start-Process -FilePath "$url/" }
    catch { Write-Warning "Buka $url/ secara manual di browser." }
}

try {
    if (-not (Test-Path -LiteralPath '.env')) {
        throw 'Salin .env.example menjadi .env dan isi konfigurasi ThingSpeak terlebih dahulu.'
    }
    $address = Get-AquaSetting 'AQUASENSE_HOST' '127.0.0.1'
    $port = [uint16](Get-AquaSetting 'AQUASENSE_PORT' '8080')
    if ($address -eq '0.0.0.0') { $address = '127.0.0.1' }
    if ($address -eq '[::]') { $address = '[::1]' }
    if (-not $port -or [Uri]::CheckHostName($address) -notin 'IPv4','IPv6') {
        throw 'Periksa AQUASENSE_HOST dan AQUASENSE_PORT di .env.'
    }
    $url = "http://${address}:$port"
    Write-Host "Memeriksa AquaSense di $url/ ..."
    if (Test-AquaReady) {
        Open-AquaDashboard
        exit 0
    }

    if (-not (Get-Command cargo.exe -ErrorAction SilentlyContinue)) {
        throw 'Pasang Rust dari https://rustup.rs/ lalu jalankan ulang.'
    }
    if (-not (Get-Command trunk.exe -ErrorAction SilentlyContinue)) {
        throw 'Jalankan cargo install trunk lalu coba lagi.'
    }
    Write-Host '[1/3] Menyiapkan backend. Build pertama membutuhkan internet.'
    cargo build -p aquasense-backend --target-dir target
    if ($LASTEXITCODE -ne 0) { throw 'Build backend gagal. Periksa pesan Cargo di atas dan koneksi internet.' }

    Write-Host '[2/3] Menyiapkan website ...'
    trunk build
    if ($LASTEXITCODE -ne 0) { throw 'Build website gagal. Pastikan rustup target add wasm32-unknown-unknown sudah dijalankan.' }

    Write-Host '[3/3] Menjalankan server. Biarkan jendela ini terbuka. Tekan Ctrl+C untuk berhenti.'
    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = (Resolve-Path -LiteralPath 'target\debug\aquasense-backend.exe').Path
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    # Serve this build from Trunk.toml's output directory, even with a deployment .env.
    $start.EnvironmentVariables['AQUASENSE_STATIC_DIR'] = 'dist'
    $server = [Diagnostics.Process]::Start($start)
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(45)
        while (-not $server.HasExited) {
            if (Test-AquaReady) {
                Open-AquaDashboard
                $server.WaitForExit()
                break
            }
            if ([DateTime]::UtcNow -gt $deadline) { throw "Website belum siap di $url/. Periksa log server." }
            Start-Sleep -Milliseconds 400
        }
        if ($server.ExitCode -ne 0) { throw "Server berhenti. Periksa konfigurasi .env dan penggunaan port $port." }
    } finally {
        if (-not $server.HasExited -and -not $server.WaitForExit(2000)) { $server.Kill() }
        $server.Dispose()
    }
} catch {
    Write-Host $_.Exception.Message -ForegroundColor Red
    exit 1
}
