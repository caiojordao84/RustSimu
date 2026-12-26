#ifndef AppVersion
  #define AppVersion "0.0.3"
#endif

#define MyAppName "RustSimu"
#define MyAppPublisher "RustSimu"
#define MyAppURL "https://github.com/caiojordao84/RustSimu"
#define MyAppExeName "RustSimu.exe"

[Setup]
AppId={{8F3D4B2A-6E91-4B28-9C4D-1A5E7F0B2D3C}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppVerName={#MyAppName} {#AppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
; Por omissão instala só para o utilizador (%LOCALAPPDATA%\Programs), sem UAC.
; Um administrador pode escolher "todos os utilizadores" e instalar em Program Files:
; é a única pasta onde as políticas de escola (AppLocker, regras por caminho)
; deixam correr programas a quem não é administrador.
DefaultDirName={autopf}\{#MyAppName}
DisableProgramGroupPage=yes
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog commandline
UsePreviousPrivileges=yes
; Mostra a GPLv3 no instalador, antes de escolher a pasta.
LicenseFile=..\..\LICENSE
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2/normal
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\icons\rustsimu.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
OutputDir=..\..\dist
OutputBaseFilename=RustSimu-windows-x86_64-setup

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "portuguese"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
; A pasta dos símbolos até à versão 0.0.2.
Type: filesandordirs; Name: "{app}\symbols_qet"

[Files]
Source: "..\..\dist\RustSimu\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\RustSimu\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\RustSimu\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\RustSimu\simbolos\*"; DestDir: "{app}\simbolos"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\dist\RustSimu\Projetos\*"; DestDir: "{app}\Projetos"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
