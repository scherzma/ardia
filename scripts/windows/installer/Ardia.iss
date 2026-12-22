#define Shell "gpui"
#define ShellMarker "ArdiaApp.dll"
#define LoginItemName "Ardia"
#define RetiredLoginItemName "Ardia WebUI"
#ifndef CompressionLevel
#define CompressionLevel "lzma2/max"
#endif
#ifndef SolidCompressionMode
#define SolidCompressionMode "yes"
#endif

[Setup]
AppId={{47A92F18-32B0-4548-A1EF-72C217FE1836}
AppName=Ardia
AppVersion={#Version}
AppVerName=Ardia {#Version}
AppPublisher=Ardia
AppPublisherURL=https://ardia.dev
AppSupportURL=https://github.com/ardia-browser/ardia/issues
DefaultDirName={localappdata}\Programs\Ardia
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
OutputDir={#Out}
OutputBaseFilename=Ardia-Setup-{#Cpu}
Compression={#CompressionLevel}
#ifndef NoLzmaThreads
LZMANumBlockThreads=8
LZMAUseSeparateProcess=yes
#endif
SolidCompression={#SolidCompressionMode}
ArchitecturesAllowed={#Allowed}
ArchitecturesInstallIn64BitMode={#Allowed}
SetupIconFile={#Icon}
UninstallDisplayIcon={app}\Ardia.ico
UninstallDisplayName=Ardia
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
#ifdef RetiredList
Source: "{#RetiredList}"; DestName: "retired-shell.txt"; Flags: dontcopy
#endif
#ifdef KeptList
Source: "{#KeptList}"; DestName: "kept-files.txt"; Flags: dontcopy
#endif
Source: "{#Source}\*"; DestDir: "{app}"; Flags: recursesubdirs createallsubdirs ignoreversion; Check: FilesNotTaken
Source: "{#Icon}"; DestDir: "{app}"; DestName: "Ardia.ico"; Flags: ignoreversion; Check: FilesNotTaken
#ifdef ShellManifest
Source: "{#ShellManifest}"; DestDir: "{app}"; DestName: "ardia-{#Shell}-files.txt"; Flags: ignoreversion; Check: FilesNotTaken
#endif

[UninstallDelete]
Type: filesandordirs; Name: "{app}\Next"
Type: files; Name: "{app}\debug.log"
Type: dirifempty; Name: "{app}"

[Registry]
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM"; ValueType: string; ValueName: ""; ValueData: "Ardia HTML Document"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM"; ValueType: string; ValueName: "AppUserModelId"; ValueData: "Ardia.Browser"
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM\Application"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Ardia"
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM\Application"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: "{app}\Ardia.exe,0"
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM\Application"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Browse the web"
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM\Application"; ValueType: string; ValueName: "ApplicationCompany"; ValueData: "Ardia"
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM\Application"; ValueType: string; ValueName: "AppUserModelId"; ValueData: "Ardia.Browser"
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\Ardia.exe,0"
Root: HKCU; Subkey: "Software\Classes\ArdiaHTM\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\Ardia.exe"" --single-argument %1"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia"; ValueType: string; ValueName: ""; ValueData: "Ardia"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Ardia"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: "{app}\Ardia.exe,0"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Browse the web"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\FileAssociations"; ValueType: string; ValueName: ".htm"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\FileAssociations"; ValueType: string; ValueName: ".shtml"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\FileAssociations"; ValueType: string; ValueName: ".svg"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webp"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\FileAssociations"; ValueType: string; ValueName: ".xht"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\FileAssociations"; ValueType: string; ValueName: ".xhtml"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\StartMenu"; ValueType: string; ValueName: "StartMenuInternet"; ValueData: "Ardia"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "ArdiaHTM"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\Ardia.exe,0"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Ardia\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\Ardia.exe"""
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "Ardia"; ValueData: "Software\Clients\StartMenuInternet\Ardia\Capabilities"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.htm\OpenWithProgids"; ValueType: string; ValueName: "ArdiaHTM"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.html\OpenWithProgids"; ValueType: string; ValueName: "ArdiaHTM"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.shtml\OpenWithProgids"; ValueType: string; ValueName: "ArdiaHTM"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.svg\OpenWithProgids"; ValueType: string; ValueName: "ArdiaHTM"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.webp\OpenWithProgids"; ValueType: string; ValueName: "ArdiaHTM"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.xht\OpenWithProgids"; ValueType: string; ValueName: "ArdiaHTM"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.xhtml\OpenWithProgids"; ValueType: string; ValueName: "ArdiaHTM"; ValueData: ""; Flags: uninsdeletevalue

[Icons]
Name: "{autoprograms}\Ardia"; Filename: "{app}\Ardia.exe"; IconFilename: "{app}\Ardia.ico"; AppUserModelID: "Ardia.Browser"
Name: "{autodesktop}\Ardia"; Filename: "{app}\Ardia.exe"; IconFilename: "{app}\Ardia.ico"; AppUserModelID: "Ardia.Browser"; Tasks: desktopicon

[Run]
Filename: "{app}\Ardia.exe"; Description: "Open Ardia"; Flags: nowait postinstall skipifsilent
Filename: "{app}\Ardia.exe"; Flags: nowait skipifnotsilent; Check: RelaunchAsked

[Code]
function CreateFile(Name: String; Access, Share, Security, Disposition, Flags, Template: Cardinal): Cardinal;
  external 'CreateFileW@kernel32.dll stdcall';
function CloseHandle(Handle: Cardinal): Boolean;
  external 'CloseHandle@kernel32.dll stdcall';
function SetFileInformationByHandle(Handle: Cardinal; InformationClass: Integer; var DeleteOnClose: Byte; Size: Cardinal): Boolean;
  external 'SetFileInformationByHandle@kernel32.dll stdcall';
function CreateHardLink(NewName, ExistingName: String; Security: Cardinal): Boolean;
  external 'CreateHardLinkW@kernel32.dll stdcall';

function RelaunchAsked: Boolean;
begin
  Result := ExpandConstant('{param:relaunch|0}') = '1';
end;

function OpenedByNobody(Path: String): Boolean;
var
  Handle: Cardinal;
begin
  Handle := CreateFile(Path, $40000000, 0, 0, 3, $80, 0);
  Result := Handle <> $FFFFFFFF;
  if Result then CloseHandle(Handle);
end;

function ReplaceableWhileOpen(Path: String): Boolean;
var
  Handle: Cardinal;
  SecondName: String;
  Mark: Byte;
begin
  Result := False;
  Handle := CreateFile(Path, $00010000, 7, 0, 3, $80, 0);
  if Handle = $FFFFFFFF then Exit;
  CloseHandle(Handle);
  SecondName := ExpandConstant('{tmp}\update-check-') + ExtractFileName(Path);
  if not FileExists(SecondName) and not CreateHardLink(SecondName, Path, 0) then Exit;
  Handle := CreateFile(SecondName, $00010000, 7, 0, 3, $80, 0);
  if Handle = $FFFFFFFF then Exit;
  Mark := 1;
  Result := SetFileInformationByHandle(Handle, 4, Mark, 1);
  CloseHandle(Handle);
end;

function BlocksUpdate(Path: String): Boolean;
begin
  Result := FileExists(Path) and not OpenedByNobody(Path) and not ReplaceableWhileOpen(Path);
end;

function AppBlocksUpdate: Boolean;
begin
  Result := BlocksUpdate(ExpandConstant('{app}\Ardia.exe')) or BlocksUpdate(ExpandConstant('{app}\chrome.dll')) or BlocksUpdate(ExpandConstant('{app}\ArdiaApp.dll'));
end;

function FolderBlocksUpdate(Folder: String): Boolean;
var
  Found: TFindRec;
  Extension: String;
begin
  Result := False;
  if not FindFirst(Folder + '\*', Found) then Exit;
  try
    repeat
      Extension := Lowercase(ExtractFileExt(Found.Name));
      if (Found.Attributes and $400) <> 0 then
        Continue
      else if (Found.Attributes and $10) <> 0 then
        Result := (Found.Name <> '.') and (Found.Name <> '..') and FolderBlocksUpdate(Folder + '\' + Found.Name)
      else if (Extension = '.exe') or (Extension = '.dll') or (Extension = '.chm') then
        Result := BlocksUpdate(Folder + '\' + Found.Name);
    until Result or not FindNext(Found);
  finally
    FindClose(Found);
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if (CurPageID <> wpPreparing) or not RelaunchAsked then Exit;
  if FolderBlocksUpdate(ExpandConstant('{app}')) then
  begin
    WizardForm.PreparingYesRadio.Checked := True;
    Exit;
  end;
  Log('The programs using Ardia''s files allow replacing them, so none of them is closed');
  WizardForm.PreparingNoRadio.Checked := True;
end;

var
  FilesTaken: Boolean;

function FilesNotTaken: Boolean;
begin
  Result := not FilesTaken;
end;

function UnpackAheadAsked: Boolean;
begin
  Result := ExpandConstant('{param:prepare|0}') = '1';
end;

const
  AheadList = 'ardia-ahead-files.txt';
  EarlierName = 'Earlier';

function AheadFolder: String;
begin
  Result := ExpandConstant('{app}\Next');
end;

function AheadStamp: String;
begin
  Result := '{#Version} {#Cpu}';
end;

function ReadAheadList(Path: String; var Lines: TArrayOfString): Boolean;
begin
  Result := FileExists(Path) and LoadStringsFromFile(Path, Lines);
  if Result then
    Result := GetArrayLength(Lines) > 1;
end;

function AheadIsThisBuild(var Lines: TArrayOfString): Boolean;
begin
  Result := ReadAheadList(AheadFolder + '\' + AheadList, Lines);
  if Result then
    Result := Lines[0] = AheadStamp;
end;

function CreateFileMapping(Handle, Security, Protect, High, Low, Name: Cardinal): Cardinal;
  external 'CreateFileMappingW@kernel32.dll stdcall';

procedure MapAsProgram(Path: String);
var
  Handle, Mapping: Cardinal;
begin
  Handle := CreateFile(Path, $A0000000, 1, 0, 3, $80, 0);
  if Handle = $FFFFFFFF then Exit;
  Mapping := CreateFileMapping(Handle, 0, $1000020, 0, 0, 0);
  if Mapping <> 0 then CloseHandle(Mapping);
  CloseHandle(Handle);
end;

procedure ListAhead(Root, Inside: String; Lines: TStringList);
var
  Found: TFindRec;
begin
  if not FindFirst(Root + '\' + Inside + '*', Found) then Exit;
  try
    repeat
      if (Found.Name = '.') or (Found.Name = '..') or (Inside + Found.Name = AheadList) then Continue;
      if (Found.Attributes and $400) <> 0 then
        Lines.Add('link|' + Inside + Found.Name)
      else if (Found.Attributes and $10) <> 0 then
        ListAhead(Root, Inside + Found.Name + '\', Lines)
      else
        Lines.Add(IntToStr(Found.SizeLow) + '|' + Inside + Found.Name);
    until not FindNext(Found);
  finally
    FindClose(Found);
  end;
end;

procedure MapPrograms(Root: String; Lines: TStringList);
var
  I: Integer;
  Name, Extension: String;
begin
  for I := 0 to Lines.Count - 1 do
  begin
    Name := Copy(Lines[I], Pos('|', Lines[I]) + 1, Length(Lines[I]));
    Extension := Lowercase(ExtractFileExt(Name));
    if (Extension = '.dll') or (Extension = '.exe') then
      MapAsProgram(Root + '\' + Name);
  end;
end;

function UnpackAhead: String;
var
  Unpacked: String;
  Known: TArrayOfString;
  Lines: TStringList;
begin
  Result := 'Ardia is ready to update.';
  if AheadIsThisBuild(Known) then
  begin
    Log('Update: the files of {#Version} are already unpacked');
    Exit;
  end;
  if not FileExists(ExpandConstant('{app}\Ardia.exe')) then
  begin
    Result := 'Ardia is not installed here, so nothing was unpacked ahead.';
    Exit;
  end;
  DelTree(AheadFolder, True, True, True);
  ExtractTemporaryFiles('{app}\*');
  Unpacked := ExpandConstant('{tmp}') + '\{app}';
  Lines := TStringList.Create;
  try
    ListAhead(Unpacked, '', Lines);
    MapPrograms(Unpacked, Lines);
    Lines.Sort;
    Lines.Insert(0, AheadStamp);
    Lines.SaveToFile(Unpacked + '\' + AheadList);
    if RenameFile(Unpacked, AheadFolder) then
      Log('Update: ' + IntToStr(Lines.Count - 1) + ' files of {#Version} wait in ' + AheadFolder)
    else
      Result := 'The unpacked update could not be moved beside Ardia.';
  finally
    Lines.Free;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Waited: Integer;
begin
  Result := '';
  if UnpackAheadAsked then
  begin
    Result := UnpackAhead;
    Exit;
  end;
  if not RelaunchAsked then Exit;
  Waited := 0;
  while AppBlocksUpdate and (Waited < 30000) do
  begin
    Sleep(250);
    Waited := Waited + 250;
  end;
  if AppBlocksUpdate then
  begin
    Log('Ardia was still running, or another program kept its files from being replaced, for 30 s, so the update stops without changing it');
    Result := 'Ardia is still running, or another program is using its files, so this update was not installed. Quit Ardia and update again.';
  end;
end;

const
  LoginItemsKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  LoginApprovalsKey = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';
  PendingOwnParentKey = 'Software\Ardia';
  PendingOwnKey = 'Software\Ardia\PendingOwnFiles';

function PendingOwnValue: String;
begin
  Result := Lowercase(ExpandConstant('{app}'));
end;

function LaunchesThisArdia(Command: String): Boolean;
var
  Exe, Rest, Next: String;
begin
  Result := False;
  Exe := ExpandConstant('{app}\Ardia.exe');
  Command := Trim(Command);
  if CompareText(Copy(Command, 1, Length(Exe) + 2), '"' + Exe + '"') = 0 then
    Rest := Copy(Command, Length(Exe) + 3, Length(Command))
  else if CompareText(Copy(Command, 1, Length(Exe)), Exe) = 0 then
    Rest := Copy(Command, Length(Exe) + 1, Length(Command))
  else
    Exit;
  Next := Copy(Rest, 1, 1);
  if (Next <> '') and (Next <> ' ') and (Next <> #9) then Exit;
  Rest := Trim(Rest);
  Result := (Rest = '') or (CompareText(Rest, '--ardia-shell=webui') = 0) or (CompareText(Rest, '--ardia-shell=rnw') = 0);
end;

function LoginItemLaunchesThisArdia(Name: String): Boolean;
var
  Command: String;
begin
  Result := RegQueryStringValue(HKCU, LoginItemsKey, Name, Command) and LaunchesThisArdia(Command);
end;

function WriteLoginItem(Name: String): Boolean;
var
  Command, Wanted: String;
begin
  Wanted := '"' + ExpandConstant('{app}\Ardia.exe') + '"';
  Result := RegQueryStringValue(HKCU, LoginItemsKey, Name, Command) and (Command = Wanted);
  if Result then Exit;
  Result := RegWriteStringValue(HKCU, LoginItemsKey, Name, Wanted);
  if Result then
    Log('Login item ' + Name + ': now ' + Wanted)
  else
    Log('Login item ' + Name + ': could not be written');
end;

function CarryLoginItemApproval(DestExisted: Boolean): Boolean;
var
  Approval: AnsiString;
begin
  Result := True;
  if DestExisted then Exit;
  if RegValueExists(HKCU, LoginApprovalsKey, '{#RetiredLoginItemName}') then
  begin
    Result := RegQueryBinaryValue(HKCU, LoginApprovalsKey, '{#RetiredLoginItemName}', Approval);
    if Result then
      Result := RegWriteBinaryValue(HKCU, LoginApprovalsKey, '{#LoginItemName}', Approval);
  end
  else if RegValueExists(HKCU, LoginApprovalsKey, '{#LoginItemName}') then
    Result := RegDeleteValue(HKCU, LoginApprovalsKey, '{#LoginItemName}');
  if not Result then
    Log('Login item {#LoginItemName}: its approval could not be carried over, so {#RetiredLoginItemName} stays');
end;

procedure ForgetLoginItem(Name: String);
begin
  RegDeleteValue(HKCU, LoginItemsKey, Name);
  RegDeleteValue(HKCU, LoginApprovalsKey, Name);
end;

procedure MoveLoginItem(DestExisted: Boolean);
begin
  if not CarryLoginItemApproval(DestExisted) then
  begin
    WriteLoginItem('{#RetiredLoginItemName}');
    Exit;
  end;
  if not WriteLoginItem('{#LoginItemName}') then
  begin
    if not DestExisted then ForgetLoginItem('{#LoginItemName}');
    WriteLoginItem('{#RetiredLoginItemName}');
    Exit;
  end;
  if RegDeleteValue(HKCU, LoginItemsKey, '{#RetiredLoginItemName}') then
  begin
    RegDeleteValue(HKCU, LoginApprovalsKey, '{#RetiredLoginItemName}');
    Log('Login item {#RetiredLoginItemName}: moved to {#LoginItemName}');
  end
  else if not DestExisted then
  begin
    ForgetLoginItem('{#LoginItemName}');
    Log('Login item {#RetiredLoginItemName}: could not be removed, so {#LoginItemName} was taken back and {#RetiredLoginItemName} stays');
  end;
end;

procedure UpdateLoginItems;
var
  DestExisted: Boolean;
begin
  DestExisted := RegValueExists(HKCU, LoginItemsKey, '{#LoginItemName}');
  if LoginItemLaunchesThisArdia('{#RetiredLoginItemName}') then
  begin
    if DestExisted and not LoginItemLaunchesThisArdia('{#LoginItemName}') then
      WriteLoginItem('{#RetiredLoginItemName}')
    else
      MoveLoginItem(DestExisted);
  end
  else if LoginItemLaunchesThisArdia('{#LoginItemName}') then
    WriteLoginItem('{#LoginItemName}');
end;

#ifdef RetiredList
const
  InvalidFileAttributes = $FFFFFFFF;
  ReparsePointAttribute = $400;
  DirectoryAttribute = $10;

var
  PreviousOwnFound: Boolean;
  PreviousOwn: TArrayOfString;

function GetFileAttributes(Name: String): Cardinal;
  external 'GetFileAttributesW@kernel32.dll stdcall';

function IsReparsePoint(Path: String): Boolean;
var
  Attributes: Cardinal;
begin
  Attributes := GetFileAttributes(Path);
  Result := (Attributes <> InvalidFileAttributes) and ((Attributes and ReparsePointAttribute) <> 0);
end;

function OwnedEntryValid(Entry: String): Boolean;
begin
  Result := (Entry <> '') and (Pos('..', Entry) = 0) and (Pos(':', Entry) = 0) and (Pos('/', Entry) = 0) and (Copy(Entry, 1, 1) <> '\') and (Copy(Entry, Length(Entry), 1) <> '\');
end;

function ExactEntryValid(Entry: String): Boolean;
begin
  Result := OwnedEntryValid(Entry) and (Pos('*', Entry) = 0) and (Pos('?', Entry) = 0);
end;

function PathWithoutLinks(Folder, Relative: String): Boolean;
var
  Rest, Path: String;
  Slash: Integer;
begin
  Result := False;
  if IsReparsePoint(Folder) then Exit;
  Path := Folder;
  Rest := Relative;
  Slash := Pos('\', Rest);
  while Slash > 0 do
  begin
    Path := Path + '\' + Copy(Rest, 1, Slash - 1);
    if IsReparsePoint(Path) then Exit;
    Rest := Copy(Rest, Slash + 1, Length(Rest) - Slash);
    Slash := Pos('\', Rest);
  end;
  Result := not IsReparsePoint(Path + '\' + Rest);
end;

function InList(List: TStringList; Entry: String): Boolean;
var
  I: Integer;
  Item: String;
begin
  Result := False;
  for I := 0 to List.Count - 1 do
  begin
    Item := List[I];
    if (Copy(Item, Length(Item), 1) = '\') and (CompareText(Copy(Entry, 1, Length(Item)), Item) = 0) then
    begin
      Result := True;
      Exit;
    end;
    if CompareText(Item, Entry) = 0 then
    begin
      Result := True;
      Exit;
    end;
  end;
end;

function ReadManifest(Folder, Name: String; var Entries: TArrayOfString): Boolean;
var
  Path: String;
begin
  Result := False;
  Path := Folder + '\' + Name;
  if not FileExists(Path) then Exit;
  if not PathWithoutLinks(Folder, Name) then Exit;
  Result := LoadStringsFromFile(Path, Entries);
end;

procedure RemoveOwnedFile(Folder, Relative: String; Removed, Failed: TStringList);
var
  Full: String;
begin
  Full := Folder + '\' + Relative;
  if not FileExists(Full) then Exit;
  if not PathWithoutLinks(Folder, Relative) then
  begin
    Log('Owned files: skipped ' + Relative + ' because a link sits in its path');
    Exit;
  end;
  if DeleteFile(Full) then
    Removed.Add(Relative)
  else
  begin
    Failed.Add(Relative);
    Log('Owned files: could not remove ' + Relative);
  end;
end;

procedure RemoveInEachFolder(Folder, FileName: String; Kept, Removed, Failed: TStringList);
var
  Found: TFindRec;
begin
  if not FindFirst(Folder + '\*', Found) then Exit;
  try
    repeat
      if ((Found.Attributes and DirectoryAttribute) <> 0) and (Found.Name <> '.') and (Found.Name <> '..') and ((Found.Attributes and ReparsePointAttribute) = 0) then
        if InList(Kept, Found.Name + '\' + FileName) then
          Log('Retired shell: ' + Found.Name + '\' + FileName + ' is kept, so it stays')
        else
          RemoveOwnedFile(Folder, Found.Name + '\' + FileName, Removed, Failed);
    until not FindNext(Found);
  finally
    FindClose(Found);
  end;
end;

procedure RemoveEmptyFolders(Folder: String; Removed: TStringList);
var
  I: Integer;
  Parent, Current: String;
begin
  for I := 0 to Removed.Count - 1 do
  begin
    Parent := ExtractFileDir(Removed[I]);
    while (Parent <> '') and (Parent <> '.') do
    begin
      Current := Folder + '\' + Parent;
      if not PathWithoutLinks(Folder, Parent) then Break;
      if not RemoveDir(Current) then Break;
      Parent := ExtractFileDir(Parent);
    end;
  end;
end;

function KeepOwnership(Path: String; Failed: TStringList): Boolean;
var
  I: Integer;
  Lines: TArrayOfString;
  Pending, Earlier: String;
begin
  Result := True;
  if Failed.Count = 0 then Exit;
  SetArrayLength(Lines, Failed.Count);
  for I := 0 to Failed.Count - 1 do
    Lines[I] := Failed[I];
  if SaveStringsToUTF8FileWithoutBOM(Path, Lines, True) then Exit;
  Result := False;
  Pending := Failed[0];
  for I := 1 to Failed.Count - 1 do
    Pending := Pending + #0 + Failed[I];
  if RegQueryMultiStringValue(HKCU, PendingOwnKey, PendingOwnValue, Earlier) and (Earlier <> '') then
    Pending := Earlier + #0 + Pending;
  Result := RegWriteMultiStringValue(HKCU, PendingOwnKey, PendingOwnValue, Pending);
  if Result then
    Log('Own files: ' + Path + ' could not record the files left behind, so the next install retries them from ' + PendingOwnKey)
  else
    Log('Own files: neither ' + Path + ' nor ' + PendingOwnKey + ' could record the files left behind');
end;

procedure AddPendingOwnFiles;
var
  Pending, Entry: String;
  Split, Count: Integer;
begin
  if not RegQueryMultiStringValue(HKCU, PendingOwnKey, PendingOwnValue, Pending) then Exit;
  Count := GetArrayLength(PreviousOwn);
  while Pending <> '' do
  begin
    Split := Pos(#0, Pending);
    if Split = 0 then
    begin
      Entry := Pending;
      Pending := '';
    end
    else
    begin
      Entry := Copy(Pending, 1, Split - 1);
      Pending := Copy(Pending, Split + 1, Length(Pending));
    end;
    if Trim(Entry) <> '' then
    begin
      SetArrayLength(PreviousOwn, Count + 1);
      PreviousOwn[Count] := Trim(Entry);
      Count := Count + 1;
      PreviousOwnFound := True;
    end;
  end;
end;

procedure ReadKeptFiles(Kept: TStringList);
var
  Entries: TArrayOfString;
  I: Integer;
begin
#ifdef KeptList
  if not FileExists(ExpandConstant('{tmp}\kept-files.txt')) then
    ExtractTemporaryFile('kept-files.txt');
  if not LoadStringsFromFile(ExpandConstant('{tmp}\kept-files.txt'), Entries) then
  begin
    Log('Retired shell: the list of kept files could not be read');
    Exit;
  end;
  for I := 0 to GetArrayLength(Entries) - 1 do
    if Trim(Entries[I]) <> '' then
      Kept.Add(Trim(Entries[I]));
#endif
end;

function RemoveRetiredShell(Folder: String; Failed: TStringList): Boolean;
var
  Entry: String;
  Entries, WebUiOwned: TArrayOfString;
  WebUiListed, WebUiUnread: Boolean;
  Removed, Kept: TStringList;
  I: Integer;
begin
  Result := False;
  WebUiListed := ReadManifest(Folder, 'ardia-webui-files.txt', WebUiOwned);
  WebUiUnread := FileExists(Folder + '\ardia-webui-files.txt') and not WebUiListed;
  if WebUiUnread then
    Log('Retired shell: ardia-webui-files.txt could not be read, so it stays for the next install');
  ExtractTemporaryFile('retired-shell.txt');
  if not LoadStringsFromFile(ExpandConstant('{tmp}\retired-shell.txt'), Entries) then
  begin
    Log('Retired shell: the retired file list could not be read');
    Exit;
  end;
  Removed := TStringList.Create;
  Kept := TStringList.Create;
  try
    ReadKeptFiles(Kept);
    for I := 0 to GetArrayLength(Entries) - 1 do
    begin
      Entry := Trim(Entries[I]);
      if CompareText(Entry, 'ardia-webui-files.txt') = 0 then
        Log('Retired shell: ardia-webui-files.txt goes once the files it lists are removed or recorded')
      else if InList(Kept, Entry) then
        Log('Retired shell: ' + Entry + ' is kept, so it stays')
      else if ExactEntryValid(Entry) then
        RemoveOwnedFile(Folder, Entry, Removed, Failed)
      else if OwnedEntryValid(Entry) and (Copy(Entry, 1, 2) = '*\') then
        RemoveInEachFolder(Folder, Copy(Entry, 3, Length(Entry) - 2), Kept, Removed, Failed)
      else if Entry <> '' then
        Log('Retired shell: ignored the entry ' + Entry);
    end;
    if WebUiListed then
      for I := 0 to GetArrayLength(WebUiOwned) - 1 do
      begin
        Entry := Trim(WebUiOwned[I]);
        if (CompareText(Copy(Entry, 1, 9), 'ardia-ui\') = 0) and ExactEntryValid(Entry) and not InList(Kept, Entry) then
          RemoveOwnedFile(Folder, Entry, Removed, Failed);
      end;
    RemoveEmptyFolders(Folder, Removed);
    Result := not WebUiUnread;
  finally
    Removed.Free;
    Kept.Free;
  end;
  if DirExists(Folder + '\ardia-ui') and not IsReparsePoint(Folder + '\ardia-ui') and not RemoveDir(Folder + '\ardia-ui') then
    Log('Retired shell: ardia-ui still holds files no earlier install recorded, so it stays');
end;

function RemoveStaleOwnFiles(Folder: String; Failed: TStringList): Boolean;
var
  Manifest, Entry: String;
  Current: TArrayOfString;
  Kept, Removed: TStringList;
  I: Integer;
begin
  Result := False;
  if not PreviousOwnFound then Exit;
  Manifest := 'ardia-{#Shell}-files.txt';
  if not ReadManifest(Folder, Manifest, Current) then
  begin
    Log('Own files: the new ' + Manifest + ' could not be read safely, so files the last build shipped stay');
    Exit;
  end;
  Kept := TStringList.Create;
  Removed := TStringList.Create;
  try
    for I := 0 to GetArrayLength(Current) - 1 do
      Kept.Add(Trim(Current[I]));
    for I := 0 to GetArrayLength(PreviousOwn) - 1 do
    begin
      Entry := Trim(PreviousOwn[I]);
      if I < Kept.Count then
        if CompareText(Kept[I], Entry) = 0 then Continue;
      if ExactEntryValid(Entry) and not InList(Kept, Entry) then
        RemoveOwnedFile(Folder, Entry, Removed, Failed);
    end;
    RemoveEmptyFolders(Folder, Removed);
    Result := True;
  finally
    Kept.Free;
    Removed.Free;
  end;
end;

function MoveFileEx(Existing, Replaced: String; Flags: Cardinal): Boolean;
  external 'MoveFileExW@kernel32.dll stdcall';

function SplitAhead(Line: String; var Size: Integer; var Entry: String): Boolean;
var
  Bar: Integer;
begin
  Bar := Pos('|', Line);
  Size := StrToIntDef(Copy(Line, 1, Bar - 1), -1);
  Entry := Copy(Line, Bar + 1, Length(Line));
  Result := (Bar > 1) and (Size >= 0) and ExactEntryValid(Entry);
end;

function AheadIsWhole(Lines: TArrayOfString): Boolean;
var
  Present: TStringList;
  I: Integer;
begin
  Present := TStringList.Create;
  try
    ListAhead(AheadFolder, '', Present);
    Present.Sort;
    Result := Present.Count = GetArrayLength(Lines) - 1;
    I := 0;
    while Result and (I < Present.Count) do
    begin
      Result := Present[I] = Lines[I + 1];
      I := I + 1;
    end;
  finally
    Present.Free;
  end;
  if not Result then
    Log('Update: the unpacked files are not as they were left, so everything is unpacked again');
end;

procedure ListTop(Folder: String; Names: TStringList);
var
  Found: TFindRec;
begin
  if not FindFirst(Folder + '\*', Found) then Exit;
  try
    repeat
      if (Found.Name <> '.') and (Found.Name <> '..') and (CompareText(Found.Name, AheadList) <> 0) then
        Names.Add(Found.Name);
    until not FindNext(Found);
  finally
    FindClose(Found);
  end;
end;

function MoveEntry(Source, Target, Name: String): Boolean;
begin
  Result := MoveFileEx(Source + '\' + Name, Target + '\' + Name, 0);
  if not Result then
    Log('Update: ' + Name + ' could not be moved to ' + Target + ' (' + IntToStr(DLLGetLastError) + ')');
end;

function SwapAheadInto(Folder: String): Boolean;
var
  Names: TStringList;
  Earlier: String;
  I, Done: Integer;
begin
  Result := False;
  Earlier := AheadFolder + '\' + EarlierName;
  Names := TStringList.Create;
  try
    ListTop(AheadFolder, Names);
    if not CreateDir(Earlier) then Exit;
    Done := 0;
    Result := True;
    while Result and (Done < Names.Count) do
    begin
      if FileOrDirExists(Folder + '\' + Names[Done]) then
        Result := MoveEntry(Folder, Earlier, Names[Done]);
      if Result then
      begin
        Result := MoveEntry(AheadFolder, Folder, Names[Done]);
        Done := Done + 1;
      end;
    end;
    if Result then Exit;
    for I := Done - 1 downto 0 do
    begin
      if FileOrDirExists(Folder + '\' + Names[I]) and not FileOrDirExists(AheadFolder + '\' + Names[I]) then
        MoveEntry(Folder, AheadFolder, Names[I]);
      if FileOrDirExists(Earlier + '\' + Names[I]) then
        MoveEntry(Earlier, Folder, Names[I]);
    end;
    Log('Update: put the earlier files back, so everything is unpacked again');
  finally
    Names.Free;
  end;
end;

procedure RemoveAheadFiles(Folder: String; Lines: TArrayOfString; Current: TStringList);
var
  I, Size: Integer;
  Entry: String;
  Removed, Failed: TStringList;
begin
  Removed := TStringList.Create;
  Failed := TStringList.Create;
  try
    for I := 1 to GetArrayLength(Lines) - 1 do
      if SplitAhead(Lines[I], Size, Entry) and (Current.IndexOf(Entry) < 0) then
        RemoveOwnedFile(Folder, Entry, Removed, Failed);
    RemoveEmptyFolders(Folder, Removed);
  finally
    Removed.Free;
    Failed.Free;
  end;
end;

procedure TakeAheadFiles;
var
  Folder, Entry: String;
  Lines, Earlier: TArrayOfString;
  Current: TStringList;
  I, Size: Integer;
begin
  Folder := ExpandConstant('{app}');
  if not AheadIsThisBuild(Lines) then Exit;
  if IsReparsePoint(Folder) or IsReparsePoint(AheadFolder) or not AheadIsWhole(Lines) then Exit;
  if not SwapAheadInto(Folder) then Exit;
  FilesTaken := True;
  Log('Update: moved ' + IntToStr(GetArrayLength(Lines) - 1) + ' unpacked files into place');
  Current := TStringList.Create;
  try
    for I := 1 to GetArrayLength(Lines) - 1 do
      if SplitAhead(Lines[I], Size, Entry) then
        Current.Add(Entry);
    Current.Sorted := True;
    if ReadAheadList(Folder + '\' + AheadList, Earlier) then
      RemoveAheadFiles(Folder, Earlier, Current);
  finally
    Current.Free;
  end;
  if not MoveFileEx(AheadFolder + '\' + AheadList, Folder + '\' + AheadList, 1) then
    Log('Update: the list of moved files could not be kept, so the uninstaller will not know them');
end;

procedure RemoveAheadFilesAtUninstall;
var
  Folder: String;
  Lines: TArrayOfString;
  None: TStringList;
begin
  Folder := ExpandConstant('{app}');
  if IsReparsePoint(Folder) or not ReadAheadList(Folder + '\' + AheadList, Lines) then Exit;
  None := TStringList.Create;
  try
    RemoveAheadFiles(Folder, Lines, None);
  finally
    None.Free;
  end;
  DeleteFile(Folder + '\' + AheadList);
end;

procedure NoteInstalledShells;
var
  Folder: String;
begin
  Folder := ExpandConstant('{app}');
  PreviousOwnFound := ReadManifest(Folder, 'ardia-{#Shell}-files.txt', PreviousOwn);
  if not PreviousOwnFound then SetArrayLength(PreviousOwn, 0);
  AddPendingOwnFiles;
end;

procedure RemoveFilesNoLongerShipped;
var
  Folder: String;
  Failed: TStringList;
  StaleChecked, RetiredChecked: Boolean;
begin
  Folder := ExpandConstant('{app}');
  if not FileExists(Folder + '\{#ShellMarker}') then
  begin
    Log('Owned files: {#ShellMarker} is not installed, so no file is removed');
    Exit;
  end;
  if IsReparsePoint(Folder) then
  begin
    Log('Owned files: ' + Folder + ' is a link, so no file is removed');
    Exit;
  end;
  Failed := TStringList.Create;
  try
    StaleChecked := RemoveStaleOwnFiles(Folder, Failed);
    RetiredChecked := RemoveRetiredShell(Folder, Failed);
    if StaleChecked then
      RegDeleteValue(HKCU, PendingOwnKey, PendingOwnValue);
    if not KeepOwnership(Folder + '\ardia-{#Shell}-files.txt', Failed) then
      Log('Retired shell: the files left behind went unrecorded, so ardia-webui-files.txt stays to name them next time')
    else if RetiredChecked and FileExists(Folder + '\ardia-webui-files.txt') and PathWithoutLinks(Folder, 'ardia-webui-files.txt') then
      if not DeleteFile(Folder + '\ardia-webui-files.txt') then
        Log('Retired shell: could not remove ardia-webui-files.txt');
  finally
    Failed.Free;
  end;
end;

#endif

procedure CurStepChanged(CurStep: TSetupStep);
begin
#ifdef RetiredList
  if CurStep = ssInstall then
  begin
    NoteInstalledShells;
    TakeAheadFiles;
  end
  else if CurStep = ssPostInstall then
  begin
    RemoveFilesNoLongerShipped;
    DelTree(AheadFolder, True, True, True);
  end;
#endif
  if CurStep = ssPostInstall then
    UpdateLoginItems;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
#ifdef RetiredList
    RemoveAheadFilesAtUninstall;
#endif
    if LoginItemLaunchesThisArdia('{#LoginItemName}') then
      ForgetLoginItem('{#LoginItemName}');
    if LoginItemLaunchesThisArdia('{#RetiredLoginItemName}') then
      ForgetLoginItem('{#RetiredLoginItemName}');
    RegDeleteValue(HKCU, PendingOwnKey, PendingOwnValue);
    RegDeleteKeyIfEmpty(HKCU, PendingOwnKey);
    RegDeleteKeyIfEmpty(HKCU, PendingOwnParentKey);
  end;
end;
