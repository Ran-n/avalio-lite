<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:26:46.388247
+ Revised: 	2026/12/10 09:11:23.932692
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **7** | **0** |

Next item number: 80

## Index

- [70. Test every install mode upgrading from old releases in a Windows sandbox](#70-test-every-install-mode-upgrading-from-old-releases-in-a-windows-sandbox)
- [73. Finish replacing chrono: move Clavren to jiff, then drop chrono](#73-finish-replacing-chrono-move-clavren-to-jiff-then-drop-chrono)
- [74. Record the 1280×800 baselines at 150 %](#74-record-the-1280800-baselines-at-150-)
- [76. Move the platform layer into its own crates](#76-move-the-platform-layer-into-its-own-crates)
- [77. Move the model layer into its own crates](#77-move-the-model-layer-into-its-own-crates)
- [78. Split the UI layer: one Slint crate, a texts crate, a window kit and Rust-only feature crates](#78-split-the-ui-layer-one-slint-crate-a-texts-crate-a-window-kit-and-rust-only-feature-crates)
- [79. Move the release tools into tools crates and check the layers from cargo metadata](#79-move-the-release-tools-into-tools-crates-and-check-the-layers-from-cargo-metadata)

## Adding an item

- Write for someone who has never seen the conversation: what happens today,
  what should happen instead, and why each non-obvious decision was made.
- Be concrete: real file paths, names, sizes, colours, keys. No open "maybe";
  if the implementer must choose, say how to choose and how to check.
- Use the template below. Implementation is a numbered list of steps in the
  order to do them; Done when is a checklist.
- Number it with "Next item number" above, then increase that number.
- File order is priority: the first item is the next one to do.
- Numbers ascend in file order. Deleting leaves a gap; when adding at the top
  or moving an item breaks the order, renumber every item in file order (from
  the lowest number in use) and update every reference to them.
- Keep the Index in file order: one `- [<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled, moved or deleted.
- Keep the count table above the Index equal to the items here and in
  `BACKLOG.md`, in both files; update it whenever an item is added, deleted,
  promoted or parked.
- Screenshots go in `docs/todo/<n>-<slug>.png`, linked from the item.
- Split anything bigger than one sitting into items that ship alone.

## Implementing an item

1. Read the whole item and every file it names; check `git status` first.
2. If the code has drifted from the item, adapt and note it; if the item
   contradicts a newer decision, ask before building.
3. Do the Implementation steps in order.
4. Write the listed tests, plus any others the change needs.
5. Lint, format, update file headers and run the full test suite until clean.
6. For visible changes, run the app and check it in the states the item names.
7. Update the listed docs; write the changelog line when committing.
8. Tick every Done when line, with evidence.
9. Delete the item, its Index line and its screenshots; add follow-up work as
   new items (here if it's planned, in `BACKLOG.md` if not).

## Template

```markdown
## <n>. <short imperative title>

**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Behaviour
- One bullet per case, edge cases included.

### Out of scope
- What this item deliberately doesn't change.

### Implementation
1. `<path>`: what changes and why.

### Tests
- `<test file>`: each case and what it proves.

### Docs
- `<doc file>`: what to change. Changelog: "<line>".

### Done when
- [ ] Checkable result.
```

---

## 70. Test every install mode upgrading from old releases in a Windows sandbox

**Why:** 0.11.0 to 0.13.0 couldn't upgrade an install made *for all users* (Inno ignored
`UsePreviousPrivileges` because `PrivilegesRequiredOverridesAllowed` was `commandline`, not `dialog`). The 0.9
updater ran the 0.11 installer silently, which added a second, per-user copy and left 0.9 in
`C:\Program Files\avalio-lite` with its shortcuts. A user then opened 0.9 from its desktop icon: it asked where
to keep the data (0.11 had moved the settings) and couldn't open the newer database. No test installs an old
release, or installs for all users, so nothing caught it.
**Goal:** a script that proves, for every install mode and for old releases, that an upgrade leaves exactly one
copy at the new version, in place, that every old shortcut opens.

### Behaviour
- `packaging/windows/test-upgrades.ps1 -Installer <new setup.exe>` runs inside **Windows Sandbox** (a fresh,
  disposable Windows with administrator rights; never on the developer's own machine, where the installer
  tests already refuse to run beside a real install).
- Cases, each from a clean sandbox: modes **per-user installer**, **all-users installer** (`/ALLUSERS`) and
  **portable**; old versions **0.9.1** (the oldest bridged release) and **the last release**; upgrade paths
  **the new installer run as the 0.9 updater runs it** (`/SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS
  /RELAUNCH=1`) and **the old version's own in-app updater** against a local release server serving the new
  build (debug overrides `AVALIO_LITE_UPDATE_SOURCES`, `AVALIO_LITE_UPDATE_KEY` need a debug build of the old
  version: build it from its tag).
- After each: one `avalio-lite.exe` at the new version (`--version`) in the original folder; one uninstall
  record (`HKCU` or `HKLM`, as before); every `.lnk` the old version made (per-user and all-users Start menu and
  Desktop) is gone or points at that exe; the old settings still reach the database.

### Out of scope
- macOS and Linux: there is no installer there yet.

### Implementation
1. Write `packaging/windows/upgrades.wsb` (a Windows Sandbox config) that maps a read-only folder with the old
   setups, the new setup and the script, and runs the script at logon, writing results to a mapped output folder.
2. Write `test-upgrades.ps1`: for each case, install the old version, run the upgrade, check the four results
   above, write one line per check, and exit non-zero on any failure.
3. For the in-app updater path, start the local release server the update tests use
   (`tests/update/support.rs` has its routes) from a small `examples/` program, sign the new build with a test key.
4. Add the run to `scripts/release-check.ps1` behind a `-Upgrades` switch, and document it in
   `docs/development.md` (Windows Sandbox must be turned on in Windows features).

### Tests
- The script itself is the test; `tests/release_scripts.rs` parses it in PowerShell 5.1 as it does the others.

### Docs
- `docs/development.md`: the release gate gains the upgrade matrix. Changelog: none.

### Done when
- [ ] All 12 cases pass on 0.13.1's installer, and the all-users case fails on 0.13.0's (proving the test sees the bug).
- [ ] `release-check.ps1 -Upgrades` runs it.

## 73. Finish replacing chrono: move Clavren to jiff, then drop chrono

**Why:** `cargo audit` reports RUSTSEC-2026-0543: chrono is unmaintained, every version, with no fix coming. The
advisory recommends `jiff` or `time`. On 2026-12-09 the app's own code moved to `jiff` 1.1 (dates, log
timestamps, backup names, the settings' last check, the update schedule). chrono is left only because
`clavren-client` and `clavren-protocol` (the Clavren repo, tag `v0.2.0`) still hand out `chrono::DateTime<Utc>`:
`Outcome::Licensed { licence_expires_at, offline_until }`, `Outcome::Expired { at }`, `ManualClock`, and the fake
server's tokens. So the warning stays until Clavren changes.
**Goal:** `cargo audit` lists no chrono advisory, and `cargo tree -i chrono` is empty.

**Wait for:** the Clavren repo had about 400 uncommitted files (purchases, payments, a new admin UI; last touched
2026-11-23) that touch the same files. Do step 1 only once that work is committed, and only when the user asks for
that repo. The user chose this order on 2026-12-09.

### Behaviour
- Nothing a user sees changes: the same licence days, the same Settings card, the same licence file contents.

### Implementation
1. In the Clavren repo, replace chrono with `jiff` in `clavren-protocol` and `clavren-client`, keeping the wire
   format (RFC 3339 strings) unchanged, and release a new tag. The server may keep chrono for `sqlx` until a later
   step there.
2. Here, move `clavren-client` and `clavren-protocol` in `Cargo.toml` to that tag (they were at `v0.2.0`; read
   Clavren's CHANGELOG from 0.2.0 to the new tag for API changes the licence code must follow).
3. Delete `timestamp_of` in `src/licence.rs` (the one chrono-to-jiff turn) and use the client's jiff times directly.
4. In the tests, replace the chrono helpers in `tests/common/licence.rs` (`jiff_time`, `jiff_date`,
   `chrono_local_day`) and every `chrono::` in `tests/` and `examples/` with jiff. Keep an independent oracle for
   the local day: compute it with `jiff::tz::TimeZone::try_system()` in the test, not through the app's code.
5. Delete the test `only_the_licence_module_names_chrono` in `tests/architecture.rs`, or turn it into "nothing
   names chrono".
6. Remove chrono from `Cargo.toml` (and its comment); check `cargo tree -i chrono` finds nothing.

### Tests
- `cargo test` passes, the golden tests (`cargo test --test golden`) unchanged.
- The licence tests (`tests/licence.rs`, `tests/ui/licence_*.rs`) pass with jiff times from the client.

### Docs
- `THIRD-PARTY-LICENSES.md` regenerated (`AVALIO_UPDATE_GOLDEN=1 cargo test --test third_party`). Changelog:
  none (no visible change).

### Done when
- [ ] `cargo audit` shows no RUSTSEC-2026-0543, and `cargo tree -i chrono` is empty.
- [ ] The full test suite and the golden files pass unchanged.

---

## 74. Record the 1280×800 baselines at 150 %

**Why:** the 150 % recording on 2026-12-08 drew every 1280×800 shot with its bottom cut off: the window
(1920×1200) was left where the app centred it, past the screen's bottom edge, which Windows leaves undrawn. The
driver's `size` command (`examples/app_driver/commands.rs`) now moves the window to the work area's top left, but
the re-recording was stopped for low memory, so the 68 tracked `*-1280x800@150.png` baselines are the old ones and
24 new ones are missing. Until then the release check fails at 150 %.
**Goal:** every `*@150.png` baseline is a full, reviewed shot and the suite passes at 150 %.

### Implementation
1. Check memory first (no `taskkill.exe` flood, several GB free), then, from PowerShell after
   `. .\scripts\use-perl.ps1`: `$env:CARGO_BUILD_JOBS = "2"; $env:AVALIO_TEST_SCALE = "1.5";
   $env:AVALIO_UPDATE_BASELINES = "1"; cargo test --test desktop -- --ignored --test-threads=1` (about 70 minutes).
2. `git status` should list only `*-1280x800@150.png` files; any other changed baseline means a flaky test: look
   at it before going on.
3. Look at every new or changed shot: the window fills the image to the bottom edge, nothing cut off.
4. Run the suite again at 1.5 without `AVALIO_UPDATE_BASELINES`.

### Tests
- The desktop suite at `AVALIO_TEST_SCALE=1.5` passes 102 of 102 (the placement test skips itself under a forced
  scale).

### Docs
- None; `docs/development.md` already describes the forced scale.

### Done when
- [ ] No `*@150.png` baseline has a blank band at the bottom.
- [ ] The suite passes at 100 %, 1.25 and 1.5.

## 76. Move the platform layer into its own crates

**Why:** D15 puts operating-system access and shared basics in `crates/platform/`. The repository is already a
Cargo workspace whose one crate is the app, `crates/app/avalio-lite/` (`src/` and `tests/` below are in it); files kept
at the root are read through `env!("AVALIO_LITE_REPO")` (`.cargo/config.toml`).
**Goal:** `crates/platform/avalio-lite-{error,config,db,logging,storage,windows}` exist, and the build refuses any of
them using the model or the UI.

### Behaviour
- `avalio-lite-error`: `src/error.rs` (`AppError`, `Result`). It loses the variants `InvalidShortcuts` and
  `Shortcut`, which name the shortcut model's types (a platform crate can't use a model crate). Where they were
  built (`state/preferences.rs:26`, `shortcuts/ui.rs:48` and `:144`), the code returns a new
  `ShortcutChangeError { Shortcut(ShortcutError), Invalid(Vec<ShortcutProblem>), App(AppError) }`, kept in the
  shortcuts code until item 77 moves it; `gradebook/ui/saved.rs:78` matches on the new type; the error texts in every
  language (`src/i18n/*/errors/shortcut_errors.rs`) take it in place of `AppError`.
- `avalio-lite-config`: `src/platform/config*`, plus `i18n::Language`, which moves here because the saved settings
  name it (`platform/config/preferences.rs:13`); `src/i18n.rs` re-exports it as `pub use avalio_lite_config::Language`.
- `avalio-lite-db`: `src/platform/db*` and `migrations/` (its `include_str!` paths change).
- `avalio-lite-logging`, `avalio-lite-storage`: their files. `src/platform/personal.rs` (the desktop tests'
  guard) goes in `avalio-lite-storage` behind a `test-support` feature, since only tests use it; check with
  `grep -rn personal` first and put it where its callers are if that's wrong.
- `avalio-lite-windows`: every `windows_sys` call: `update/windows.rs` (uninstall entries) whole,
  `app/placement/work_area.rs` whole, and the raw calls inside `update/elevated.rs`, `update/install.rs`,
  `update/ui/old_copy.rs`, `update/ui/schedule.rs`, `app/lifecycle.rs` and `window/dialogs.rs` as small
  functions named after what they do. The rules (when to run elevated, which copy to remove) stay in place.
- Every platform crate depends only on `avalio-lite-error` and outside crates.

### Out of scope
- The model, UI and tools layers (items 77 to 79).

### Implementation
1. Create each crate (`Cargo.toml` with workspace keys, `src/lib.rs`), one at a time, starting with
   `avalio-lite-error`, and move its files with `git mv`.
2. Make the two wrong-way uses point the right way (the shortcut errors, `Language`) as described above.
3. In the app crate, replace `crate::platform::x` and `crate::error` with the new crate names (grep callers in
   `src/` and `tests/`); no re-export at the old paths, so nothing can reach them the old way.
4. Log targets change (`avalio_lite::platform::db` becomes `avalio_lite_db`): update the logging filter in
   `platform/logging.rs` and any test that checks a target.
5. Each crate's tests move into `crates/platform/<crate>/tests/it/main.rs` (one binary per crate, `autotests = false`
   plus one `[[test]]`): `tests/config.rs`, `tests/db/`, `tests/logging.rs`, `tests/storage.rs`,
   `tests/encryption.rs`, `tests/personal.rs`, `tests/error_logging.rs` as fits their subject. Shared helpers they
   need from `tests/common/` go behind a `test-support` feature of the crate they stand in for.
6. `.cargo/mutants.toml`: the new crates are mutation-tested (logic); `crates/platform/avalio-lite-windows` is
   excluded like the UI, since only the desktop tests reach it.
7. `metadata -c` on new files, `-m` on edited ones, `-v` on moved ones.

### Tests
- The moved tests pass unchanged except for paths. New: `shortcut_change_error_texts_every_language` in the i18n
  tests (every language has a text for each `ShortcutChangeError` case).
- `tests/architecture.rs` keeps passing (update the file classes it reads to the new paths).
- Full suite, clippy, release check.

### Docs
- `docs/design-decisions.md` D3: status `Superseded by D15`. `docs/development.md`: source map.
- Changelog: "Changed: the platform layer is now its own crates (D15)."

### Done when
- [ ] `cargo tree -p avalio-lite-db` (and each platform crate) shows no `avalio-lite-*` crate but `avalio-lite-error`.
- [ ] Full suite, clippy and release check pass.

---

## 77. Move the model layer into its own crates

**Why:** D15 puts the data and rules in `crates/model/`, one crate per domain, so the build stops them from
using Slint or the UI. After item 76.
**Goal:** `crates/model/avalio-lite-{backup,gradebook,licence,lock,pupil-view,shortcuts,signature,spreadsheet,state,update}`
exist; none depends on `slint` or any `avalio-lite-ui-*` crate.

### Behaviour
- Each crate takes the logic part of its folder: everything in `src/<feature>/` and `src/<feature>.rs` except
  the `ui` submodule, which stays in the app crate until item 78. `pupil_view` becomes `avalio-lite-pupil-view`.
- `avalio-lite-signature` is `src/update/signature/` alone, because the release tools (item 79) need it and
  nothing else of updating.
- `avalio-lite-state` is `src/state/` and depends on backup, lock, shortcuts, gradebook and the platform crates,
  as today.
- `ShortcutChangeError` (item 76) moves to `avalio-lite-shortcuts`.
- Core logic still doesn't use the translations: the ports such as `ColumnTitles` stay, now in the model crates.

### Out of scope
- The UI wiring (item 78) and the tools (item 79).

### Implementation
1. Create the crates bottom-up so each builds before the next: shortcuts, lock, signature, licence, gradebook,
   pupil-view, spreadsheet, backup, update, state. `git mv` the files; `pub` what the app crate's UI code uses.
2. Replace `crate::<feature>` with the crate name in the app crate (`src/`, `tests/`), no re-exports at old paths.
3. Logic that today calls a `pub(crate)` helper of a UI module (grep each crate's errors) gets the helper moved down
   into the model crate; never a dependency upward.
4. Move each domain's tests into its crate's `tests/it/main.rs`: `tests/gradebook/`, `tests/compute/`,
   `tests/spreadsheet/`, `tests/backup/`, `tests/update/`, `tests/state/`, `tests/lock.rs`, `tests/licence.rs`,
   `tests/shortcuts.rs`, `tests/pupil_view.rs`, `tests/duplicate.rs`, `tests/golden/` as fits.
   `tests/common/` helpers go behind each crate's `test-support` feature.
5. `.cargo/mutants.toml`: the excluded globs name `crates/app/**` and `crates/ui/**`; model crates are mutation-tested.
6. Log targets change; update any test that names one.
7. `metadata -c`/`-m`/`-v` as above.

### Tests
- The moved tests pass, only their paths changed. `cargo tree -p <each model crate> -e normal` shows no `slint` and
  no `avalio-lite-ui-*`.
- Full suite, clippy, release check; `cargo mutants --list` names the model crates.

### Docs
- `docs/design-decisions.md` D2: status `Superseded by D15`. `docs/development.md`: source map, mutation-testing paths.
- Changelog: "Changed: the gradebook, backup, update and other rules are now their own crates (D15)."

### Done when
- [ ] No model crate depends on Slint or a UI crate (`cargo tree` output above).
- [ ] Full suite, clippy, release check pass.

---

## 78. Split the UI layer: one Slint crate, a texts crate, a window kit and Rust-only feature crates

**Why:** D15: every `.slint` file compiles once, in `ui/shared`; each feature's wiring is a Rust-only crate the build
keeps apart from the others. After item 77.
**Goal:** `crates/ui/shared` (package `avalio-lite-ui-shared`), `crates/ui/texts` (`avalio-lite-ui-texts`),
`crates/ui/workspace` (`avalio-lite-ui-workspace`) and
`crates/ui/{about,backup,gradebook,licence,lock,pupil-view,shortcuts,spreadsheet,update}` (`avalio-lite-ui-<name>`)
exist, and the app looks and behaves exactly as before. Each folder is exactly `crates/ui/<name>`, so the
workspace's `members = ["crates/*/*"]` finds it.

### Behaviour
- `avalio-lite-ui-shared`: the only `build.rs` with `slint-build` (from the app crate's `build.rs`, minus the icon
  and the linker note, which stay with the exe); every `ui/**/*.slint`; and
  `pub mod ui { slint::include_modules!(); }`, so every UI crate uses the same generated `AppWindow`.
- `avalio-lite-ui-texts`: `src/i18n/` (the Rust-side texts, about 11,000 lines), with no Slint dependency, so it
  builds alongside `ui-shared` and a text fix doesn't rerun `slint-build` (the user's choice, for build speed).
  It depends on the model crates (it names column kinds, shortcut actions, update errors) and the platform crates.
- Translations: Slint's bundled domain is the compiling crate's name, so `lang/<code>/LC_MESSAGES/avalio-lite.po`
  becomes `crates/ui/shared/lang/<code>/LC_MESSAGES/avalio-lite-ui-shared.po` (rename each
  file and its header's `Project-Id-Version`); every language still shows translated after the move.
- `avalio-lite-ui-workspace`: `src/window/` (dialogs, language, theme, view, worker).
- Each feature crate: its `src/<feature>/ui.rs` and `ui/` folder; it depends on its model crate,
  `ui-workspace`, `ui-shared`, `ui-texts` and the platform crates, never on another feature crate. Where one feature's UI calls
  another's today (grep `crate::<other>::ui`), the call moves to the app crate (it wires features together), or
  the shared part moves to `ui-workspace`.
- `i-slint-backend-testing` is pinned exactly (`=1.18.1`, today's Slint) behind a `test-support` feature of
  `ui-shared`; the UI tests turn it on.

### Out of scope
- The release tools (item 79). Changing any `.slint` file's content.

### Implementation
1. Create `avalio-lite-ui-shared` with the `.slint` files, `lang/` and the build script; point the app crate's
   `crate::ui` users at it. Check with `cargo tree -p avalio-lite-ui-shared` that it depends on no model crate.
2. Create `avalio-lite-ui-texts` from `src/i18n/`; point the `crate::i18n` users at it.
3. Create `avalio-lite-ui-workspace` from `src/window/`.
4. Create the feature crates one at a time, smallest first (about, licence, lock, pupil-view, shortcuts, backup,
   spreadsheet, update, gradebook).
5. Move the UI tests: `tests/ui/` and `tests/i18n/` go to the crate they test (`tests/it/main.rs`), with the
   headless backend from `test-support`. The desktop tests (`tests/desktop*`, `tests/window_lifetime.rs`,
   `tests/placement.rs`) stay with the app crate: they run the exe.
6. Update the release-check and CI steps that name `lang/` or `ui/` paths, and the `.po` check in
   `scripts/` (grep `LC_MESSAGES`).
7. `metadata -c`/`-m`/`-v` as above.

### Tests
- All UI and desktop tests pass with no change to their assertions; the rendered baselines match pixel for pixel.
- New: `every_language_shows_translated_after_the_move` (start the headless window in each language and check one
  known label is not English), proving the renamed `.po` domain is found.
- `cargo tree -p avalio-lite-ui-gradebook` (each feature crate) shows no other `avalio-lite-ui-<feature>`.

### Docs
- `docs/design-decisions.md` D1: status `Superseded by D15`. `docs/development.md`: source map, where translations live.
- Changelog: "Changed: the window's wiring is split into one crate per feature (D15)."

### Done when
- [ ] Every UI crate builds alone (`cargo build -p <crate>`); no feature crate depends on another.
- [ ] Full suite, desktop tests, clippy and release check pass; baselines unchanged.

---

## 79. Move the release tools into tools crates and check the layers from cargo metadata

**Why:** D15: the release tools in `src/bin/` become `crates/tools/`, and the layer rules are checked from the
crates' real dependencies instead of from `use` lines. The last of the D15 moves, after item 78.
**Goal:** `crates/tools/avalio-lite-{sign,asset-name}` build `avalio-lite-sign.exe` and `avalio-lite-asset-name.exe`
as today, and `tests/architecture.rs` checks every crate's dependencies against D15.

### Behaviour
- `avalio-lite-sign` depends on `avalio-lite-signature` (and what it uses today); `avalio-lite-asset-name` on
  `avalio-lite-update`. Neither depends on Slint or a UI crate.
- The exes keep their names, so `scripts/` and the release workflow call them unchanged; `cargo run -p avalio-lite-sign`
  replaces `cargo run --bin avalio-lite-sign`.
- The architecture test reads `cargo metadata --format-version 1 --no-deps` and fails, naming the crate pair, when a
  crate depends on one its layer may not use: `app` → all; `ui/<feature>` → `ui/workspace`, `ui/shared`, `ui/texts`,
  model, platform; `ui/workspace` → `ui/shared`, `ui/texts`, platform; `ui/shared` → platform; `ui/texts` → model, platform; model → model, platform;
  platform → `avalio-lite-error`; tools → model. It keeps the rule that core logic doesn't use the translations
  (no model crate depends on `avalio-lite-ui-texts`, which the first rule already covers) and drops the cycle and
  `use`-line checks, which Cargo now enforces.
- The app crate drops `default-run` (it has one binary left).

### Out of scope
- Any change to what the tools do.

### Implementation
1. `git mv src/bin/avalio-lite-sign.rs crates/tools/avalio-lite-sign/src/main.rs` (same for asset-name); `Cargo.toml`
   for each.
2. Update `scripts/*.ps1`, `.github/workflows/*.yml` and `docs/development.md` where they say `--bin`.
3. Rewrite `tests/architecture.rs` and `tests/architecture_support/` as described; delete the source-reading code.
4. Remove the app crate's `default-run`; `metadata -c`/`-m`/`-v` as above.

### Tests
- `architecture.rs`: `every_crate_depends_only_on_allowed_layers`, plus a case that feeds it a made-up metadata
  with `avalio-lite-gradebook` depending on `avalio-lite-ui-gradebook` and checks it is reported.
- `tests/release_scripts.rs` and the signing tests pass; full suite, clippy, release check.

### Docs
- `docs/design-decisions.md`: D4 `Superseded by D15`, D15 `Done`. `docs/development.md`: release tool commands.
- Changelog: "Changed: the release tools are their own crates, and the layer rules are checked from the crates' dependencies (D15)."

### Done when
- [ ] Both exes build with their old names, and the release check signs with them.
- [ ] The architecture test fails on the made-up wrong-way dependency and passes on the real tree.

---
