# Run from a regular Windows PowerShell or PowerShell 7 session.
[CmdletBinding()]
param([switch]$Install, [switch]$InitGit, [switch]$Activate, [switch]$StartDb)
$ErrorActionPreference = 'Stop'

function Test-Executable([string]$Name) {
    return [bool](Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue)
}

function Invoke-CheckedCommand([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed (exit $LASTEXITCODE)." }
}

function New-DatabasePassword {
    $bytes = New-Object byte[] 24
    $generator = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    try { $generator.GetBytes($bytes) } finally { $generator.Dispose() }
    return [BitConverter]::ToString($bytes).Replace('-', '').ToLowerInvariant()
}

function Install-ProjectTools {
    $copies = @()
    foreach ($pair in @(@('tooling/codex', '.codex'), @('tooling/skills', '.agents/skills'))) {
        $source = (Resolve-Path -LiteralPath $pair[0]).Path
        foreach ($file in Get-ChildItem -LiteralPath $source -File -Recurse) {
            $dest = Join-Path $pair[1] $file.FullName.Substring($source.Length + 1)
            if (Test-Path -LiteralPath $dest) {
                if ((Get-FileHash -LiteralPath $dest).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) {
                    throw "Local file differs: $dest. Review and merge it manually."
                }
            } else { $copies += @{ Source = $file.FullName; Destination = $dest } }
        }
    }
    foreach ($copy in $copies) {
        New-Item -ItemType Directory -Force -Path (Split-Path $copy.Destination) | Out-Null
        [IO.File]::Copy($copy.Source, (Join-Path $PSScriptRoot $copy.Destination), $false)
    }
    Write-Host "Project tools match tracked files. Open a new trusted project session."
}

Push-Location $PSScriptRoot
try {
    $packages = [ordered]@{
        'git' = 'Git.Git'
        'npm.cmd' = 'OpenJS.NodeJS.LTS'
        'rustup' = 'Rustlang.Rustup'
        'docker' = 'Docker.DockerDesktop'
    }
    if ($Install) {
        foreach ($item in $packages.GetEnumerator()) {
            if (!(Test-Executable $item.Key)) {
                try { Invoke-CheckedCommand 'winget' @('install','--exact','--id',$item.Value,'--source','winget') }
                catch { Write-Warning "$($item.Value) needs manual setup. $_" }
            }
        }
        Write-Host 'Check the MSVC prerequisites in docs/setup.md. Reopen the terminal after installing.'
    }
    if ($InitGit -and !(Test-Path -LiteralPath '.git')) {
        Invoke-CheckedCommand 'git' @('init','-b','main')
    }
    if ($Activate) { Install-ProjectTools }
    if ($StartDb) {
        if (!(Test-Executable 'docker')) { throw 'Docker CLI missing. See docs/setup.md.' }
        Invoke-CheckedCommand 'docker' @('compose','version')
        Invoke-CheckedCommand 'docker' @('info','--format','{{.ServerVersion}}')
        if (!(Test-Path -LiteralPath '.env')) {
            $lines = @('RT_DB_PORT=5433', "RT_OWNER_PASSWORD=$(New-DatabasePassword)", "RT_APP_PASSWORD=$(New-DatabasePassword)")
            $stream = [IO.File]::Open((Join-Path $PSScriptRoot '.env'), 'CreateNew', 'Write')
            try { $writer = New-Object IO.StreamWriter($stream); $lines | ForEach-Object { $writer.WriteLine($_) }; $writer.Flush() }
            finally { $stream.Dispose() }
        }
        Invoke-CheckedCommand 'docker' @('compose','config','--quiet')
        Invoke-CheckedCommand 'docker' @('compose','up','-d','--wait','db')
        Get-Content -LiteralPath 'infra/smoke.sql' -Raw | docker compose exec -T db sh -c 'export PGPASSWORD=$RT_APP_PASSWORD; exec psql -X -h 127.0.0.1 -U rt_app -d roadtripping'
        if ($LASTEXITCODE -ne 0) { throw 'Database smoke test failed.' }
    }
    $missing = @()
    foreach ($command in @('git','node','npm.cmd','rustup','rustc','cargo','docker')) {
        if (Test-Executable $command) {
            try { Invoke-CheckedCommand $command @('--version') }
            catch { $missing += $command }
        } else { $missing += $command }
    }
    if ($missing.Count) { Write-Warning "Missing or unavailable: $($missing -join ', '). See docs/setup.md." }
    if (!(Test-Path '.git')) { Write-Host 'Git repository not initialized. Use -InitGit.' }
    if (!(Test-Path '.codex/agents/backend_lead.toml') -or !(Test-Path '.agents/skills/ponytail/SKILL.md')) {
        Write-Host 'Project configuration pending. Use -Activate.'
    }
} finally { Pop-Location }
