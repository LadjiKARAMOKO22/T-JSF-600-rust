# run_tests.ps1 - Lance les tests d'integration automatiquement
# Usage: depuis le dossier server/, lancer: powershell -ExecutionPolicy Bypass -File .\run_tests.ps1

Write-Host "=== RTC API Tests ===" -ForegroundColor Cyan
Write-Host ""

# 1. Arreter tout processus serveur existant
Write-Host "[1/5] Arret des processus existants..." -ForegroundColor Yellow
Get-Process -Name "server" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2

# 2. Compiler tout (server + tests)
Write-Host "[2/5] Compilation (server + tests)..." -ForegroundColor Yellow
cargo build 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Host "  ERREUR: cargo build a echoue" -ForegroundColor Red
    cargo build 2>&1
    exit 1
}
cargo test --test api_tests --no-run 2>&1 | Out-Null
Write-Host "  Compilation OK" -ForegroundColor Green

# 3. Lancer le binaire serveur directement (PAS cargo run)
Write-Host "[3/5] Demarrage du serveur..." -ForegroundColor Yellow
$serverProc = Start-Process -FilePath ".\target\debug\server.exe" -PassThru -WindowStyle Hidden
Write-Host "  Serveur PID: $($serverProc.Id)" -ForegroundColor Gray

# 4. Attendre que le serveur soit pret (max 60s)
Write-Host "[4/5] Attente du serveur sur port 3001..." -ForegroundColor Yellow
$ready = $false
for ($i = 0; $i -lt 60; $i++) {
    Start-Sleep -Seconds 1
    try {
        $null = Invoke-WebRequest -Uri "http://localhost:3001/health" -TimeoutSec 2 -ErrorAction Stop
        $ready = $true
        Write-Host "  Serveur pret! ($($i+1)s)" -ForegroundColor Green
        break
    } catch {
        if ($i % 5 -eq 0) {
            Write-Host "  Attente... ($($i+1)s)" -ForegroundColor Gray
        }
    }
}

if (-not $ready) {
    Write-Host "ERREUR: Le serveur n'a pas demarre en 60s" -ForegroundColor Red
    Write-Host "Verifiez que PostgreSQL et MongoDB sont lances!" -ForegroundColor Red
    Stop-Process -Id $serverProc.Id -Force -ErrorAction SilentlyContinue
    exit 1
}

# 5. Lancer les tests
Write-Host "[5/5] Lancement des tests..." -ForegroundColor Yellow
Write-Host ""
cargo test --test api_tests -- --test-threads=1 2>&1 | ForEach-Object {
    $line = $_.ToString()
    if ($line -match "FAILED") {
        Write-Host $line -ForegroundColor Red
    } elseif ($line -match "\.\.\. ok$") {
        Write-Host $line -ForegroundColor Green
    } elseif ($line -match "test result") {
        Write-Host ""
        Write-Host $line -ForegroundColor Cyan
    } else {
        Write-Host $line
    }
}

# Cleanup
Write-Host ""
Write-Host "Nettoyage..." -ForegroundColor Yellow
Stop-Process -Id $serverProc.Id -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1
Write-Host "=== Termine ===" -ForegroundColor Cyan
