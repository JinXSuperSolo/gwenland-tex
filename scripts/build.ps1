# GLTeX Build Script - Multi-Preset WASM Builder
param(
    [string]$Preset = "all"
)

$outDir = "examples/browser/public"
if (!(Test-Path $outDir)) { New-Item -ItemType Directory -Path $outDir | Out-Null }

# Ensure wasm32 target is installed
rustup target add wasm32-unknown-unknown 2>$null

# Define presets
$presets = @(
    @{ Name = "core";     Features = "";                     File = "gltex-core.wasm" },
    @{ Name = "matrix";   Features = "--features matrix";    File = "gltex-matrix.wasm" },
    @{ Name = "ams-lite"; Features = "--features ams-lite";  File = "gltex-ams-lite.wasm" }
)

# Filter presets if specific one requested
if ($Preset -ne "all") {
    $presets = $presets | Where-Object { $_.Name -eq $Preset }
    if ($presets.Count -eq 0) {
        Write-Host "Unknown preset: $Preset"
        exit 1
    }
}

$rawWasm = "target/wasm32-unknown-unknown/release/gltex_wasm.wasm"

function Invoke-GLTeXWasmOpt {
    param(
        [string]$InputFile,
        [string]$OutputFile
    )

    $optArgs = @(
        "-Oz",
        "--strip-debug",
        "--strip-producers",
        "--strip-target-features",
        "--enable-bulk-memory",
        $InputFile,
        "-o",
        $OutputFile
    )

    $wasmOpt = Get-Command wasm-opt -ErrorAction SilentlyContinue
    if ($wasmOpt) {
        & $wasmOpt.Source @optArgs
    } else {
        $npx = Get-Command npx.cmd -ErrorAction SilentlyContinue
        if (-not $npx) {
            $npx = Get-Command npx -ErrorAction SilentlyContinue
        }
        if (-not $npx) {
            throw "wasm-opt is not installed and npx is unavailable"
        }

        & $npx.Source --yes wasm-opt @optArgs
    }

    if ($LASTEXITCODE -ne 0) {
        throw "wasm-opt failed with exit code $LASTEXITCODE"
    }
}

foreach ($p in $presets) {
    Write-Host ""
    Write-Host "=== Building preset: $($p.Name) ==="

    # Build
    $buildCmd = "cargo build --release --target wasm32-unknown-unknown -p gltex-wasm $($p.Features)"
    Write-Host "  > $buildCmd"
    Invoke-Expression $buildCmd

    # Optimize
    $optWasm = "$outDir/$($p.File)"
    Write-Host "  > Optimizing with wasm-opt -Oz + strip..."
    Invoke-GLTeXWasmOpt -InputFile $rawWasm -OutputFile $optWasm

    # Report size
    $size = (Get-Item $optWasm).Length
    Write-Host "  OK $($p.File): $size bytes"
}

# Copy ams-lite preset as the default gltex.wasm for backward compat
$amsLiteFile = "$outDir/gltex-ams-lite.wasm"
$defaultFile = "$outDir/gltex.wasm"
if (Test-Path $amsLiteFile) {
    Copy-Item $amsLiteFile -Destination $defaultFile -Force
}

Write-Host ""
Write-Host "=== Build complete ==="
