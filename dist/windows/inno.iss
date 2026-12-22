; Man Language toolchain -- Windows installer (Inno Setup 6)
;
; L7p / spec ch.14 s3.9: per-user install, no admin, PATH only, no shell-profile
; edits, does NOT overwrite any system LLVM.
;
; Build FULL installer (D53 default; private LLVM/LLD + MSVC/UCRT/SDK libs bundled):
;
;   powershell -File dist\package.ps1 -Full -KeepStage -SkipBuild -LlvmBin <LLVM bin>
;   ISCC /DAppVersion=0.1.0 dist\windows\inno.iss
;
; A slim stage (package.ps1 without -Full) still builds a slim installer for
; developers who already have LLVM on PATH. The full stage adds lib\man\llvm\*
; and lib\man\msvc\* to {app}\lib\man\*, so the installed toolchain is self-contained.
;
; (package.ps1 builds the static-CRT release lanc.exe itself; add -SkipBuild to reuse it.)
;
; Output: dist/out/ManLang-Setup-<ver>-x64.exe
; Acceptance: powershell -File dist\windows\inno-smoke.ps1 [-Full] (compile+silent install+
; uninstall, PATH isolated through MAN_INNO_ENV_KEY; D61 manifest + zero-residue assertions;
; -Full also asserts bundled LLVM/CRT + clean-PATH doctor/hello).
;
; ASCII-only on purpose: ISCC reads BOM-less files as ANSI on some systems.

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#define AppName "Man Language"
#define AppPublisher "Man Language Project"
#define AppExe "lanc.exe"
; Stable AppId: must NEVER change, or upgrades install side-by-side.
; {{...} is an escaped brace in Inno's preprocessor.
#define AppId "{{7A1F2C64-3B7E-4F2A-9C55-0D1E2B3A4C60}"

[Setup]
AppId={#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
; Per-user location: no admin, uninstalls cleanly, survives other users.
DefaultDirName={localappdata}\Programs\Man
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; lowest = no UAC prompt; the only writable places are {localappdata} and HKCU.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\out
OutputBaseFilename=ManLang-Setup-{#AppVersion}-x64
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; We touch the user PATH -> tell the environment to refresh.
ChangesEnvironment=yes
UninstallDisplayName={#AppName} {#AppVersion}
LicenseFile=..\..\LICENSE
; No "silent telemetry"; no download during install (spec s3.9.10).
DisableReadyMemo=no
SetupLogging=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addtopath"; Description: "Add {#AppExe} to my PATH (recommended)"; GroupDescription: "Environment:"
Name: "desktopicon"; Description: "Create a documentation shortcut"; GroupDescription: "Shortcuts:"; Flags: unchecked

[Files]
; Everything comes from the portable stage produced by dist/package.ps1 -KeepStage.
Source: "..\stage\bin\{#AppExe}"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "..\stage\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\stage\mans.toml"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\stage\mans.lock"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\stage\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\stage\manifest.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\stage\sbom.spdx.json"; DestDir: "{app}"; Flags: ignoreversion
; Target packages (if any) land next to the toolchain, not in {app}\bin.
Source: "..\stage\targets\*"; DestDir: "{app}\targets"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
; D53 full payload: private LLVM/LLD + MSVC/UCRT/SDK libs (present when the stage
; was built with `package.ps1 -Full`; skip cleanly for a slim stage).
Source: "..\stage\lib\man\llvm\*"; DestDir: "{app}\lib\man\llvm"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "..\stage\lib\man\msvc\*"; DestDir: "{app}\lib\man\msvc"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
; D61: writes <app>\install-manifest.json at the end of installation (see [Code]).
Source: "manifest-helper.ps1"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Man Language Docs"; Filename: "{app}\README.md"
Name: "{group}\Uninstall Man Language"; Filename: "{uninstallexe}"
Name: "{userdesktop}\Man Language Docs"; Filename: "{app}\README.md"; Tasks: desktopicon

[Run]
; Post-install self check: shows the same output as `lanc doctor`.
; runascurrentuser keeps it in the user's context (no elevation).
Filename: "{app}\bin\{#AppExe}"; Parameters: "doctor"; Description: "Run `lanc doctor` self-check"; Flags: postinstall runascurrentuser nowait skipifsilent

[UninstallRun]
; Nothing to stop: lanc is a CLI. Kept as an explicit placeholder so future
; background components (LSP daemon) have a documented hook.
Filename: "{cmd}"; Parameters: "/c exit 0"; Flags: runhidden; RunOnceId: "ManNoop"

[UninstallDelete]
; D61: install-manifest.json is written after [Files] extraction, so Inno's own
; uninstall log does not know about it; delete it explicitly. Then remove the
; directories only when empty (user files are never deleted).
Type: files; Name: "{app}\install-manifest.json"
Type: files; Name: "{app}\manifest-helper.log"
Type: dirifempty; Name: "{app}\bin"
Type: dirifempty; Name: "{app}\targets"
; Full payload dirs (D53): remove only when empty, deepest first.
Type: dirifempty; Name: "{app}\lib\man\llvm\bin"
Type: dirifempty; Name: "{app}\lib\man\llvm"
Type: dirifempty; Name: "{app}\lib\man\msvc\lib\x64\msvc"
Type: dirifempty; Name: "{app}\lib\man\msvc\lib\x64\ucrt"
Type: dirifempty; Name: "{app}\lib\man\msvc\lib\x64\um"
Type: dirifempty; Name: "{app}\lib\man\msvc\lib\x64\clang"
Type: dirifempty; Name: "{app}\lib\man\msvc\lib\x64"
Type: dirifempty; Name: "{app}\lib\man\msvc\lib"
Type: dirifempty; Name: "{app}\lib\man\msvc"
Type: dirifempty; Name: "{app}\lib\man"
Type: dirifempty; Name: "{app}\lib"
Type: dirifempty; Name: "{app}"

; F-02 (2026-12-22): upgrade / rollback cleanup. Inno does not run the previous version's
; uninstaller on an in-place upgrade; without this, files that only the OLD version shipped
; (e.g. targets\*, lib\man\** payloads) stay behind -> mixed-version install, stale entries in
; install-manifest.json and residue after uninstall. Delete ONLY product-managed payload dirs and
; package root files (all of which are re-created by [Files]/[Code] below); user files in {app}
; are never touched.
[InstallDelete]
Type: filesandordirs; Name: "{app}\bin"
Type: filesandordirs; Name: "{app}\targets"
Type: filesandordirs; Name: "{app}\lib\man"
Type: files; Name: "{app}\README.md"
Type: files; Name: "{app}\mans.toml"
Type: files; Name: "{app}\mans.lock"
Type: files; Name: "{app}\LICENSE"
Type: files; Name: "{app}\manifest.json"
Type: files; Name: "{app}\sbom.spdx.json"
Type: files; Name: "{app}\manifest-helper.ps1"
Type: files; Name: "{app}\install-manifest.json"
Type: dirifempty; Name: "{app}\lib"

[Code]
{ Add/remove the bin directory on the USER PATH (HKCU\Environment).
  We deliberately do NOT touch the system PATH and do NOT edit any shell profile. }

const
  PathValue = 'Path';

var
  RootExistedBefore: Boolean;

{ D61 test hook: the default is HKCU\Environment. Tests set MAN_INNO_ENV_KEY to a
  scratch key so the real user PATH is never touched. }
function EnvKey(): string;
begin
  Result := 'Environment';
  if GetEnv('MAN_INNO_ENV_KEY') <> '' then
    Result := GetEnv('MAN_INNO_ENV_KEY');
end;

function GetUserPath(): string;
var
  V: string;
begin
  if not RegQueryStringValue(HKCU, EnvKey(), PathValue, V) then
    V := '';
  Result := V;
end;

function PathContains(const Path, Dir: string): Boolean;
var
  P, D: string;
begin
  P := ';' + Uppercase(Path) + ';';
  D := ';' + Uppercase(Dir) + ';';
  Result := Pos(D, P) > 0;
end;

procedure SetUserPath(const Value: string);
begin
  RegWriteExpandStringValue(HKCU, EnvKey(), PathValue, Value);
end;

function NeedsAddPath(Param: string): Boolean;
begin
  Result := not PathContains(GetUserPath(), ExpandConstant(Param));
end;

procedure AddToPath(Dir: string);
var
  P: string;
begin
  P := GetUserPath();
  if PathContains(P, Dir) then
    exit;
  if (P <> '') and (P[Length(P)] <> ';') then
    P := P + ';';
  SetUserPath(P + Dir);
end;

procedure RemoveFromPath(Dir: string);
var
  P, Item, Acc: string;
  I: Integer;
begin
  P := GetUserPath();
  if P = '' then
    exit;
  { SplitString is available in Inno 6; keep it simple and manual otherwise. }
  Acc := '';
  while P <> '' do
  begin
    I := Pos(';', P);
    if I = 0 then
    begin
      Item := P;
      P := '';
    end
    else
    begin
      Item := Copy(P, 1, I - 1);
      P := Copy(P, I + 1, Length(P));
    end;
    if (Item <> '') and (Uppercase(Item) <> Uppercase(Dir)) then
    begin
      if Acc <> '' then
        Acc := Acc + ';';
      Acc := Acc + Item;
    end;
  end;
  SetUserPath(Acc);
end;

procedure WriteManifest();
var
  Cmd, Root, PathEntry, CreatedRoot, PsExe: string;
  Code, I: Integer;
begin
  Root := ExpandConstant('{app}');
  PathEntry := '';
  if WizardIsTaskSelected('addtopath') then
    PathEntry := ExpandConstant('{app}\bin');
  if RootExistedBefore then
    CreatedRoot := 'false'
  else
    CreatedRoot := 'true';
  { 286b: use the absolute Windows PowerShell path. GitHub runners launch setup
    with a PATH that includes pwsh 7 but not WindowsPowerShell\v1.0, so a bare
    'powershell.exe' Exec can fail there and leave install-manifest.json unwritten. }
  PsExe := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  if not FileExists(PsExe) then
    PsExe := 'powershell.exe';
  { 286c: redirect the helper's stdout+stderr to manifest-helper.log in the app dir
    (removed by UninstallDelete) so a silent-install failure leaves the real error for CI. }
  Cmd := '/c ""' + PsExe + '" -NoProfile -ExecutionPolicy Bypass -File "' + Root + '\manifest-helper.ps1"' +
         ' -Root "' + Root + '"' +
         ' -Version "{#AppVersion}"' +
         ' -PathEntry "' + PathEntry + '"' +
         ' -CreatedRoot ' + CreatedRoot +
         ' > "' + Root + '\manifest-helper.log" 2>&1"';
  Log('D61 manifest helper: ' + PsExe + ' ' + Cmd);
  if not Exec(ExpandConstant('{cmd}'), Cmd, '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Log('D61 manifest helper could not start: ' + PsExe)
  else if Code <> 0 then
    Log('D61 manifest helper failed with code ' + IntToStr(Code))
  else begin
    I := 0;
    while (not FileExists(Root + '\install-manifest.json')) and (I < 100) do begin
      Sleep(100);
      I := I + 1;
    end;
    if FileExists(Root + '\install-manifest.json') then
      Log('D61 manifest written')
    else
      Log('D61 manifest still missing after helper');
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    RootExistedBefore := DirExists(ExpandConstant('{app}'));
  if CurStep = ssPostInstall then
  begin
    if WizardIsTaskSelected('addtopath') then
      AddToPath(ExpandConstant('{app}\bin'));
    WriteManifest();
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromPath(ExpandConstant('{app}\bin'));
end;

{ Guard: refuse to install over a *different* product's directory (spec s3.9.10:
  never overwrite system LLVM or another Man variant). }
function InitializeSetup(): Boolean;
var
  Existing: string;
begin
  Result := True;
  if RegQueryStringValue(HKCU, 'Software\ManLanguage', 'InstallDir', Existing) then
    if (Existing <> '') and (Existing <> ExpandConstant('{app}')) then
      if MsgBox('Another Man Language install is registered at:' + #13#10 +
                Existing + #13#10#13#10 + 'Continue anyway?', mbConfirmation, MB_YESNO) = IDNO then
        Result := False;
end;
