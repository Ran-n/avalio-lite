<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:26:46.388247
+ Revised: 	2026/12/24 12:10:52.620407
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **3** | **0** |

Next item number: 85

## Index

- [70. Test every install mode upgrading from old releases in a Windows sandbox](#70-test-every-install-mode-upgrading-from-old-releases-in-a-windows-sandbox)
- [73. Finish replacing chrono: move Clavren to jiff, then drop chrono](#73-finish-replacing-chrono-move-clavren-to-jiff-then-drop-chrono)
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
  platform → lower platform layers only (the test `platform_crates_use_only_the_layers_below` already checks that
  part, from the same metadata; fold it in); tools → model. It keeps the rule that core logic doesn't use the translations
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

