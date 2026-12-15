<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:12:32.445859
+ Revised: 	2026/12/10 11:32:01.322871
#>

# The test gate before a release is tagged: Clippy and rustfmt, then the default suite under its line and branch coverage
# gates, then the desktop tests, which open the real window: at the display's own scale, then drawn at 125 % and
# 150 % (AVALIO_TEST_SCALE; the display itself is never switched), and last the real-input tests, which take over
# the mouse and keyboard for a few minutes. Run it on the commit to release, before bumping the version and tagging
# (docs/development.md, Releases).
#   .\scripts\release-check.ps1

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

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
foreach ($scale in '1.25', '1.5') {
    $env:AVALIO_TEST_SCALE = $scale
    try {
        cargo test --test desktop -- --ignored --test-threads=1
        if ($LASTEXITCODE -ne 0) { throw "desktop tests failed at scale $scale" }
    } finally {
        Remove-Item Env:AVALIO_TEST_SCALE
    }
}

Write-Host 'Next, the real-input tests: they take over the mouse and keyboard for a few minutes. Leave the computer alone until they end.'
cargo test --test desktop_real -- --ignored --test-threads=1
if ($LASTEXITCODE -ne 0) { throw 'real-input tests failed' }

Write-Host 'Release checks passed. Next: bump the version, update CHANGELOG.md, tag vX.Y.Z and push.'
