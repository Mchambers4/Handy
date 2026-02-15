param(
  [string]$TargetPath = "src-tauri/resources/llama/ggml-base.dll",
  [switch]$JsonOnly,
  [switch]$FailOnLock
)

$ErrorActionPreference = "Continue"

function Is-Truthy {
  param([string]$Value)
  if ([string]::IsNullOrWhiteSpace($Value)) { return $false }
  switch ($Value.Trim().ToLowerInvariant()) {
    "1" { return $true }
    "true" { return $true }
    "yes" { return $true }
    "on" { return $true }
    default { return $false }
  }
}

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

$holders = Get-LockHolders -Path $resolvedTarget
$isUnlocked = Test-FileUnlocked -Path $resolvedTarget
$handleAvailable = $null -ne (Get-Command handle.exe -ErrorAction SilentlyContinue)
$shouldFailFast = $FailOnLock -or (Is-Truthy -Value $env:HANDY_LOCK_PROBE_FAIL_FAST)

$report = [ordered]@{
  script = "probe-llama-locks.ps1"
  targetPath = $TargetPath
  resolvedTargetPath = $resolvedTarget
  checkedAtUtc = [DateTime]::UtcNow.ToString("o")
  handleExeAvailable = $handleAvailable
  lockDetected = -not $isUnlocked
  holders = $holders
  holderCount = $holders.Count
  failFast = $shouldFailFast
}

if (-not $JsonOnly) {
  if ($report.lockDetected) {
    Write-Warning "[dev-preflight] Lock probe: target appears locked: $resolvedTarget"
    if ($report.holderCount -gt 0) {
      foreach ($holder in $holders) {
        Write-Warning "[dev-preflight] Lock holder PID $($holder.pid) ($($holder.process)) source=$($holder.source)"
      }
    } else {
      Write-Warning "[dev-preflight] Lock holder process could not be resolved"
    }
  } else {
    Write-Host "[dev-preflight] Lock probe: target appears unlocked: $resolvedTarget"
  }
}

$json = $report | ConvertTo-Json -Depth 6 -Compress
Write-Output "HANDY_LOCK_PROBE::$json"

if ($report.lockDetected -and $shouldFailFast) {
  Write-Error "[dev-preflight] HANDY_LOCK_PROBE_FAIL_FAST enabled and lock detected"
  exit 2
}
