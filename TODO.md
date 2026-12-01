<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:26:46.388247
+ Revised: 	2026/12/01 18:33:15.808694
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **5** | **0** |

Next item number: 72

## Index

- [50. Keep the release signing key GPG-encrypted for unattended signing](#50-keep-the-release-signing-key-gpg-encrypted-for-unattended-signing)
- [60. Propose a Rust and Slint source skeleton for approval](#60-propose-a-rust-and-slint-source-skeleton-for-approval)
- [69. Record the group and add-pupil screenshots at 125 % and 150 %](#69-record-the-group-and-add-pupil-screenshots-at-125--and-150-)
- [70. Test every install mode upgrading from old releases in a Windows sandbox](#70-test-every-install-mode-upgrading-from-old-releases-in-a-windows-sandbox)
- [71. Stop the sheet scrolling sideways when a mark cell is clicked](#71-stop-the-sheet-scrolling-sideways-when-a-mark-cell-is-clicked)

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

## 50. Keep the release signing key GPG-encrypted for unattended signing

**Why:** `feedback_in_app_updater.md` (section 7, "Release key custody") says the signing key lives in
`~/.release-keys/<app>-release-signing.key.gpg`, encrypted to the user's GPG key, with a copy in KeePass. Claude
uses it for every release without asking the user for anything. The backup key lives only in KeePass. Today
`scripts/release.ps1:22,137-139,216-217` reads the key from KeePassXC (`keepassxc-cli show -s -a Password
<db> "avalio-lite release key"`), which asks the user for the database password on every release.
`~/.release-keys/` has no avalio lite file. `docs/development.md:161` and the project spec line 39 describe the
KeePassXC route. The user decided this is a gap: follow the global rule.

**Goal:** a release is signed unattended from
`~/.release-keys/avalio-lite-release-signing.key.gpg`. The backup's secret is only in KeePass, and the signing
key's KeePass copy stays as its recovery copy.

### Behaviour
- `release.ps1` decrypts the key into a pipe, never to disk:
  `gpg --batch -q --pinentry-mode error -d ~/.release-keys/avalio-lite-release-signing.key.gpg | avalio-lite-sign sign - <assets>`.
  It runs this pipe through Git Bash, because PowerShell 5.1 re-encodes native output and adds CRLF.
- If decrypting fails (the GPG key is missing or gained a passphrase), the script stops with that reason. It never
  falls back to a plain file or to KeePassXC.
- No plain copy of the signing key ever touches disk while the `.gpg` file is made.

### Out of scope
- The backup key and the signature format.
- Changing the keys themselves: `BUILT_IN_KEYS[0]` stays.

### Implementation
1. Make the `.gpg` file with the user at the keyboard, because KeePassXC asks for its password once. In Git Bash:
   `keepassxc-cli show -s -a Password <releases.kdbx> "avalio-lite release key" | gpg --batch -e -r AA4C66BE276AA0D8D95F003D11705FC643951387 -o ~/.release-keys/avalio-lite-release-signing.key.gpg`.
   The fingerprint is the one on the `GPG` line of `CONTRIBUTORS`; always use the full fingerprint, never a name.
2. Check it, without printing the key:
   `gpg --batch -q --pinentry-mode error -d ~/.release-keys/avalio-lite-release-signing.key.gpg | cargo run --release --quiet --bin avalio-lite-sign -- public -`
   must print `BUILT_IN_KEYS[0]`. Repeat with Gpg4win's `gpg` (`%APPDATA%\gnupg`), since both GnuPG installs must
   decrypt with no prompt.
3. `scripts/release.ps1`:
   - drop `-KeePassXCli`, `-KeyDatabase` and `-KeyEntry`;
   - add `-SigningKey` with the default `$HOME\.release-keys\avalio-lite-release-signing.key.gpg`, and fail early if
     the file or `gpg` is missing;
   - build `avalio-lite-sign` once (`cargo build --release --bin avalio-lite-sign`) and run
     `bash -c "gpg --batch -q --pinentry-mode error -d '<key>' | '<target>/release/avalio-lite-sign.exe' sign - <assets>"`;
   - check `$LASTEXITCODE`, and keep `-DryRun` printing the command.
4. Update the header comment of `scripts/release.ps1` (lines 8-16) to the new needs: gpg with the user's key, Git
   Bash, gh, glab, b3sum, curl, `CODEBERG_TOKEN`.
5. Run `.\scripts\release.ps1 -DryRun` on the current tag to check that it prints the gpg pipe and no KeePassXC step.

### Tests
- `.\scripts\release.ps1 -DryRun`: prints the gpg pipe, finds the key file, and fails with a clear message when
  `-SigningKey` points at a missing file.
- The step 2 check (public key equals `BUILT_IN_KEYS[0]`) is recorded with its output in the hand-over.
- `cargo test` stays green. No Rust code changes, apart from any trimming fix the pipe shows is needed. If one is
  needed, add a test that a key with `\r\n` from a pipe reads.

### Docs
- `docs/development.md` Signing keys (lines 159-172):
  - the signing key is `~/.release-keys/avalio-lite-release-signing.key.gpg`, encrypted to the CONTRIBUTORS GPG
    fingerprint, with a copy in KeePass; the backup is only in KeePass;
  - list the GPG pipe, and the KeePassXC pipe (`keepassxc-cli show -s -a Password <db> "<entry>" | avalio-lite-sign sign - …`)
    for other maintainers;
  - say "never decrypt the key to disk; never delete the `.gpg` file".
- `docs/design-decisions.md` D8, "Losing the signing key": name the new custody.
- Project spec line 39: "The release signing key is in `~/.release-keys/avalio-lite-release-signing.key.gpg`
  (GPG-encrypted, never delete it), with a copy in KeePass; the backup key is only in KeePass." The user asked
  for this change.
- Changelog: none (maintainer tooling only).

### Done when
- [ ] `~/.release-keys/avalio-lite-release-signing.key.gpg` exists and decrypts, with no prompt, to the key whose
      public half is `BUILT_IN_KEYS[0]`, under both GnuPG installs.
- [ ] `release.ps1 -DryRun` shows the gpg pipe; no KeePassXC parameter is left.
- [ ] The development guide, D8 and the spec describe the new custody.

---

## 60. Propose a Rust and Slint source skeleton for approval

**Why:** `feedback_source_organization.md` says every project uses an approved skeleton: the base skeleton's
layers as build-enforced packages (`app/<app>`, `model/<domain>`, `ui/{shared,workspace,<feature>}`,
`platform/<thing>`, `tools/<tool>`), package names `<app>`, `<app>-<name>` and `<app>-ui-<name>`, and the dependency
direction `app` → all, `ui` → `model` + `platform`, `model` → `platform`, `tools` → `model`. Only Rust + gpui is
approved. For any other tech, the rule says: say none is defined, research it (official sources first), propose
one skeleton, and get the user's choice. avalio lite is one crate, `src/<feature>/` with `ui` submodules
(D1–D4). `tests/architecture.rs` enforces its direction by discipline, not by the build. The release tools sit
in `src/bin/`, not `tools/`. Rust + Slint has no approved skeleton.

Research is done ([docs/todo/60-skeleton-research.md](docs/todo/60-skeleton-research.md)). The shared error type goes in
`platform/avalio-lite-error` for now: the user picked it, then said they didn't understand the choice, so settle it in the
same talk. On 2026-11-22 the user deferred the UI-split choice ("we'll talk about it later"): pick this
item up only after that talk. The skeleton is for a Rust + Slint *desktop app*, since the app type matters more than the
language. The design entry is D15, because D11 is the BCNF check, D12 the pupil view, D13 the pictures and D14 the grouped tests.

**Goal:** a written proposal the user approves or changes, saved in the global memory. After approval, the moves
are filed as their own items. None is done here.

### Behaviour
- The proposal is a tree with depth lines: a Cargo workspace (`members = ["crates/*/*"]`, shared version,
  dependencies and `[workspace.lints]`), `crates/app/avalio-lite`, `crates/model/<domain>` (gradebook,
  spreadsheet, backup, licence, update, shortcuts, state), `crates/ui/{shared,workspace,<feature>}`,
  `crates/platform/{config,db,logging,storage,windows}` and `crates/tools/{sign,asset-name}`, plus `ui/` `.slint`
  placement and `migrations/`, `lang/`, `assets/`, `packaging/windows/`.
- It answers the Slint-specific questions from Slint's own docs:
  - where `.slint` files live and which crate runs `slint-build` (one `ui` crate compiling all `.slint`, or one per
    feature crate);
  - how `@tr` translations and `lang/` bundling work per crate;
  - how the headless testing backend (`i-slint-backend-testing`) is shared through a `test-support` feature.
- It names where it follows and where it deviates from the Cargo book (flat `crates/`) and Slint's guidance.

### Out of scope
- Moving any file. After approval, one item per layer goes at the end of this file (tools, platform, model, ui,
  app), each moving one layer with every import updated.

### Implementation
1. Read the official sources: the Cargo book (workspaces, `[workspace.lints]`, package layout), Slint's docs
   (Rust API `slint-build`, `slint::include_modules!`, translations, the testing backend), and Slint's own
   repository examples with several crates. Quote what they say, and say where they are silent.
2. Read `tests/architecture.rs` and D1–D4, and map every current module to its target crate in a table (module →
   crate).
3. Write the proposal (tree, dependency graph, the Slint answers, deviations) in the reply. Ask the user with
   AskUserQuestion to approve it or pick between the real alternatives found in step 1 (for example one `ui` crate
   or one per feature).
4. On approval, add it to `~/.claude/memory/feedback_source_organization.md` under "Approved
   skeletons" as "Rust + Slint desktop app", with its reason and the date. Add a D15 to `docs/design-decisions.md`
   (the chosen skeleton and its deviations, Status `Accepted (TODO items …)`).
5. File the move items with `/todo`, in dependency order.

### Tests
- None for the proposal. Each move item lists its tests (architecture rules enforced by crate boundaries, and the
  full suite).

### Docs
- `docs/design-decisions.md` D15 (on approval). Changelog: none.

### Done when
- [ ] The user approved a skeleton, and it is saved in the global memory.
- [ ] D15 is written and the move items are filed.

---

## 69. Record the group and add-pupil screenshots at 125 % and 150 %

**Why:** 0.13.0 added a **Group** entry to the add-column menu, the group's panel, the sheet with a group's
parts hidden, and the ✓ in the add-pupil row. Their desktop baselines were recorded only at the display scale the
release was made on (100 %). At 125 % and 150 % the `add-column-menu-*` baselines still show the old menu, and
`group-panel-*`, `group-parts-hidden-*` and `sheet-adding-pupil-*` have none, so `cargo test --test desktop --
--ignored` fails at those scales.
**Goal:** the desktop suite passes at 100 %, 125 % and 150 %.

### Behaviour
- Nothing in the app changes; only `tests/desktop/baselines/` gains and replaces images.

### Out of scope
- Other screens: their baselines at every scale are current.

### Implementation
1. Ask the user to set the primary monitor to 125 % (Settings → System → Display → Scale); they do it, not Claude.
2. Run `$env:AVALIO_UPDATE_BASELINES = "1"; cargo test --test desktop -- --ignored --test-threads=1 add_column column_panel groups a_name_being_added_shows_its_tick`.
3. Open every new or changed `@125.png` and check nothing is clipped, wrapped or cut off (Galician at 1000 × 600 above all).
4. Run the whole desktop suite again without the variable; it must pass.
5. Repeat steps 1–4 at 150 % (the 1280 × 800 window needs a monitor at least 1200 physical pixels high).
6. Ask the user to put the scale back.

### Tests
- `tests/desktop/` as it is: the new baselines are what it compares against.

### Docs
- None. Changelog: none.

### Done when
- [ ] `add-column-menu-*`, `group-panel-*`, `group-parts-hidden-*` and `sheet-adding-pupil-*` exist at `@125` and `@150` and were reviewed.
- [ ] The desktop suite passes at 100 %, 125 % and 150 %.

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

## 71. Stop the sheet scrolling sideways when a mark cell is clicked

**Why:** since 0.13.0, clicking a mark cell that is already fully in view (Daniel Souto, Exam 1 in the sample
class at 1000 x 600) scrolls the sheet about 180 px to the right, hiding the pictures and first names. The
desktop test `sheet_editing::a_mark_being_typed_shows_its_tick` catches it (20 396 pixels differ from
`sheet-typing-light-1000x600@100.png`); it fails the same on 0.13.0's code, and 0.13.1 shipped with it on the
user's say-so so the updater fix could go out.
**Goal:** clicking or typing in a visible cell never scrolls the sheet; a cell partly out of view scrolls only
as far as needed to show it.

### Behaviour
- A click in a cell that is fully visible leaves the sheet where it is.
- Tab or arrow keys to a cell partly or fully out of view scroll the least that shows it whole.

### Implementation
1. Find what moves `sheet-view` (`ui/sheet/sheet-grid.slint`, the `ScrollView`): Slint scrolling the focused
   element into view, or the mark editor's width (`ui/components/fields.slint`: the `TextInput` is as wide as its
   text plus the cursor, and the ✓ button sits beside it) making the focused item look wider than the cell.
2. Fix it at the cause, not by resetting the scroll after the fact.

### Tests
- The desktop test above passes again against its unchanged baseline, in every look.
- A rendered UI test: focus a visible mark cell and check the sheet's horizontal scroll is still 0; Tab to the
  last column and check it scrolls just enough.

### Docs
- Changelog: "Fixed: clicking a mark no longer scrolls the sheet sideways."

### Done when
- [ ] `cargo test --test desktop -- --ignored` passes in full.
