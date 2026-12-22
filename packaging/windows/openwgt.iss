; The Windows installer (Inno Setup 6): the program, a Start menu entry, a
; desktop icon (a box to tick, ticked) and an uninstaller, for the one user
; without asking for administrator rights. Built by CI, one per architecture:
;   iscc /DVersion=0.15.0 /DArch=x64compatible /DExe=openwgt-windows-x86_64.exe /DOut=openwgt-windows-x86_64-setup openwgt.iss
;   iscc /DVersion=0.15.0 /DArch=arm64 /DExe=openwgt-windows-arm64.exe /DOut=openwgt-windows-arm64-setup openwgt.iss
; (the paths are from this folder; the .exe is taken from, and the setup
; written to, the repository's root, where CI's Package step puts them.)

#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef Arch
  #define Arch "x64compatible"
#endif
#ifndef Exe
  #define Exe "openwgt-windows-x86_64.exe"
#endif
#ifndef Out
  #define Out "openwgt-windows-x86_64-setup"
#endif

[Setup]
AppId={{6F1D2C1E-5B7A-4E35-9C55-0E8B6F2A7D14}
AppName=OpenWGT
AppVersion={#Version}
AppPublisher=The OpenWGT authors
AppPublisherURL=https://gustavn.se/openwgt
AppSupportURL=https://github.com/gustavn64/OpenWGT
DefaultDirName={autopf}\OpenWGT
DefaultGroupName=OpenWGT
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed={#Arch}
ArchitecturesInstallIn64BitMode={#Arch}
LicenseFile=..\..\LICENSE
SetupIconFile=..\..\crates\openwgt\res\icon.ico
UninstallDisplayIcon={app}\openwgt.exe
OutputDir=..\..
OutputBaseFilename={#Out}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "da"; MessagesFile: "compiler:Languages\Danish.isl"
Name: "nb"; MessagesFile: "compiler:Languages\Norwegian.isl"
Name: "nl"; MessagesFile: "compiler:Languages\Dutch.isl"
; (Swedish and Icelandic where this Inno Setup has them)
#if FileExists(CompilerPath + "Languages\Swedish.isl")
Name: "sv"; MessagesFile: "compiler:Languages\Swedish.isl"
#endif
#if FileExists(CompilerPath + "Languages\Icelandic.isl")
Name: "is"; MessagesFile: "compiler:Languages\Icelandic.isl"
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\{#Exe}"; DestDir: "{app}"; DestName: "openwgt.exe"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\crates\engine\fonts\README.md"; DestDir: "{app}\fonts"; Flags: ignoreversion
Source: "..\..\crates\engine\fonts\LICENSE-*.txt"; DestDir: "{app}\fonts"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\OpenWGT"; Filename: "{app}\openwgt.exe"
Name: "{autodesktop}\OpenWGT"; Filename: "{app}\openwgt.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\openwgt.exe"; Description: "{cm:LaunchProgram,OpenWGT}"; Flags: nowait postinstall skipifsilent
