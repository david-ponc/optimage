param(
    [Parameter(Mandatory)]
    [string] $InstallerPath
)

$ErrorActionPreference = "Stop"

$installer = (Resolve-Path -LiteralPath $InstallerPath).Path
$smokeRoot = Join-Path ([System.IO.Path]::GetTempPath()) "optimage-installer-smoke-$PID"
$installPath = Join-Path $smokeRoot "install"
$appProcess = $null

try {
    New-Item -ItemType Directory -Force -Path $smokeRoot | Out-Null

    $install = Start-Process `
        -FilePath $installer `
        -ArgumentList "/S /D=$installPath" `
        -Wait `
        -PassThru
    if ($install.ExitCode -ne 0) {
        throw "Silent installation failed with exit code $($install.ExitCode)"
    }

    $appPath = Join-Path $installPath "optimage.exe"
    $uninstallerPath = Join-Path $installPath "uninstall.exe"
    if (-not (Test-Path -LiteralPath $appPath -PathType Leaf)) {
        throw "Installed application was not found at $appPath"
    }
    if (-not (Test-Path -LiteralPath $uninstallerPath -PathType Leaf)) {
        throw "Uninstaller was not found at $uninstallerPath"
    }

    $appProcess = Start-Process -FilePath $appPath -PassThru
    Start-Sleep -Seconds 8
    $appProcess.Refresh()
    if ($appProcess.HasExited) {
        throw "Optimage exited during the launch smoke test (exit code $($appProcess.ExitCode))"
    }

    Stop-Process -Id $appProcess.Id -Force
    $appProcess = $null

    $uninstall = Start-Process `
        -FilePath $uninstallerPath `
        -ArgumentList "/S" `
        -Wait `
        -PassThru
    if ($uninstall.ExitCode -ne 0) {
        throw "Silent uninstallation failed with exit code $($uninstall.ExitCode)"
    }
    if (Test-Path -LiteralPath $appPath) {
        throw "Optimage executable remains after uninstallation"
    }

    Write-Output "Windows installer install, launch, and uninstall smoke test passed."
}
finally {
    if ($appProcess -and -not $appProcess.HasExited) {
        Stop-Process -Id $appProcess.Id -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $smokeRoot) {
        Remove-Item -LiteralPath $smokeRoot -Recurse -Force
    }
}
