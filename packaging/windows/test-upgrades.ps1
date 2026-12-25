<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:54:26.875243
+ Revised: 	2026/12/25 03:50:28.691426
#>

# Proves that upgrading leaves exactly one working copy, for every way avalio-lite is installed:
#   packaging\windows\test-upgrades.ps1 -OldVersion 0.9.1 -OldFiles old -NewVersion 0.18.0 -NewFiles new `
#       [-UpdaterExe patched.exe -UpdateKey <hex>] [-Modes per-user,all-users,portable,beside-all-users] [-Paths installer,updater]
# It installs and removes avalio-lite for this user and for all users and deletes its settings and data, so
# it only runs on a machine made to be thrown away: a GitHub-hosted runner (.github/workflows/upgrades.yml,
# which downloads and builds what it needs) or Windows Sandbox.
#
# Modes: the setup for this user, the setup for all users (/ALLUSERS), the portable exe, and the setup for this
# user with another copy for all users beside it, which must stay as it was.
# Paths: "installer", the new setup run as the updater of 0.6.0 to 0.10.0 runs it (from those versions, and with
# two copies, the bridge file they download); and "updater", the old
# version's own in-app updater, asked by a click on its button, against a server on this machine. The old
# release trusts only the real key, so that path runs -UpdaterExe in its place: the same version built from
# its tag to trust the key the new files are signed with here.
#
# After each upgrade: the copy that was installed is at the new version, in its folder, and no other copy was
# made; it stays in its own mode, for this user or for all, with one uninstall record; every shortcut opens
# it; and the new version finds the old settings and database. A portable copy can't be upgraded by a setup:
# there it must stay as it was, beside one install for all users, which is what a setup told nothing makes.
# Relative paths are taken from the current folder. Windows PowerShell 5.1 compatible.

param(
    [Parameter(Mandatory = $true)][string]$OldVersion,
    [Parameter(Mandatory = $true)][string]$OldFiles,
    [Parameter(Mandatory = $true)][string]$NewVersion,
    [Parameter(Mandatory = $true)][string]$NewFiles,
    [string]$UpdaterExe,
    [string]$UpdateKey,
    [ValidateSet('per-user', 'all-users', 'portable', 'beside-all-users')][string[]]$Modes = @('per-user', 'all-users', 'portable', 'beside-all-users'),
    [ValidateSet('installer', 'updater')][string[]]$Paths = @('installer', 'updater')
)

if ($env:GITHUB_ACTIONS -ne 'true' -and $env:USERNAME -ne 'WDAGUtilityAccount') {
    throw 'refusing to run: this test removes avalio-lite, its settings and its data. Run it on a GitHub runner (gh workflow run upgrades.yml) or in Windows Sandbox.'
}
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

# the AppId of avalio-lite.iss, the same in every version
$RecordName = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F2B8A1E-3C4D-4E5F-9A7B-8C1D2E3F4A5B}_is1'
$PerUserFolder = Join-Path $env:LOCALAPPDATA 'Programs\avalio-lite'
$AllUsersFolder = Join-Path $env:ProgramFiles 'avalio-lite'
$PortableFolder = Join-Path $env:PUBLIC 'avalio-lite portable'
# 0.10.0 and earlier kept the settings in the first folder; later versions move them to the second
$OldSettings = Join-Path $env:APPDATA 'avalio-lite'
$NewSettings = Join-Path $env:APPDATA 'Breren\avalio-lite'
$ShortcutFolders = 'Programs', 'CommonPrograms', 'Desktop', 'CommonDesktopDirectory' |
    ForEach-Object { [Environment]::GetFolderPath($_) }
$FeedPort = 48611
$script:Failures = New-Object System.Collections.Generic.List[string]

function Check {
    # Prints one line per check and keeps going, so every failure is reported, not only the first.
    param([bool]$Passed, [string]$Description)
    $line = "${script:Case}: $Description"
    if ($Passed) { Write-Host "  ok    $line" } else { Write-Host "  FAIL  $line"; $script:Failures.Add($line) }
}

function Wait-Until {
    # The condition's value once it is true, or its last value after the timeout.
    param([Parameter(Mandatory = $true)][scriptblock]$Condition, [Parameter(Mandatory = $true)][int]$Seconds)
    $deadline = (Get-Date).AddSeconds($Seconds)
    do {
        $value = & $Condition
        if ($value) { return $value }
        Start-Sleep -Milliseconds 500
    } while ((Get-Date) -lt $deadline)
    return $value
}

function Find-File {
    # The one file in $Folder called like one of $Names; the first name that is there wins.
    param([string]$Folder, [string[]]$Names)
    foreach ($name in $Names) {
        $path = Join-Path (Resolve-Path -LiteralPath $Folder).Path $name
        if (Test-Path -LiteralPath $path -PathType Leaf) { return $path }
    }
    throw "no $($Names -join ' or ') in $Folder"
}

function Invoke-Setup {
    param([string]$Setup, [string]$Arguments)
    $process = Start-Process -FilePath $Setup -ArgumentList $Arguments -PassThru
    # without the handle, Windows PowerShell gives no exit code once the process has ended
    [void]$process.Handle
    if (-not $process.WaitForExit(300000)) { $process.Kill(); throw "$Setup did not finish within 5 minutes" }
    if ($process.ExitCode -ne 0) { throw "$Setup exited with code $($process.ExitCode)" }
}

function Get-AppProcess { @(Get-Process -Name 'avalio-lite' -ErrorAction SilentlyContinue) }

function Stop-App {
    Get-AppProcess | Stop-Process -Force -ErrorAction SilentlyContinue
    if (-not (Wait-Until { (Get-AppProcess).Count -eq 0 } 30)) { throw 'avalio-lite could not be stopped' }
}

function Find-Control {
    # The control called $Name in a window of avalio-lite, or nothing.
    param([string]$Name)
    $automation = [System.Windows.Automation.AutomationElement]
    foreach ($process in Get-AppProcess) {
        $ofProcess = New-Object System.Windows.Automation.PropertyCondition($automation::ProcessIdProperty, $process.Id)
        $window = $automation::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, $ofProcess)
        if ($null -eq $window) { continue }
        $named = New-Object System.Windows.Automation.PropertyCondition($automation::NameProperty, $Name)
        $button = New-Object System.Windows.Automation.PropertyCondition(
            $automation::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
        $both = New-Object System.Windows.Automation.AndCondition($named, $button)
        $control = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $both)
        if ($null -ne $control) { return $control }
    }
}

function Invoke-Button {
    param([string]$Name, [int]$Seconds)
    $button = Wait-Until { Find-Control $Name } $Seconds
    if ($null -eq $button) { throw "no button '$Name' after $Seconds seconds" }
    $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
}

function Get-SavedDatabase {
    # The database the settings name, from wherever this version keeps them.
    param([string[]]$Folders)
    foreach ($folder in $Folders) {
        $file = Join-Path $folder 'config.toml'
        if (-not (Test-Path -LiteralPath $file)) { continue }
        $line = Get-Content -LiteralPath $file -Encoding UTF8 | Where-Object { $_ -match '^database_path\s*=' } | Select-Object -First 1
        if ($line) { return ($line -replace '^database_path\s*=\s*', '').Trim('"', "'").Replace('\\', '\') }
    }
}

function Get-Shortcut {
    # Every shortcut to an avalio-lite.exe in the Start menus and on the desktops.
    $shell = New-Object -ComObject WScript.Shell
    foreach ($folder in $ShortcutFolders) {
        Get-ChildItem -LiteralPath $folder -Filter '*.lnk' -Recurse -ErrorAction SilentlyContinue | ForEach-Object {
            $target = [string]$shell.CreateShortcut($_.FullName).TargetPath
            # Windows' own shortcuts (File Explorer, Run) have no target
            if ($target -and (Split-Path -Leaf $target) -ieq 'avalio-lite.exe') { [pscustomobject]@{ Path = $_.FullName; Target = $target } }
        }
    }
}

function Get-Record {
    param([string]$Hive)
    Get-ItemProperty -LiteralPath "${Hive}:\$RecordName" -ErrorAction SilentlyContinue
}

function Get-ExeVersion {
    # The version in the exe's properties, which every release has; 0.9.1 doesn't know --version and opens.
    param([string]$Exe)
    if (Test-Path -LiteralPath $Exe -PathType Leaf) { return (Get-Item -LiteralPath $Exe).VersionInfo.ProductVersion.Trim() }
}

function Remove-Everything {
    # Leaves the machine as if avalio-lite had never been on it.
    Stop-App
    foreach ($hive in 'HKCU', 'HKLM') {
        $record = Get-Record $hive
        if ($null -eq $record) { continue }
        $uninstaller = ([string]$record.UninstallString).Trim('"')
        if (Test-Path -LiteralPath $uninstaller) {
            Start-Process -FilePath $uninstaller -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -Wait
            [void](Wait-Until { $null -eq (Get-Record $hive) } 60)
        }
        Remove-Item -LiteralPath "${hive}:\$RecordName" -Recurse -Force -ErrorAction SilentlyContinue
    }
    $folders = @($PerUserFolder, $AllUsersFolder, $PortableFolder, $OldSettings, $NewSettings,
        (Join-Path $env:LOCALAPPDATA 'Breren\avalio-lite'), (Join-Path $env:TEMP 'avalio-lite-update'))
    if ($script:Database) { $folders += Split-Path -Parent $script:Database }
    foreach ($folder in $folders) {
        [void](Wait-Until { Remove-Item -LiteralPath $folder -Recurse -Force -ErrorAction SilentlyContinue; -not (Test-Path -LiteralPath $folder) } 30)
        if (Test-Path -LiteralPath $folder) { throw "$folder is still there from the last case" }
    }
    Get-Shortcut | ForEach-Object { Remove-Item -LiteralPath $_.Path -Force }
    $script:Database = $null
}

function Start-Feed {
    # Serves $Folder's files, and /latest, the newest release as GitHub's API words it. Every other address
    # (GitLab's) answers 404, as a forge that is down: one that answers is enough for a check.
    param([string]$Folder)
    $job = Start-Job -ArgumentList $Folder, $NewVersion, $FeedPort -ScriptBlock {
        param($folder, $version, $port)
        $base = "http://127.0.0.1:$port"
        $assets = @(Get-ChildItem -LiteralPath $folder -File | ForEach-Object {
            @{ name = $_.Name; browser_download_url = "$base/files/$($_.Name)"; size = $_.Length } })
        $latest = @{ tag_name = "v$version"; html_url = 'https://github.com/Ran-n/avalio-lite/releases'; assets = $assets } |
            ConvertTo-Json -Depth 4
        $listener = New-Object System.Net.HttpListener
        $listener.Prefixes.Add("$base/")
        $listener.Start()
        while ($true) {
            $context = $listener.GetContext()
            $path = $context.Request.Url.AbsolutePath
            $file = Join-Path $folder (Split-Path -Leaf $path)
            if ($path -eq '/latest') {
                $bytes = [System.Text.Encoding]::UTF8.GetBytes($latest)
            } elseif ($path -like '/files/*' -and (Test-Path -LiteralPath $file -PathType Leaf)) {
                $bytes = [System.IO.File]::ReadAllBytes($file)
            } else {
                $bytes = New-Object byte[] 0
                $context.Response.StatusCode = 404
            }
            try {
                $context.Response.ContentLength64 = $bytes.Length
                $context.Response.OutputStream.Write($bytes, 0, $bytes.Length)
                $context.Response.Close()
            } catch {
                # the app closed the connection; the next request is served all the same
                Write-Output "a request for $path broke off: $($_.Exception.Message)"
            }
        }
    }
    $answers = {
        try { (Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:$FeedPort/latest").StatusCode -eq 200 } catch { $false }
    }
    if (-not (Wait-Until $answers 30)) { Receive-Job $job; throw 'the release server did not start' }
    return $job
}

function Install-Old {
    # Puts the old version on the machine in $Mode, makes its database as a new user does, and returns its exe.
    param([string]$Mode, [string]$Path)
    if ($Mode -eq 'beside-all-users') { Invoke-Setup $OldSetup '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /ALLUSERS /TASKS=desktopicon' }
    switch ($Mode) {
        { $_ -in 'per-user', 'beside-all-users' } { Invoke-Setup $OldSetup '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /TASKS=desktopicon'; $exe = Join-Path $PerUserFolder 'avalio-lite.exe' }
        'all-users' { Invoke-Setup $OldSetup '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /ALLUSERS /TASKS=desktopicon'; $exe = Join-Path $AllUsersFolder 'avalio-lite.exe' }
        'portable' {
            New-Item -ItemType Directory -Path $PortableFolder -Force | Out-Null
            $exe = Join-Path $PortableFolder 'avalio-lite.exe'
            Copy-Item -LiteralPath $OldPortable -Destination $exe
        }
    }
    if ((Get-ExeVersion $exe) -ne $OldVersion) { throw "the old setup left no avalio-lite $OldVersion at $exe" }
    if ($Path -eq 'updater') { Copy-Item -LiteralPath $UpdaterExe -Destination $exe -Force }
    Start-Process -FilePath $exe
    Invoke-Button 'Create database' 60
    $script:Database = Wait-Until { Get-SavedDatabase @($NewSettings, $OldSettings) } 30
    if (-not $script:Database) { throw 'the old version saved no settings' }
    return $exe
}

function Update-Old {
    # Upgrades the running old version by $Path; the new version is left to open by itself.
    param([string]$Mode, [string]$Path)
    if ($Path -eq 'installer') {
        Stop-App
        $asBridge = $Mode -eq 'beside-all-users' -or ($Mode -ne 'portable' -and [version]$OldVersion -lt [version]'0.11.0')
        $setup = if ($asBridge) { $BridgeSetup } else { $NewSetup }
        Invoke-Setup $setup '/SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /RELAUNCH=1'
        return
    }
    # 0.9.1 calls its button "Update now"; the first check comes up to a minute after the start
    $names = 'Update now', 'Update and restart'
    $name = Wait-Until { $names | Where-Object { $null -ne (Find-Control $_) } | Select-Object -First 1 } 150
    if (-not $name) { throw 'the old version did not offer the update' }
    Invoke-Button $name 10
}

function Test-Upgraded {
    param([string]$Mode, [string]$Path, [string]$Exe)
    $stays = $Mode -eq 'portable' -and $Path -eq 'installer'
    $other = if ($Mode -eq 'beside-all-users') { Join-Path $AllUsersFolder 'avalio-lite.exe' }
    $installed = if ($stays) { Join-Path $AllUsersFolder 'avalio-lite.exe' } else { $Exe }
    $running = Wait-Until { Get-AppProcess | Where-Object { $_.Path -ieq $installed -and (Get-ExeVersion $installed) -eq $NewVersion } } 180
    Check ([bool]$running) "avalio-lite $NewVersion opened by itself from $installed (running: $((Get-AppProcess).Path -join ', '))"

    $exes = @($PerUserFolder, $AllUsersFolder, $PortableFolder | ForEach-Object { Join-Path $_ 'avalio-lite.exe' } |
        Where-Object { Test-Path -LiteralPath $_ })
    $expected = if ($stays) { @($installed, $Exe) } elseif ($other) { @($Exe, $other) } else { @($Exe) }
    Check (($exes -join '|') -ieq ($expected -join '|')) "the copies are $($expected -join ' and ') (found $($exes -join ' and '))"
    Check ((Get-ExeVersion $installed) -eq $NewVersion) "$installed is $NewVersion (it is $(Get-ExeVersion $installed))"
    if ($stays) { Check ((Get-ExeVersion $Exe) -eq $OldVersion) 'the portable copy is as it was' }
    if ($other) {
        Check ((Get-ExeVersion $other) -eq $OldVersion) 'the copy for all users is as it was'
        Check ((Get-Record 'HKLM').DisplayVersion -eq $OldVersion) 'and so is its uninstall record'
    }

    $hive = switch ($Mode) { { $_ -in 'per-user', 'beside-all-users' } { 'HKCU' } 'all-users' { 'HKLM' } 'portable' { if ($stays) { 'HKLM' } } }
    foreach ($candidate in 'HKCU', 'HKLM') {
        if ($candidate -eq $hive) {
            $right = Wait-Until { (Get-Record $candidate).DisplayVersion -eq $NewVersion } 60
            Check ([bool]$right) "the $candidate uninstall record says $NewVersion (it says '$((Get-Record $candidate).DisplayVersion)')"
        } elseif (-not $other) {
            Check ($null -eq (Get-Record $candidate)) "there is no $candidate uninstall record"
        }
    }

    $shortcuts = @(Get-Shortcut)
    if ($other) {
        Check (@($shortcuts | Where-Object { $_.Target -ieq $other }).Count -gt 0) 'the copy for all users keeps its shortcuts'
        $shortcuts = @($shortcuts | Where-Object { $_.Target -ine $other })
    }
    foreach ($shortcut in $shortcuts) { Check ($shortcut.Target -ieq $installed) "$($shortcut.Path) opens $installed (it opens $($shortcut.Target))" }
    if ($hive) { Check ($shortcuts.Count -gt 0) 'the installed copy has a shortcut' }

    $database = Wait-Until { Get-SavedDatabase @($NewSettings) } 30
    Check ($database -ieq $script:Database) "the settings still name $($script:Database) (they name '$database')"
    Check (Test-Path -LiteralPath $script:Database) 'the database is still there'
    # nothing here is licensed, so past the first-run screen every version shows the licence screen
    $drawn = Wait-Until { Find-Control 'Back up my data' } 60
    Check ($null -ne $drawn -and $null -eq (Find-Control 'Create database')) 'the new version opens on that database, not on the first-run screen'
}

$OldSetup = Find-File $OldFiles @("avalio-lite-$OldVersion-windows-x86_64-setup.exe", "avalio-lite-$OldVersion-setup.exe")
$OldPortable = Find-File $OldFiles @("avalio-lite-$OldVersion-windows-x86_64-portable.exe", "avalio-lite-$OldVersion-portable.exe")
$NewSetup = Find-File $NewFiles @("avalio-lite-$NewVersion-windows-x86_64-setup.exe")
$BridgeSetup = Find-File $NewFiles @("avalio-lite-$NewVersion-setup.exe")
$feed = $null
if ($Paths -contains 'updater') {
    if (-not $UpdaterExe -or -not $UpdateKey) { throw 'the updater path needs -UpdaterExe and -UpdateKey' }
    $UpdaterExe = (Resolve-Path -LiteralPath $UpdaterExe).Path
    $feed = Start-Feed (Resolve-Path -LiteralPath $NewFiles).Path
    # read by 0.9.1, and by a debug build of any later version
    $env:AVALIO_RELEASES_API = "http://127.0.0.1:$FeedPort/latest"
    $env:AVALIO_LITE_UPDATE_SOURCES = "http://127.0.0.1:$FeedPort/latest|http://127.0.0.1:$FeedPort/gitlab"
    $env:AVALIO_LITE_UPDATE_KEY = $UpdateKey
    $env:AVALIO_LITE_RELEASE_TARGET = 'windows-x86_64'
}

try {
    foreach ($mode in $Modes) {
        foreach ($path in $Paths) {
            $script:Case = "$mode, $OldVersion to $NewVersion, by the $path"
            Write-Host $script:Case
            try {
                Remove-Everything
                $exe = Install-Old -Mode $mode -Path $path
                Update-Old -Mode $mode -Path $path
                Test-Upgraded -Mode $mode -Path $path -Exe $exe
            } catch {
                Check $false "the case stopped: $($_.Exception.Message)"
            }
        }
    }
    Remove-Everything
} finally {
    if ($feed) { Stop-Job $feed; Remove-Job $feed -Force }
}

Write-Host ''
if ($script:Failures.Count -gt 0) {
    Write-Host "$($script:Failures.Count) check(s) failed:"
    foreach ($failure in $script:Failures) { Write-Host "  - $failure" }
    exit 1
}
Write-Host 'All upgrade checks passed.'
