[CmdletBinding()]
param(
    [string]$ApiUrl,
    [string]$DeviceSerial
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
        if ($null -ne $address) { return $address.IPAddress }
    }
    throw 'Could not detect a LAN IPv4 address. Start scripts/local-lan.ps1 manually, then pass -ApiUrl.'
}

function Get-AdbPath {
    $onPath = Get-Command adb -ErrorAction SilentlyContinue
    if ($null -ne $onPath) { return $onPath.Source }

    $candidates = @()
    if (-not [string]::IsNullOrWhiteSpace($env:ANDROID_SDK_ROOT)) {
        $candidates += Join-Path $env:ANDROID_SDK_ROOT 'platform-tools\adb.exe'
    }
    if (-not [string]::IsNullOrWhiteSpace($env:ANDROID_HOME)) {
        $candidates += Join-Path $env:ANDROID_HOME 'platform-tools\adb.exe'
    }
    if (-not [string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) {
        $candidates += Join-Path $env:LOCALAPPDATA 'Android\Sdk\platform-tools\adb.exe'
    }

    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate) { return $candidate }
    }

    throw 'adb was not found. Install Android Studio and its Android SDK Platform-Tools, then restart PowerShell.'
}

$repoRoot = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($ApiUrl)) {
    $lanIp = Get-LanIp
    & (Join-Path $PSScriptRoot 'local-lan.ps1') -LanIp $lanIp
    $ApiUrl = "http://${lanIp}:8080"
}

if ($ApiUrl -notmatch '^http://[^/]+(:[0-9]+)?$') {
    throw 'ApiUrl must be an HTTP origin such as http://192.168.1.20:8080.'
}

$adb = Get-AdbPath
$devices = @(& $adb devices | Select-String '^\S+\s+device$' | ForEach-Object {
    (($_.ToString() -replace '\s+device$', '')).Trim()
})

if ([string]::IsNullOrWhiteSpace($DeviceSerial)) {
    if ($devices.Count -eq 0) { throw 'No authorized Android device found. Connect and unlock the phone, enable USB debugging, then accept the RSA prompt.' }
    if ($devices.Count -gt 1) { throw "Multiple Android devices found. Re-run with -DeviceSerial <serial>: $($devices -join ', ')" }
    $DeviceSerial = $devices[0]
}
elseif ($devices -notcontains $DeviceSerial) {
    throw "Android device '$DeviceSerial' is not authorized. Run '$adb devices' and accept the USB debugging prompt on the phone."
}

Push-Location (Join-Path $repoRoot 'clients\android')
try {
    & .\gradlew.bat "-PguphubApiBaseUrl=$ApiUrl" installDebug
    if ($LASTEXITCODE -ne 0) { throw 'Gradle could not build and install the Guphub debug app.' }
}
finally {
    Pop-Location
}

& $adb -s $DeviceSerial shell monkey -p com.guphub.app -c android.intent.category.LAUNCHER 1 | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'The app installed but Android could not launch it.' }

Write-Host "Guphub is installed and running on $DeviceSerial."
Write-Host "It is using $ApiUrl. Edit Android files in Codex or Android Studio, then run this command again to refresh the phone."
