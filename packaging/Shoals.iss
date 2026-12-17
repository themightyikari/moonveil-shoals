#define Version "0.45.6"
#define Project "https://github.com/themightyikari/moonveil-shoals"
#define Exe "Moonveil Shoals.exe"
#define Args "--first-seed 693417 --first-workshop --first-town"
#define Runtime "dlss-2.14.16"
[Setup]
AppId={{6089F90A-70DE-49DA-8916-31FC567CCB23}
AppName=Moonveil Shoals
AppVersion={#Version}
AppVerName=Moonveil Shoals 45.6
AppPublisher=themightyikari
AppPublisherURL={#Project}
AppSupportURL={#Project}/issues
AppUpdatesURL={#Project}/releases
VersionInfoVersion={#Version}.0
VersionInfoDescription=Moonveil Shoals 45.6 Setup
VersionInfoCompany=themightyikari
DefaultDirName={localappdata}\Programs\Moonveil Shoals
DefaultGroupName=Moonveil Shoals
PrivilegesRequired=lowest
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0.17763
WizardStyle=modern dynamic
SetupIconFile={#Root}\game\Moonveil.ico
UninstallDisplayIcon={app}\{#Exe}
DisableWelcomePage=no
DisableProgramGroupPage=yes
DisableDirPage=no
DisableReadyPage=no
UsePreviousTasks=yes
Compression=lzma2/fast
SolidCompression=yes
OutputDir={#OutDir}
#ifdef Bundle
OutputBaseFilename=Moonveil-Shoals-45-Setup-x64-with-DLSS
#else
OutputBaseFilename=Moonveil-Shoals-45-Setup-x64
#endif
RestartApplications=no
CloseApplications=no
SetupLogging=yes
[Messages]
WelcomeLabel1=Moonveil Shoals
WelcomeLabel2=This will install Moonveil Shoals 45.6 for your Windows account.%n%nClose the game before installing. Worlds are kept separately from the game files and survive an uninstall.
FinishedLabel=Moonveil Shoals is installed. Open it from the Start menu. Your first world starts in Gullwatch Castle on seed 693417.%n%nAllow time for the first island to load. Press Y on Xbox or I on a keyboard to open your inventory.
[Tasks]
Name: "desktop"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts"; Flags: unchecked
[Files]
#ifdef Bundle
Source: "{#Terms}"; Flags: dontcopy
#endif
Source: "{#Artwork}"; DestDir: "{app}"; DestName: "Shoals.dat"; Flags: ignoreversion
Source: "{#Root}\ASSETS.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\ART-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Game}"; DestDir: "{app}"; DestName: "{#Exe}"; Flags: ignoreversion
Source: "{#DXC}\dxcompiler.dll"; DestDir: "{app}\compiler"; Flags: ignoreversion
Source: "{#DXC}\dxil.dll"; DestDir: "{app}\compiler"; Flags: ignoreversion
Source: "{#DXC}\LICENSE-MS.txt"; DestDir: "{app}\compiler"; Flags: ignoreversion
Source: "{#DXC}\LICENSE-LLVM.txt"; DestDir: "{app}\compiler"; Flags: ignoreversion
Source: "{#Root}\game\Building guide.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\Valheim files.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\Feedback.url"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\game\Read me.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\game\assets\woodland\Reserve.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\packaging\Dependencies.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#Root}\LICENSE-streamline.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\CREDITS.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\THIRD-PARTY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\EXPLORE.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\LANDSCAPES.md"; DestDir: "{app}"; Flags: ignoreversion
#ifdef Bundle
Source: "{#Sdk}\bin\x64\sl.interposer.dll"; DestDir: "{app}\{#Runtime}"; Flags: ignoreversion; Check: InstallRuntime
Source: "{#Sdk}\bin\x64\sl.common.dll"; DestDir: "{app}\{#Runtime}"; Flags: ignoreversion; Check: InstallRuntime
Source: "{#Sdk}\bin\x64\sl.dlss.dll"; DestDir: "{app}\{#Runtime}"; Flags: ignoreversion; Check: InstallRuntime
Source: "{#Sdk}\bin\x64\nvngx_dlss.dll"; DestDir: "{app}\{#Runtime}"; Flags: ignoreversion; Check: InstallRuntime
Source: "{#Sdk}\bin\x64\nvngx_dlss.license.txt"; DestDir: "{app}\{#Runtime}"; Flags: ignoreversion; Check: InstallRuntime
Source: "{#Sdk}\license.txt"; DestDir: "{app}\{#Runtime}"; Flags: ignoreversion; Check: InstallRuntime
Source: "{#Sdk}\3rd-party-licenses.md"; DestDir: "{app}\{#Runtime}"; Flags: ignoreversion; Check: InstallRuntime
#endif
[Icons]
Name: "{group}\Moonveil Shoals"; Filename: "{app}\{#Exe}"; Parameters: "{#Args}"; WorkingDir: "{app}"
Name: "{group}\The Awakening"; Filename: "{app}\{#Exe}"; Parameters: "--awakening"; WorkingDir: "{app}"
Name: "{group}\Getting started"; Filename: "{app}\Read me.txt"; WorkingDir: "{app}"
Name: "{userdesktop}\Moonveil Shoals"; Filename: "{app}\{#Exe}"; Parameters: "{#Args}"; WorkingDir: "{app}"; Tasks: desktop; Check: DesktopAvailable
Name: "{group}\Issues and feedback"; Filename: "{app}\Feedback.url"
[Run]
Filename: "{app}\{#Exe}"; Parameters: "{#Args}"; WorkingDir: "{app}"; Description: "Launch Moonveil Shoals"; Flags: nowait postinstall skipifsilent
[Code]
function DesktopAvailable: Boolean;
var Link: String;
begin
  Link := ExpandConstant('{userdesktop}\Moonveil Shoals.lnk');
  Result := not FileExists(Link);
end;
#ifdef Bundle
var
  OptionalPage: TWizardPage;
  Accept: TNewCheckBox;
  TermsView: TNewMemo;
  Info: TNewStaticText;
function InstallRuntime: Boolean;
begin
  Result := (not WizardSilent) and Accept.Checked;
end;
procedure InitializeWizard;
begin
  OptionalPage := CreateCustomPage(wpSelectTasks, 'Optional DLSS Super Resolution',
    'Leave the box clear to install the game without adding any NVIDIA files.');
  Info := TNewStaticText.Create(OptionalPage);
  Info.Parent := OptionalPage.Surface;
  Info.AutoSize := False;
  Info.WordWrap := True;
  Info.SetBounds(0, 0, OptionalPage.SurfaceWidth, ScaleY(38));
  Info.Caption := 'For a compatible GeForce RTX GPU. The files are inside this installer. These terms apply only to the optional NVIDIA software. Existing files are left in place if you skip.';
  TermsView := TNewMemo.Create(OptionalPage);
  TermsView.Parent := OptionalPage.Surface;
  TermsView.ReadOnly := True;
  TermsView.ScrollBars := ssVertical;
  TermsView.WordWrap := True;
  TermsView.SetBounds(0, Info.Height, OptionalPage.SurfaceWidth, OptionalPage.SurfaceHeight - Info.Height - ScaleY(37));
  ExtractTemporaryFile('OptionalTerms.txt');
  TermsView.Lines.LoadFromFile(ExpandConstant('{tmp}\OptionalTerms.txt'));
  if Length(TermsView.Text) < 1000 then RaiseException('Unable to display the NVIDIA terms.');
  Accept := TNewCheckBox.Create(OptionalPage);
  Accept.Parent := OptionalPage.Surface;
  Accept.SetBounds(0, TermsView.Top + TermsView.Height + ScaleY(6), OptionalPage.SurfaceWidth, ScaleY(25));
  Accept.Caption := 'I agree to the NVIDIA terms and want to install DLSS.';
  Accept.Checked := False;
end;
#endif
