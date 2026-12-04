#ifndef AppVersion
  #define AppVersion "3.0.0"
#endif

[Setup]
AppId={{8F6C6C3B-9D6B-4E15-9A3B-24F56B0F62C1}
AppName=Audio Guardian Rust
AppVersion={#AppVersion}
AppPublisher=Audio Guardian Contributors
AppPublisherURL=https://github.com/farmanullah1/audio-auto-mute-rust
AppSupportURL=https://github.com/farmanullah1/audio-auto-mute-rust/issues
DefaultDirName={localappdata}\Audio Guardian Rust
DefaultGroupName=Audio Guardian Rust
PrivilegesRequired=lowest
OutputDir=..\target\installer
OutputBaseFilename=AudioGuardianRust-Setup-v{#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\audio-auto-mute-rust.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "Launch Audio Guardian Rust when Windows starts"; GroupDescription: "Startup:"

[Files]
Source: "..\target\release\audio-auto-mute-rust.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Audio Guardian Rust"; Filename: "{app}\audio-auto-mute-rust.exe"; Parameters: "--gui"
Name: "{group}\Uninstall Audio Guardian Rust"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Audio Guardian Rust"; Filename: "{app}\audio-auto-mute-rust.exe"; Parameters: "--gui"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Audio Guardian Rust"; ValueData: """{app}\audio-auto-mute-rust.exe"" --gui"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\audio-auto-mute-rust.exe"; Parameters: "--gui"; Description: "{cm:LaunchProgram,Audio Guardian Rust}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ConfigDir: String;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    ConfigDir := ExpandConstant('{userprofile}\.config\Audio Guardian Rust');
    if DirExists(ConfigDir) then
    begin
      if MsgBox('Do you want to remove your saved Audio Guardian Rust settings and logs?' #13#10 + ConfigDir, mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      begin
        DelTree(ConfigDir, True, True, True);
      end;
    end;
  end;
end;
