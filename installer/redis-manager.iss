; Redis Manager Windows installer (Inno Setup 7; also works with 6)
; Build: cargo release   (or .\scripts\build-installer.ps1)
; Windows x64 only. Expects the portable binary:
;   dist\redis-manager-portable-{version}-x64.exe
; Installed process name stays redis-manager.exe (shortcuts / taskkill / autostart).

#define MyAppName "Redis Manager"
#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif
#define MyAppPublisher "Redis Manager"
#define MyAppExeName "redis-manager.exe"
#define MyPortableName "redis-manager-portable-" + MyAppVersion + "-x64.exe"
#define MySetupName "redis-manager-setup-" + MyAppVersion + "-x64"

[Setup]
AppId={{C1D2E3F4-A5B6-4789-9ABC-DEF012345678}
; x64compatible also matches Windows 11 on Arm, which runs x64 apps via emulation.
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion} (x64)
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
; User picks the install folder on this page.
DisableDirPage=no
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename={#MySetupName}
SetupIconFile=app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
MinVersion=10.0
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; Install as redis-manager.exe.
Source: "..\dist\{#MyPortableName}"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent runascurrentuser

[UninstallDelete]
; Runtime extracts (runtime/redis) live beside the exe.
; config.json lives in %LOCALAPPDATA%\Redis Manager.
Type: filesandordirs; Name: "{app}"

[Code]
function InitializeUninstall(): Boolean;
var
  ResultCode: Integer;
begin
  // Stop a running instance so files can be removed.
  Exec('taskkill.exe', '/F /IM {#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec('taskkill.exe', '/F /IM redis-server.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Result := True;
end;
