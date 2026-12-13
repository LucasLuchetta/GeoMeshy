<#
.SYNOPSIS  Install the GeoMeshy neural lab (CPU only). Idempotent; safe to re-run.
.DESCRIPTION
  Creates .venv (Python 3.12), installs pinned CPU-only dependencies, clones TripoSR at a pinned
  commit into the persistent cache, downloads + SHA-256-verifies the TripoSR weights, runs the hardware diagnosis. Nothing heavy ever enters Git.
  Cache: %LOCALAPPDATA%\GeoMeshy\neural-lab (override with GEOMESHY_NEURAL_HOME).
#>
param([switch]$SkipWeights, [switch]$Force)
. "$PSScriptRoot\common.ps1"
$cfg = Get-Content (Join-Path $Lab 'configs\default.json') -Raw | ConvertFrom-Json
$t = $cfg.triposr
New-Item -ItemType Directory -Force -Path $NHome, "$NHome\src", "$NHome\weights\triposr" | Out-Null

Write-Step 'Python 3.12 virtual environment'

if (-not (Test-Path $Py)) { & py -3.12 -m venv "$Lab\.venv"; if ($LASTEXITCODE -ne 0) { throw 'Python 3.12 not found (py -3.12)' } }
& $Py -m pip install --quiet --upgrade pip
Write-Step 'CPU-only PyTorch + pinned dependencies'
& $Py -m pip install --quiet 'torch==2.5.1' --index-url https://download.pytorch.org/whl/cpu
if ($LASTEXITCODE -ne 0) { throw 'torch CPU install failed' }
$req = Get-Content "$Lab\requirements.txt" | Where-Object { $_ -and $_ -notmatch '^\s*#' -and $_ -notmatch '^torch' }
& $Py -m pip install --quiet @req
if ($LASTEXITCODE -ne 0) { throw 'dependency install failed' }
if ($LASTEXITCODE -ne 0) { throw "pip install failed" }
& $Py -m pip check
if ($LASTEXITCODE -ne 0) { throw "Dependency check failed" }
& $Py -m pip freeze | Set-Content -Encoding utf8 "$Lab\requirements.lock.txt"

Write-Step "TripoSR source @ $($t.src_commit.Substring(0,8))"
$src = "$NHome\src\TripoSR"
if (-not (Test-Path "$src\tsr")) { git clone --quiet $t.src_repo $src; if ($LASTEXITCODE -ne 0) { throw 'git clone failed' } }
git -C $src fetch --quiet --depth 1 origin $t.src_commit 2>$null
git -C $src checkout --quiet $t.src_commit
if ($LASTEXITCODE -ne 0) { throw 'pinned TripoSR commit not available' }

if (-not $SkipWeights) {
    Write-Step 'TripoSR weights (MIT, ~1.7 GB, resumable)'
    $w = "$NHome\weights\triposr"
    $base = "https://huggingface.co/$($t.hf_repo)/resolve/$($t.hf_revision)"
    foreach ($f in 'config.yaml', 'model.ckpt') {
        if (-not (Test-Path "$w\$f") -or $Force) { & curl.exe -L -C - --retry 5 --fail -o "$w\$f" "$base/$f"; if ($LASTEXITCODE -ne 0) { throw "download failed: $f" } }
    }
    $meta = Invoke-RestMethod "https://huggingface.co/api/models/$($t.hf_repo)/tree/$($t.hf_revision)"
    $want = ($meta | Where-Object path -eq 'model.ckpt').lfs.oid
    $got = Get-FileSha256 "$w\model.ckpt"
    if (-not $want -or $want -ne $got) { throw "model.ckpt checksum mismatch ($got != $want); delete it and re-run" }
    Write-Host "model.ckpt sha256 verified: $got"
    # The DINO image encoder (facebook/dino-vitb16, ~340 MB) is fetched by transformers into the cache on first use.
    & $Py -c "import os; os.environ['HF_HOME']=r'$NHome\hf'; os.environ['HF_HUB_DISABLE_SYMLINKS_WARNING']='1'; from huggingface_hub import snapshot_download; snapshot_download('$($t.dino_repo)', allow_patterns=['*.json','*.safetensors'], revision='main')"
    if ($LASTEXITCODE -ne 0) { throw 'DINO download failed' }
}

Write-Step 'Hardware diagnosis'
Invoke-Py -m neural_lab.hardware
Write-Host 'Install complete. Next: python -m neural_lab.finish --help' -ForegroundColor Green
