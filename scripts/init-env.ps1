[CmdletBinding()]
param(
    [switch]$Rotate
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$template = Join-Path $repoRoot '.env.example'
$target = Join-Path $repoRoot '.env'

function Write-Utf8NoBom([string]$Path, [string]$Content) {
    $encoding = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($Path, $Content, $encoding)
}

function New-Hex([int]$ByteCount) {
    $bytes = New-Object byte[] $ByteCount
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    try {
        $rng.GetBytes($bytes)
    }
    finally {
        $rng.Dispose()
    }

    return ([System.BitConverter]::ToString($bytes)).Replace('-', '').ToLowerInvariant()
}

if (-not (Test-Path -LiteralPath $target)) {
    Copy-Item -LiteralPath $template -Destination $target
}
else {
    $contents = [System.IO.File]::ReadAllText($target)
    if ($contents -match '(?m)^GUPHUP_' -or $contents -match '(?m)^DATABASE_URL=.*guphup') {
        # Preserve existing local credentials while migrating a pre-rename checkout.
        $contents = [regex]::Replace($contents, '(?m)^GUPHUP_', 'GUPHUB_')
        $contents = [regex]::Replace($contents, '(?m)(^DATABASE_URL=.*)guphup', '$1guphub')
        Write-Utf8NoBom -Path $target -Content $contents
    }
}

$contents = [System.IO.File]::ReadAllText($target)
$hasCredentials = $contents -match '(?m)^LIVEKIT_API_KEY=.+$' `
    -and $contents -match '(?m)^LIVEKIT_API_SECRET=.+$' `
    -and $contents -notmatch '(?m)=generated-by-scripts-init-env$'

if (-not $Rotate -and $hasCredentials) {
    exit 0
}

$apiKey = "dev_$(New-Hex 8)"
$apiSecret = New-Hex 32
$contents = [regex]::Replace($contents, '(?m)^LIVEKIT_API_KEY=.*$', "LIVEKIT_API_KEY=$apiKey")
$contents = [regex]::Replace($contents, '(?m)^LIVEKIT_API_SECRET=.*$', "LIVEKIT_API_SECRET=$apiSecret")
Write-Utf8NoBom -Path $target -Content $contents
