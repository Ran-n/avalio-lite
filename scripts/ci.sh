#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/22 12:36:58.566491
#+ Revised: 	2026/12/22 12:37:24.826225
# ------------------------------------------------------------------------------

# The checks CI runs (.github/workflows/ci.yml calls this script, job by job), and the same ones to run
# on the PC before a push (docs/development.md, Working on it). From Git Bash:
#   bash scripts/ci.sh            every job that runs on this system: check on Windows, then audit
#   bash scripts/ci.sh check      clippy with warnings as errors, formatting, the default tests (Windows only)
#   bash scripts/ci.sh audit      cargo audit: known vulnerabilities in Cargo.lock (any system)
# The opt-in groups (desktop tests, real-input tests, coverage, release) stay in scripts/release-check.ps1.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# cargo-audit's version: the one CI always installed, so the local and CI audits are the same
readonly AUDIT_VERSION=0.22.2

is_windows() {
    case "$(uname -s)" in
        MINGW* | MSYS* | CYGWIN*) return 0 ;;
        *) return 1 ;;
    esac
}

# SQLCipher's OpenSSL is compiled from source, and its build needs modules that Git's bundled Perl lacks,
# so a full Perl goes first on PATH (the same as scripts/use-perl.ps1, which the PowerShell scripts use).
use_strawberry_perl() {
    local dir="${AVALIO_PERL_DIR:-/c/Strawberry/perl/bin}"
    if [[ ! -x "$dir/perl.exe" ]]; then
        echo "ci.sh: Strawberry Perl not found in $dir: install it (winget install StrawberryPerl.StrawberryPerl) or set AVALIO_PERL_DIR to its perl/bin folder (as a Git Bash path, e.g. /c/Strawberry/perl/bin)" >&2
        exit 1
    fi
    PATH="$dir:$PATH"
    export PATH
}

check() {
    if ! is_windows; then
        echo "ci.sh: the check job builds the Windows app, so it runs on Windows only" >&2
        exit 1
    fi
    use_strawberry_perl
    # the toolchain comes from rust-toolchain.toml; --locked: the committed Cargo.lock, as it is
    cargo clippy --workspace --all-targets --test desktop_real --locked -- -D warnings
    cargo fmt --check
    # --workspace: every crate's tests, not only the app's (the default member)
    cargo test --workspace --locked
}

audit() {
    # Fails on a dependency with a known vulnerability (RustSec advisory database); unmaintained crates are
    # listed as warnings. It reads only Cargo.lock, so it runs the same on every system.
    local installed
    installed="$(cargo audit --version 2>/dev/null || true)"
    if [[ "$installed" != *" $AUDIT_VERSION" ]]; then
        cargo install cargo-audit --version "$AUDIT_VERSION" --locked
    fi
    cargo audit
}

job="${1:-all}"
case "$job" in
    check) check ;;
    audit) audit ;;
    all)
        if is_windows; then
            check
        fi
        audit
        ;;
    *)
        echo "usage: bash scripts/ci.sh [check|audit]" >&2
        exit 2
        ;;
esac
echo "ci.sh: $job passed"
