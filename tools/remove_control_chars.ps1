param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string[]]$Path,
    [switch]$Recurse
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Get-TargetFiles {
    param(
        [string]$InputPath,
        [switch]$Recurse
    )

    if (Test-Path -LiteralPath $InputPath -PathType Leaf) {
        return ,(Get-Item -LiteralPath $InputPath)
    }
    if (Test-Path -LiteralPath $InputPath -PathType Container) {
        $opts = @{ LiteralPath = $InputPath; File = $true }
        if ($Recurse) { $opts.Recurse = $true }
        return Get-ChildItem @opts
    }

    throw "Path not found: $InputPath"
}

$pattern = '[\x00-\x08\x0B\x0C\x0E-\x1F\x7F]'
$citePattern = "\uE200cite\uE202[^\uE201]+\uE201"

foreach ($p in $Path) {
    foreach ($file in (Get-TargetFiles -InputPath $p -Recurse:$Recurse)) {
        $content = Get-Content -LiteralPath $file.FullName -Raw
        $clean = $content -replace $pattern, ''
        $clean = $clean -replace $citePattern, ''
        if ($clean -ne $content) {
            [System.IO.File]::WriteAllText($file.FullName, $clean, [System.Text.UTF8Encoding]::new($false))
            Write-Host "Cleaned: $($file.FullName)"
        }
    }
}
