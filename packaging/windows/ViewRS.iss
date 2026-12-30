#ifndef MyAppVersion
  #define MyAppVersion "0.2.35"
#endif

[Setup]
AppId={{9F4C2A6E-7B31-4E5B-9A28-5C1D0E4B8A14}
AppName=ViewRS
AppVersion={#MyAppVersion}
AppVerName=ViewRS {#MyAppVersion}
AppPublisher=ViewRS Contributors
AppPublisherURL=https://github.com/pandaJS404/ViewRS
AppSupportURL=https://github.com/pandaJS404/ViewRS/issues
AppUpdatesURL=https://github.com/pandaJS404/ViewRS/releases
DefaultDirName={autopf}\ViewRS
DefaultGroupName=ViewRS
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\..\dist
OutputBaseFilename=ViewRS-v{#MyAppVersion}-windows-x64-setup
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\viewrs.exe
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
RestartApplications=no
LicenseFile=..\..\LICENSE

[Languages]
Name: "chinesesimplified"; MessagesFile: "ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "associate"; Description: "将 ViewRS 添加到 Windows 图片右键「打开方式」菜单"; GroupDescription: "文件关联："
Name: "thumbnails"; Description: "在 Windows 资源管理器中为 JXL / SVGZ / TGA / PNM / QOI / ICO / 超大 TIFF 提供缩略图预览（可选，仅补全空缺）"; GroupDescription: "系统集成："; Flags: unchecked

[Files]
Source: "..\..\target\release\viewrs.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\crates\viewrs-thumb\target\release\viewrs_thumb.dll"; DestDir: "{app}"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.en.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.zh-TW.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.ja.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\ViewRS"; Filename: "{app}\viewrs.exe"
Name: "{autodesktop}\ViewRS"; Filename: "{app}\viewrs.exe"; Tasks: desktopicon

[Registry]
; App Paths，支持通过运行框直接输入 viewrs.exe 启动
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\viewrs.exe"; ValueType: string; ValueName: ""; ValueData: "{app}\viewrs.exe"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\viewrs.exe"; ValueType: string; ValueName: "Path"; ValueData: "{app}"

; 注册到「打开方式」菜单（不会强制修改用户的默认看图程序）
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "ViewRS"; Flags: uninsdeletekey; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\viewrs.exe"" ""%1"""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".jpg"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".jpeg"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".png"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".webp"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".gif"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".bmp"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".tif"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".tiff"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".ico"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".qoi"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".tga"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".svg"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".svgz"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".jxl"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".cr2"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".cr3"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".crw"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".nef"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".nrw"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".arw"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".sr2"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".srf"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".dng"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".raf"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".orf"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".rw2"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".pef"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".srw"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".x3f"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".mrw"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".erf"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".kdc"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".dcr"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".iiq"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".3fr"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".rwl"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".gpr"; ValueData: ""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\viewrs.exe\SupportedTypes"; ValueType: string; ValueName: ".raw"; ValueData: ""; Tasks: associate

[Run]
Filename: "{sys}\regsvr32.exe"; Parameters: "/s ""{app}\viewrs_thumb.dll"""; Flags: runhidden waituntilterminated; Tasks: thumbnails
Filename: "{app}\viewrs.exe"; Description: "{cm:LaunchProgram,ViewRS}"; Flags: nowait postinstall skipifsilent
Filename: "{app}\viewrs.exe"; Flags: nowait; Check: IsAutoUpdateRelaunch

[UninstallRun]
Filename: "{sys}\regsvr32.exe"; Parameters: "/s /u ""{app}\viewrs_thumb.dll"""; Flags: runhidden waituntilterminated; RunOnceId: "UnregisterViewRSThumb"

[Code]
procedure SHChangeNotify(wEventId: Longint; uFlags: Cardinal; dwItem1, dwItem2: Longint);
  external 'SHChangeNotify@shell32.dll stdcall';

const
  SHCNE_ASSOCCHANGED = $08000000;
  SHCNF_IDLIST = $0000;

function IsAutoUpdateRelaunch: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
  begin
    if CompareText(ParamStr(I), '/AUTOUPDATE') = 0 then
    begin
      Result := True;
      Exit;
    end;
  end;
end;

procedure CleanupFileAssociations;
var
  SubKeys, ValueNames: TArrayOfString;
  I, J: Integer;
  SubKey, OpenWithKey, ValName: String;
begin
  // 清理应用内「设置 → 默认应用」写入的 ViewRS.Image.* ProgId 与 OpenWithProgids 残留
  if RegGetSubkeyNames(HKCU, 'Software\Classes', SubKeys) then
  begin
    for I := 0 to GetArrayLength(SubKeys) - 1 do
    begin
      SubKey := SubKeys[I];
      if Pos('ViewRS.Image.', SubKey) = 1 then
      begin
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\' + SubKey);
      end
      else if (Length(SubKey) > 1) and (SubKey[1] = '.') then
      begin
        OpenWithKey := 'Software\Classes\' + SubKey + '\OpenWithProgids';
        if RegGetValueNames(HKCU, OpenWithKey, ValueNames) then
        begin
          for J := 0 to GetArrayLength(ValueNames) - 1 do
          begin
            ValName := ValueNames[J];
            if Pos('ViewRS.Image.', ValName) = 1 then
              RegDeleteValue(HKCU, OpenWithKey, ValName);
          end;
        end;
      end;
    end;
  end;

  // 清理默认应用注册与 Applications 兜底项
  RegDeleteValue(HKCU, 'Software\RegisteredApplications', 'ViewRS');
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\ViewRS');
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\Applications\viewrs.exe');

  // 通知资源管理器立即刷新文件关联与右键「打开方式」缓存
  SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, 0, 0);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    CleanupFileAssociations;
end;
