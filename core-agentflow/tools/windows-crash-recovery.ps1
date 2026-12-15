param(
    [Parameter(Mandatory=$true)][string]$Executable,
    [Parameter(Mandatory=$true)][string]$UserDataOption,
    [Parameter(Mandatory=$true)][string]$PrimaryTitle
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
# UI Automation omits hidden windows. Enumerate the tested process's top-level
# native windows so the same check covers startup before any workspace is shown.
Add-Type @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class StartupWorkspaceProbe {
    private delegate bool Visit(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] private static extern bool EnumWindows(Visit visit, IntPtr data);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern int GetWindowText(IntPtr window, StringBuilder text, int length);
    [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr window);
    public static bool IsHiddenWorkspace(uint pid, string title) {
        bool found = false;
        EnumWindows(delegate(IntPtr window, IntPtr data) {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner != pid) return true;
            var text = new StringBuilder(1024);
            GetWindowText(window, text, text.Capacity);
            if (text.ToString() != title) return true;
            found = !IsWindowVisible(window);
            return false;
        }, IntPtr.Zero);
        return found;
    }
}
'@
function Wait-For([scriptblock]$Check,[string]$Failure) {
    $timer=[Diagnostics.Stopwatch]::StartNew()
    do {
        $value=& $Check
        if ($value) { return $value }
        if ($sample.HasExited) { throw "Desktop exited with $($sample.ExitCode) while waiting for $Failure" }
        Start-Sleep -Milliseconds 100
    } while ($timer.Elapsed.TotalSeconds -lt 40)
    throw $Failure
}
function Test-StartupFailure([string]$Stage) {
$root=Join-Path ([IO.Path]::GetTempPath()) ('dsh-crash-recovery-'+[guid]::NewGuid().ToString('N'))
$sample=$null
try {
    $userData=Join-Path $root 'shell data'
    $profile=Join-Path $root 'home\profiles\desktop'
    $journal=Join-Path $userData 'plugin-operations'
    [void][IO.Directory]::CreateDirectory($profile)
    [void][IO.Directory]::CreateDirectory($journal)
    $utf8=New-Object Text.UTF8Encoding($false)
    $inputFile=if ($Stage -eq 'prepare') { Join-Path $profile 'package.json' } else { Join-Path $profile 'cordis.patch.yml' }
    $invalid=if ($Stage -eq 'prepare') { '{broken' } else { 'not an array' }
    [IO.File]::WriteAllText($inputFile,$invalid,$utf8)
    $record='{"runId":"33333333-3333-4333-8333-333333333333","operation":{"id":"11111111-1111-4111-8111-111111111111","time":"2026-09-22T10:30:00.123Z","reason":"plugin","target":"sample","stage":"enable","phase":"started"},"transportDropped":0}'
    [IO.File]::WriteAllText((Join-Path $journal 'operations.jsonl'),($record+"`n"),$utf8)
    $start=New-Object Diagnostics.ProcessStartInfo
    $start.FileName=$Executable
    $start.UseShellExecute=$false
    $start.WorkingDirectory=[IO.Path]::GetDirectoryName($Executable)
    $start.Arguments='"--'+$UserDataOption+$userData+'"'
    $start.EnvironmentVariables['DSH_HOME']=Join-Path $root 'home'
    $start.EnvironmentVariables['WEBVIEW2_USER_DATA_FOLDER']=Join-Path $root 'wv2'
    $sample=[Diagnostics.Process]::Start($start)
    $logs=Join-Path $userData 'logs'
    $report=Wait-For {
        if (Test-Path -LiteralPath $logs) {
            Get-ChildItem -LiteralPath $logs -Filter 'crash-*-host.log' | Select-Object -First 1
        }
    } 'native startup report'
    $condition=New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::ProcessIdProperty, $sample.Id)
    $buttonCondition=New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
    $dialog=Wait-For {
        foreach ($w in [Windows.Automation.AutomationElement]::RootElement.FindAll([Windows.Automation.TreeScope]::Children,$condition)) {
            if ($w.FindAll([Windows.Automation.TreeScope]::Descendants,$buttonCondition).Count -ge 4) { return $w }
        }
    } 'native recovery dialog'
    if (-not [StartupWorkspaceProbe]::IsHiddenWorkspace($sample.Id, $PrimaryTitle)) {
        throw 'Startup must navigate the hidden primary document before preparing the profile and keep it hidden on failure'
    }
    $footer='--- operation history collection complete; consult omission counters above ---'
    $wait=[Diagnostics.Stopwatch]::StartNew()
    do {
        $body=[IO.File]::ReadAllText($report.FullName)
        if ($body.Contains($footer)) { break }
        Start-Sleep -Milliseconds 50
    } while ($wait.Elapsed.TotalSeconds -lt 2)
    foreach($fact in @('source: host','phase: startup','shell: Tauri ','runtime: rustc ',"shell pid: $($sample.Id)",'--- error ---','--- auxiliary diagnostics ---')) {
        if (-not $body.Contains($fact)) {throw "Missing startup report field $fact"}
    }
    $hostSection='--- host diagnostic (as reported by the Host process) ---'
    if ($body.Contains($hostSection) -ne ($Stage -eq 'host')) {throw "Unexpected Host diagnostic presence during $Stage"}
    $complete=$body.Contains($footer)
    if ($complete -and -not $body.Contains('"target":"sample"')) {throw 'Completed history lacks the seeded plugin record'}
    # Closing a native task dialog via its window pattern takes the source's cancel/exit action.
    $dialog.GetCurrentPattern([Windows.Automation.WindowPattern]::Pattern).Close()
    if (-not $sample.WaitForExit(10000) -or $sample.ExitCode -ne 0) {throw 'Recovery cancel did not exit the sampled Desktop cleanly'}
    if ([IO.File]::ReadAllText($inputFile) -ne $invalid) {throw 'Exit changed the profile'}
    if (@(Get-ChildItem -LiteralPath $logs -Filter 'crash-*.log').Count -ne 1) {throw 'A single startup failure produced multiple reports'}
    [pscustomobject]@{source='host';phase='startup';stage=$Stage;hiddenWorkspace=$true;dialogClosed=$true;historyComplete=$complete}
} finally {
    if ($null -ne $sample) {
        if (-not $sample.HasExited) { $sample.Kill(); $sample.WaitForExit() }
        $sample.Dispose()
    }
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
}
$cases=@(Test-StartupFailure 'prepare'
         Test-StartupFailure 'host')
[pscustomobject]@{
    source=$cases[0].source
    phase=$cases[0].phase
    dialogClosed=$cases[0].dialogClosed
    historyComplete=$cases[0].historyComplete
    cases=$cases
} | ConvertTo-Json -Depth 4 -Compress
