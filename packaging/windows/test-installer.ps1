<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:12:32.169305
+ Revised: 	2026/12/25 03:50:28.102560
#>

# Tests the setup silently, in both its modes:
#   packaging\windows\test-installer.ps1 -Installer dist\<setup>.exe [-BuildDirectory target]
# For this user, in a scratch folder inside the build directory (only the first install says /CURRENTUSER, so
# the second shows that the mode is kept), then as a silent install that says nothing: for all users, in
# Program Files. The second needs administrator rights, which GitHub's machines have; without them it is left
# out, with a warning. In each mode it installs, checks the install, installs again over itself and checks
# that, uninstalls, and checks that nothing is left; for this user, also that uninstalling is refused while the
# program is open. The checks: the uninstall record's DisplayName is exactly "avalio lite" and its
# DisplayVersion is the version in Cargo.toml; the Start-menu and desktop shortcuts exist and point at the
# installed exe; the shortcuts earlier setups made under the hyphenated name are removed; and
# "avalio-lite.exe --version" prints "avalio lite <the record's version>".
# It refuses to run while a real installation exists on this machine, because the test uses the same
# uninstall record and shortcuts. Relative paths are taken from the repository root.

param(
    [Parameter(Mandatory = $true)][string]$Installer,
    [string]$BuildDirectory = 'target'
)

. "$PSScriptRoot\..\..\scripts\release-common.ps1"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $root

# the AppId of avalio-lite.iss; the app reads the uninstall record under it (crates/model/avalio-lite-update/src/windows.rs)
$AppId = '{6F2B8A1E-3C4D-4E5F-9A7B-8C1D2E3F4A5B}'
$RecordPath = "Software\Microsoft\Windows\CurrentVersion\Uninstall\${AppId}_is1"
$LocalInstall = Join-Path $env:LOCALAPPDATA 'Programs\avalio-lite'
$AllUsersInstall = Join-Path $env:ProgramFiles 'avalio-lite'
# Where each mode puts its record, its shortcuts and the app ({group} in the .iss is a folder named
# "avalio lite" inside the Start menu's Programs). App is set below: the per-user install goes to the scratch folder.
$PerUser = @{
    Name = 'this user'; Record = "HKCU:\$RecordPath"; Other = "HKLM:\$RecordPath"; App = $null
    StartShortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'avalio lite\avalio lite.lnk'
    DesktopShortcut = Join-Path ([Environment]::GetFolderPath('Desktop')) 'avalio lite.lnk'
}
$AllUsers = @{
    Name = 'all users'; Record = "HKLM:\$RecordPath"; Other = "HKCU:\$RecordPath"; App = $AllUsersInstall
    StartShortcut = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'avalio lite\avalio lite.lnk'
    DesktopShortcut = Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) 'avalio lite.lnk'
}
# what setups up to 0.10.0 made; [InstallDelete] removes them
$OldStartFolder = Join-Path ([Environment]::GetFolderPath('Programs')) 'avalio-lite'
$OldStartShortcut = Join-Path $OldStartFolder 'avalio-lite.lnk'
# what an upgrade by setups up to 0.17.0 made in that old folder
$OldGroupShortcut = Join-Path $OldStartFolder 'avalio lite.lnk'
$OldDesktopShortcut = Join-Path ([Environment]::GetFolderPath('Desktop')) 'avalio-lite.lnk'

$setup = Resolve-FullPath -Root $root -Path $Installer
if (-not (Test-Path -LiteralPath $setup -PathType Leaf)) { throw "no installer at $setup" }
$buildDir = Resolve-FullPath -Root $root -Path $BuildDirectory
if (-not (Test-Path -LiteralPath $buildDir -PathType Container)) { throw "no build directory at $buildDir" }
$version = Get-AppVersion

# Refuses before anything is created or changed.
$traces = @()
foreach ($place in $PerUser, $AllUsers) {
    if (Test-Path -LiteralPath $place.Record) { $traces += "uninstall record $($place.Record)" }
    if (Test-Path -LiteralPath $place.StartShortcut) { $traces += "Start-menu shortcut $($place.StartShortcut)" }
    if (Test-Path -LiteralPath $place.DesktopShortcut) { $traces += "desktop shortcut $($place.DesktopShortcut)" }
}
foreach ($folder in $LocalInstall, $AllUsersInstall) {
    if (Test-Path -LiteralPath $folder) { $traces += "install folder $folder" }
}
if (Test-Path -LiteralPath $OldStartShortcut) { $traces += "Start-menu shortcut $OldStartShortcut" }
if (Test-Path -LiteralPath $OldGroupShortcut) { $traces += "Start-menu shortcut $OldGroupShortcut" }
if (Test-Path -LiteralPath $OldDesktopShortcut) { $traces += "desktop shortcut $OldDesktopShortcut" }
if ($traces.Count -gt 0) {
    throw ('refusing to run: a real avalio-lite installation exists on this machine (' + ($traces -join '; ') +
        '). Uninstall it first; this test would share its uninstall record and shortcuts.')
}

$scratch = Join-Path $buildDir ('installer-test-' + [guid]::NewGuid().ToString('N'))
Assert-InsideDirectory -Path $scratch -Directory $buildDir
$PerUser.App = Join-Path $scratch 'app'
$logs = Join-Path $scratch 'logs'
$config = Join-Path $scratch 'config'
New-Item -ItemType Directory -Path $logs, $config -ErrorAction Stop | Out-Null

$script:Failures = New-Object System.Collections.Generic.List[string]

function Check {
    # Prints one line per check and keeps going, so every failure is reported, not only the first.
    param([bool]$Passed, [string]$Description)
    if ($Passed) {
        Write-Host "  ok    $Description"
    } else {
        Write-Host "  FAIL  $Description"
        $script:Failures.Add($Description)
    }
}

function Invoke-Program {
    # Runs a program and waits for it. One still running after the timeout is stopped, and the call throws.
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [string]$Arguments,
        [Parameter(Mandatory = $true)][int]$TimeoutSeconds,
        [string]$OutputFile
    )
    $start = @{ FilePath = $FilePath; PassThru = $true }
    if ($Arguments) { $start.ArgumentList = $Arguments }
    if ($OutputFile) { $start.RedirectStandardOutput = $OutputFile }
    $process = Start-Process @start
    # Windows PowerShell only keeps the exit code of a process whose handle was read while it ran
    [void]$process.Handle
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        $process.Kill()
        throw "$(Split-Path -Leaf $FilePath) did not finish within $TimeoutSeconds seconds and was stopped"
    }
    return $process.ExitCode
}

function Install-Setup {
    # $Switches: what this install says beyond being silent (the mode and folder, or nothing)
    param([string]$Label, [string]$Switches)
    $log = Join-Path $logs "$Label.log"
    $arguments = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS=desktopicon /LOG=`"$log`" $Switches"
    $code = Invoke-Program -FilePath $setup -Arguments $arguments -TimeoutSeconds 900
    if ($code -ne 0) { throw "$Label exited with code $code; its log is $log" }
}

function Uninstall-Setup {
    param([hashtable]$Place)
    $uninstaller = Join-Path $Place.App 'unins000.exe'
    if (-not (Test-Path -LiteralPath $uninstaller -PathType Leaf)) { throw "no uninstaller at $uninstaller" }
    $log = Join-Path $logs 'uninstall.log'
    $code = Invoke-Program -FilePath $uninstaller -Arguments "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=`"$log`"" -TimeoutSeconds 300
    if ($code -ne 0) { throw "the uninstaller exited with code $code; its log is $log" }
    # The uninstaller copies itself to %TEMP% and that copy does the removing, so the process above can
    # exit first. Wait until the record, the files and the shortcuts are gone, for up to two minutes.
    $deadline = (Get-Date).AddSeconds(120)
    while (((Test-Path -LiteralPath $Place.Record) -or (Test-Path -LiteralPath $Place.App) -or
            (Test-Path -LiteralPath $Place.StartShortcut) -or (Test-Path -LiteralPath $Place.DesktopShortcut)) -and
           ((Get-Date) -lt $deadline)) {
        Start-Sleep -Milliseconds 500
    }
}

function Test-RefusedWhileOpen {
    # Held open so nobody can write to it, as Windows holds a running program.
    # $Name: the program, or the old one an in-app update set aside for a user who still had it open.
    param([hashtable]$Place, [string]$Name)
    $program = Join-Path $Place.App $Name
    if (-not (Test-Path -LiteralPath $program)) { Copy-Item -LiteralPath (Join-Path $Place.App 'avalio-lite.exe') -Destination $program }
    $held = [System.IO.File]::Open($program, 'Open', 'Read', 'Read')
    try {
        $code = Invoke-Program -FilePath (Join-Path $Place.App 'unins000.exe') `
            -Arguments '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -TimeoutSeconds 300
        # the uninstaller works from a copy of itself in %TEMP%: time for it to have done any harm
        Start-Sleep -Seconds 5
    } finally {
        $held.Dispose()
    }
    Check ($code -ne 0) "uninstall while $Name is open: refused (exit code $code)"
    Test-Installed -Label "uninstall while $Name is open" -Place $Place
}

function Test-Shortcut {
    param([string]$Label, [string]$Path, [string]$Target, [string]$What)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        Check $false "${Label}: the $What exists"
        return
    }
    $shell = New-Object -ComObject WScript.Shell
    try {
        $actual = [string]$shell.CreateShortcut($Path).TargetPath
    } finally {
        [void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($shell)
    }
    Check ($actual -ne '' -and [System.IO.Path]::GetFullPath($actual) -ieq [System.IO.Path]::GetFullPath($Target)) `
        "${Label}: the $What points at the installed exe (it points at '$actual')"
}

function Test-Installed {
    param([string]$Label, [hashtable]$Place)
    $exe = Join-Path $Place.App 'avalio-lite.exe'
    Check (Test-Path -LiteralPath $exe -PathType Leaf) "${Label}: avalio-lite.exe is in the install folder"

    $record = Get-ItemProperty -LiteralPath $Place.Record -ErrorAction SilentlyContinue
    Check ($null -ne $record) "${Label}: the uninstall record is $($Place.Name)'s"
    Check (-not (Test-Path -LiteralPath $Place.Other)) "${Label}: there is no second record in the other mode"
    if ($null -eq $record) { return }
    Check ($record.DisplayName -ceq 'avalio lite') "${Label}: the record's DisplayName is 'avalio lite' (it is '$($record.DisplayName)')"
    Check (-not (Test-Path -LiteralPath $OldStartShortcut)) "${Label}: the old Start-menu shortcut $OldStartShortcut is gone"
    Check (-not (Test-Path -LiteralPath $OldStartFolder)) "${Label}: the old Start-menu folder $OldStartFolder is gone"
    Check (-not (Test-Path -LiteralPath $OldDesktopShortcut)) "${Label}: the old desktop shortcut $OldDesktopShortcut is gone"
    Check ($record.DisplayVersion -ceq $version) "${Label}: the record's DisplayVersion is the Cargo.toml version $version (it is '$($record.DisplayVersion)')"

    Test-Shortcut -Label $Label -Path $Place.StartShortcut -Target $exe -What 'Start-menu shortcut'
    Test-Shortcut -Label $Label -Path $Place.DesktopShortcut -Target $exe -What 'desktop shortcut'

    # the exe is started with its settings folder in the scratch folder, so the real settings are never read
    $expected = "avalio lite $($record.DisplayVersion)"
    $output = Join-Path $scratch "$Label-version.txt"
    $printed = $null
    $previous = $env:AVALIO_LITE_CONFIG_DIR
    $env:AVALIO_LITE_CONFIG_DIR = $config
    try {
        Invoke-Program -FilePath $exe -Arguments '--version' -TimeoutSeconds 30 -OutputFile $output | Out-Null
        $printed = ([string](Get-Content -LiteralPath $output -Raw)).Trim()
    } catch {
        Check $false "${Label}: avalio-lite.exe --version: $($_.Exception.Message)"
    } finally {
        $env:AVALIO_LITE_CONFIG_DIR = $previous
    }
    if ($null -ne $printed) {
        Check ($printed -ceq $expected) "${Label}: avalio-lite.exe --version prints '$expected' (it printed '$printed')"
    }
}

function Test-Removed {
    param([string]$Label, [hashtable]$Place)
    Check (-not (Test-Path -LiteralPath $Place.Record)) "${Label}: the uninstall record is gone"
    Check (-not (Test-Path -LiteralPath $Place.StartShortcut)) "${Label}: the Start-menu shortcut is gone"
    Check (-not (Test-Path -LiteralPath $Place.DesktopShortcut)) "${Label}: the desktop shortcut is gone"
    $left = @()
    if (Test-Path -LiteralPath $Place.App) {
        $left = @(Get-ChildItem -LiteralPath $Place.App -Force -Recurse | ForEach-Object { $_.FullName })
    }
    $detail = ''
    if ($left.Count -gt 0) { $detail = ': ' + ($left -join ', ') }
    Check ($left.Count -eq 0) "${Label}: nothing is left in the install folder$detail"
}

Write-Host "Testing $setup (avalio-lite $version)"
Write-Host "Scratch folder, removed at the end: $scratch"
$uninstalled = @()
$me = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
$isAdministrator = $me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
try {
    Write-Host '1. install silently for this user, over the shortcuts an older setup left'
    # stand-ins for the hyphen-named shortcuts of setups up to 0.10.0; the install must remove them
    New-Item -ItemType Directory -Path $OldStartFolder -Force | Out-Null
    Set-Content -LiteralPath $OldStartShortcut -Value 'stand-in' -Encoding ascii
    Set-Content -LiteralPath $OldGroupShortcut -Value 'stand-in' -Encoding ascii
    Set-Content -LiteralPath $OldDesktopShortcut -Value 'stand-in' -Encoding ascii
    Install-Setup -Label 'install' -Switches "/CURRENTUSER /DIR=`"$($PerUser.App)`""
    Test-Installed -Label 'install' -Place $PerUser

    Write-Host '2. install again, saying neither mode nor folder: both are kept'
    Install-Setup -Label 'reinstall'
    Test-Installed -Label 'reinstall' -Place $PerUser

    Write-Host '3. uninstall silently: refused while the program is open, then done'
    Test-RefusedWhileOpen -Place $PerUser -Name 'avalio-lite.exe'
    # and left there: uninstalling takes it away too
    Test-RefusedWhileOpen -Place $PerUser -Name 'avalio-lite.exe.old-2'
    $uninstalled += $PerUser.Name
    Uninstall-Setup -Place $PerUser
    Test-Removed -Label 'uninstall' -Place $PerUser

    if ($isAdministrator) {
        Write-Host '4. install silently, saying nothing: for all users'
        Install-Setup -Label 'all-users-install'
        Test-Installed -Label 'all-users-install' -Place $AllUsers

        Write-Host '5. install again over it, then uninstall'
        Install-Setup -Label 'all-users-reinstall'
        Test-Installed -Label 'all-users-reinstall' -Place $AllUsers
        $uninstalled += $AllUsers.Name
        Uninstall-Setup -Place $AllUsers
        Test-Removed -Label 'all-users-uninstall' -Place $AllUsers
    } else {
        Write-Warning 'the install for all users was not tested: it needs administrator rights'
    }
} catch {
    Check $false "the test stopped: $($_.Exception.Message)"
} finally {
    # The stand-ins, if the install failed before removing them (none existed when the test began).
    foreach ($standIn in @($OldStartShortcut, $OldGroupShortcut, $OldDesktopShortcut)) {
        if (Test-Path -LiteralPath $standIn) { Remove-Item -LiteralPath $standIn -Force }
    }
    if (Test-Path -LiteralPath $OldStartFolder) { Remove-Item -LiteralPath $OldStartFolder -Force }
    # Whatever happened, take back what this test installed; the record was absent when the test began.
    foreach ($place in $PerUser, $AllUsers) {
        $installedHere = (Test-Path -LiteralPath $place.Record) -or (Test-Path -LiteralPath $place.App)
        if ($installedHere -and $uninstalled -notcontains $place.Name) {
            Write-Host "cleaning up: uninstalling the copy this test installed for $($place.Name)"
            try {
                Uninstall-Setup -Place $place
            } catch {
                Check $false "cleanup: $($_.Exception.Message)"
            }
        }
        if (Test-Path -LiteralPath $place.Record) {
            Check $false "cleanup: the uninstall record $($place.Record) is still there; delete that key by hand"
        }
    }
    # The uninstaller's temp copy can still hold its log for a moment after the record is gone: retry for 30 seconds.
    $deadline = (Get-Date).AddSeconds(30)
    while ($true) {
        try {
            Assert-InsideDirectory -Path $scratch -Directory $buildDir
            if (Test-Path -LiteralPath $scratch) { Remove-Item -LiteralPath $scratch -Recurse -Force -ErrorAction Stop }
            break
        } catch {
            if ((Get-Date) -ge $deadline) {
                Check $false "cleanup: the scratch folder $scratch couldn't be removed: $($_.Exception.Message)"
                break
            }
            Start-Sleep -Milliseconds 500
        }
    }
}

Write-Host ''
if ($script:Failures.Count -gt 0) {
    Write-Host "$($script:Failures.Count) check(s) failed:"
    foreach ($failure in $script:Failures) { Write-Host "  - $failure" }
    exit 1
}
Write-Host 'All installer checks passed.'
