$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    if (-not $env:RUSTUP_HOME) { $env:RUSTUP_HOME = 'C:\Users\Vijay Brara\.rustup' }
    if (-not $env:CARGO_HOME) { $env:CARGO_HOME = 'C:\Users\Vijay Brara\.cargo' }

    $cargoToml = Get-Content -LiteralPath (Join-Path $repoRoot 'Cargo.toml') -Raw
    if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
        throw 'Could not parse workspace version from Cargo.toml'
    }
    $version = $Matches[1]
    $outDir = Join-Path $repoRoot "release\v$version"
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null

    $remapFlags = @(
        "--remap-path-prefix=$repoRoot=bloodup",
        "--remap-path-prefix=$env:CARGO_HOME=cargo",
        "--remap-path-prefix=$env:RUSTUP_HOME=rustup"
    )
    $env:CARGO_ENCODED_RUSTFLAGS = ($remapFlags -join [char]0x1f)
    # Trim MSVC C __FILE__ paths (e.g. aws-lc-sys) so local usernames never leak into binaries.
    $cargoTrim = $env:CARGO_HOME.TrimEnd('\')
    $repoTrim = $repoRoot.TrimEnd('\')
    $env:_CL_ = "/d1trimfile:`"$cargoTrim`" /d1trimfile:`"$repoTrim`""
    $env:CFLAGS = $env:_CL_
    $env:CARGO_BUILD_JOBS = '4'

    cargo build --locked --release -p bloodup
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

    $binSrc = Join-Path $repoRoot 'target\release\bloodup.exe'
    $binDst = Join-Path $outDir 'bloodup.exe'
    Copy-Item -LiteralPath $binSrc -Destination $binDst -Force

    $stageDir = Join-Path $outDir 'pkg-stage'
    if (Test-Path $stageDir) { Remove-Item -Recurse -Force $stageDir }
    New-Item -ItemType Directory -Force -Path $stageDir | Out-Null
    Copy-Item -LiteralPath $binDst -Destination (Join-Path $stageDir 'bloodup.exe')
    Copy-Item -LiteralPath (Join-Path $repoRoot 'README.md') -Destination (Join-Path $stageDir 'README.md')
    Copy-Item -LiteralPath (Join-Path $repoRoot 'LICENSE') -Destination (Join-Path $stageDir 'LICENSE')

    $zipPath = Join-Path $outDir "bloodup-v$version-x86_64-pc-windows-msvc.zip"
    if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
    Compress-Archive -Path (Join-Path $stageDir '*') -DestinationPath $zipPath -CompressionLevel Optimal
    Remove-Item -Recurse -Force $stageDir

    $sumLines = @()
    foreach ($file in @($binDst, $zipPath)) {
        $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
        $name = Split-Path -Leaf $file
        $sumLines += "$hash  $name"
    }
    $sumsPath = Join-Path $outDir 'SHA256SUMS.txt'
    [System.IO.File]::WriteAllText($sumsPath, (($sumLines -join "`n") + "`n"), [System.Text.UTF8Encoding]::new($false))

    $exeSize = (Get-Item -LiteralPath $binDst).Length
    Write-Host "Staged bloodup v$version in $outDir (bloodup.exe = $exeSize bytes)"
    Get-Content -LiteralPath $sumsPath
}
finally {
    Pop-Location
}
