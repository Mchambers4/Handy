#!/usr/bin/env pwsh
param(
    [string]$ConfigPath = "src-tauri/tauri.conf.json"
)

$ErrorActionPreference = "Stop"

$configFullPath = Resolve-Path $ConfigPath -ErrorAction Stop
$config = Get-Content -Raw -Path $configFullPath | ConvertFrom-Json

if (-not $config.plugins -or -not $config.plugins.updater) {
    throw "Updater plugin configuration missing at plugins.updater"
}

$updater = $config.plugins.updater
$pubkey = [string]$updater.pubkey
$endpoints = @($updater.endpoints)

if ([string]::IsNullOrWhiteSpace($pubkey)) {
    throw "Updater pubkey is empty"
}

if ($pubkey.Contains("__FORK_UPDATER_PUBKEY__")) {
    throw "Updater pubkey still contains placeholder value"
}

if ($endpoints.Count -eq 0) {
    throw "Updater endpoints array is empty"
}

foreach ($endpoint in $endpoints) {
    $value = [string]$endpoint
    if ([string]::IsNullOrWhiteSpace($value)) {
        throw "Updater endpoint contains an empty entry"
    }
    if ($value.Contains("__FORK_UPDATER_ENDPOINTS__")) {
        throw "Updater endpoints still contain placeholder value"
    }

    if (-not [Uri]::IsWellFormedUriString($value, [UriKind]::Absolute)) {
        throw "Updater endpoint is not a valid absolute URL: $value"
    }

    $uri = [Uri]$value
    if ($uri.Scheme -ne "https") {
        throw "Updater endpoint must use HTTPS: $value"
    }
}

Write-Host "[updater] Validation successful for $configFullPath"
Write-Host "[updater] Endpoints validated: $($endpoints.Count)"
