param(
    [Parameter(Mandatory=$true)][string]$Executable,
    [Parameter(Mandatory=$true)][string]$UserDataOption,
    [Parameter(Mandatory=$true)][string]$SettingsRelative,
    [Parameter(Mandatory=$true)][int]$ExpectedWidth,
    [Parameter(Mandatory=$true)][int]$ExpectedHeight,
    [Parameter(Mandatory=$true)][int]$MinWidth,
    [Parameter(Mandatory=$true)][int]$MinHeight
)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class WorkspaceWindowProbe {
  [StructLayout(LayoutKind.Sequential)] public struct Rect {public int Left, Top, Right, Bottom;}
  [StructLayout(LayoutKind.Sequential)] public struct MonitorInfo {public int Size; public Rect Monitor, Work; public uint Flags;}
  [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
  [StructLayout(LayoutKind.Sequential)] public struct Point {public int X,Y;}
  [StructLayout(LayoutKind.Sequential)] public struct MinMaxInfo {public Point Reserved,MaxSize,MaxPosition,MinTrackSize,MaxTrackSize;}
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr SendMessageTimeout(IntPtr hwnd,uint msg,IntPtr wp,ref MinMaxInfo limits,uint flags,uint timeout,out UIntPtr result);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr window);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window,out Rect rect);
  [DllImport("user32.dll")] public static extern IntPtr MonitorFromWindow(IntPtr window,uint flags);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern bool GetMonitorInfo(IntPtr monitor,ref MonitorInfo info);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
  [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr window,int command);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll",EntryPoint="GetWindowLongW")] public static extern int GetWindowLong(IntPtr window,int index);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window,out uint pid);
  public static bool IsForeground(uint pid) {uint current; GetWindowThreadProcessId(GetForegroundWindow(),out current);return current==pid;}
}
'@
function Wait-For([scriptblock]$Check,[string]$Failure) {
    $timer=[Diagnostics.Stopwatch]::StartNew()
    while (-not (& $Check)) {
        if ($timer.Elapsed.TotalSeconds -gt 45) { throw $Failure }
        Start-Sleep -Milliseconds 100
    }
}
$root=Join-Path ([IO.Path]::GetTempPath()) ("dsh-window-"+[guid]::NewGuid().ToString('N'))
$children=New-Object 'System.Collections.Generic.List[System.Diagnostics.Process]'
$previousDpi=[WorkspaceWindowProbe]::SetThreadDpiAwarenessContext([IntPtr](-4))
function Start-Sample([string]$Name,[string]$DataDirectory,[switch]$UpdatedLaunch) {
    $info=New-Object Diagnostics.ProcessStartInfo
    $info.FileName=$Executable
    $info.WorkingDirectory=[IO.Path]::GetDirectoryName($Executable)
    $info.UseShellExecute=$false
    $info.Arguments='"--'+$UserDataOption+$DataDirectory+'"'
    if ($UpdatedLaunch) { $info.Arguments += ' --updated' }
    $info.EnvironmentVariables['DSH_HOME']=Join-Path $root $Name
    # This probe measures workspace chrome. The empty-profile welcome case has
    # its own probe. A local fixture selects the workspace without a live login.
    $info.EnvironmentVariables['DEEPSEEK_API_KEY']='window-geometry-test-fixture'
    $info.EnvironmentVariables['WEBVIEW2_USER_DATA_FOLDER']=Join-Path $root ('webview-'+$Name)
    $p=[Diagnostics.Process]::Start($info)
    $children.Add($p)
    return $p
}
try {
    [void][IO.Directory]::CreateDirectory($root)
    $shellData=Join-Path $root 'shell user data'
    $settings=Join-Path $shellData $SettingsRelative
    $owner=Start-Sample 'owner' $shellData
    Wait-For { if ($owner.HasExited) { throw "Primary process exited with $($owner.ExitCode)" }; $owner.Refresh();$owner.MainWindowHandle -ne [IntPtr]::Zero } 'No visible primary window'
    if (-not (Test-Path -LiteralPath $settings -PathType Leaf)) {throw 'The isolated owner did not initialize its own settings'}
    $created=[IO.File]::ReadAllText($settings) | ConvertFrom-Json
    if ($created.updates.allowTestAuthPopupWindow -isnot [bool] -or $created.updates.allowTestAuthPopupWindow) {throw 'Unexpected first-launch popup consent'}
    # A second owner would migrate this valid legacy document on startup.
    $legacy='{"updates":{"channel":"nightly","channelUnlocked":true}}'
    [IO.File]::WriteAllText($settings,$legacy,(New-Object Text.UTF8Encoding($false)))
    $window=$owner.MainWindowHandle
    $rect=New-Object WorkspaceWindowProbe+Rect
    if (-not [WorkspaceWindowProbe]::GetWindowRect($window,[ref]$rect)) {throw 'GetWindowRect failed'}
    $scale=[WorkspaceWindowProbe]::GetDpiForWindow($window)/96.0
    $monitor=New-Object WorkspaceWindowProbe+MonitorInfo
    $monitor.Size=[Runtime.InteropServices.Marshal]::SizeOf($monitor)
    if (-not [WorkspaceWindowProbe]::GetMonitorInfo([WorkspaceWindowProbe]::MonitorFromWindow($window,2),[ref]$monitor)) {throw 'GetMonitorInfo failed'}
    $w=$rect.Right-$rect.Left
    $h=$rect.Bottom-$rect.Top
    $fits=($monitor.Work.Right-$monitor.Work.Left -ge $ExpectedWidth*$scale) -and ($monitor.Work.Bottom-$monitor.Work.Top -ge $ExpectedHeight*$scale)
    if ($fits -and ([Math]::Abs($w-$ExpectedWidth*$scale) -gt 2 -or [Math]::Abs($h-$ExpectedHeight*$scale) -gt 2)) {
        throw "Unexpected outer bounds $w x $h at scale $scale"
    }
    $limits=New-Object WorkspaceWindowProbe+MinMaxInfo
    $messageResult=[UIntPtr]::Zero
    if ([WorkspaceWindowProbe]::SendMessageTimeout($window,0x24,[IntPtr]::Zero,[ref]$limits,2,5000,[ref]$messageResult) -eq [IntPtr]::Zero) {throw 'No primary window resize limits'}
    if ([Math]::Abs($limits.MinTrackSize.X-$MinWidth*$scale) -gt 2 -or [Math]::Abs($limits.MinTrackSize.Y-$MinHeight*$scale) -gt 2) {throw "Unexpected minimum outer size $($limits.MinTrackSize.X) x $($limits.MinTrackSize.Y)"}
    foreach ($mode in @('minimized','hidden')) {
        if ($mode -eq 'minimized') {
            [void][WorkspaceWindowProbe]::ShowWindowAsync($window,6)
            Wait-For { [WorkspaceWindowProbe]::IsIconic($window) } 'Primary window did not minimize'
        } else {
            [void][WorkspaceWindowProbe]::ShowWindowAsync($window,0)
            Wait-For { -not [WorkspaceWindowProbe]::IsWindowVisible($window) } 'Primary window did not hide'
        }
        $secondary=Start-Sample $mode $shellData
        if (-not $secondary.WaitForExit(45000) -or $secondary.ExitCode -ne 0) {throw "Duplicate $mode process did not leave normally"}
        Wait-For { [WorkspaceWindowProbe]::IsWindowVisible($window) -and -not [WorkspaceWindowProbe]::IsIconic($window) -and [WorkspaceWindowProbe]::IsForeground($owner.Id) } "Owner was not restored and focused from $mode"
        if ([IO.File]::ReadAllText($settings) -cne $legacy) {throw "Duplicate $mode launch reinitialized shell settings"}
        if (Test-Path -LiteralPath (Join-Path $root "$mode/profiles/desktop")) {throw "Duplicate $mode launch entered profile preparation"}
        $owner.Refresh()
        if ($owner.MainWindowHandle -ne $window) {throw 'Activation replaced the existing workspace window'}
    }
    $separate=Join-Path $root 'other shell user data'
    $other=Start-Sample 'independent' $separate -UpdatedLaunch
    Wait-For {if ($other.HasExited) {throw 'A different data directory was redirected to the first instance'}; $other.Refresh(); $other.MainWindowHandle -ne [IntPtr]::Zero} 'No independent window'
    if ($other.MainWindowHandle -eq $window -or -not (Test-Path -LiteralPath (Join-Path $separate $SettingsRelative) -PathType Leaf)) {throw 'Independent shell settings were not initialized'}
    Wait-For { [WorkspaceWindowProbe]::GetForegroundWindow() -eq $other.MainWindowHandle } 'The restarted workspace did not receive focus'
    if (([WorkspaceWindowProbe]::GetWindowLong($other.MainWindowHandle,-20) -band 8) -ne 0) {throw 'The restarted workspace stayed permanently topmost'}
    if ([IO.File]::ReadAllText($settings) -cne $legacy) {throw 'Independent shell touched the first settings document'}
    [ordered]@{isolatedUserData=$true;restored=@('minimized','hidden');restartFocused=$true;restartTopmost=$false;outerPixels=@($w,$h);minimumOuterPixels=@($limits.MinTrackSize.X,$limits.MinTrackSize.Y);scale=$scale;comparedOuterGeometry=$fits} | ConvertTo-Json -Compress
} finally {
    if ($previousDpi -ne [IntPtr]::Zero) {[void][WorkspaceWindowProbe]::SetThreadDpiAwarenessContext($previousDpi)}
    foreach ($p in $children) {try {if (-not $p.HasExited) {$p.Kill();$p.WaitForExit()}} finally {$p.Dispose()}}
    for ($i=0;$i -lt 50 -and (Test-Path -LiteralPath $root);$i++) {
        try {Remove-Item -LiteralPath $root -Recurse -Force} catch {if ($i -eq 49) {throw};Start-Sleep -Milliseconds 200}
    }
}
