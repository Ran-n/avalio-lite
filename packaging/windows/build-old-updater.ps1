<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:54:26.917822
+ Revised: 	2026/12/24 12:10:51.291026
#>

# Builds a released version of avalio-lite from its tag so that its in-app updater trusts a test key, for
# test-upgrades.ps1:
#   packaging\windows\build-old-updater.ps1 -Source <checkout of the tag> -Version 0.9.1 -UpdateKey <hex> -Output old.exe
# From 0.11.0 on, a debug build takes the key from AVALIO_LITE_UPDATE_KEY, so the tag is built unchanged.
# Earlier versions have the key built in, so it is replaced in the source first. They also show the update bar
# only once licensed, and a test machine never is, so the bar is added above their licence screen, which stays.
# Never publish what this builds.

param(
    [Parameter(Mandatory = $true)][string]$Source,
    [Parameter(Mandatory = $true)][version]$Version,
    [Parameter(Mandatory = $true)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$UpdateKey,
    [Parameter(Mandatory = $true)][string]$Output
)

. "$PSScriptRoot\..\..\scripts\use-perl.ps1"

function Edit-Source {
    # Replaces the one place in $File that says $Old.
    param([string]$File, [string]$Old, [string]$New)
    $path = Join-Path (Resolve-Path -LiteralPath $Source).Path $File
    $text = [System.IO.File]::ReadAllText($path)
    if (([regex]::Matches($text, [regex]::Escape($Old))).Count -ne 1) { throw "$File doesn't say '$Old' exactly once" }
    [System.IO.File]::WriteAllText($path, $text.Replace($Old, $New))
}

if ($Version -lt [version]'0.11.0') {
    $bytes = for ($at = 0; $at -lt 64; $at += 2) { [Convert]::ToByte($UpdateKey.Substring($at, 2), 16) }
    $key = [Convert]::ToBase64String([byte[]]$bytes).TrimEnd('=').Replace('+', '-').Replace('/', '_')
    Edit-Source 'src\update\mod.rs' '8b8n9Uqg_5-ReHLUbp5xyfL6HwdVgYNXiJQdP0Uex5o' $key
    Edit-Source 'ui\app-window.slint' 'import { Update } from "update.slint";' `
        "import { Update } from `"update.slint`";`nimport { UpdateBar } from `"update-bar.slint`";"
    Edit-Source 'ui\app-window.slint' '    callback erase-last(string) -> string;' `
        "    if !Licence.licensed && Update.notice != `"`": UpdateBar { x: 0; y: 0; width: root.width; height: 48px; }`n`n    callback erase-last(string) -> string;"
}

Push-Location -LiteralPath $Source
try {
    cargo build --locked --bin avalio-lite
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $built = (Resolve-Path -LiteralPath (Join-Path $target 'debug\avalio-lite.exe')).Path
} finally {
    Pop-Location
}
Copy-Item -LiteralPath $built -Destination $Output -Force -ErrorAction Stop
Write-Host "Built avalio-lite $Version with the test key: $Output"
