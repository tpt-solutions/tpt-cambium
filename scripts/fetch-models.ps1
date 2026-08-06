# SPDX-License-Identifier: MIT OR Apache-2.0
# Fetches + content-address-verifies GGUF weights and Archive blobs.
# Invoked via: just fetch-models  (or: pwsh scripts/fetch-models.ps1)
param()

$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')

function Get-Sha256 {
    param([string]$Path)
    (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLower()
}

function Invoke-FetchManifest {
    param([string]$ManifestPath)
    if (-not (Test-Path $ManifestPath)) { return @() }
    $toml = Get-Content $ManifestPath -Raw
    # Minimal TOML array-of-tables parse for [[artifact]] blocks.
    $blocks = @()
    $cur = $null
    foreach ($line in $toml -split "`n") {
        if ($line -match '^\s*\[\[artifact\]\]\s*$') {
            if ($cur) { $blocks += $cur }
            $cur = @{}
        } elseif ($line -match '^\s*(\w+)\s*=\s*"(.*)"\s*$') {
            if ($cur) { $cur[$Matches[1]] = $Matches[2] }
        } elseif ($line -match '^\s*(\w+)\s*=\s*(\d+)\s*$') {
            if ($cur) { $cur[$Matches[1]] = [long]$Matches[2] }
        }
    }
    if ($cur) { $blocks += $cur }
    $blocks
}

function Fetch-Dir {
    param([string]$Dir, [string]$ManifestRel)
    $manifest = Join-Path $Root $ManifestRel
    $entries = Invoke-FetchManifest $manifest
    if ($entries.Count -eq 0) {
        Write-Host "no manifest at $ManifestRel — skipping"
        return
    }
    foreach ($e in $entries) {
        $dest = Join-Path $Root (Join-Path $Dir $e['name'])
        $sidecar = "$dest.verified"
        if ((Test-Path $dest) -and (Test-Path $sidecar)) {
            Write-Host "ok   $($e['name']) (verified)"
            continue
        }
        Write-Host "get  $($e['name']) <- $($e['source'])"
        if (-not $e['source']) { Write-Warning "no source for $($e['name']); skipping"; continue }
        try {
            Invoke-WebRequest -Uri $e['source'] -OutFile $dest -UseBasicParsing
        } catch {
            Write-Warning "download failed for $($e['name']): $_"
            continue
        }
        $actual = Get-Sha256 $dest
        if ($actual -ne $e['sha256'].ToLower()) {
            Write-Error "hash mismatch for $($e['name']): expected $($e['sha256']), got $actual"
            Remove-Item $dest -Force
            continue
        }
        Set-Content -LiteralPath $sidecar -Value $actual
        Write-Host "ok   $($e['name']) (hash verified)"
    }
}

Write-Host "TPT Cambium — fetching content-addressed assets"
Fetch-Dir 'models'        'models/MANIFEST.toml'
Fetch-Dir 'archive/content' 'archive/MANIFEST.toml'
Write-Host "done"
