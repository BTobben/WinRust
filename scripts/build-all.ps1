# Full build: every plugin into payload\, then the launcher with all of them embedded (one self-contained exe).
#   powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
# Close a running plugin-launcher.exe first.
param([string]$EdenSource)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
& "$PSScriptRoot\build-plugins.ps1"
$features = @()
if ($EdenSource) {
    $source = (Resolve-Path -LiteralPath $EdenSource).Path
    $target = Join-Path $source 'target'
    Push-Location $source
    try {
        cargo build --locked --release --bin EdenExplorer --target-dir $target
        if ($LASTEXITCODE) { throw 'EdenExplorer build failed' }
    } finally { Pop-Location }
    Copy-Item -LiteralPath (Join-Path $target 'release\EdenExplorer.exe') -Destination "$root\payload\EdenExplorer.exe" -Force
    Copy-Item -LiteralPath (Join-Path $source 'LICENSE') -Destination "$root\payload\EdenExplorer-LICENSE.txt" -Force
    $features = @('--features', 'eden')
}
Push-Location $root
try { cargo build --release -p plugin-launcher @features; if ($LASTEXITCODE) { throw 'launcher build failed' } } finally { Pop-Location }
Write-Host "done: $root\target\release\plugin-launcher.exe"
