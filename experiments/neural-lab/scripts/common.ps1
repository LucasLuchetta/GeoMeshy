# Shared helpers (dot-source). Windows PowerShell 5.1 and PowerShell 7 compatible.
$ErrorActionPreference = 'Stop'
$Script:Lab = Split-Path -Parent $PSScriptRoot
$Script:NHome = if ($env:GEOMESHY_NEURAL_HOME) { $env:GEOMESHY_NEURAL_HOME } else { Join-Path $env:LOCALAPPDATA 'GeoMeshy\neural-lab' }
$Script:Py = Join-Path $Script:Lab '.venv\Scripts\python.exe'
function Write-Step($m) { Write-Host "==> $m" -ForegroundColor Cyan }
function Get-FileSha256($p) { (Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash.ToLower() }
function Invoke-Py {
    if (-not (Test-Path $Script:Py)) { throw "venv missing: run scripts\install.ps1 first" }
    $env:HF_HOME = Join-Path $Script:NHome 'hf'
    $env:HF_HUB_DISABLE_SYMLINKS_WARNING = '1'
    $env:PYTHONUNBUFFERED = '1'
    $env:PYTHONWARNINGS = 'ignore'
    Push-Location $Script:Lab
    try { & $Script:Py @args; if ($LASTEXITCODE -ne 0) { throw "python exited with $LASTEXITCODE" } } finally { Pop-Location }
}
