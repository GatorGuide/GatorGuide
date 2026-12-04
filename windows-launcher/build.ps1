param(
    [ValidateSet("build", "dev", "fast-build", "uninstall")]
    [string]$Mode = "build"
)

$ErrorActionPreference = "Stop"
$workspace = [IO.Path]::GetFullPath($PSScriptRoot)
$manifest = Join-Path $workspace "Cargo.toml"
$target = Join-Path $workspace "target"
$projectRoot = [IO.Path]::GetFullPath((Join-Path $workspace ".."))
$vaultRoot = [IO.Path]::GetFullPath((Join-Path $workspace "..\..\.."))
$shared = Join-Path $vaultRoot "libraries\rust-build\build.bat"

if ($Mode -eq "uninstall") {
    if (Test-Path -LiteralPath $shared -PathType Leaf) {
        if (Test-Path -LiteralPath $target -PathType Container) {
            & $shared --register-cargo-target $target --workspace $workspace
            if ($LASTEXITCODE -ne 0) { throw "Cargo target ownership could not be verified; no cache was removed." }
        }
        & $shared --uninstall --workspace $workspace --target-dir $target
        if ($LASTEXITCODE -ne 0) { throw "Shared rust-build uninstall failed with exit code $LASTEXITCODE" }
    } else {
        & cargo clean --manifest-path $manifest --target-dir $target
        if ($LASTEXITCODE -ne 0) { throw "Cargo clean failed with exit code $LASTEXITCODE" }
    }
    Write-Host "The managed Cargo cache was removed; published launcher copies were preserved."
    return
}

if (Test-Path -LiteralPath $shared -PathType Leaf) {
    & $shared "--$Mode" --workspace $workspace --target-dir $target `
        --package gatorguide-windows-launcher --bin gatorguide-windows-launcher --locked --no-sync
    if ($LASTEXITCODE -ne 0) { throw "Shared rust-build failed with exit code $LASTEXITCODE" }
    & $shared --register-cargo-target $target --workspace $workspace
    if ($LASTEXITCODE -ne 0) { Write-Warning "Cargo target was not adopted for shared cache cleanup." }
} else {
    if ($Mode -eq "fast-build") {
        throw "--fast-build requires the ObsidianNotes libraries/rust-build checkout."
    }
    $cargoArgs = @("build", "--locked", "--manifest-path", $manifest, "--target-dir", $target,
        "--bin", "gatorguide-windows-launcher")
    if ($Mode -eq "build") { $cargoArgs += "--release" }
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed with exit code $LASTEXITCODE" }
}

$profileDirectory = switch ($Mode) {
    "build" { "release" }
    "dev" { "debug" }
    "fast-build" { "rust-build-fast-release\release" }
}
$launcher = Join-Path $target "$profileDirectory\gatorguide-windows-launcher.exe"
if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
    throw "Build succeeded but the launcher was not found: $launcher"
}
if ($Mode -ne "build") {
    Write-Host "Built $Mode GatorGuide launcher without changing the published copies: $launcher"
    return
}
$destinations = @(
    (Join-Path $projectRoot "Course-Planner-Updater.exe"),
    (Join-Path $projectRoot "Start-to-run.exe"),
    (Join-Path $projectRoot "add-or-remove-resources.exe"),
    (Join-Path $projectRoot "source\scripts\Course-Planner-Updater.exe")
)
foreach ($destination in $destinations) {
    Copy-Item -LiteralPath $launcher -Destination $destination -Force
}
Write-Host "Built and copied $Mode GatorGuide launcher: $launcher"
