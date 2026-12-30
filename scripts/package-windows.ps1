param(
    [string] $OutputDirectory = "dist/windows"
)

$ErrorActionPreference = "Stop"

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$target = "x86_64-pc-windows-msvc"
$metadataJson = & cargo metadata --format-version 1 --no-deps --locked
if ($LASTEXITCODE -ne 0) {
    throw "cargo metadata failed with exit code $LASTEXITCODE"
}

$metadata = ($metadataJson -join "`n") | ConvertFrom-Json
$package = $metadata.packages | Where-Object { $_.name -eq "optimage" } | Select-Object -First 1
if (-not $package) {
    throw "Could not find the optimage package in cargo metadata"
}

$outputPath = Join-Path $repoRoot $OutputDirectory
$outputPath = [System.IO.Path]::GetFullPath($outputPath)
$stagingPath = Join-Path ([System.IO.Path]::GetTempPath()) "optimage-packager-$PID"
$finalName = "Optimage_{0}_windows_x64_setup.exe" -f $package.version
$generatedName = "optimage_{0}_x64-setup.exe" -f $package.version

Push-Location $repoRoot
try {
    & cargo build --locked --release --target $target
    if ($LASTEXITCODE -ne 0) {
        throw "Release build failed with exit code $LASTEXITCODE"
    }

    New-Item -ItemType Directory -Force -Path $stagingPath | Out-Null
    & cargo packager --release --formats nsis --target $target --out-dir $stagingPath
    if ($LASTEXITCODE -ne 0) {
        throw "cargo packager failed with exit code $LASTEXITCODE"
    }

    $generatedInstaller = Join-Path $stagingPath $generatedName
    if (-not (Test-Path -LiteralPath $generatedInstaller -PathType Leaf)) {
        throw "Packager did not create the expected installer: $generatedInstaller"
    }

    New-Item -ItemType Directory -Force -Path $outputPath | Out-Null
    $finalInstaller = Join-Path $outputPath $finalName
    Move-Item -LiteralPath $generatedInstaller -Destination $finalInstaller -Force
    Write-Output $finalInstaller
}
finally {
    Pop-Location
    if (Test-Path -LiteralPath $stagingPath) {
        Remove-Item -LiteralPath $stagingPath -Recurse -Force
    }
}
