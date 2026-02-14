#!/usr/bin/env pwsh
param(
    [ValidateSet("SC-001", "SC-002", "SC-003", "SC-004", "SC-005")]
    [string]$Scenario,
    [ValidateSet("pass", "fail")]
    [string]$Outcome,
    [string]$Mode = "manual",
    [string]$RunId = "",
    [string]$Notes = "",
    [string]$OutputPath = "specs/019-model-provisioning-gate/drafts/provisioning-metrics.jsonl",
    [switch]$Summary,
    [switch]$Reset
)

$ErrorActionPreference = "Stop"

$thresholds = @{
    "SC-001" = 95
    "SC-002" = 99
    "SC-003" = 100
    "SC-004" = 90
    "SC-005" = 100
}

$resolvedOutputPath = Join-Path (Get-Location) $OutputPath
$outputDir = Split-Path -Parent $resolvedOutputPath
if (-not (Test-Path $outputDir)) {
    New-Item -ItemType Directory -Path $outputDir -Force | Out-Null
}

if ($Reset) {
    if (Test-Path $resolvedOutputPath) {
        Remove-Item $resolvedOutputPath -Force
        Write-Host "[metrics] Cleared existing metrics file: $resolvedOutputPath"
    }
}

function Read-Metrics {
    param([string]$Path)

    if (-not (Test-Path $Path)) {
        return @()
    }

    $rows = @()
    foreach ($line in (Get-Content -Path $Path)) {
        if ([string]::IsNullOrWhiteSpace($line)) {
            continue
        }
        $rows += ($line | ConvertFrom-Json)
    }
    return $rows
}

function Write-Metric {
    param(
        [string]$Path,
        [string]$ScenarioCode,
        [string]$Result,
        [string]$ExecutionMode,
        [string]$ExecutionRunId,
        [string]$ExecutionNotes
    )

    if ([string]::IsNullOrWhiteSpace($ExecutionRunId)) {
        $ExecutionRunId = [guid]::NewGuid().ToString()
    }

    $entry = [ordered]@{
        timestamp = (Get-Date).ToString("o")
        scenario = $ScenarioCode
        outcome = $Result
        mode = $ExecutionMode
        runId = $ExecutionRunId
        notes = $ExecutionNotes
    }

    Add-Content -Path $Path -Value ($entry | ConvertTo-Json -Compress)
    Write-Host "[metrics] Recorded $ScenarioCode => $Result ($ExecutionMode)"
}

function Show-Summary {
    param([object[]]$Rows)

    if ($Rows.Count -eq 0) {
        Write-Host "[metrics] No measurements found."
        return
    }

    $summary = foreach ($scenarioKey in $thresholds.Keys | Sort-Object) {
        $scenarioRows = @($Rows | Where-Object { $_.scenario -eq $scenarioKey })
        $total = $scenarioRows.Count
        $passed = @($scenarioRows | Where-Object { $_.outcome -eq "pass" }).Count
        $failed = @($scenarioRows | Where-Object { $_.outcome -eq "fail" }).Count
        $successRate = if ($total -eq 0) { 0 } else { [math]::Round(($passed / $total) * 100, 2) }
        $target = $thresholds[$scenarioKey]
        $status = if ($total -gt 0 -and $successRate -ge $target) { "PASS" } else { "FAIL" }

        [PSCustomObject]@{
            Scenario = $scenarioKey
            Runs = $total
            Passed = $passed
            Failed = $failed
            SuccessRate = "$successRate%"
            Target = "$target%"
            Status = $status
        }
    }

    $summary | Format-Table -AutoSize
}

if (-not $Summary) {
    if ([string]::IsNullOrWhiteSpace($Scenario) -or [string]::IsNullOrWhiteSpace($Outcome)) {
        throw "Scenario and Outcome are required unless -Summary is used."
    }

    Write-Metric -Path $resolvedOutputPath -ScenarioCode $Scenario -Result $Outcome -ExecutionMode $Mode -ExecutionRunId $RunId -ExecutionNotes $Notes
}

$rows = Read-Metrics -Path $resolvedOutputPath
Show-Summary -Rows $rows
