<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:12:32.445859
+ Revised: 	2026/12/24 12:10:50.063170
#>

# The test gate before a release is tagged: Clippy and rustfmt, then the default suite under its line and branch coverage
# gates, then the desktop tests, which open the real window, and last the real-input tests, which take over the
# mouse and keyboard for a few minutes. Run it on the commit to release, before bumping the version and tagging
# (docs/development.md, Releases).
#   .\scripts\release-check.ps1
# With -Upgrades it only upgrades old releases to the version of this commit, in every install mode, on GitHub's
# Windows machines (.github/workflows/upgrades.yml), and waits for the result (about an hour). The commit must be
# pushed and its version bumped. It is a step of its own because it needs both, which the rest comes before.
#   .\scripts\release-check.ps1 -Upgrades

param([switch]$Upgrades)

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if ($Upgrades) {
    $repository = 'Ran-n/avalio-lite'
    $commit = git rev-parse HEAD
    $branch = git branch --show-current
    if ((git ls-remote github "refs/heads/$branch") -notlike "$commit*") { throw "push $branch to github first: the test runs on what is there" }
    $startedAt = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    gh workflow run upgrades.yml -R $repository --ref $branch
    if ($LASTEXITCODE -ne 0) { throw 'the upgrade test could not be started' }
    $run = $null
    for ($try = 0; -not $run -and $try -lt 20; $try++) {
        Start-Sleep -Seconds 3
        $run = gh run list -R $repository --workflow upgrades.yml --commit $commit --created ">=$startedAt" --limit 1 --json databaseId --jq '.[0].databaseId'
    }
    if (-not $run) { throw 'the upgrade test was started, but its run was not found; look at the Actions page' }
    Write-Host "Upgrading old releases: https://github.com/$repository/actions/runs/$run"
    do {
        Start-Sleep -Seconds 30
        $state = gh run view $run -R $repository --json status,conclusion | ConvertFrom-Json
    } while ($state.status -ne 'completed')
    if ($state.conclusion -ne 'success') { throw "the upgrade test ended as $($state.conclusion): gh run view $run -R $repository --log-failed" }
    Write-Host 'Upgrade checks passed.'
    return
}

. "$PSScriptRoot\use-perl.ps1"

# every crate (--workspace); --all-targets leaves out the real-input tests (test = false), so they are named
cargo clippy --workspace --all-targets --test desktop_real -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'clippy found problems' }
cargo fmt --check
if ($LASTEXITCODE -ne 0) { throw 'the code is not formatted; run cargo fmt' }

& "$PSScriptRoot\coverage.ps1"
& "$PSScriptRoot\coverage.ps1" -Branches
cargo test --test desktop -- --ignored --test-threads=1
if ($LASTEXITCODE -ne 0) { throw 'desktop tests failed' }

Write-Host 'Next, the real-input tests: they take over the mouse and keyboard for a few minutes. Leave the computer alone until they end.'
cargo test --test desktop_real -- --ignored --test-threads=1
if ($LASTEXITCODE -ne 0) { throw 'real-input tests failed' }

Write-Host 'Release checks passed. Next: bump the version, update CHANGELOG.md, tag vX.Y.Z and push.'
