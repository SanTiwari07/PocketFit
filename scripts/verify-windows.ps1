# Test the archive's actual launcher in a clean folder with an empty browser.
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$zip = Join-Path $root 'release\PocketFit-Windows-x64.zip'
$expected = (Get-Content -LiteralPath ($zip + '.sha256') -Raw).Split(' ')[0]
if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $expected) {
    throw 'ZIP digest mismatch'
}
if (Get-NetTCPConnection -State Listen -LocalPort 8000 -ErrorAction SilentlyContinue) {
    throw 'Close the previous demo on port 8000 before running this check'
}
$out = Join-Path $root ('tmp\test archive ' + [Guid]::NewGuid().ToString('N'))
Expand-Archive -LiteralPath $zip -DestinationPath $out
$install = Join-Path $out 'PocketFit'
$server = (Resolve-Path -LiteralPath (Join-Path $install 'pocketfit-server.exe')).Path
$cmd = Start-Process -FilePath $env:ComSpec -ArgumentList '/d', '/c', '.\START.cmd' -WorkingDirectory $install -PassThru -WindowStyle Hidden -RedirectStandardOutput (Join-Path $out 'console.log') -RedirectStandardError (Join-Path $out 'error.log')
Push-Location -LiteralPath (Join-Path $root 'frontend')
try {
    $active = $false
    for ($i = 0; $i -lt 30; $i++) {
        if ($cmd.HasExited) { throw 'Launcher exited before test' }
        $listener = Get-NetTCPConnection -State Listen -LocalPort 8000 -LocalAddress 127.0.0.1 -ErrorAction SilentlyContinue
        if ($listener) {
            $process = Get-Process -Id $listener.OwningProcess
            if ($process.Path -ne $server) { throw 'Unexpected process at the verification port' }
            $active = $true
            break
        }
        Start-Sleep -Milliseconds 150
    }
    if (-not $active) { throw 'No local listener found' }
    node scripts/check-portable.mjs
    if ($LASTEXITCODE) { throw 'Portable browser check failed' }
    Write-Output "Verified ZIP $expected"
}
finally {
    Get-Process -Name 'pocketfit-server' -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -eq $server } | Stop-Process
    if (-not $cmd.WaitForExit(2000)) { $cmd.Kill() }
    Pop-Location
}
