; Audio Guardian Rust Installer Script
; For use with Inno Setup (https://jrsoftware.org/isinfo.php)
; To compile: iscc audio-guardian-rust-installer.iss

[Setup]
AppName=Audio Guardian Rust
AppVersion=2.0.0
AppPublisher=Audio Guardian Project
AppURL=https://github.com/farmanullah1/audio-auto-mute-rust
AppCopyright=Copyright © 2024 Audio Guardian Project
DefaultDirName={pf}\Audio Guardian Rust
DefaultGroupName=Audio Guardian
LicenseFile=LICENSE
InfoBeforeFile=README.md
OutputDir=installer
OutputBaseFilename=audio-guardian-rust-2.0.0-installer
SetupIconFile=installer\icon.ico
Compression=lzma
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=low

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startmenuicon"; Description: "{cm:CreateStartupIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: checked

[Files]
Source: "target\release\audio-auto-mute-rust.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Audio Guardian Rust"; Filename: "{app}\audio-auto-mute-rust.exe"
Name: "{group}\Uninstall Audio Guardian"; Filename: "{uninstallexe}"
Name: "{autostart}\Audio Guardian Rust"; Filename: "{app}\audio-auto-mute-rust.exe"; Tasks: startmenuicon
Name: "{commondesktop}\Audio Guardian Rust"; Filename: "{app}\audio-auto-mute-rust.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\audio-auto-mute-rust.exe"; Description: "{cm:LaunchProgram,Audio Guardian Rust}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: dirifempty; Name: "{app}"

[Code]
function InitializeSetup(): Boolean;
begin
  Result := True;
end;
