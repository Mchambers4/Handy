#!/usr/bin/env pwsh
param(
    [string]$ConfigPath = "src-tauri/tauri.conf.json",
    [string]$EndpointsEnv = "FORK_UPDATER_ENDPOINTS",
    [string]$PubKeyEnv = "FORK_UPDATER_PUBKEY"
)

$ErrorActionPreference = "Stop"

$configFullPath = Resolve-Path $ConfigPath -ErrorAction Stop
$endpointsRaw = [Environment]::GetEnvironmentVariable($EndpointsEnv)
$pubkey = [Environment]::GetEnvironmentVariable($PubKeyEnv)

if ([string]::IsNullOrWhiteSpace($endpointsRaw)) {
    throw "Missing required environment variable '$EndpointsEnv'."
}

if ([string]::IsNullOrWhiteSpace($pubkey)) {
    throw "Missing required environment variable '$PubKeyEnv'."
}

$endpoints = $endpointsRaw.Split(',') |
    ForEach-Object { $_.Trim() } |
    Where-Object { -not [string]::IsNullOrWhiteSpace($_) }

if ($endpoints.Count -eq 0) {
    throw "No endpoint URLs were parsed from '$EndpointsEnv'. Provide a comma-separated list."
}

$config = Get-Content -Raw -Path $configFullPath | ConvertFrom-Json

if (-not $config.plugins) {
    $config | Add-Member -NotePropertyName plugins -NotePropertyValue ([PSCustomObject]@{})
}

if (-not $config.plugins.updater) {
    $config.plugins | Add-Member -NotePropertyName updater -NotePropertyValue ([PSCustomObject]@{})
}

$config.plugins.updater.pubkey = $pubkey
$config.plugins.updater.endpoints = @($endpoints)

$config | ConvertTo-Json -Depth 100 | Set-Content -Path $configFullPath -Encoding UTF8

Write-Host "[updater] Injected fork updater configuration into $configFullPath"
Write-Host "[updater] Endpoints injected: $($endpoints.Count)"
