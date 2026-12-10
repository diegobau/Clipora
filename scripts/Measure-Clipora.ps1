[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [int] $RootProcessId,
    [ValidateRange(2, 600)]
    [int] $Seconds = 20
)

$ErrorActionPreference = 'Stop'
if ((Get-Process -Id $RootProcessId).ProcessName -ne 'clipora') {
    throw 'RootProcessId must identify a running Clipora process.'
}

function Read-Tree {
    $byParent = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId | Group-Object ParentProcessId -AsHashTable
    $queue = [System.Collections.Generic.Queue[int]]::new()
    $queue.Enqueue($RootProcessId)
    $seen = [System.Collections.Generic.HashSet[int]]::new()
    while ($queue.Count) {
        $processId = $queue.Dequeue()
        if (-not $seen.Add($processId)) { continue }
        $process = Get-Process -Id $processId -ErrorAction SilentlyContinue
        if (!$process) { continue }
        foreach ($child in $byParent[[string] $processId]) {
            $queue.Enqueue([int] $child.ProcessId)
        }
        [pscustomobject] @{
            Id = $processId
            Name = $process.ProcessName
            CpuSeconds = $process.CPU
            WorkingSet = $process.WorkingSet64
            PrivateBytes = $process.PrivateMemorySize64
        }
    }
}

$timer = [System.Diagnostics.Stopwatch]::StartNew()
$first = @{}
foreach ($entry in Read-Tree) { $first[$entry.Id] = $entry.CpuSeconds }
Start-Sleep -Seconds $Seconds
$last = @(Read-Tree)
$elapsed = $timer.Elapsed.TotalSeconds
if ($RootProcessId -notin $last.Id) { throw 'Clipora exited during the sample.' }
$cpu = ($last | ForEach-Object {
    if ($first.ContainsKey($_.Id)) { [Math]::Max(0, ($_.CpuSeconds - $first[$_.Id])) }
} | Measure-Object -Sum).Sum

[pscustomobject] @{
    Seconds = [Math]::Round($elapsed, 2)
    Processes = $last.Count
    WebView2 = @($last | Where-Object Name -eq msedgewebview2).Count
    CpuPercentOfMachine = [Math]::Round($cpu * 100 / $elapsed / [Environment]::ProcessorCount, 3)
    WorkingSetMiB = [Math]::Round(($last | Measure-Object WorkingSet -Sum).Sum / 1MB, 2)
    PrivateMiB = [Math]::Round(($last | Measure-Object PrivateBytes -Sum).Sum / 1MB, 2)
}
