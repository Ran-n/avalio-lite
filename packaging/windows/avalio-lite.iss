; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/02 09:11:29.644537
;+ Revised: 	2026/12/25 03:50:26.917014
; ------------------------------------------------------------------------------

; Inno Setup script for the avalio-lite setup (installer) for Windows 64-bit.
; packaging/windows/build-installer.ps1 runs ISCC with these defines, and only these:
;   /DAppVersion=<version>       from Cargo.toml
;   /DOutputName=<name>          the asset name without .exe, from avalio-lite-asset-name
;   /DOutputDir=<folder>         where the setup is written
;   /DSourceExe=<path>           the exe to install, as a full path
;   /DForOldUpdaters             only for the bridge file, which the updaters of 0.6.0 to 0.10.0 run
; The output name is not built here, so the name rules live only in crates/model/avalio-lite-update/src/target.rs.
; Relative paths below are relative to this file, in packaging\windows\.

#ifndef AppVersion
  #error AppVersion must be defined (/DAppVersion=x.y.z, from Cargo.toml)
#endif
#ifndef OutputName
  #error OutputName must be defined (/DOutputName=..., from avalio-lite-asset-name)
#endif
#ifndef OutputDir
  #error OutputDir must be defined (/DOutputDir=folder)
#endif
#ifndef SourceExe
  #error SourceExe must be defined (/DSourceExe=path\to\avalio-lite.exe)
#endif

[Setup]
; The app reads this uninstall record (...\Uninstall\{...}_is1, in HKLM for all users or HKCU for one) to tell where it was installed,
; so the AppId must never change. Inno reads "{{" as one "{".
AppId={{6F2B8A1E-3C4D-4E5F-9A7B-8C1D2E3F4A5B}
AppName=avalio lite
AppVersion={#AppVersion}
AppPublisher=Breren
AppPublisherURL=https://breren.com
DefaultDirName={autopf}\avalio-lite
DefaultGroupName=avalio lite
DisableProgramGroupPage=yes
; Always the group above, never the one of an earlier install: Inno would keep putting the shortcut in the
; "avalio-lite" group of the setups up to 0.10.0, which [InstallDelete] removes.
UsePreviousGroup=no
; The setup asks for its language, starting from Windows' own: many who want Galician have Windows in
; Spanish. A silent install doesn't ask. Default yes, stated here on purpose.
ShowLanguageDialog=yes
; For all users: {autopf} is Program Files, with administrator rights (UAC). A silent install that says
; nothing is this one too.
#ifndef ForOldUpdaters
PrivilegesRequired=admin
#else
; Those updaters say nothing of the mode. With a copy for one user beside one for all, Inno takes neither as the
; earlier install and follows this line: it must be the mode those updaters were written for, or the other copy
; is upgraded and the one that asked is left behind. With one copy, its own mode is kept either way.
PrivilegesRequired=lowest
#endif
; "dialog" (which allows /ALLUSERS and /CURRENTUSER too): a new install asks "for all users" (the
; default) or "for me only", which needs no rights and goes to %LOCALAPPDATA%\Programs. It must stay:
; without it Inno ignores UsePreviousPrivileges, and an update of a copy in the other mode (the updater of
; 0.10.0 and earlier runs this installer silently) puts a second copy beside it and leaves the old one
; and its icons in place.
PrivilegesRequiredOverridesAllowed=dialog
; Default yes, stated here on purpose: an earlier install is upgraded in its own mode and folder
; without asking: a per-user one needs no administrator rights, an all-users one does. Needs an AppId
; without constants, and "dialog" above.
UsePreviousPrivileges=yes
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
LicenseFile=..\..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; 64-bit only; Windows 10 1809 (build 17763) or later
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
SetupIconFile=..\..\assets\logo.ico
; Plain name: Inno's default "avalio-lite version X" would be stale after an in-app update.
UninstallDisplayName=avalio lite
; the exe carries the logo too (build.rs embeds it), so the uninstall entry shows it
UninstallDisplayIcon={app}\avalio-lite.exe
; The in-app updater runs this setup silently right after the app closes: the Restart Manager
; closes a copy still exiting. RestartApplications=no: this setup never restarts the app itself;
; the [Run] entries below open it.
CloseApplications=force
RestartApplications=no

[Languages]
; the app's languages that Inno Setup has a translation for; English first, for any other Windows language
Name: "en"; MessagesFile: "compiler:Default.isl"
; not one of the translations Inno Setup installs: its unofficial one, completed (see the file)
Name: "gl"; MessagesFile: "Galician.isl"
Name: "ca"; MessagesFile: "compiler:Languages\Catalan.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
; off by default: the desktop icon is opt-in
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; the installed exe is the same binary as the portable release
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "avalio-lite.exe"; Flags: ignoreversion

[InstallDelete]
; the shortcuts earlier setups made under the hyphenated name, so an upgrade leaves no second entry
Type: files; Name: "{autoprograms}\avalio-lite\avalio-lite.lnk"
; an upgrade by the setups up to 0.17.0 left the new name in the old group
Type: files; Name: "{autoprograms}\avalio-lite\avalio lite.lnk"
Type: dirifempty; Name: "{autoprograms}\avalio-lite"
Type: files; Name: "{autodesktop}\avalio-lite.lnk"

[Icons]
Name: "{group}\avalio lite"; Filename: "{app}\avalio-lite.exe"
Name: "{autodesktop}\avalio lite"; Filename: "{app}\avalio-lite.exe"; Tasks: desktopicon

[Run]
; a normal install offers to open the app at the end; a silent install never does
Filename: "{app}\avalio-lite.exe"; Description: "{cm:LaunchProgram,avalio lite}"; Flags: nowait postinstall skipifsilent runasoriginaluser
; For the bridge: copies 0.6.0 to 0.10.0 run this setup silently with /RELAUNCH=1 and expect it to
; open the app again. Remove it with the bridge file names (after 2027-05-15).
; As the user: an all-users setup has administrator rights, which the app must not inherit.
Filename: "{app}\avalio-lite.exe"; Flags: nowait runasoriginaluser; Check: Relaunch

[UninstallDelete]
; what an in-app update set aside and could not delete while the old program ran
Type: files; Name: "{app}\avalio-lite.exe.old*"
Type: files; Name: "{app}\avalio-lite.exe.new"

; The database, logs and settings are deliberately not removed on uninstall:
; they live in folders the user chose and hold their students' records.

[Code]
// Windows won't delete a program while it runs: uninstalling then would leave it behind, with no entry left to
// remove it by. Nobody can write to a running program's file, whichever user opened it. (Not AppMutex, which
// the setup would obey too: the updater of 0.10.0 and earlier starts it while the app is still closing.)
// After an in-app update another user may still run the old program, set aside as avalio-lite.exe.old, .old-2...
function ProgramIsOpen: Boolean;
var
  Found: TFindRec;
begin
  Result := False;
  if FindFirst(ExpandConstant('{app}\avalio-lite.exe*'), Found) then
    try
      repeat
        try
          TFileStream.Create(ExpandConstant('{app}\') + Found.Name, fmOpenReadWrite or fmShareDenyNone).Free;
        except
          Result := True;
        end;
      until Result or not FindNext(Found);
    finally
      FindClose(Found);
    end;
end;

function InitializeUninstall: Boolean;
begin
  Result := True;
  while Result and ProgramIsOpen do
    Result := SuppressibleMsgBox(FmtMessage(SetupMessage(msgUninstallAppRunningError), ['avalio lite']),
      mbError, MB_OKCANCEL, IDCANCEL) = IDOK;
end;

// The in-app updater passes /RELAUNCH=1; a silent install for any other reason doesn't open the app.
function Relaunch: Boolean;
begin
  Result := ExpandConstant('{param:RELAUNCH|0}') = '1';
end;
