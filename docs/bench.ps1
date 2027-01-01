param(
    [string]$Bin = "",
    [string]$OutJson = ""
)

$ErrorActionPreference = "Stop"

if (-not $Bin) {
    $candidates = @(
        (Join-Path $PSScriptRoot "..\release\v1.0.0\bloodup.exe"),
        (Join-Path $PSScriptRoot "..\target\release\bloodup.exe")
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) { $Bin = (Resolve-Path $c).Path; break }
    }
}

if (-not $Bin -or -not (Test-Path $Bin)) {
    throw "Could not find bloodup binary. Build with scripts\build-windows.ps1 or pass -Bin <path>."
}

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("bloodup-bench-" + [Guid]::NewGuid().ToString("N").Substring(0, 8))
New-Item -ItemType Directory -Path $tmp | Out-Null

try {
    # Build a synthetic 50-file Windows Blood ZIP with .blood-proof-mtimes for offline extract benchmarking.
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zipPath = Join-Path $tmp "blood-0.0.28-windows-x86_64.zip"
    $sumsPath = Join-Path $tmp "SHA256SUMS.txt"
    $proofTicks = New-Object System.Collections.Generic.List[byte]

    $fs = [System.IO.File]::Open($zipPath, [System.IO.FileMode]::Create)
    $za = New-Object System.IO.Compression.ZipArchive($fs, [System.IO.Compression.ZipArchiveMode]::Create)
    try {
        $eBin = $za.CreateEntry("bin/blood.exe")
        $s = $eBin.Open(); $b = [System.Text.Encoding]::ASCII.GetBytes("stub-blood-bin"); $s.Write($b, 0, $b.Length); $s.Dispose()
        $eSys = $za.CreateEntry("share/blood/std-store/sysroot.k2")
        $s = $eSys.Open(); $b = [System.Text.Encoding]::ASCII.GetBytes("stub-sysroot-k2"); $s.Write($b, 0, $b.Length); $s.Dispose()

        $payload = New-Object byte[] 4096
        $baseTicks = [int64]639344448000000000
        for ($i = 0; $i -lt 50; $i++) {
            $name = ("share/blood/std-store/k2-std/0a1b/proofs/p_{0:D3}.k2p" -f $i)
            $entry = $za.CreateEntry($name)
            $s = $entry.Open(); $payload[0] = [byte]($i -band 0xff); $s.Write($payload, 0, $payload.Length); $s.Dispose()
            $tBytes = [System.BitConverter]::GetBytes($baseTicks + ($i * 10000000))
            $proofTicks.AddRange($tBytes)
        }
        $eMtimes = $za.CreateEntry(".blood-proof-mtimes")
        $s = $eMtimes.Open(); $arr = $proofTicks.ToArray(); $s.Write($arr, 0, $arr.Length); $s.Dispose()
    } finally {
        $za.Dispose()
        $fs.Dispose()
    }
    $hash = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    [System.IO.File]::WriteAllText($sumsPath, "$hash  blood-0.0.28-windows-x86_64.zip`n")

    $bloodHome = Join-Path $tmp "home"
    $cacheHome = Join-Path $tmp "cache"
    New-Item -ItemType Directory -Path $bloodHome, $cacheHome | Out-Null
    $oldHome = $env:BLOOD_HOME
    $oldCache = $env:BLOOD_CACHE_DIR
    $env:BLOOD_HOME = $bloodHome
    $env:BLOOD_CACHE_DIR = $cacheHome

    function Measure-Median {
        param(
            [string]$Label,
            [scriptblock]$Action,
            [int]$Runs = 3
        )
        & $Action | Out-Null
        $times = @()
        for ($i = 0; $i -lt $Runs; $i++) {
            $sw = [System.Diagnostics.Stopwatch]::StartNew()
            & $Action | Out-Null
            $sw.Stop()
            $times += [math]::Round($sw.Elapsed.TotalMilliseconds, 1)
        }
        $sorted = $times | Sort-Object
        $median = $sorted[[int][math]::Floor($sorted.Count / 2)]
        [pscustomobject]@{
            operation = $Label
            median_ms = $median
            runs_ms   = @($times)
        }
    }

    $results = @(
        (Measure-Median "CLI startup (--version)" { & $Bin --version })
        (Measure-Median "Tools catalog (tools list --json)" { & $Bin tools list --json })
        (Measure-Median "Cache status (cache status --json)" { & $Bin cache status --json })
        (Measure-Median "Shell completions (powershell)" { & $Bin completions powershell })
        (Measure-Median "Doctor probe (doctor --json)" { & $Bin doctor --json })
        (Measure-Median "Offline install 50-proof ZIP + SHA256 + mtimes" {
            if (Test-Path (Join-Path $bloodHome "toolchains\v0.0.28")) {
                Remove-Item -Recurse -Force (Join-Path $bloodHome "toolchains\v0.0.28")
            }
            & $Bin install 0.0.28 --offline --skip-smoke --no-modify-path --archive $zipPath --checksums $sumsPath
        })
    )

    $env:BLOOD_HOME = $oldHome
    $env:BLOOD_CACHE_DIR = $oldCache

    $versionOut = (& $Bin --version).Trim()
    $binBytes = (Get-Item -LiteralPath $Bin).Length
    $report = [pscustomobject]@{
        version      = $versionOut
        platform     = "windows-x64"
        binary_bytes = $binBytes
        binary_mb    = [math]::Round($binBytes / 1048576.0, 2)
        measured_at  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
        results      = $results
    }

    $json = $report | ConvertTo-Json -Depth 4
    if (-not $OutJson) {
        $OutJson = Join-Path $PSScriptRoot "bench_results.json"
    }
    [System.IO.File]::WriteAllText($OutJson, ($json + "`n"), [System.Text.UTF8Encoding]::new($false))
    $results | Format-Table -AutoSize
    Write-Host "Wrote $OutJson (binary = $binBytes bytes)"
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
