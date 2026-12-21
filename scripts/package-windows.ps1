# Run from the repository on Windows x64. Only the files below enter the archive.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$release = Join-Path $root 'release'
$job = Join-Path $root ('tmp\package-' + [Guid]::NewGuid().ToString('N'))
$stage = Join-Path $job 'PocketFit'
$rustTarget = Join-Path $root 'tmp\windows-target'
$previousFlags = $env:CARGO_ENCODED_RUSTFLAGS
$previousStrip = $env:CARGO_PROFILE_RELEASE_STRIP
$hostInfo = (rustc --version --verbose | Select-String '^host: x86_64-pc-windows-(gnu|msvc)$')
if (-not $hostInfo) { throw 'Use a Windows x64 Rust toolchain' }
New-Item -ItemType Directory -Path $stage | Out-Null
if (-not (Test-Path -LiteralPath $release)) {
    New-Item -ItemType Directory -Path $release | Out-Null
}
Push-Location -LiteralPath $root
try {
    Set-Location -LiteralPath (Join-Path $root 'frontend')
    npm.cmd ci
    if ($LASTEXITCODE) { throw 'Client dependency installation failed' }
    npm.cmd run build
    if ($LASTEXITCODE) { throw 'Client build failed' }
    Set-Location -LiteralPath (Join-Path $root 'backend')
    $env:CARGO_ENCODED_RUSTFLAGS = @(
        "--remap-path-prefix=$root=/pocketfit",
        "--remap-path-prefix=$env:USERPROFILE=/builder"
    ) -join [char]31
    $env:CARGO_PROFILE_RELEASE_STRIP = 'symbols'
    cargo build --locked --release --target-dir $rustTarget -p pocketfit-server
    if ($LASTEXITCODE) { throw 'Rust build failed' }
    node ../scripts/rust-notices.mjs $stage
    if ($LASTEXITCODE) { throw 'A third-party notice needs review' }
    Copy-Item -LiteralPath (Join-Path $rustTarget 'release\pocketfit-server.exe') -Destination $stage
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination $stage
    Copy-Item -LiteralPath (Join-Path $root 'frontend\dist') -Destination (Join-Path $stage 'web') -Recurse
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-readme.txt') -Destination (Join-Path $stage 'README.txt')
    $launch = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'START.cmd')
    Set-Content -LiteralPath (Join-Path $stage 'START.cmd') -Encoding Ascii -Value $launch

    $all = Get-ChildItem -LiteralPath $stage -Force -Recurse -File
    foreach ($item in $all) {
        $name = $item.FullName.Substring($stage.Length + 1).Replace('\', '/')
        if ($name -notmatch '^(LICENSE|START\.cmd|README\.txt|pocketfit-server\.exe|server-notices\.txt|rust-library/(COPYRIGHT-library\.html|licenses/[\w.-]+\.txt)|web/(index\.html|notices\.txt|sw\.js|icon-(180|192|512)\.png|pocket\.svg|pocketfit-target\.pdf|manifest\.webmanifest|assets/[\w.-]+\.(js|css|woff2)|samples/(camp|stripe|shoppers)\.webp|samples/(camp|stripe)-scan\.jpg))$') {
            throw "Unexpected package entry $name"
        }
    }
    $zip = Join-Path $release 'PocketFit-Windows-x64.zip'
    Compress-Archive -LiteralPath $stage -DestinationPath $zip -CompressionLevel Optimal -Force
    $sha = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    Set-Content -LiteralPath ($zip + '.sha256') -Value ($sha + '  ' + (Split-Path $zip -Leaf)) -Encoding Ascii
    Write-Output "Built $zip with $($all.Count) files"
    Write-Output "SHA-256 $sha"
}
finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previousFlags
    $env:CARGO_PROFILE_RELEASE_STRIP = $previousStrip
    Pop-Location
}
