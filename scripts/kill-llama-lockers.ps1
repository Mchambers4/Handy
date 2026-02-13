param(
  [string]$TargetPath = "src-tauri/resources/llama/ggml-base.dll"
)

$ErrorActionPreference = "SilentlyContinue"

try {
  $repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
  Set-Location $repoRoot
} catch {
}

try {
  $resolvedTarget = (Resolve-Path $TargetPath).Path
} catch {
  $resolvedTarget = $TargetPath
}

Write-Host "[dev-preflight] Releasing file lock candidates for: $resolvedTarget"

$killed = New-Object System.Collections.Generic.HashSet[int]

function Stop-ProcessById {
  param([int]$ProcessId)
  if ($ProcessId -le 0) { return }
  if ($killed.Contains($ProcessId)) { return }

  try {
    Stop-Process -Id $ProcessId -Force -ErrorAction Stop
    $null = $killed.Add($ProcessId)
    Write-Host "[dev-preflight] Killed PID $ProcessId"
  } catch {
  }
}

function Test-FileUnlocked {
  param([string]$Path)
  try {
    $stream = [System.IO.File]::Open($Path, 'Open', 'ReadWrite', 'None')
    $stream.Close()
    return $true
  } catch {
    return $false
  }
}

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
    Stop-ProcessById -ProcessId $_.Id
  }
}

# Kill processes launched from this repo's debug outputs
try {
  $repoRootPath = (Resolve-Path .).Path
  $procList = Get-CimInstance Win32_Process -ErrorAction SilentlyContinue
  foreach ($proc in $procList) {
    $exePath = $proc.ExecutablePath
    if ([string]::IsNullOrWhiteSpace($exePath)) { continue }
    if ($exePath -like "$repoRootPath\\src-tauri\\target\\debug\\*") {
      Stop-ProcessById -ProcessId ([int]$proc.ProcessId)
    }
  }
} catch {
}

# Try exact lock detection using Sysinternals handle.exe if present
$handleCmd = Get-Command handle.exe -ErrorAction SilentlyContinue
if ($null -ne $handleCmd) {
  try {
    $handleOutput = & $handleCmd.Source -accepteula $resolvedTarget 2>$null
    foreach ($line in $handleOutput) {
      if ($line -match "\spid:\s*(\d+)" -or $line -match "\sPID:\s*(\d+)") {
        Stop-ProcessById -ProcessId ([int]$Matches[1])
      }
    }
  } catch {
  }
}

# Last pass: check loaded modules for exact DLL path
Get-Process -ErrorAction SilentlyContinue | ForEach-Object {
  $proc = $_
  try {
    foreach ($mod in $proc.Modules) {
      if ($mod.FileName -ieq $resolvedTarget) {
        Stop-ProcessById -ProcessId $proc.Id
        break
      }
    }
  } catch {
  }
}

for ($attempt = 1; $attempt -le 5; $attempt++) {
  if (Test-FileUnlocked -Path $resolvedTarget) {
    Write-Host "[dev-preflight] Target file is unlocked"
    break
  }

  Start-Sleep -Milliseconds 250

  if ($attempt -eq 5) {
    Write-Host "[dev-preflight] Warning: target file still appears locked"
  }
}

Write-Host "[dev-preflight] Lock cleanup complete"
