<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:12:32.445859
+ Revised: 	2026/12/19 23:33:09.332949
#>

# The test gate before a release is tagged: Clippy and rustfmt, then the default suite under its line and branch coverage
# gates, then the desktop tests, which open the real window, and last the real-input tests, which take over the
# mouse and keyboard for a few minutes. Run it on the commit to release, before bumping the version and tagging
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

Write-Host 'Next, the real-input tests: they take over the mouse and keyboard for a few minutes. Leave the computer alone until they end.'
cargo test --test desktop_real -- --ignored --test-threads=1
if ($LASTEXITCODE -ne 0) { throw 'real-input tests failed' }

Write-Host 'Release checks passed. Next: bump the version, update CHANGELOG.md, tag vX.Y.Z and push.'
