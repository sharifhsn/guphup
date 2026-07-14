[CmdletBinding()]
param(
    [string]$LanIp
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Get-LanIp {
    $route = Get-NetRoute -AddressFamily IPv4 -DestinationPrefix '0.0.0.0/0' |
        Sort-Object RouteMetric |
        Select-Object -First 1

    if ($null -ne $route) {
        $address = Get-NetIPAddress -AddressFamily IPv4 -InterfaceIndex $route.InterfaceIndex |
            Where-Object { $_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*' } |
            Select-Object -First 1
        if ($null -ne $address) {
            return $address.IPAddress
        }
    }

    $fallback = Get-NetIPAddress -AddressFamily IPv4 |
        Where-Object { $_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*' } |
        Select-Object -First 1
    if ($null -ne $fallback) {
        return $fallback.IPAddress
    }

    throw 'Could not detect a LAN IPv4 address. Run with -LanIp <your-laptop-ip>.'
}

if ([string]::IsNullOrWhiteSpace($LanIp)) {
    $LanIp = Get-LanIp
}

$repoRoot = Split-Path -Parent $PSScriptRoot
& (Join-Path $PSScriptRoot 'init-env.ps1')

$env:API_BIND_ADDRESS = '0.0.0.0'
$env:LIVEKIT_BIND_ADDRESS = '0.0.0.0'
$env:LIVEKIT_NODE_IP = $LanIp
$env:LIVEKIT_URL = "ws://${LanIp}:7880"
$env:GUPHUB_PUBLIC_BASE_URL = "http://${LanIp}:8080"

Push-Location $repoRoot
try {
    & docker compose --env-file .env -f infrastructure/compose.yaml --profile local-media up -d --build db livekit-local api
    if ($LASTEXITCODE -ne 0) { throw 'Docker Compose could not start the local Guphub stack.' }

    & docker compose --env-file .env -f infrastructure/compose.yaml run --rm --no-deps --entrypoint /usr/local/bin/seed api
    if ($LASTEXITCODE -ne 0) { throw 'Could not seed the local Guphub development users.' }
}
finally {
    Pop-Location
}

Write-Host "Guphub is ready for physical devices:"
Write-Host "  API:     http://${LanIp}:8080"
Write-Host "  LiveKit: ws://${LanIp}:7880"
Write-Host 'Keep this PowerShell window open only if you want to watch Docker output; the stack runs in Docker Desktop.'
