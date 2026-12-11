param(
    [Parameter(Mandatory=$true)][string]$Executable,
    [Parameter(Mandatory=$true)][ValidatePattern('^[a-zA-Z0-9-]+=$')][string]$UserDataOption,
    [Parameter(Mandatory=$true)][string]$PrimaryTitle,
    [string]$ReferenceExecutable,
    [string]$ReferencePrimaryTitle,
    [string]$NodeExecutable = 'node',
    [ValidateRange(5,300)][int]$TimeoutSeconds = 60
)
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
# Jobs are assigned before the GUI process resumes. Closing one stops that
# particular cold start and its browser/Host children, including after failure.
Add-Type @'
using System;
using System.Collections;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
namespace WelcomeAcceptance {
  public sealed class Launch : IDisposable {
    [StructLayout(LayoutKind.Sequential)]
    struct Limits {
      public long ProcessTime, JobTime; public uint Flags; public UIntPtr MinWs,MaxWs;
      public uint MaxProcesses; public UIntPtr Affinity; public uint Priority, Schedule;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct Extended {
      public Limits Limits;
      public ulong ReadOps,WriteOps,OtherOps,ReadBytes,WriteBytes,OtherBytes;
      public UIntPtr ProcessMemory,JobMemory,PeakProcessMemory,PeakJobMemory;
    }
    [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
    struct Startup {
      public int Size; public string Reserved,Desktop,Title;
      public int X,Y,Width,Height,XChars,YChars,Fill,Flags; public short Show,ReservedBytes;
      public IntPtr ReservedData,In,Out,Err;
    }
    [StructLayout(LayoutKind.Sequential)] struct ProcessInfo { public IntPtr Process,Thread; public uint Pid,Tid; }
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] static extern IntPtr CreateJobObject(IntPtr sa,string name);
    [DllImport("kernel32.dll",SetLastError=true)] static extern bool SetInformationJobObject(IntPtr job,int kind,ref Extended limits,int size);
    [DllImport("kernel32.dll",SetLastError=true)] static extern bool AssignProcessToJobObject(IntPtr job,IntPtr process);
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] static extern bool CreateProcess(string file,StringBuilder arguments,IntPtr processSa,IntPtr threadSa,bool inherit,uint flags,IntPtr environment,string directory,ref Startup startup,out ProcessInfo result);
    [DllImport("kernel32.dll",SetLastError=true)] static extern uint ResumeThread(IntPtr thread);
    [DllImport("kernel32.dll")] static extern bool TerminateProcess(IntPtr process,uint code);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    public Process Owner { get; private set; }
    IntPtr job;
    public Launch(string file,string arguments,string directory,IDictionary environment) {
      job=CreateJobObject(IntPtr.Zero,null);
      if(job==IntPtr.Zero) throw new Win32Exception();
      IntPtr block=IntPtr.Zero;
      var info=new ProcessInfo();
      try {
        var limits=new Extended(); limits.Limits.Flags=0x2000; // KILL_ON_JOB_CLOSE
        if(!SetInformationJobObject(job,9,ref limits,Marshal.SizeOf(typeof(Extended)))) throw new Win32Exception();
        var sorted=new SortedDictionary<string,string>(StringComparer.OrdinalIgnoreCase);
        foreach(DictionaryEntry entry in environment) sorted.Add((string)entry.Key,(string)entry.Value);
        var values=new StringBuilder();
        foreach(var entry in sorted) values.Append(entry.Key).Append('=').Append(entry.Value).Append('\0');
        block=Marshal.StringToHGlobalUni(values.Append('\0').ToString());
        var startup=new Startup(); startup.Size=Marshal.SizeOf(typeof(Startup));
        var command=new StringBuilder("\""+file+"\" "+arguments);
        if(!CreateProcess(file,command,IntPtr.Zero,IntPtr.Zero,false,0x404,block,directory,ref startup,out info)) throw new Win32Exception();
        if(!AssignProcessToJobObject(job,info.Process)) throw new Win32Exception();
        Owner=Process.GetProcessById((int)info.Pid);
        if(Owner.Handle==IntPtr.Zero) throw new Exception("Could not retain the test process");
        if(ResumeThread(info.Thread)==uint.MaxValue) throw new Win32Exception();
      } catch {
        if(info.Process!=IntPtr.Zero) TerminateProcess(info.Process,1);
        Dispose(); throw;
      } finally {
        if(block!=IntPtr.Zero) Marshal.FreeHGlobal(block);
        if(info.Process!=IntPtr.Zero) CloseHandle(info.Process);
        if(info.Thread!=IntPtr.Zero) CloseHandle(info.Thread);
      }
    }
    public void Dispose() {
      if(job!=IntPtr.Zero) { CloseHandle(job); job=IntPtr.Zero; }
      if(Owner!=null) { try { if(!Owner.WaitForExit(10000)) throw new Exception("Owned GUI process did not exit"); }
                        finally { Owner.Dispose(); Owner=null; } }
    }
  }

  public sealed class Window {
    public IntPtr Handle; public string Title,ClassName; public bool Visible,Iconic;
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int Left,Top,Right,Bottom; }
    delegate bool EnumProc(IntPtr hwnd,IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback,IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd,out uint pid);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr hwnd,StringBuilder s,int n);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr hwnd,StringBuilder s,int n);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd,out Rect r);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr hwnd,int cmd);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    public static Window[] Of(int owner) {
      var list=new List<Window>();
      EnumWindows(delegate(IntPtr h,IntPtr d){
        uint pid; GetWindowThreadProcessId(h,out pid);
        if(pid!=owner) return true;
        Rect r; if(!GetWindowRect(h,out r)||(!IsIconic(h) && (r.Right-r.Left<240||r.Bottom-r.Top<160))) return true;
        var title=new StringBuilder(1024); GetWindowText(h,title,title.Capacity);
        var cls=new StringBuilder(256); GetClassName(h,cls,cls.Capacity);
        list.Add(new Window { Handle=h,Title=title.ToString(),ClassName=cls.ToString(),Visible=IsWindowVisible(h),Iconic=IsIconic(h) });
        return true;
      },IntPtr.Zero);
      return list.ToArray();
    }
  }

  public static class Keyboard {
    [StructLayout(LayoutKind.Sequential)] struct Mouse { public int X,Y; public uint Data,Flags,Time; public UIntPtr Extra; }
    [StructLayout(LayoutKind.Sequential)] struct Key { public ushort Vk,Scan; public uint Flags,Time; public UIntPtr Extra; }
    [StructLayout(LayoutKind.Explicit)] struct Data { [FieldOffset(0)] public Key Key; [FieldOffset(0)] public Mouse Mouse; }
    [StructLayout(LayoutKind.Sequential)] struct Input { public uint Kind; public Data Data; }
    [DllImport("user32.dll",SetLastError=true)] static extern uint SendInput(uint count,Input[] inputs,int size);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    static Input Stroke(ushort vk,ushort scan,uint flags) {
      var result=new Input(); result.Kind=1; result.Data.Key=new Key {Vk=vk,Scan=scan,Flags=flags}; return result;
    }
    public static void Replace(IntPtr hwnd,string synthetic) {
      if(Window.GetForegroundWindow()!=hwnd) throw new Exception("Welcome does not own keyboard focus");
      var events=new List<Input>{Stroke(0x11,0,0),Stroke(0x41,0,0),Stroke(0x41,0,2),Stroke(0x11,0,2)};
      foreach(char c in synthetic) { events.Add(Stroke(0,c,4)); events.Add(Stroke(0,c,6)); }
      if(SendInput((uint)events.Count,events.ToArray(),Marshal.SizeOf(typeof(Input)))!=(uint)events.Count) throw new Win32Exception();
    }
  }
}
'@

function Wait-Probe([scriptblock]$Check,[string]$Description) {
    $watch=[Diagnostics.Stopwatch]::StartNew()
    do {
        if ($script:active -and $script:active.Owner.HasExited) { throw "Desktop exited during $Description (exit $($script:active.Owner.ExitCode))" }
        try { $result=& $Check }
        catch [Windows.Automation.ElementNotAvailableException] { $result=$null }
        catch [System.Runtime.InteropServices.COMException] { $result=$null }
        if ($result) {return $result}
        Start-Sleep -Milliseconds 100
    } while ($watch.Elapsed.TotalSeconds -lt $TimeoutSeconds)
    throw "Timed out waiting for $Description"
}

$encoded=& $NodeExecutable (Join-Path $PSScriptRoot 'desktop-welcome-probe.mjs')
if ($LASTEXITCODE -ne 0 -or -not $encoded) {throw 'Could not read the pinned Welcome accessibility labels'}
$labels=[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($encoded)) | ConvertFrom-Json
$script:active=$null

function Get-Control($Window,[string]$Id,[ValidateSet('Button','Edit')][string]$Role,[string]$LabelKey) {
    $tree=[Windows.Automation.AutomationElement]::FromHandle($Window.Handle)
    $type=if ($Role -eq 'Button') {[Windows.Automation.ControlType]::Button} else {[Windows.Automation.ControlType]::Edit}
    $typeCond=[Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty,$type)
    $idCond=[Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::AutomationIdProperty,$Id)
    $scope=[Windows.Automation.TreeScope]::Descendants
    $expected=@($labels | ForEach-Object { $_.$LabelKey })
    $node=$tree.FindFirst($scope,[Windows.Automation.AndCondition]::new($typeCond,$idCond))
    if ($node -and !$node.Current.IsOffscreen) {
        if (!$node.Current.Name) {return}
        if ($expected -cnotcontains $node.Current.Name) {throw "Unexpected accessible name for $Id"}
        return $node
    }
    # Some Chromium UIA providers expose the label but omit the DOM id.
    $candidates=@($tree.FindAll($scope,$typeCond) | Where-Object {
        !$_.Current.IsOffscreen -and $expected -ccontains $_.Current.Name
    })
    if ($candidates.Count -gt 1) {throw "Ambiguous Welcome accessibility label for $Id"}
    if ($candidates.Count -eq 1) {return $candidates[0]}
}

function Click-Control($Window,[string]$Id,[string]$LabelKey) {
    $control=Wait-Probe {
        $node=Get-Control $Window $Id Button $LabelKey
        if ($node -and $node.Current.IsEnabled) {return $node}
    } "$Id enabled in the Welcome document"
    $pattern=$control.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern)
    $pattern.Invoke()
}

function Enter-SyntheticKey($Window,[string]$Value) {
    $field=Wait-Probe {Get-Control $Window 'key-input' Edit 'welcomeKeyPlaceholder'} 'the labeled API-key editor'
    if (!$field.Current.IsPassword) {throw 'Welcome did not expose a protected password editor'}
    $valuePattern=$null
    $submitted=$false
    if ($field.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern,[ref]$valuePattern)) {
        try { $valuePattern.SetValue($Value); $submitted=$true } catch { $submitted=$false }
    }
    if ($submitted) {
        $watch=[Diagnostics.Stopwatch]::StartNew()
        do {
            $save=Get-Control $Window 'save-key' Button 'welcomeKeySave'
            if ($save -and $save.Current.IsEnabled) {return 'ValuePattern'}
            Start-Sleep -Milliseconds 75
        } while ($watch.Elapsed.TotalSeconds -lt 2)
    }
    # Password controls can refuse ValuePattern. Send only this fixture literal,
    # never clipboard contents, and only when the exact UIA edit owns focus.
    [void][WelcomeAcceptance.Keyboard]::SetForegroundWindow($Window.Handle)
    $field.SetFocus()
    [void](Wait-Probe {
        $focused=[Windows.Automation.AutomationElement]::FocusedElement
        $focused -and [Windows.Automation.Automation]::Compare($focused,$field) -and
            [WelcomeAcceptance.Window]::GetForegroundWindow() -eq $Window.Handle
    } 'focus on the protected Welcome editor')
    [WelcomeAcceptance.Keyboard]::Replace($Window.Handle,$Value)
    [void](Wait-Probe {
        $save=Get-Control $Window 'save-key' Button 'welcomeKeySave'
        $save -and $save.Current.IsEnabled
    } 'save enabled after native keyboard input')
    return 'focused Unicode input'
}

function New-SampleEnvironment([string]$Base) {
    $user=Join-Path $Base 'os-user'
    $envs=@{}
    foreach ($name in @('SystemRoot','windir','SystemDrive','ComSpec','ProgramFiles','ProgramFiles(x86)','ProgramW6432',
            'CommonProgramFiles','CommonProgramFiles(x86)','CommonProgramW6432','PROCESSOR_ARCHITECTURE','NUMBER_OF_PROCESSORS','OS')) {
        $value=[Environment]::GetEnvironmentVariable($name)
        if ($value) {$envs[$name]=$value}
    }
    $envs['PATH']=[Environment]::SystemDirectory+';'+$envs['SystemRoot']
    $envs['USERPROFILE']=$user
    $envs['HOME']=$user
    $envs['HOMEDRIVE']=[IO.Path]::GetPathRoot($user).TrimEnd('\')
    $envs['HOMEPATH']=$user.Substring($envs['HOMEDRIVE'].Length)
    $envs['DSH_HOME']=Join-Path $Base 'host home'
    $envs['APPDATA']=Join-Path $user 'AppData\Roaming'
    $envs['LOCALAPPDATA']=Join-Path $user 'AppData\Local'
    $envs['TEMP']=Join-Path $Base 'temp'
    $envs['TMP']=$envs['TEMP']
    $envs['WEBVIEW2_USER_DATA_FOLDER']=Join-Path $Base 'browser data'
    $envs['WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS']='--force-renderer-accessibility'
    foreach ($name in @('DSH_HOME','USERPROFILE','APPDATA','LOCALAPPDATA','TEMP','WEBVIEW2_USER_DATA_FOLDER')) {
        [void][IO.Directory]::CreateDirectory($envs[$name])
    }
    return $envs
}

function Start-Owned($Sample) {
    $arguments='"--'+$UserDataOption+$Sample.Data+'"'
    if ($Sample.Reference) {$arguments+=' --force-renderer-accessibility'}
    return [WelcomeAcceptance.Launch]::new($Sample.Exe,$arguments,$Sample.Cwd,$Sample.Env)
}

function Get-OwnedWindows { [WelcomeAcceptance.Window]::Of($script:active.Owner.Id) }

function Wait-Welcome([string]$WorkspaceTitle) {
    $titles=@($labels | ForEach-Object { $_.welcomeTitle })
    $welcome=Wait-Probe {
        $all=@(Get-OwnedWindows)
        foreach ($win in $all) {
            if (!$win.Visible -or $win.Iconic) {continue}
            if ($WorkspaceTitle -and $titles -cnotcontains $WorkspaceTitle -and $win.Title -ceq $WorkspaceTitle) {
                throw 'Workspace was displayed before the clean-profile Welcome choice'
            }
            if ($titles -cnotcontains $win.Title) {continue}
            $key=Get-Control $win 'api-key' Button 'welcomeApiKey'
            if ($key -and (Get-Control $win 'sign-in' Button 'welcomeSignIn')) {return $win}
        }
    } 'the localized Welcome entry'
    # UIA only sees the visible window. Keep the native hidden HWND(s), then
    # identify the workspace positively when that same handle is revealed.
    $hidden=@(Wait-Probe {
        @(Get-OwnedWindows | Where-Object {
            !$_.Visible -and $_.Handle -ne $welcome.Handle -and
            (($WorkspaceTitle -and $_.Title -ceq $WorkspaceTitle) -or
             (!$WorkspaceTitle -and $_.ClassName -ceq $welcome.ClassName))
        })
    } 'a pre-existing hidden workspace beside Welcome')
    $key=Get-Control $welcome 'api-key' Button 'welcomeApiKey'
    return [pscustomobject]@{Window=$welcome;Hidden=@($hidden | ForEach-Object {$_.Handle});KeyName=$key.Current.Name}
}

function Wait-Handoff($Previous) {
    return Wait-Probe {
        $windows=@(Get-OwnedWindows)
        if ($windows | Where-Object {$_.Handle -eq $Previous.Window.Handle -and $_.Visible}) {return}
        $revealed=@($windows | Where-Object {$_.Visible -and !$_.Iconic -and $Previous.Hidden -contains $_.Handle})
        if ($revealed.Count -eq 1) {return $revealed[0]}
        if ($revealed.Count -gt 1) {throw 'More than one initially hidden workspace became visible'}
    } 'the original hidden workspace to replace Welcome'
}

function Assert-DuplicateActivation($Sample,$Previous) {
    [void][WelcomeAcceptance.Window]::ShowWindowAsync($Previous.Window.Handle,6)
    [void](Wait-Probe {Get-OwnedWindows | Where-Object {$_.Handle -eq $Previous.Window.Handle -and $_.Iconic}} 'Welcome to minimize')
    $second=Start-Owned $Sample
    try {
        if (!$second.Owner.WaitForExit(1000*$TimeoutSeconds) -or $second.Owner.ExitCode -ne 0) {
            throw 'The second instance did not deliver activation and exit normally'
        }
        $restored=Wait-Probe {
            $windows=@(Get-OwnedWindows)
            if ($windows | Where-Object {$_.Visible -and $Previous.Hidden -contains $_.Handle}) {
                throw 'Duplicate activation revealed the workspace before a Welcome choice'
            }
            $same=$windows | Where-Object {$_.Handle -eq $Previous.Window.Handle -and $_.Visible -and !$_.Iconic}
            if ($same -and (Get-Control $same 'key-input' Edit 'welcomeKeyPlaceholder')) {return $same}
        } 'the same Welcome window and API-key screen after duplicate activation'
        return [WelcomeAcceptance.Window]::GetForegroundWindow() -eq $restored.Handle
    } finally { $second.Dispose() }
}

function Wait-DirectWorkspace($Previous,[string]$ExpectedTitle) {
    $observed=New-Object 'System.Collections.Generic.HashSet[long]'
    $stable=[Diagnostics.Stopwatch]::new()
    $titles=@($labels | ForEach-Object {$_.welcomeTitle})
    return Wait-Probe {
        $visible=@(Get-OwnedWindows | Where-Object {$_.Visible -and !$_.Iconic -and $_.ClassName -ceq $Previous.ClassName})
        foreach ($win in $visible) {
            [void]$observed.Add($win.Handle.ToInt64())
            if ($titles -ccontains $win.Title -and (Get-Control $win 'api-key' Button 'welcomeApiKey') -and
                    (Get-Control $win 'sign-in' Button 'welcomeSignIn')) {throw 'Saved profile returned to Welcome'}
        }
        if ($observed.Count -gt 1) {throw 'Another application window appeared before the saved-profile workspace'}
        if ($visible.Count -ne 1) {$stable.Reset();return}
        $win=$visible[0]
        if ($ExpectedTitle -and $win.Title -cne $ExpectedTitle) {$stable.Reset();return}
        $documentRoot=[Windows.Automation.AutomationElement]::FromHandle($win.Handle)
        $docCond=[Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty,[Windows.Automation.ControlType]::Document)
        if (!$documentRoot.FindFirst([Windows.Automation.TreeScope]::Descendants,$docCond)) {$stable.Reset();return}
        if (!$stable.IsRunning) {$stable.Start()}
        if ($stable.ElapsedMilliseconds -ge 1200) {return $win}
    } 'one directly visible workspace document on cold relaunch'
}

function Run-Scenario([string]$File,[string]$Title,[string]$Base,[bool]$Reference) {
    $resolved=(Get-Item -LiteralPath $File -ErrorAction Stop).FullName
    $sample=[pscustomobject]@{Exe=$resolved;Cwd=(Join-Path $Base 'project');Data=(Join-Path $Base 'shell user data')
        Env=(New-SampleEnvironment $Base);Reference=$Reference}
    [void][IO.Directory]::CreateDirectory($sample.Cwd)
    [void][IO.Directory]::CreateDirectory($sample.Data)
    $trace=New-Object 'System.Collections.Generic.List[string]'
    $reveal=$null
    try {
        $script:active=Start-Owned $sample
        $first=Wait-Welcome $Title
        $trace.Add('clean:welcome-workspace-hidden')
        Click-Control $first.Window 'api-key' 'welcomeApiKey'
        [void](Wait-Probe {Get-Control $first.Window 'key-input' Edit 'welcomeKeyPlaceholder'} 'key form before reactivation')
        $foreground=Assert-DuplicateActivation $sample $first
        $trace.Add('duplicate:same-welcome-key-screen')
        Click-Control $first.Window 'skip-key' 'welcomeKeyLater'
        $reveal=Wait-Handoff $first
        $trace.Add('skip:same-workspace-visible')
    } finally { if ($script:active) {$script:active.Dispose();$script:active=$null} }
    try {
        $script:active=Start-Owned $sample
        $again=Wait-Welcome $Title
        $trace.Add('restart-after-skip:welcome-workspace-hidden')
        Click-Control $again.Window 'api-key' 'welcomeApiKey'
        # This fixture is not a provider-issued key. The driver never invokes sign-in.
        $inputMode=Enter-SyntheticKey $again.Window 'local-welcome-acceptance-fixture'
        Click-Control $again.Window 'save-key' 'welcomeKeySave'
        $reveal=Wait-Handoff $again
        $trace.Add('save:same-workspace-visible')
    } finally { if ($script:active) {$script:active.Dispose();$script:active=$null} }
    try {
        $script:active=Start-Owned $sample
        $direct=Wait-DirectWorkspace $reveal $Title
        $trace.Add('restart-after-save:direct-workspace')
    } finally { if ($script:active) {$script:active.Dispose();$script:active=$null} }
    return [ordered]@{
        executableSha256=(Get-FileHash -LiteralPath $resolved -Algorithm SHA256).Hash.ToLowerInvariant()
        transitions=$trace.ToArray(); keyActionLabel=$first.KeyName; protectedEditInput=$inputMode
        duplicateForegroundObserved=[bool]$foreground; directWorkspaceClass=$direct.ClassName
    }
}

$root=Join-Path ([IO.Path]::GetTempPath()) ('dsh-welcome-uia-'+[Guid]::NewGuid().ToString('N'))
try {
    [void][IO.Directory]::CreateDirectory($root)
    $port=Run-Scenario $Executable $PrimaryTitle (Join-Path $root 'port') $false
    $comparison='reference-executable-not-supplied'
    $reference=$null
    if ($ReferenceExecutable) {
        $reference=Run-Scenario $ReferenceExecutable $ReferencePrimaryTitle (Join-Path $root 'original') $true
        if (($port.transitions -join '|') -cne ($reference.transitions -join '|')) {throw 'Welcome transition traces differ'}
        if ($port.keyActionLabel -cne $reference.keyActionLabel) {throw 'Welcome used different localized key actions'}
        $comparison='compared-with-supplied-executable'
    }
    [ordered]@{port=$port;reference=$reference;comparison=$comparison;coldRestart='owned job closed after each observed transition'} | ConvertTo-Json -Depth 5 -Compress
} finally {
    for ($i=0;$i -lt 80 -and (Test-Path -LiteralPath $root);$i++) {
        try {Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction Stop}
        catch {if ($i -eq 79) {throw}; Start-Sleep -Milliseconds 125}
    }
}
