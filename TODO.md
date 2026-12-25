<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:26:46.388247
+ Revised: 	2026/12/25 03:49:49.411269
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **1** | **1** |

Next item number: 86

## Index

- [85. Update installed copies through their setup](#85-update-installed-copies-through-their-setup)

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

## 85. Update installed copies through their setup

**Why:** an installed copy updates by swapping its exe. The new version's setup never runs, so whatever else it would change stays as the old version left it: shortcut names and icons, the uninstaller, the languages of the setup, a new entry in Windows' installed apps. The uninstall record's version is patched by the app itself at the next start.
**Goal:** after **Update and restart**, an installed copy is exactly what a fresh install of the new version makes. Portable copies go on swapping their exe.

### Behaviour
- A copy is installed when the folder in its setup's uninstall record is the folder of the running exe, ignoring case and a trailing separator. It is offered `avalio-lite-<version>-windows-x86_64-setup.exe`; any other copy, the portable file as today.
- The setup is verified as every download is (the signed statement before one byte is asked for, then its BLAKE3 hash and signature), and its hash is checked again just before it runs.
- The app closes, then the setup runs with no window: silent switches, `/DIR` of this copy, a log in the download folder. It waits for the closing copy to end, at most 60 s, by the lock the app holds on its settings (`avalio-lite.lock`); past that it stops before changing anything. When it ends, finished or not, the app opens again.
- The app leaves a note file before the setup starts, which the setup deletes only when it finishes. A note still there at the next start means it stopped part-way: the banner says so, with the log's path and the release page, and the note is deleted.
- An all-users copy runs its setup through the helper with administrator rights: one question from Windows. The helper trusts nothing it is given: a plain file named as a download, directly in a folder that isn't a link, signed by a built-in key for this build's setup of a newer version. It copies the setup to a folder only administrators can write, and checks and runs that copy. What runs as administrator never writes in the user's folder: its log, note and result go beside the program, since any program of the user's could turn the download folder into a link after the check.
- The first version with this route is itself reached by an exe swap. At its first start, an installed copy whose record names another version fetches its own version's setup and runs it once. A file notes the version tried, so a setup that fails isn't tried at every start.
- A shortcut whose name differs from the current one only in capitals is renamed (Windows keeps the old spelling when it writes over a file).

### Out of scope
- Portable copies, a portable copy in a protected folder included: they keep the exe swap.

### Implementation
1. `crates/model/avalio-lite-update/src/target.rs`: a `Form` for the running copy, from `registration.rs`, so the check offers the setup or the portable file.
2. `crates/model/avalio-lite-update/src/install.rs`: beside `replace`, `run_setup(exe, &Verified)`, with the note, the log and the switches, started by `relaunch`'s place in `app/lifecycle.rs`, once the database is closed and the settings lock is free.
3. `crates/model/avalio-lite-update/src/elevated.rs`: a second helper argument for a setup, sharing `Trusted` and the signature checks of `replace_signed`.
4. `packaging/windows/avalio-lite.iss`: `[Code]` that waits for the lock file, deletes the note at `ssDone`, renames shortcuts and opens the app again as the user (`runasoriginaluser`).
5. `crates/ui/update/src/`: the banner for a setup that stopped part-way, and the catching up at the first start, never under the test driver.
6. The banner's texts in all 14 languages.

### Tests
- `crates/model/avalio-lite-update/tests/it/install.rs`: which file each kind of copy is offered; a setup changed after its check never runs; the note.
- `tests/it/elevated.rs`: each thing the helper refuses (a link, another name, an older version, the portable file, a wrong key).
- `packaging/windows/test-installer.ps1`: waits for a closing copy; one that doesn't close makes it stop, with the note kept and the copy left running; shortcut spelling renewed; the app opened again.
- `packaging/windows/test-upgrades.ps1`: the updater's route from the last release, per user and for all users, with the record, shortcuts and uninstaller of the new version.

### Docs
- `docs/design-decisions.md`, D8, "Installing". `docs/user-guide.md`, Updates. Changelog: "An installed copy updates through its setup, so its shortcuts, uninstaller and entry in Windows' installed apps are the new version's too".

### Done when
- [ ] `test-upgrades.ps1` passes from 0.9.1 and from the last release in every mode.
- [ ] A copy updated by the app and a fresh install have the same files, shortcuts and uninstall record.
