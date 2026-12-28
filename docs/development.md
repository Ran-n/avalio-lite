<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/01 21:11:24.728640
+ Revised: 	2026/12/28 03:16:34.936910
-->

# Developing avalio-lite

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Design decisions](design-decisions.md)

How to build, test and release avalio-lite. To report a bug or send a change, see [CONTRIBUTING.md](../CONTRIBUTING.md); for what the app does, the [user guide](user-guide.md).

**Contents:** [Building from source](#building-from-source) · [Working on it](#working-on-it) · [Tests](#tests) · [Layout](#layout) · [Translations and schema changes](#translations-and-schema-changes) · [Releases](#releases)

## Building from source

### Requirements

- **Windows** with the **MSVC C++ build tools**: Visual Studio Build Tools with the *Desktop development with C++* workload (`winget install Microsoft.VisualStudio.2022.BuildTools`, then add the workload in the Visual Studio Installer).
- **Rust** through [rustup](https://rustup.rs/) (`winget install Rustlang.Rustup`). The version is pinned in `rust-toolchain.toml`, and rustup installs it on the first build.
- **[Strawberry Perl](https://strawberryperl.com/)** (`winget install StrawberryPerl.StrawberryPerl`), because SQLCipher's OpenSSL is compiled from source. Git's bundled Perl lacks modules the build needs. Perl is only used at build time.
- **[Inno Setup 6](https://jrsoftware.org/isinfo.php)** (`winget install JRSoftware.InnoSetup`), only to build the installer.
- **A short checkout path:** OpenSSL's build fails on paths longer than Windows' 260-character limit.

`.gitattributes` keeps the golden files and migrations in LF; don't remove it, or the golden tests fail on a Windows checkout.

### Steps

Clone from either forge. HTTPS needs no key; SSH needs a key added to that forge's account.

| Forge | HTTPS | SSH |
|---|---|---|
| GitHub | `https://github.com/Ran-n/avalio-lite.git` | `git@github.com:Ran-n/avalio-lite.git` |
| GitLab | `https://gitlab.com/Ran-n/avalio-lite.git` | `git@gitlab.com:Ran-n/avalio-lite.git` |

In PowerShell:

```powershell
git clone https://github.com/Ran-n/avalio-lite.git C:\src\avalio-lite   # or the GitLab mirror
cd C:\src\avalio-lite
. .\scripts\use-perl.ps1   # puts Strawberry Perl first on PATH for this session
cargo build --release      # the first build compiles OpenSSL and takes a while
```

The app is then `target\release\avalio-lite.exe`: one file with everything in it, which you can run as is or copy anywhere (it is the same file as the portable release).

To build the installer as well, after the release build:

```powershell
.\packaging\windows\build-installer.ps1
```

It writes the setup to `dist\` under the name the release uses (see [Releases](#releases)), with the version from `Cargo.toml`. It finds Inno Setup 6 on PATH or in its usual folders, and says where to get it if it's missing. Run the setup to install the app as from a release. Releases are built and tested by CI, not on your machine; see [Releases](#releases).

To update later: `git pull`, then `cargo build --release` again.

## Working on it

Run `bash scripts/ci.sh` from Git Bash before every push. It runs the checks CI runs, with the same flags: `check` (Windows) is Clippy with warnings as errors over every crate and the real-input tests named, `cargo fmt --check`, and the default test suite; `audit` is `cargo audit` on the dependencies, and installs cargo-audit 0.22.2 when it is missing. Run one of them alone with `bash scripts/ci.sh check` or `bash scripts/ci.sh audit`. GitHub runs the same script (`.github/workflows/ci.yml`) for pull requests, not on every push; by hand, `gh workflow run ci.yml --ref <branch>`. The first run after a clean checkout is slow because nothing is built yet. `scripts/release-check.ps1` adds the coverage gates and the desktop tests.

`cargo audit` passes with seven "unmaintained" warnings (as of 0.19.0) and no known vulnerability; a warning not listed here is new and needs a look. `cargo tree -i <crate> --target all` shows what brings one in.

- `chrono`: through Slint itself (`i-slint-core` 1.18.1), so it goes when Slint drops it. Our own crates and Clavren's client use `jiff`.
- `pin-utils`: through Slint's build tools and macros (`spin_on`), so it goes when Slint drops it.
- `ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`: through Slint's window backend for Linux (window borders and screen readers). They aren't in the Windows app.
- `bincode`: only named in `Cargo.lock`, as an optional part of `typed-index-collections`; no build uses it.

```powershell
cargo run                  # debug build, keeps a console for log output
cargo fmt
cargo run --example demo_data -- D:\somewhere\avalio-lite.db gl   # sample classes to try the app with (en or gl)
```

Clippy enforces the size limits (`clippy.toml`, `[workspace.lints.clippy]` in the root `Cargo.toml`, which every crate takes with `[lints] workspace = true`): a function over 40 lines, more than 4 parameters, more than 3 bools in a struct, any bool parameter, or blocks nested deeper than 3, and a folder's module file is `<folder>.rs`, never `mod.rs` (except the shared test folders, where a `<folder>.rs` in `tests/` would be a test of its own). An exception is `#[expect(clippy::…, reason = "…")]` beside the code, never a bare `#[allow]`, so the reason is written down and the compiler says when the exception is no longer needed.

Set `LOG_LEVEL` (`error`, `warn`, `info`, `debug`, `trace`) to change how much is logged; the default is `info`. Set `AVALIO_LITE_CONFIG_DIR` to keep the settings file somewhere other than `%APPDATA%\Breren\avalio-lite`, for example to try the app on scratch data. The first-run screen then suggests that folder for the data too, and the licence is kept there instead of the real one. To try a debug build on a copy of real data, copy `config.toml` and `licence.dat` into that folder and the database beside them, then point `database_path` and `log_dir` in the copied `config.toml` at the copies: the settings file names the database, so an unchanged copy opens the real file, and a build with a newer migration upgrades it for good.

## Tests

```powershell
cargo test --workspace           # the default suite, every crate's: logic, database, files, the UI headless (plain `cargo test` runs only the app crate's)
cargo test -p avalio-lite-gradebook   # one crate's tests
.\scripts\coverage.ps1           # the same under coverage; fails below the line-coverage gate
.\scripts\coverage.ps1 -Branches # the branch-coverage gate instead (nightly toolchain); release-check.ps1 runs both
cargo mutants --workspace --gitignore true --jobserver false --in-place --file crates/model/avalio-lite-lock/src/lib.rs   # mutation testing, one module at a time
cargo test --test desktop -- --ignored --test-threads=1   # the real app in its real window
cargo test --test desktop_real -- --ignored --test-threads=1   # the real mouse and keyboard: takes them over for a few minutes
cargo test --workspace regression   # only the regression tests, one per fixed bug
```

- **Default suite**: each crate tests itself in one binary, `tests/it/main.rs`, with one module per topic: unit and property tests (proptest) for the logic; integration tests on real databases and folders. The app crate's `tests/` hold what needs the app put together or its exe: golden files for the saved formats (`tests/golden/`; the formats of one crate are in its own `tests/it/golden/`); a step-by-step migration walk; the entry point and quit path; the real worker thread handing its results back through an event loop (`tests/worker.rs`); error logging; the version; the layers (`tests/architecture.rs`, from `cargo metadata`; see D15 in the [design decisions](design-decisions.md)); and the UI (`tests/ui/`). The UI tests run the real window on Slint's headless backend, click and type into it through its controls' accessible labels, and answer dialogs with a fake. They find only controls the window shows: one clipped or scrolled out of view isn't found, as for a user. Keep the window at its normal size rather than widening it until a control fits; a control that fits only a wide window is a bug to fix (as the group band's buttons were, now following the visible part of the sheet).
- **Where a test goes**: with the crate it tests, in the module of its feature. A test of the window goes in the app crate's `tests/ui/`, since only the app puts every feature in it. A test binary of the app crate too big for one file is a folder, `tests/<name>/` (`ui`, `update`, `golden`, `desktop`): `main.rs` is its root and each feature is one module file, with the helpers they share beside them (`tests/ui/driver.rs`, `fixtures.rs`, `screens.rs`, `pupil_screens.rs`). A helper several crates' tests share is in the crate it is about, behind its `test-support` feature (see Layout); one that several binaries of the app crate share is in `tests/common/`.
- **Desktop tests** (`tests/desktop/`) open real windows, so `cargo test` leaves them out. They start the app through `examples/app_driver/` on scratch data, click and type through Windows messages (the test posts clicks and keys; the driver posts typed text on the window's own thread, because winit drops a character that isn't already queued when its key press is handled), and check colours and positions pixel by pixel. They compare every screen in light and dark, at the normal and the minimum window size, and in Galician at the minimum size, against reviewed baselines in `tests/desktop/baselines/` (the README shows these images). The app shows the version the baselines were recorded with, whatever the release (`AVALIO_LITE_VERSION`, which only a debug build reads), so a version bump changes no screenshot.
  - The window stays hidden while they run: the driver cloaks it (DWM still draws it, so captures and posted clicks work), so it never shows on the screen, in the taskbar or in Alt+Tab, and never takes the foreground. Set `$env:AVALIO_LITE_SHOW_TEST_WINDOW = "1"` to watch a run. The exceptions are the two tests in `real_dialogs.rs`, which run the shipped exe, whose window the tests can't hide, for a few seconds: `the_real_dialogs_open_and_close` (its real folder dialog) and `regression_the_window_shows_only_once_its_first_frame_is_drawn` (no white frame on the screen as it opens).
  - The shipped exe keeps its window cloaked from its creation until its first paint while shown has been handled and 40 ms more (`avalio-lite-windows` `first_paint`, called from `app/lifecycle.rs`; at most two seconds), because Windows shows a window before Direct3D presents its first frame. Slint's rendering notifier can't do it: the renderer the app uses doesn't call it at the right moment. The driver doesn't use it; it cloaks its windows itself.
  - With no look chosen, the app follows Windows' `AppsUseLightTheme` (read from the registry at start and passed in `Ports::system_dark`), not Slint's colour scheme, which says light until the window is on the screen. The driver starts on a light Windows; `App::start_on_dark_windows` (`AVALIO_DRIVER_WINDOWS_DARK`) starts on a dark one.
  - Nothing personal reaches the screen: every test's scratch folder is under `%PUBLIC%\avalio-lite-tests\` (one `run-*` folder per test, deleted afterwards), never under the user profile, and the helper that makes it (`avalio_lite_storage::test_support::scratch_dir`) fails if its own path names the Windows account or profile folder. The driver checks every `state` answer, every key and value at any depth, with the same matcher (`avalio_lite_storage::personal`) and refuses one that names the user before anything is captured, because baselines are committed and no text scanner reads pixels.
  - Baselines (`<screen>-<look>-<width>x<height>@100.png`) are recorded at 100 % display scale only, so run the suite with the primary monitor at 100 %. The window stays on that monitor wherever the mouse is, so the other monitors can have any scale. Larger scales were dropped on 2026-12-19: they tripled the run for little gain. `tests/placement.rs` still checks where the window opens at every scale. The driver puts the window at the top left of the work area whenever a test sets its size, because the part of a window past the screen's edge is captured blank. A capture counts as settled once two frames in a row differ by no more than a blinking caret. Each capture first tells the window it is the active one, so a window brought to the front during the run doesn't change the images; the user's foreground window is never touched.
  - At another display scale, or on a machine whose fonts render differently, the snapshots fail: the first says it has no baseline, the second shows the difference.
  - After a deliberate change to the look, rewrite the baselines with `$env:AVALIO_UPDATE_BASELINES = "1"`. Open every changed image and check nothing is clipped, wrapped or cut off (Galician at 1000 × 600 above all) before committing. A snapshot lets 0.1 % of the pixels differ, so a changed digit can pass unseen: rewrite the baselines whenever the sample's figures change, even if the suite passes.
  - A failure saves the screen and a marked diff in `target\desktop-failures\`. For a screen that never stops changing, it saves the last two frames and what still changes.
- **Real-input tests** (`tests/desktop_real/`) prove what posted messages can't: the gestures where Windows or Slint reads the real mouse and keyboard. One test per gesture: the title-bar drag (Windows' own move loop) and the corner drag (its size loop), each with the place or size kept at the next start; the wheel over the sheet; a header and a group's band dragged with the button really held; a header under the real cursor, lit and with the hand cursor; Ctrl+A, Ctrl+C, Ctrl+V and Ctrl+Z in a mark cell; Tab and Shift+Tab across the cells; and the first click on the window while another one is active. A gesture a posted message can prove stays in `tests/desktop/`; each test here says in its module why it can't.
  - They send real input (`SendInput`), so they **take over the mouse and keyboard** for a few minutes: leave the computer alone until they end. `Cargo.toml` marks the binary `test = false`, so neither `cargo test` nor `cargo test -- --ignored` runs them; run them with `cargo test --test desktop_real -- --ignored --test-threads=1`. `--all-targets` skips them too, so the lint gate names them (`--test desktop_real`).
  - The window is shown for them, whatever `AVALIO_LITE_SHOW_TEST_WINDOW` says, and brought to the front. Before every key and click the helper (`tests/desktop_real/real_input/guard.rs`) checks that the app's window is the active one and that the point under the cursor is on it, and stops the test otherwise, so no input reaches another program. Each test gives back the cursor position and the clipboard as it found them, on a failure too, and lets go of any key or button still held. The clipboard is kept format by format (text, rich text, HTML, a picture as a DIB, copied files); a clipboard holding a metafile can't be put back whole, so the test refuses to start then.
  - They run at the display's own scale, once, in the release gate. With the computer locked or in use, run them on a hosted runner instead: `gh workflow run real-input.yml -R Ran-n/avalio-lite` (`.github/workflows/real-input.yml`).
  - On your own computer the screen must be unlocked: while it is locked Windows refuses the clipboard (error 5), so every test that keeps it fails. Nothing else may take the foreground while they run (a browser bringing itself forward stopped several tests in the 0.16.0 gate). The first-click and wheel tests depend on the real cursor staying where they put it; if one of them fails alone, rerun just it before looking for a bug.
- **Golden files** change only when a format does: `$env:AVALIO_UPDATE_GOLDEN = "1"; cargo test --test golden` rewrites the current-format samples (for a crate's own, `cargo test -p <crate>` with the same variable: the messages of `avalio-lite-ui-texts`, the signature of `avalio-lite-signature`). After a baseline the README shows changes, `cargo test --test readme` fails until its SVG is written again with the same variable. Samples of older formats are never rewritten.
- **Coverage** needs `cargo install cargo-llvm-cov` and `rustup component add llvm-tools-preview`.
  - Raise the gates in `scripts\coverage.ps1` (`$MinLines`, and `$MinBranches` for `-Branches`) as coverage grows; never lower them.
  - Branch data needs the nightly toolchain (`rustup toolchain install nightly --component llvm-tools-preview`). Without it, `-Branches` fails with that hint instead of skipping the check. The line gate is measured with the pinned toolchain only, because which lines count as code (closing braces, lines ending in `?`) changes from one compiler to the next; `release-check.ps1` runs both.
  - The script lists the few lines left uncovered on purpose, with the reason for each: the real exe and its Windows dialogs on screen (a desktop test covers them instead), checks that can't fail, and double faults. Any other uncovered line needs a test.
  - If the coverage build kept stale code from an earlier build (a file then reports more executable lines than it has), the script says so, cleans it and measures again. `-Branches` builds in `target\llvm-cov-branches`, apart from `target\llvm-cov-target`, so one mode's test programs are never counted in the other's report.
  - The script turns off the nightly cargo's new build-folder layout (`__CARGO_TEMPORARY_BUILD_DIR_NEW_LAYOUT_OPT_OUT`): with it, rustc's command line is too long for Windows, the coverage tool instruments nothing and the report fails with "no coverage data found", or keeps describing an older build. After a toolchain change, delete both folders first and check the totals are of the current code.
- **Mutation testing** (`cargo install cargo-mutants`) changes the code one small edit at a time and checks that some test fails. Run it now and then on the model crates and the platform crates (not `avalio-lite-windows`, the Win32 calls; the app and UI crates are left out too), with `--workspace` (it otherwise sees only the app crate); each mutant is tested by every crate's tests (`test_workspace` in `.cargo/mutants.toml`), with `--in-place` so it reuses the already built `target\` instead of rebuilding OpenSSL in a copy. Don't edit sources while it runs. Every mutant it reports as missed needs a test, unless the mutant can't change behaviour; those are listed with the reason in `.cargo/mutants.toml`. A *timeout* is a mutant the tests caught by hanging (cargo-mutants exits with 3 then), not a missed one. The last runs, before the crates were split, over the grade calculation, columns, cells, migrations, storage, lock, texts and the app's state (505 mutants, about 13 hours), caught every one but the equivalent ones listed in `.cargo/mutants.toml`. A run over the lines changed in `crates/model/avalio-lite-state/src/` and `crates/model/avalio-lite-spreadsheet/src/` when they were split into smaller files (133 mutants, 28 of which don't compile) found 8 more without a test; all are caught now. To go faster, name the crates whose tests cover the code with `--test-package=<crate>`; a mutant only another crate's tests catch is then reported as missed.

## Layout

Why it is laid out like this: [design decisions](design-decisions.md), D15. It is a Cargo workspace: every crate is `crates/<layer>/<name>`, and a crate uses only what its layer may use, which `tests/architecture.rs` checks from `cargo metadata`:

| Layer | What it holds | May use |
|---|---|---|
| `app` | the exe: startup, the wiring of the features, the Settings and setup screens, where the window opens | everything |
| `ui/<feature>` | one feature's window code, in Rust | `ui/workspace`, `ui/shared`, `ui/texts`, model, platform; never another feature |
| `ui/workspace` | the window kit every feature uses | `ui/shared`, `ui/texts`, model, platform |
| `ui/texts` | the texts written in Rust | model, platform |
| `ui/shared` | the window: the Slint files and their translations | platform |
| `model` | the data and the rules, with no window and no texts | model, platform |
| `platform` | files, database, settings, log, Win32 | the platform layers below: error and windows, then storage, then config, db and logging |
| `tools` | the release tools | model |

What a feature needs of another (the lock screen after a failed restore, the sheet redrawn after an import) goes through `Screens` (`ui/workspace/src/screens.rs`), which the app crate implements in `src/app/screens.rs`. The logic asks for words through ports too, `ColumnTitles` (gradebook) and `ExportTexts` (spreadsheet), which `Wording` in the texts crate answers.

A crate's `test-support` feature holds the helpers other crates' tests share, in its `test_support` module: a scratch database and a sample class (gradebook), a scratch folder with settings, database and logs (state), a fake Clavren in memory (licence), the tests' release key (signature), a small HTTP server and the releases published on it (update), row counts and pupil names (db), a file held open the way another program holds it, scratch folders outside the user profile and the guard against personal data on screen (storage), the worker that runs each job at once (`InlineWorker`, workspace), and Slint's headless backend (`avalio_lite_ui_shared::testing`).

In this guide `src/` and `tests/` are the app crate's unless a crate is named.

```
Cargo.toml      the workspace (D15): members crates/*/*, the version, dependencies and lints all crates share
.cargo/         config.toml sets AVALIO_LITE_REPO, the repository root, for code and tests reading files kept there (assets/, README.md, packaging/); mutants.toml
crates/
  app/avalio-lite/  Cargo.toml, build.rs (embeds the icon), and:
    src/app/        `lifecycle.rs` is the process around the window (logging, `--version`, start and clean shutdown); `instance.rs` handles a second start (D20); `screens.rs` answers what one feature asks of another; `settings.rs`, `setup.rs`; where the window opens is `placement.rs`, with the sizes and fitting maths in `placement/fit.rs`, the screen query in `placement/work_area.rs` and what is kept for the next start in `placement/remember.rs`
    examples/       demo_data: builds a sample database; app_driver/: runs the app for the desktop tests (main, startup, commands, releases, state); render_logo: the icon files; replace_self: a program that replaces its own file, for the update tests
    tests/          what needs the whole app or its exe
      ui/           the window's tests, headless: `main.rs` and one module per feature
      update/       a program replacing its own file, the helper with administrator rights
      common/       fixtures shared by the tests and the app driver: the window opened on scratch data, fake dialogs, controls, Win32
      golden/       samples of the settings, the database in every version, and the Excel export
      desktop/      desktop tests: `main.rs` and one module per feature, `fixtures.rs` and `screens.rs` shared; `baselines/` holds the reviewed images, which are also the README's screenshots
      desktop_real/ real-input tests (the real mouse and keyboard): `main.rs`, one module per area, `real_input` (the guarded `SendInput`, the clipboard keeper, the window's frame)
      desktop_support/  desktop-test harness: `App` (the driver client, `app.rs`, with its setup, input, locate, capture and page moves in sibling files), the Win32 window (`window.rs`), pixels, theme colours, the built binaries, and the real app's own dialogs (`real_app.rs`)
  model/            the rules, one crate per domain (`avalio-lite-<name>`)
    gradebook       classes, evaluations, pupils, columns, cells (SQL) and grade calculation (compute.rs); `columns/` holds the settings each kind takes, the kinds' defaults and storage, the order (`settings.rs`, `kinds.rs`, `order.rs`), and the rule that a group and its parts move as one block (`blocks.rs`, D14); `model/names.rs` the name rules; `year.rs` the Final tab's year; `pictures.rs` makes, stores and reads pupils' pictures (D13)
    pupil-view      what one pupil is shown of a class: their grades, never the notes (D12)
    spreadsheet     Excel export (writing, safe names, the columns tab in `export/settings.rs`, texts cut to a cell's limit in `export/cuts.rs`) and import (cell text in `import/cell.rs`, read, plan, apply)
    backup          .avalio backup files: export, open and check, add classes
    lock            PIN rules and guess limiting
    licence         the licence check through Clavren (clavren-client): server, product, trusted token keys, and what each answer means
    shortcuts       keyboard shortcuts: the actions, their keys and the rules for config.toml
    signature       the release keys and signatures: minisign's format in `minisign.rs`, the two hashes in `hashes.rs`, the 0.10.0 format in `bridge.rs`
    update          the updater, one module per concern: which build this is and the asset names (target.rs), the forges' answers (release.rs), GitHub and GitLab and the one HTTP client (source.rs), the check and its schedule (check.rs), the verified download (download.rs), replacing and relaunching the program (install.rs, elevated.rs), the uninstall entry (registration.rs, windows.rs)
    state           the app's core: settings, the open database and its PIN (the file swap of a PIN change in `protection/swap.rs`), data moves, backups
  ui/               the window (packages `avalio-lite-ui-<name>`)
    shared          the only crate that compiles Slint. `ui/`: the Slint files with their own light and dark theme (theme.slint); `components/` the shared widgets, one file per family (buttons, fields, menu, navigation, icons, surfaces, focus); one folder per page (`sheet/`, `settings/`, `lock/`, `licence/`, `column-panel/`, `pupil-view/`) holding the page and its parts, with the folding sidebar in sidebar.slint and the update bar across the window's top in update-bar.slint; the sheet's column headers in column-header.slint, with a group's merged band in group-band.slint and the press-or-drag both share in header-touch.slint; gradebook.slint holds the sheet's data and actions, shortcuts.slint the keyboard shortcuts, backup.slint the Backup card's actions. `lang/`: the translations of their strings, bundled into the exe
    texts           the texts built in Rust, by topic (`messages/` for the enums, one folder per language for the texts, with one file per topic and the errors in `errors.rs`); `Wording` gives the model's ports their words
    workspace       callback wrappers, shared handles, dialogs, status and error line, theme, language, the worker that runs work off the UI thread (D7), what features read of the open sheet (`sheet.rs`), whether anything has the keyboard (`keyboard.rs`), and the pictures (`avatars.rs`, which keeps each decoded picture by the hash of its bytes and its size, so a changed one is never stale; all are dropped when the database is locked or another opens, or past 64 MB)
    gradebook       the classes, the sheet, the Final tab and the column and pupil panels
    update          the update bar and the Updates card: the state (`updater.rs`), the callbacks (`wiring.rs`), the timers and checks (`schedule.rs`), the download and install (`installing.rs`), the old all-users copy (`old_copy.rs`) and what is shown (`view.rs`). **Skip this version** works on the first-run screen too, where there are no settings to save it in: the state keeps it in memory (`pending_skip`) and it goes into the settings the first database chosen writes
    about, backup, licence, lock, pupil-view, shortcuts, spreadsheet   the other features; `shortcuts/src/key_events.rs` reads key events, `pupil-view/src/pages.rs` fills the pupil view's pages
  platform/         plumbing every feature uses (`avalio-lite-<name>`)
    error           AppError, the error type every crate shares
    storage         safe cross-drive file moves and the path helpers the others share; `instance.rs`, which keeps two copies of the app off the same settings; `personal.rs`, the guard against personal data on screen
    config          config.toml: data locations and view preferences (`preferences.rs`), read and written by `store.rs`, its folders in `place.rs`, the 0.10.0 settings move in `legacy.rs`; the interface languages it names (`language.rs`); the app's name; the debug builds' overrides
    db              SQLite connection, copy/verify, schema migrations (src/migrations.rs runs the numbered SQL files in migrations/, embedded in the exe)
    logging         file logger whose folder can change at runtime
    windows         every Win32 call, each a small function named after what it does: registry values, running as administrator, opening with the default program, the terminal, the screens' work areas, keeping the window hidden until its first paint (`cloak.rs`, `first_paint.rs`), bringing another process's window forward (`foreground.rs`)
  tools/            avalio-lite-sign (signs and checks release files) and avalio-lite-asset-name (prints an asset's name for the scripts and the release workflow)
assets/         logo (SVG source, generated .ico/.png; regenerate with cargo run --example render_logo -- <preview folder>); breren-logo.svg, Breren's original mark for the README footer, copied unchanged (it switches colours for light and dark by itself); badges/, the README's fixed badges; screenshots/, the README's screenshots: each SVG holds a screen's light and dark baseline and shows the one for the reader's mode (GitLab strips `<picture>`), written by `tests/readme.rs`
packaging/      windows/: the Inno Setup script (avalio-lite.iss), build-installer.ps1, test-installer.ps1, and the upgrade test with what it needs (test-upgrades.ps1, build-old-updater.ps1)
scripts/        ci.sh (the checks CI and the PC run before a push), release-check (tests before tagging), release (after CI), release-common (shared helpers), coverage gate, Perl setup
.github/        workflows/: ci.yml (the checks, on pull requests), release.yml (the release build, on a tag), real-input.yml and upgrades.yml (tests started by hand)
```

## Translations and schema changes

A new language is one folder `crates/ui/texts/src/<language>/` (copy a language's files, `labels.rs` included), its `crates/ui/shared/lang/<code>/LC_MESSAGES/avalio-lite-ui-shared.po` (Slint looks for the name of the crate that compiles the window), a variant of `Language` in `crates/platform/avalio-lite-config/src/language.rs` (its serde name, its arm in `code` and its place in `LANGUAGES`), one arm in `profile` (`crates/ui/texts/src/lib.rs`) and its `Profile` in `words.rs` beside it (own name, decimal separator, date format, flag). Any text added to the UI with `@tr("…")` needs an entry in every one of those `.po` files, and any text built in Rust needs a translation in every `crates/ui/texts/src/<language>/<topic>.rs`, where the topic is the one whose enum in `crates/ui/texts/src/messages/<topic>.rs` holds the text (`sheet`, `data`, `spreadsheet`, `shortcuts`, `licence`, `update`, `app`). Error texts are in `crates/ui/texts/src/<language>/errors.rs`: `error` for `AppError`, `shortcut_error` for the shortcuts' own `ShortcutChangeError`. `crates/ui/texts/tests/it/` (its `main.rs` and one module per topic in the same folder) fails until both are complete. The golden copies `crates/ui/texts/tests/it/golden/messages-<code>.txt` hold every message and error in each language: after a deliberate change of wording, run `AVALIO_UPDATE_GOLDEN=1 cargo test -p avalio-lite-ui-texts` and review the diff.

Schema changes go in a new `crates/platform/avalio-lite-db/migrations/NNN_*.sql` file, added to the list in that crate's `src/migrations.rs`. Shipped migrations are never edited. Migrations run with foreign keys off (a table rebuild would otherwise cascade-delete the rows pointing at it), all that a file needs in one transaction, which is committed only once `PRAGMA foreign_key_check` finds no dangling reference, so a failure leaves the file as it was; the runner turns foreign keys back on afterwards, also when a migration fails. Before rewriting the golden samples for a new migration, copy `tests/golden/db-current.db` to `db-v<previous version>.db` and add an upgrade test for that sample in `tests/golden/`, so files users already have stay covered.

## Releases

CI builds every release on a Windows runner and makes a draft. The maintainer signs the exes on their own machine, from the tagged checkout, and publishes. The signing key never goes to CI or a forge, and is never written to disk unencrypted.

### Assets

Each release has these files on GitHub and GitLab. The names come only from `avalio-lite-asset-name` (`cargo run --release -p avalio-lite-asset-name -- windows-x86_64 portable|setup [--bridge]`), and CI, `release.ps1` and the docs follow it.

| File | What it is |
|---|---|
| `avalio-lite-<version>-windows-x86_64-portable.exe` | The app in one file, for Windows 64-bit. It runs from any folder. |
| `avalio-lite-<version>-windows-x86_64-setup.exe` | The installer, for all users by default or only for the current one: a Start-menu entry, an optional desktop icon, an uninstaller. |
| `avalio-lite-<version>-portable.exe` | The bridge: a byte-identical copy of the portable file under the name the 0.6.0 to 0.10.0 updaters look for. Kept until 2027-05-15. |
| `avalio-lite-<version>-setup.exe` | The bridge: the setup under the name the same updaters look for. It is a build of its own (`build-installer.ps1 -Bridge`): told nothing, it installs for one user, as those updaters expect. Kept until 2027-05-15. |

Next to each exe is `<file>.b3`, one line with the BLAKE3 hash, two spaces and the file name, and its signature: `<file>.minisig` (minisign's format, which the app checks before and after it downloads an update) for the two new names, and `<file>.sig` (the 0.10.0 format) for the two bridge names. That is twelve files: four exes, four `.b3`, two `.minisig` and two `.sig`. CI makes the exes and the `.b3` files, and the maintainer's script adds the signatures. Anyone can check a file by hand with `minisign -Vm <file> -P <key>`, using a key from the README.

- **Runner:** `windows-latest`. **Target:** `windows-x86_64`. CI builds with `AVALIO_LITE_RELEASE_TARGET=windows-x86_64`; a build without that variable is "from source" and never updates itself.
- **Bridge:** the 0.6.0 to 0.10.0 updaters need the bridge names and the old signature format, and `avalio-lite-sign` writes that format for them. After 2027-05-15, remove the bridge steps from `.github/workflows/release.yml` and `scripts/release.ps1`, and the bridge `[Run]` entry from `packaging/windows/avalio-lite.iss`.

### Installer and its test

```powershell
.\packaging\windows\build-installer.ps1 [-Binary target\release\avalio-lite.exe] [-OutputDirectory dist]
.\packaging\windows\test-installer.ps1 -Installer dist\<setup file> [-BuildDirectory target]
```

`build-installer.ps1` builds the setup with Inno Setup 6 (`packaging/windows/avalio-lite.iss`). The setup installs for all users by default, into `C:\Program Files\avalio-lite`, with administrator rights; it also offers *only for me* (`%LOCALAPPDATA%\Programs\avalio-lite`, without them). It speaks the app's languages Inno Setup has a translation for; `Galician.isl` is Inno Setup's unofficial Galician translation, modified. An upgrade keeps the mode and folder of the install it finds (`UsePreviousPrivileges`, which Inno only applies while `PrivilegesRequiredOverridesAllowed` allows `dialog`: without it, 0.11.0 to 0.13.0 left an all-users install behind and added a per-user one; such a per-user copy offers to remove the old one at start, `crates/ui/update/src/old_copy.rs`). An in-app update of an all-users copy runs the program again with administrator rights (`crates/model/avalio-lite-update/src/elevated.rs`, `--replace-installed`), which takes only the download's path: it checks the `.minisig` beside it with the built-in keys, requires a newer version, replaces only its own exe and updates the `HKLM` uninstall entry. It closes a running copy before it replaces it. Windows' installed apps and the Start menu list it as **avalio lite** (`DISPLAY_NAME` in `crates/platform/avalio-lite-config/src/lib.rs`; a test ties the installer's `AppName` and `UninstallDisplayName` to it); the install folder and the exe keep the program name `avalio-lite`. An upgrade removes the `avalio-lite` shortcuts earlier setups made (`[InstallDelete]`). Uninstalling keeps the database, logs and settings.

`test-installer.ps1` tests the setup silently, in a scratch folder under the build directory. It installs, checks the install (the uninstall record's name and version, the two shortcuts, `avalio-lite.exe --version`), installs again over itself, checks that uninstalling is refused while the program is open, uninstalls, and checks that nothing is left. It does this in both modes, except the refusal while open, which it checks only for `/CURRENTUSER`: a silent first install with no mode goes to Program Files and `HKLM`, and is left out with a warning without administrator rights; `/CURRENTUSER` goes to the scratch folder and `HKCU`. It refuses to run while a real avalio-lite installation exists on the machine, because the test uses the same uninstall record and shortcuts. CI runs it on every release build, and `upgrades.yml` runs it before there is a tag. Run it locally only on a machine without a real installation.

```powershell
.\scripts\release-check.ps1 -Upgrades
gh workflow run upgrades.yml -R Ran-n/avalio-lite -f new=0.17.0 [-f last=0.16.1] [-f modes=all-users] [-f paths=installer]
```

`test-upgrades.ps1` checks that an upgrade leaves one working copy. It covers 24 cases: a per-user install, an all-users install, a portable copy and a per-user install beside an all-users one, each at 0.6.0 (the oldest release with an updater, which the bridge still updates), at 0.9.1 and at the last release, upgraded by the new setup run as the 0.9 updater runs it, and by the old version's own updater (the test clicks its button). After each one it checks the copies and their versions, the uninstall record, every shortcut, and that the new version opens the old database. A setup can't upgrade a portable copy, so there the portable copy must stay as it was, beside one new install, for all users; an installed copy keeps its mode and has one uninstall record; and of two copies only the one that updates changes. Old releases fail it for bugs fixed since: 0.13.0 (`new=0.13.0`) puts a second copy beside an all-users one (fixed in 0.13.1), and a version up to 0.15.0 leaves the all-users uninstall record at the old number when the in-app updater ran as administrator, as it does on those machines (fixed in 0.16.0).

It deletes the app's settings and data, so it refuses to run anywhere but on a throwaway machine. `.github/workflows/upgrades.yml` runs it on GitHub's Windows machines, which are new for each run and have administrator rights; Windows Sandbox would need a Windows feature turned on and a restart. The new files are signed with a key made for the run. The old versions trust it because `build-old-updater.ps1` builds them from their tags for the test. Without inputs the workflow builds the checkout, whose version must be newer than the last release; `new` takes a published release instead.

### Signing keys

- **The signing key** signs every release. It lives in `~/.release-keys/avalio-lite-release-signing.key.gpg`, encrypted to the maintainer's GPG key (the fingerprint on the `GPG` line of `CONTRIBUTORS`), so `scripts/release.ps1` signs without asking for anything: `gpg --batch -q --pinentry-mode error -d <file> | avalio-lite-sign sign - <assets>`. A copy is in the maintainer's KeePass (`avalio-lite release key`), as its recovery copy. Another maintainer without the `.gpg` file pipes the key from their password manager instead: `keepassxc-cli show -s -a Password <db> "<entry>" | avalio-lite-sign sign - <assets>`. Never decrypt the key to disk, and never delete the `.gpg` file.
- **The backup key** is a second key, not a copy of the first. Its secret exists only in the maintainer's KeePass, in a database kept apart from the signing key's, and is used only if the signing key is lost or stolen. No file of it stays on any computer.
- The app trusts the keys in `BUILT_IN_KEYS` (`crates/model/avalio-lite-signature/src/lib.rs`), in hex. The first entry is the signing key, which the 0.6.0 to 0.10.0 copies trust too, so it stays first. The second is the backup key's public half. A test checks both are real, distinct keys, and another that the README lists them as `avalio-lite-sign keys` prints them.
- A plain key file, such as one `keygen` just wrote, is wiped with `shred -u -z -n 3 <file>` (Git Bash) once it is safely stored, never with `rm`, `del` or the Recycle Bin.
- `avalio-lite-sign public -` prints a key's public half, in hex (what `BUILT_IN_KEYS` holds) and then in minisign's form; `avalio-lite-sign keys` prints the two built-in keys in minisign's form, signing key first, as the README publishes them (a test keeps the two equal). `avalio-lite-sign keygen <file>` makes a new key and never overwrites a file. `avalio-lite-sign sign - <assets>` signs (the key on standard input): a `.minisig` for each new name, the old `.sig` for each bridge name, and nothing unless every file can be signed. `verify <assets>` checks each in its own format.

If the release key is lost or stolen:

1. Sign the next release with the backup key.
2. In that release, replace `BUILT_IN_KEYS` with the backup key and a newly generated key, and store the new key's backup in a separate database.
3. Ship that release at once.

Copies that don't trust the backup key can't check that release, so their users install it by hand once.

### Steps

1. Run `.\scripts\release-check.ps1` on the commit to release. It runs the default suite under the line and branch coverage gates, then the desktop tests, which open the real window, and last the real-input tests, which take over the mouse and keyboard for a few minutes (the script says when they start: leave the computer alone then). The UI tests under coverage alone take 15–20 minutes on the maintainer's machine, and the desktop tests about 45. Run the steps one after another, not at once: in parallel they need more than 16 GB of free memory, and runs were killed for low memory. `$env:CARGO_BUILD_JOBS = "2"` keeps each build's memory down too.
2. Bump the version in the root `Cargo.toml` (`[workspace.package]`; the level comes from the changes), move the `[Unreleased]` notes in `CHANGELOG.md` under `## [X.Y.Z] - date`, and commit. Tag the commit `vX.Y.Z`, and push the commit and the tag to `github` and `gitlab`.
3. CI (`.github/workflows/release.yml`) checks that the tag is the version in `Cargo.toml`, builds the exe and the setup, tests the setup, makes the bridge files, writes and checks the `.b3` files, attests the build of every file, and creates a **draft** GitHub release with the eight files and the version's CHANGELOG section as its notes. Look over the draft on GitHub. If a job fails with "The hosted runner lost communication with the server" (as the 0.15.0 build did during the setup test), nothing in the code is wrong: run the failed jobs again with `gh run rerun <run id> -R Ran-n/avalio-lite --failed`.
   Before signing (step 4), take the first look at the draft's files: download them (`gh release download vX.Y.Z`), check that each exe shows the app's icon, and launch the portable copy cold with an empty config folder (`AVALIO_LITE_CONFIG_DIR`), a dark one and a light one, capturing the window with `PrintWindow` every ~40 ms with its `DWMWA_CLOAKED` state. No frame shown while not cloaked may be white or from the wrong look. Capture only the app's own window: winit also makes a visible 16 × 16 "Winit Thread Event Target" window, which captures black.
4. Run `.\scripts\release.ps1` in the tagged checkout. It downloads the draft's files and checks the `.b3` files and the build attestations of the four exes. Then it signs the four exes with the signing key, which gpg decrypts from `~/.release-keys` straight into `avalio-lite-sign` (nothing is asked for), verifies the signatures, uploads the two `.minisig` and two `.sig` files to the draft, creates the GitLab release with all twelve files, publishes the GitHub draft last, and checks that each forge lists every file at its size. `-DryRun` runs the read-only steps and prints the rest without doing it.

The script needs `gh` and `glab`, both signed in; `b3sum` 1.8.5 (`cargo install b3sum --version 1.8.5 --locked`); `gpg` holding the maintainer's GPG key with no passphrase prompt; and Git Bash (the decrypt runs in a Git Bash pipe). It stops at the first failed check, and signs nothing that failed one. It doesn't roll back: if a step fails after a forge was changed, delete that forge's release by hand before running the script again.
