$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    & .\scripts\build-windows.ps1
    Set-Location desktop
    npm ci --no-fund --no-audit
    if ($LASTEXITCODE) {throw 'Failed to install UI dependencies'}
    npm run check
    if ($LASTEXITCODE) {throw 'Svelte checks failed'}
    npm run build
    if ($LASTEXITCODE) {throw 'Dashboard build failed'}
    $buildJobs = if ($env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS } else { 4 }
    cargo build --manifest-path src-tauri/Cargo.toml --locked -j $buildJobs
    if ($LASTEXITCODE) {throw 'Tauri build failed'}
    $output=Join-Path (Split-Path -Parent $PSScriptRoot) 'target/debug'
    Copy-Item -LiteralPath 'src-tauri/target/debug/idle-master-desktop.exe' -Destination $output -Force
    Write-Output (Join-Path $output 'idle-master-desktop.exe')
} finally {
    Pop-Location
}
