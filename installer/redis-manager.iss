; Redis Manager Windows installer (Inno Setup 7; also works with 6)
; Build: cargo release   (or .\scripts\build-installer.ps1)
; Targets come from .env: BUILD_WINDOWS_X64 / BUILD_WINDOWS_ARM64
; Compile with /DMyArch=x64 or /DMyArch=arm64.
; Expects the matching portable binary:
;   dist\redis-manager-portable-{version}-{arch}.exe
; Installed process name stays redis-manager.exe (shortcuts / taskkill / autostart).

#define MyAppName "Redis Manager"
#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif
#ifndef MyArch
  #define MyArch "x64"
#endif
#define MyAppPublisher "Redis Manager"
#define MyAppExeName "redis-manager.exe"
#define MyPortableName "redis-manager-portable-" + MyAppVersion + "-" + MyArch + ".exe"
#define MySetupName "redis-manager-setup-" + MyAppVersion + "-" + MyArch
#if MyArch == "arm64"
  #define MyArchLabel "ARM64"
#else
  #define MyArchLabel "x64"
#endif

[Setup]
#if MyArch == "arm64"
AppId={{E3F4A5B6-C7D8-4901-BCDE-F01234567890}
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
AppId={{C1D2E3F4-A5B6-4789-9ABC-DEF012345678}
; Prefer native ARM64 installer on Arm PCs (x64compatible would also match Win11 ARM).
ArchitecturesAllowed=x64compatible and not arm64
ArchitecturesInstallIn64BitMode=x64compatible
#endif
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion} ({#MyArchLabel})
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
; One arch per installer; install as redis-manager.exe.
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
