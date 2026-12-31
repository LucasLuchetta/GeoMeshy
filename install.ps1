# Installs the geomeshy command on Windows:
#   irm https://raw.githubusercontent.com/LucasLuchetta/GeoMeshy/main/install.ps1 | iex
# GEOMESHY_BIN changes the folder. Uses the ready file of the latest release, or cargo when there is none.
& {
    $ErrorActionPreference = 'Stop'
    $repo = 'https://github.com/LucasLuchetta/GeoMeshy'
    $url = if ($env:GEOMESHY_URL) { $env:GEOMESHY_URL } else { "$repo/releases/latest/download" }
    $bin = if ($env:GEOMESHY_BIN) { $env:GEOMESHY_BIN } else { Join-Path $env:LOCALAPPDATA 'GeoMeshy\bin' }
    $tmp = Join-Path ([IO.Path]::GetTempPath()) "geomeshy-$PID"
    New-Item -ItemType Directory -Force $tmp, $bin | Out-Null
    try {
        curl.exe -fsSL "$url/geomeshy-windows-x86_64.zip" -o "$tmp\geomeshy.zip"
        if ($LASTEXITCODE -eq 0) {
            Expand-Archive "$tmp\geomeshy.zip" $tmp -Force
            $exe = "$tmp\geomeshy.exe"
        } elseif (Get-Command cargo -ErrorAction SilentlyContinue) {
            Write-Host 'No ready file yet; compiling it, which takes a few minutes.'
            cargo install --locked --git $repo geomeshy-cli --bin geomeshy --root "$tmp\cargo"
            if ($LASTEXITCODE -ne 0) { throw 'cargo could not compile geomeshy' }
            $exe = "$tmp\cargo\bin\geomeshy.exe"
        } else {
            throw 'No ready file yet. Install Rust from https://rustup.rs and run this again.'
        }
        Copy-Item $exe "$bin\geomeshy.exe" -Force
        Write-Host "Installed $bin\geomeshy.exe"
        $path = [Environment]::GetEnvironmentVariable('Path', 'User')
        if (($path -split ';') -notcontains $bin) {
            [Environment]::SetEnvironmentVariable('Path', "$bin;$path", 'User')
            Write-Host 'Added it to your PATH; terminals opened from now on will find it.'
        }
        if (($env:Path -split ';') -notcontains $bin) { $env:Path = "$bin;$env:Path" }
    } finally {
        Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
    }
}
