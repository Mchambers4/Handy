param(
  [string]$TargetPath = "src-tauri/resources/llama/ggml-base.dll",
  [switch]$JsonOnly
)

$ErrorActionPreference = "Continue"

try {
  $repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
  Set-Location $repoRoot
} catch {
}

try {
  $resolvedTarget = (Resolve-Path $TargetPath -ErrorAction Stop).Path
} catch {
  $resolvedTarget = $TargetPath
}

$report = [ordered]@{
  script = "kill-llama-lockers.ps1"
  targetPath = $TargetPath
  resolvedTargetPath = $resolvedTarget
  startedAtUtc = [DateTime]::UtcNow.ToString("o")
  attempted = @()
  terminated = @()
  terminateFailures = @()
  probes = @()
  initialLockHolders = @()
  finalLockHolders = @()
  lockReleased = $false
}

if (-not $JsonOnly) {
  Write-Host "[dev-preflight] Releasing file lock candidates for: $resolvedTarget"
}

$seenKillAttempts = New-Object System.Collections.Generic.HashSet[int]

function Test-FileUnlocked {
  param([string]$Path)
  try {
    if (-not (Test-Path -LiteralPath $Path)) {
      return $true
    }
    $stream = [System.IO.File]::Open($Path, 'Open', 'ReadWrite', 'None')
    $stream.Close()
    return $true
  } catch {
    return $false
  }
}

function Get-LockHoldersFromHandle {
  param([string]$Path)

  $holders = @()
  $handleCmd = Get-Command handle.exe -ErrorAction SilentlyContinue
  if ($null -eq $handleCmd) {
    return $holders
  }

  try {
    $handleOutput = & $handleCmd.Source -accepteula $Path 2>$null
    foreach ($line in $handleOutput) {
      if ($line -match "^(.*?)\s+pid:\s*(\d+)" -or $line -match "^(.*?)\s+PID:\s*(\d+)") {
        $holders += [ordered]@{
          pid = [int]$Matches[2]
          process = $Matches[1].Trim()
          source = "handle.exe"
        }
      }
    }
  } catch {
  }

  return $holders
}

function Get-LockHoldersFromModules {
  param([string]$Path)

  $holders = @()
  Get-Process -ErrorAction SilentlyContinue | ForEach-Object {
    $proc = $_
    try {
      foreach ($mod in $proc.Modules) {
        if ($mod.FileName -ieq $Path) {
          $holders += [ordered]@{
            pid = [int]$proc.Id
            process = $proc.ProcessName
            source = "module-scan"
          }
          break
        }
      }
    } catch {
    }
  }

  return $holders
}

function Get-LockHolders {
  param([string]$Path)

  $holders = @()
  $holders += Get-LockHoldersFromHandle -Path $Path
  $holders += Get-LockHoldersFromModules -Path $Path

  $byPid = @{}
  foreach ($holder in $holders) {
    $pidValue = [int]$holder.pid
    if ($byPid.ContainsKey($pidValue)) {
      continue
    }
    $byPid[$pidValue] = $holder
  }

  $result = @()
  foreach ($value in $byPid.Values) {
    $result += $value
  }

  return ,$result
}

function Stop-ProcessById {
  param(
    [int]$ProcessId,
    [string]$Reason
  )

  if ($ProcessId -le 0) { return }
  if ($seenKillAttempts.Contains($ProcessId)) { return }

  $null = $seenKillAttempts.Add($ProcessId)
  $processName = $null
  try {
    $processName = (Get-Process -Id $ProcessId -ErrorAction Stop).ProcessName
  } catch {
    $processName = "unknown"
  }

  $attemptRecord = [ordered]@{
    pid = $ProcessId
    process = $processName
    reason = $Reason
  }
  $report.attempted += $attemptRecord

  try {
    Stop-Process -Id $ProcessId -Force -ErrorAction Stop
    $report.terminated += $attemptRecord
    if (-not $JsonOnly) {
      Write-Host "[dev-preflight] Killed PID $ProcessId ($processName) reason=$Reason"
    }
  } catch {
    $failure = [ordered]@{
      pid = $ProcessId
      process = $processName
      reason = $Reason
      error = $_.Exception.Message
    }
    $report.terminateFailures += $failure
    if (-not $JsonOnly) {
      Write-Warning "[dev-preflight] Failed to kill PID $ProcessId ($processName) reason=${Reason}: $($_.Exception.Message)"
    }
  }
}

$report.probes += [ordered]@{
  stage = "initial"
  unlocked = (Test-FileUnlocked -Path $resolvedTarget)
}

$initialHolders = Get-LockHolders -Path $resolvedTarget
$report.initialLockHolders = $initialHolders

$candidateNames = @(
  "handy",
  "handy-app",
  "llama-server",
  "llama-cli",
  "llama-batched-bench",
  "llama-perplexity",
  "llama-quantize",
  "llama-tokenize",
  "llama-tts",
  "llama-fit-params",
  "llama-mtmd-cli",
  "cmake",
  "msbuild"
)

foreach ($name in $candidateNames) {
  Get-Process -Name $name -ErrorAction SilentlyContinue | ForEach-Object {
    Stop-ProcessById -ProcessId $_.Id -Reason "name-match:$name"
  }
}

try {
  $repoRootPath = (Resolve-Path .).Path
  $procList = Get-CimInstance Win32_Process -ErrorAction SilentlyContinue
  foreach ($proc in $procList) {
    $exePath = $proc.ExecutablePath
    if ([string]::IsNullOrWhiteSpace($exePath)) { continue }
    if ($exePath -like "$repoRootPath\\src-tauri\\target\\debug\\*") {
      Stop-ProcessById -ProcessId ([int]$proc.ProcessId) -Reason "debug-output-path"
    }
  }
} catch {
}

foreach ($holder in $initialHolders) {
  Stop-ProcessById -ProcessId ([int]$holder.pid) -Reason "initial-lock-holder:$($holder.source)"
}

for ($attempt = 1; $attempt -le 5; $attempt++) {
  $isUnlocked = Test-FileUnlocked -Path $resolvedTarget
  $report.probes += [ordered]@{
    stage = "retry-$attempt"
    unlocked = $isUnlocked
  }

  if ($isUnlocked) {
    $report.lockReleased = $true
    break
  }

  Start-Sleep -Milliseconds 250
}

$finalHolders = Get-LockHolders -Path $resolvedTarget
$report.finalLockHolders = $finalHolders
$report.finishedAtUtc = [DateTime]::UtcNow.ToString("o")

if (-not $report.lockReleased -and $finalHolders.Count -eq 0) {
  $report.lockReleased = (Test-FileUnlocked -Path $resolvedTarget)
}

if (-not $JsonOnly) {
  if ($report.lockReleased) {
    Write-Host "[dev-preflight] Target file is unlocked"
  } else {
    Write-Warning "[dev-preflight] Target file still appears locked"
  }

  if ($report.finalLockHolders.Count -gt 0) {
    foreach ($holder in $report.finalLockHolders) {
      Write-Warning "[dev-preflight] Still locked by PID $($holder.pid) ($($holder.process)) source=$($holder.source)"
    }
  }

  Write-Host "[dev-preflight] Lock cleanup complete"
}

$json = $report | ConvertTo-Json -Depth 6 -Compress
Write-Output "HANDY_LOCK_REPORT::$json"
