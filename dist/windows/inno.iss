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
; D153 / task-35 (2026-12-24) icon wiring:
;   - SetupIconFile = assets/brand/man-icon/man-icon.ico (finalized lycoris-seed icon)
;   - dist/package.ps1 stages the same ico as <stage>\man.ico; [Files] installs it to
;     {app}\man.ico (listed in manifest.files / SBOM / doctor D16)
;   - Start Menu + Uninstall shortcuts use IconFilename="{app}\man.ico";
;     UninstallDisplayIcon="{app}\man.ico" covers Apps & Features.
;   - lanc.exe itself has no embedded icon yet (needs a Rust/cargo resource change,
;     requested from mainline); shortcuts therefore point at {app}\man.ico.
;   - To compile in a TEMP layout without touching real dist\stage / dist\out:
;       ISCC /DAppVersion=0.1.0 /DStageDir=<abs stage> /O<abs out> inno.iss
;     (a stage without man.ico fails the build: the icon is required).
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
; D180: same id without the directive-level brace escape, passed to update-helper.ps1
; so it can look up the real uninstall registry key ({GUID}_is1).
#define AppIdPlain "{7A1F2C64-3B7E-4F2A-9C55-0D1E2B3A4C60}"

; D153/task-35: [Files] stage dir. Default keeps the historical repo layout
; (dist\windows\..\stage = dist\stage); smokes/tests override it with an absolute
; TEMP path so the real dist\stage is never touched.
#ifndef StageDir
  #define StageDir "..\stage"
#endif

; D153/task-35: finalized Man icon (assets/brand/man-icon/man-icon.ico, relative to
; this script = repo root). Used at compile time for the Setup/uninstaller icon.
#ifndef IconFile
  #define IconFile "..\..\assets\brand\man-icon\man-icon.ico"
#endif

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
; D153/task-35: installer + uninstaller icon = finalized Man lycoris-seed icon.
SetupIconFile={#IconFile}
; We touch the user PATH -> tell the environment to refresh.
ChangesEnvironment=yes
UninstallDisplayName={#AppName} {#AppVersion}
; D153/task-35: Apps & Features / Uninstall entry icon = installed {app}\man.ico
; (the .ico is shipped by [Files] and listed in manifest.files).
UninstallDisplayIcon={app}\man.ico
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
Source: "{#StageDir}\bin\{#AppExe}"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "{#StageDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\mans.toml"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\mans.lock"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\manifest.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\sbom.spdx.json"; DestDir: "{app}"; Flags: ignoreversion
; D153/task-35: finalized Man icon (staged as man.ico by dist/package.ps1). Required:
; deliberately NO skipifsourcedoesntexist -- a stage without man.ico fails the build.
Source: "{#StageDir}\man.ico"; DestDir: "{app}"; Flags: ignoreversion
; Target packages (if any) land next to the toolchain, not in {app}\bin.
Source: "{#StageDir}\targets\*"; DestDir: "{app}\targets"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
; D53 full payload: private LLVM/LLD + MSVC/UCRT/SDK libs (present when the stage
; was built with `package.ps1 -Full`; skip cleanly for a slim stage).
Source: "{#StageDir}\lib\man\llvm\*"; DestDir: "{app}\lib\man\llvm"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "{#StageDir}\lib\man\msvc\*"; DestDir: "{app}\lib\man\msvc"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
; D61: writes <app>\install-manifest.json at the end of installation (see [Code]).
Source: "manifest-helper.ps1"; DestDir: "{app}"; Flags: ignoreversion
; D180: pre-install update helper (not installed).  InitializeSetup extracts it to {tmp},
; detects a valid old install, runs its uninstaller silently, verifies it is cleared, and
; aborts the setup if not.  See dist/windows/update-helper.ps1.
Source: "update-helper.ps1"; Flags: dontcopy

[Icons]
; D153/task-35: Start Menu (docs + uninstall) and desktop docs shortcuts use the
; installed Man icon ({app}\man.ico). lanc.exe has no embedded icon yet, so we do
; NOT point shortcuts at {app}\bin\lanc.exe. IconFilename is asserted by inno-smoke.
Name: "{group}\Man Language Docs"; Filename: "{app}\README.md"; IconFilename: "{app}\man.ico"
Name: "{group}\Uninstall Man Language"; Filename: "{uninstallexe}"; IconFilename: "{app}\man.ico"
Name: "{userdesktop}\Man Language Docs"; Filename: "{app}\README.md"; Tasks: desktopicon; IconFilename: "{app}\man.ico"

[Run]
; Post-install self check: shows the same output as `lanc doctor`.
; runascurrentuser keeps it in the user's context (no elevation).
Filename: "{app}\bin\{#AppExe}"; Parameters: "doctor"; Description: "Run `lanc doctor` self-check"; Flags: postinstall runascurrentuser nowait skipifsilent

[UninstallRun]
; Nothing to stop: lanc is a CLI. Kept as an explicit placeholder so future
; background components (LSP daemon) have a documented hook.
Filename: "{cmd}"; Parameters: "/c exit 0"; Flags: runhidden; RunOnceId: "ManNoop"

[UninstallDelete]
; F-02/FI-FIND-05 P1 (B04 v4; repair 496) second layer: [InstallDelete] now removes
; any stale unins* pair on reinstall, but an install created by a pre-fix build (or an
; edge state where a stale pair coexists with the active uninstaller) can still reach
; uninstall with unins000.* + unins001.*. The active uninstaller does not own the
; stale pair -> deleting {app} fails (145) and prefix/unins000* remain after a
; successful uninstall (D61 zero-residue violation). Delete stale Inno uninstaller
; files here; the running uninstaller and its own .dat are handled by Inno's
; self-cleanup. Only Inno-style names (unins + 3 chars + .exe/.dat, e.g.
; unins000/unins001) in {app} match; user files such as "uninstall-helper.exe" or
; "my-notes.txt" are not touched.
Type: files; Name: "{app}\unins???.exe"
Type: files; Name: "{app}\unins???.dat"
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
; F-02/FI-FIND-05 P1 (B04 v4; repair 496): an interrupted install can leave a stale
; incomplete unins000.exe/.dat. A recovery reinstall would otherwise create unins001.*
; next to it (dual uninstallers; the stale pair is not owned by the active uninstaller
; and later blocks {app} deletion -> residue). Delete the stale/uninstaller pair before
; [Files]; Setup then creates its own current uninstaller (unins000) at the end.
; [UninstallDelete] below is the second layer for installs that predate this fix.
; Only Inno-style names (unins + 3 chars + .exe/.dat) in {app} match; user files are
; never touched.
Type: files; Name: "{app}\unins???.exe"
Type: files; Name: "{app}\unins???.dat"
Type: filesandordirs; Name: "{app}\bin"
Type: filesandordirs; Name: "{app}\targets"
Type: filesandordirs; Name: "{app}\lib\man"
Type: files; Name: "{app}\README.md"
Type: files; Name: "{app}\mans.toml"
Type: files; Name: "{app}\mans.lock"
Type: files; Name: "{app}\LICENSE"
Type: files; Name: "{app}\manifest.json"
Type: files; Name: "{app}\sbom.spdx.json"
; D153/task-35: old icon is re-copied from the new stage on upgrade/rollback.
Type: files; Name: "{app}\man.ico"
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

{ D180 (spec s3.9.10): update = uninstall the old version first, then install the new one.
  Called from PrepareToInstall (the earliest point where the app dir is initialized and
  before InstallDelete/Files run).  update-helper.ps1 makes the policy decision (valid old
  install vs incomplete/interrupted install vs fresh), runs the old Inno uninstaller
  silently, verifies the old install items are cleared, and aborts on any failure/residual.
  This setup never falls back to overwrite-install. }
function RunD180UpdateHelper(): Integer;
var
  PsExe, Helper, Cmd, HelperLog: string;
  Code: Integer;
begin
  Result := 0;
  ExtractTemporaryFile('update-helper.ps1');
  Helper := ExpandConstant('{tmp}\update-helper.ps1');
  HelperLog := ExpandConstant('{tmp}\d180-update-helper.log');
  PsExe := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  if not FileExists(PsExe) then
    PsExe := 'powershell.exe';
  Cmd := '/c ""' + PsExe + '" -NoProfile -ExecutionPolicy Bypass -File "' + Helper + '"' +
         ' -AppDir "' + ExpandConstant('{app}') + '"' +
         ' -AppId "{#AppIdPlain}"' +
         ' -EnvKey "' + EnvKey() + '"' +
         ' > "' + HelperLog + '" 2>&1"';
  Log('D180 update helper: ' + Cmd);
  if not Exec(ExpandConstant('{cmd}'), Cmd, '', SW_HIDE, ewWaitUntilTerminated, Code) then
  begin
    Log('D180 update helper could not start');
    Result := 99;
  end
  else
  begin
    Log('D180 update helper exit code ' + IntToStr(Code));
    Result := Code;
  end;
end;

{ D180: runs before InstallDelete/Files; returning a non-empty string aborts the
  setup (no new version installed).  Also keeps the guard against a *different* product's
  directory / unverified old install (spec s3.9.10: never overwrite system LLVM or another
  Man variant; D180: abort, no overwrite fallback). }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Existing: string;
  Code: Integer;
begin
  Result := '';
  NeedsRestart := False;
  Code := RunD180UpdateHelper();
  if Code <> 0 then
  begin
    Log('D180 update aborted; no new version installed (helper exit ' + IntToStr(Code) + ')');
    Result := 'Man Language update aborted: the previous version could not be removed/verified (' +
              'helper exit ' + IntToStr(Code) + '). No new version was installed.' + #13#10#13#10 +
              'No user project files were deleted. See %TEMP%\man-lang-update.log for details, ' +
              'remove the old installation manually, then run this installer again.';
    exit;
  end;
  if RegQueryStringValue(HKCU, 'Software\ManLanguage', 'InstallDir', Existing) then
    if (Existing <> '') and (Existing <> ExpandConstant('{app}')) then
    begin
      Log('D180 legacy InstallDir mismatch after old-uninstall check: ' + Existing);
      Result := 'Another Man Language install is registered at:' + #13#10 +
                Existing + #13#10#13#10 +
                'Update aborted to avoid overwriting/coexisting versions. Remove it manually, then retry.';
    end;
end;
