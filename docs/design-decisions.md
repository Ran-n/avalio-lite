<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/02 21:31:24.223445
+ Revised: 	2026/12/27 20:41:29.336079
-->

# Design decisions

[README](../README.md) · [User guide](user-guide.md) · [Development guide](development.md) · **Design decisions**

Why the code is laid out as it is. Each entry is a short architecture decision record: the
**Context** (the problem, with the files involved), the **Decision**, its **Consequences** (what
gets easier, what it costs) and its **Status**. A decision is `Accepted (TODO item N)` until the
backlog item that carries it out ships, then `Done`. Decisions are never deleted: one that is
reversed gets the status `Superseded by Dn`, and the new entry says why.

Paths in D1 to D14 are as they were when each was written; D15 says which crate each folder became.

Product decisions (column types, grade formulas) are in the [user guide](user-guide.md).

## D1. Package by feature, with a composition root and a window kit

**Context:** `src/app/` mirrored the feature folders: `app/gradebook/` wired `gradebook/`,
`app/backup.rs` wired `backup.rs`, `app/shortcuts.rs` wired `shortcuts.rs`, `app/lock_screen.rs`
wired `lock.rs`. A change to one feature edited two trees, and nothing showed which UI file
belonged to which feature.

**Decision:** each feature folder (`gradebook/`, `spreadsheet/`, `backup/`, `shortcuts/`,
`lock/`) holds its logic plus a `ui` submodule wiring it to Slint. `app/` only starts the app and
wires the features together (the composition root). `window/` is the shared UI kit every feature
UI uses: callback wrappers, shared handles, dialogs, the status and error line, theme, language.

**Consequences:** one folder per feature change. Feature UIs need things `app` used to own
(`SharedState`, `with_window`), and `app` needs every feature UI to wire it, so the `window/` kit
exists to break that cycle. Moving the files changes log targets and the paths tests import.

**Status:** Superseded by D15: each feature's logic and window code are crates of their own, `crates/model/avalio-lite-<feature>` and `crates/ui/<feature>`, and the window kit is `crates/ui/workspace`.

## D2. The app state is the core, outside the UI

**Context:** `src/app/state/` (`AppState`) held the settings, the open database, its PIN, data
moves and backups, with no UI code, yet lived inside the UI layer. That hid the app's core from
someone reading the tree and kept it out of mutation testing by accident, since
`.cargo/mutants.toml` excludes `src/app/**`.

**Decision:** `src/state/` at the crate root owns the settings, the open database, its PIN, data
moves and backups, with no Slint code, split into one file per concern. Its PIN methods stay in
`state/protection.rs` rather than `lock/`, because they need `AppState`'s private fields.

**Consequences:** the UI layer only wires; the state is mutation-tested. The move changes
`avalio_lite::app::state::…` to `avalio_lite::state::…`; no alias is kept at the old path, so new
code can't reach the core through the UI layer.

**Status:** Superseded by D15: the app state is the crate `crates/model/avalio-lite-state`.

## D3. Shared infrastructure under `platform/`

**Context:** the top of `src/` mixed the app's features with plumbing every feature uses
(`config.rs`, `db/`, `logging.rs`, `storage.rs`), so the tree didn't show what the app is about.

**Decision:** `config`, `db`, `logging` and `storage` sit together under `src/platform/`. The top
level then reads as the app's features (Screaming Architecture). `error` and `i18n` stay at the
top: every layer uses them.

**Consequences:** paths become `avalio_lite::platform::{config, db, logging, storage}`, with no
re-export at the old ones. `include_str!` paths to `migrations/` gain a `../`.

**Status:** Superseded by D15: the platform modules and `error` are crates of their own under `crates/platform/`.

## D4. Dependencies point one way

**Context:** layers pointed the wrong way in places that each looked fine file by file: the
gradebook imported the translations to name new columns (`gradebook → i18n → gradebook`), the
shortcut rules imported Slint's key events, and feature UIs reached into `app`.

**Decision:** dependencies run `app → feature ui → window → state → feature logic → platform →
error`. A file is UI if it is under `src/app/` or `src/window/`, is `src/lib.rs` or `src/main.rs`,
or has a `ui` path component (`src/<feature>/ui.rs`, `src/<feature>/ui/…`); every other file is
logic. `tests/architecture.rs` reads every `crate::…` and `super::…` path (and bare paths through a
module imported whole) and enforces four rules:

1. Logic names no `slint::` path, has no `use slint` and doesn't use `crate::ui`, `crate::app`,
   `crate::window` or any feature's `ui` module.
2. Nothing outside `src/app/` and `src/main.rs` uses `crate::app`.
3. Core logic, `src/gradebook/` (except `ui/`) and `src/lock.rs`, doesn't use `crate::i18n`; it uses
   ports (traits) the caller fills, such as `ColumnTitles`. (The database and storage code, once
   covered here too, are platform crates now: the build keeps them from the translations.)
4. The module graph has no cycle. Its nodes are the top-level modules and each feature's `ui`; a
   failure prints the cycle as `a → b → a`.

**Consequences:** the logic can be built, read and tested without the UI framework or the
translation tables. A port costs a trait and an adapter where a direct call used to do.

**Status:** Superseded by D15: the build keeps the layers apart, and `tests/architecture.rs` checks each crate's dependencies from `cargo metadata`.

## D5. Files split at about 200 lines, by what changes together

**Context:** several files had grown well past 200 lines, each doing several jobs
(`ui/components.slint`, the large Slint pages, the shortcut rules, the translations, the Excel
import and export, backups, grade calculation), so one change meant scrolling through others.

**Decision:** larger files are split along the lines of change, never into arbitrary halves.
Public paths stay through `pub use` in the folder's module file (`<folder>.rs` beside it), so callers don't change. The translations are split the same way: `Message` joins one enum per topic (`src/i18n/messages/<topic>.rs`), and each language has one file per topic (`src/i18n/<language>/<topic>.rs`), so a translator works in one topic's file.

Clippy holds the limits in place (`clippy.toml` and `[lints.clippy]` in `Cargo.toml`): functions
of at most 40 lines and 4 parameters, no bool parameters, nesting at most 3 deep, a module file
beside its folder instead of `mod.rs`. An exception carries `#[expect(..., reason = "...")]`;
a bare `#[allow]` fails the lint.

**Consequences:** a translator works in one language's file, a menu change stays out of the
buttons' file. More files, and a helper a new sibling needs becomes `pub(super)`. Splitting the
translations by topic changed no word: `tests/golden/messages-en.txt` and `messages-gl.txt` hold
every message and error, and the golden test compares them with the code.

**Status:** Done

## D6. No repeated code

**Context:** the "no database open" guard was written out 13 times in `AppState`, the encrypted
file's "whole 512-byte pages" check twice with its own constant each time, and the UI's "log a
warning and show the error" pair in 10 places.

**Decision:** each lives in one helper: `open_config`, `open_connection` and `update_config` in the
state, `has_whole_pages` and `SMALLEST_PAGE` in the database module, and the `report_failure!`
macro in the window kit (a macro, so log lines keep the target of the feature that failed).

**Consequences:** one place to change each rule; log lines and messages stay as they were.

**Status:** Done

## D7. Background work goes through a Worker

**Context:** checking a licence goes online, which can take up to 15 seconds; the window must
never wait for it. Slint hands results back to the window through its event loop, which the
headless UI tests don't have, so work started from a thread there would never report back.

**Decision:** work that must not block the window goes through the `Worker` trait in
`src/window/worker.rs`. The job runs off the UI thread and returns what to do with the window;
`ThreadWorker` (the app) runs it on a thread and hands that back through the event loop, and
`InlineWorker` (the tests and the desktop driver) runs it at once. Nothing else spawns threads for
the UI. The worker lives in the window kit, not in a feature, because it needs Slint (D4) and
every feature that goes online uses it. `launch` waits for running work at shutdown.

**Consequences:** the UI tests drive activation and checks synchronously against a fake server.
The thread and the event-loop hand-off have a test binary of their own, `tests/worker.rs`, which
runs Slint's testing backend with an event loop; a screen that waits for work starts it with
`worker::run_or`, which ends the wait when the work can't start or breaks off.

**Status:** Done

## D8. In-app updates: two forges, a minisign signature, checked before the download

**Context:** the updater downloads a program and runs it, so a tampered or substituted file would
run with the user's rights. The release files carry no Windows (Authenticode) signature, and HTTPS
only proves a file came from a forge, not that the developer made it. All of the author's apps
update themselves the same way, whatever they are written in; this is that standard, built in Rust.

**Decision:** `src/update/`, one module per concern, none of them knowing the window except `ui`:

- **Which build** (`target`): a release build has its target (`windows-x86_64`) compiled in through
  `AVALIO_LITE_RELEASE_TARGET`; any other build is from source and never checks or replaces itself.
  The asset names are made in one function, which the release workflow also calls through
  `avalio-lite-asset-name`, so the two can't drift apart.
- **The check** (`source`, `check`): GitHub's and GitLab's latest release are asked at the same time
  on every check; the newest version either reports wins, so one forge can't hide a release or stop
  the updates by being down. A pre-release is only offered to a pre-release. Every
  start checks 2 s after the window opens, however recent the last check was, and while the app stays
  open it checks again an hour after an answer, or 15 minutes after a failed check or a release whose
  files aren't all up yet. Until 2026-12-27 a check in the last day put the one at start off, so a new
  version could go unsaid for a day. Requests carry only the URL, `Accept` and `User-Agent`.
- **The proof** (`signature`, `download`): every asset has `<asset>.b3` (its BLAKE3 hash) and
  `<asset>.minisig`, a signature in minisign's format (`signature::minisign`), so anyone can check a
  file with `minisign -Vm <file> -P <key>`. Its trusted comment is the release statement,
  `avalio-lite-release-v2 version:<version> file:<asset> blake3:<hash>`; its first signature is
  over the file's BLAKE2b-512 hash (minisign's prehashed mode, the only one accepted; that is why
  BLAKE2b is used next to BLAKE3); the second is over the first plus the comment. The signature
  names its key by an 8-byte ID, the start of the key's BLAKE3 hash, and a signature whose ID is no
  trusted key's is refused. Two checks, in this order: before one byte of the asset is requested,
  the comment must be the one built from the offered version, name and `.b3` hash, and the second
  signature must hold; then the asset is streamed into a temporary file, hashed as it arrives
  (both hashes in one pass, `signature::hashes`), compared with the signed BLAKE3 hash, and the
  first signature checked over the bytes received. The limits are 200 MiB, 60 s without data and
  30 minutes in all. Anything that fails deletes the file. Two public keys are built in, the
  signing key and a backup; a signature by either is accepted, and the README publishes both.
- **Installing** (`install`, `registration`): installed and portable copies are the same binary,
  so both update by replacing the running exe (`install::replace`), closing as every quit does and
  starting the new one. The new program is copied whole beside the old one before the old one is
  moved aside, and the old one goes back if the swap fails, so a full disk never leaves no program
  (`self_replace::self_replace` moves the program away first; only its delete-after-exit is used).
  An installed copy brings its uninstall entry to the new version at the next
  start. Old download files are cleaned up after 40 minutes. An all-users copy runs itself again as
  administrator to do the swap. Any program can start that helper, so it trusts nothing it is passed:
  it checks the signature itself and replaces only its own exe, with a newer version. It reads the
  download once and writes only the bytes it checked, since the folder is the user's to change
  meanwhile. When another user has updated the shared copy already, it says so and the app just
  starts again. One that doesn't
  answer in time is reported as unknown, not as failed. Updating installed copies through their setup
  instead is item 85 in `TODO.md`.
- **Before the app:** on the setup, PIN and licence screens Settings can't be opened, so the automatic
  check runs there even when it is switched off, and offers a skipped version: it may be what gets the user
  further. Once the app is reached the skip counts again and the offer goes; skipping it on such a screen
  hides it for that run. The licence screen has no Settings button: this app has no network route to
  repair there, and the language, the backup and the update are on the screen itself.
- **When to look again for newer data:** the version a newer database needs is looked for again after
  60 s, doubling up to an hour.
- **Certificates:** Windows' own store, so the app works on a school's network that inspects HTTPS. The
  release signature is still what makes a download trusted. The licence client does the same: such a
  network can read the licence key, but can't forge a licence, whose tokens are signed.

Release builds ignore every test override (`AVALIO_LITE_UPDATE_SOURCES`, `AVALIO_LITE_UPDATE_KEY`,
`AVALIO_LITE_UPDATE_DIR`, a run-time `AVALIO_LITE_RELEASE_TARGET`); debug builds read them, so the
tests run the whole path against a local server with a key of their own.

**Compared with common practice:** most desktop updaters trust the HTTPS download, or an
Authenticode signature bought from a certificate authority. Here the trust is our own key: no
certificate to buy or renew, and a compromised forge account alone can't push a working update.
Signing the version and the name as well as the hash means a genuine older build, or another
target's, can't be served as the offered one. Checking the proof first means a forged release
costs two tiny requests, not a 25 MB download.

**The bridge from 0.6.0 to 0.10.0:** those copies ask GitHub only, for
`avalio-lite-<version>-portable.exe` or `-setup.exe` with a `.sig` in their own format (base64url,
over three lines without the version). Until 2027-05-15 every release also carries those names,
signed in that format by the same key: the portable file is a byte-identical copy, and the setup is the
same but for its default mode, for one user, which those updaters count on. They don't say which copy
they update, and where a copy for one user stands beside one for all, a setup that defaults to all users
would upgrade the other one (`ForOldUpdaters` in `avalio-lite.iss`)
(`signature::bridge`, written only by `avalio-lite-sign`; the app never accepts it). A release
therefore has twelve files: four exes, four `.b3`, a `.minisig` for each new name and a `.sig` for
each bridge name. A test runs 0.10.0's own check against what the tool writes, so the bridge can't
break unnoticed.

**Consequences and accepted limits:**

- No operating-system code signing: the first download from a release page isn't covered by the
  signature, only updates are. SmartScreen warns on that first download (README, "Unblock").
- No rollback.
- A forge reporting a fake higher version wins the comparison; its download then fails the
  signature check and the error is shown, rather than falling back to the other forge.
- The build attestation proves a file came from the release workflow, not that the workflow was
  honest; reproducible builds would close that.
- avalio-lite has no long tasks and saves as you type, so an update restarts the app as soon as
  it is in place: there is no "installed, starts when you close" state and no unsaved-edits
  question to hold the restart.
- Key custody: the signing key is GPG-encrypted in
  `~/.release-keys/avalio-lite-release-signing.key.gpg`, so a release is signed unattended, with a
  recovery copy in the maintainer's KeePass; the backup key's secret is only in KeePass, in a
  separate database, and on no computer.
- Losing the signing key: the next release is signed with the backup key and ships new built-in
  keys (docs/development.md, Releases). Copies from 0.6.0 to 0.10.0 trust only the first key, so
  if that one is lost they need one manual download.

**Status:** Done

## D9. Name columns are sheet columns

**Context:** pupils used to have one name, shown in a pupil column fixed at the left of the sheet
with its width in `classes`. Splitting the name into first name and surname, and letting teachers
put them anywhere (Surname first, or an info column before the names), needed the names to take
part in the column order that `sheet_columns.position` already kept for the mark columns.

**Decision:** every class has exactly one `first_name` and one `surname` row in `sheet_columns`
(migration 007; a trigger adds them to each new class, a partial unique index keeps them single,
and since migration 009 triggers keep them from being deleted or changed into another kind).
They hold no title, settings or cells: the names themselves stay in `pupils`, because a pupil is
shared by all their classes and their name is one fact. `SheetRow.values` carries the names in
those columns, so the sheet, the export and the import line up with `columns` without a special
case. Migration 007 rebuilds `sheet_columns` to widen its kind CHECK, so the migration runner turns
foreign keys off around migrations and checks them with `foreign_key_check` before committing.

**Consequences:** one ordered list means one way to move, resize, drag and export every column; the
× that removes a pupil moved to a fixed strip at the start of each row, so it stays reachable
wherever the names are. Code that means "typed cells" asks `ColumnKind::holds_cells` rather than
"not computed", since name columns are neither.

**Status:** Done

## D10. Comma names are split once, by a migration

**Context:** migration 006 gave pupils a surname but left every existing name whole in the first
name, because guessing where "Xoán Carlos Pérez" splits would get some names wrong. Many teachers
had typed their pupils as school lists write them, "Pérez López, Ana", and in that form the comma
marks the split, so fixing them by hand was work the app could do without guessing.

**Decision:** migration 008 splits a pupil whose surname is empty and whose name has exactly one
comma with text on both sides: the part before the comma becomes the surname, the part after the
first name, both trimmed. Everything else stays as it was. It is a migration rather than a script
for teachers to run or a check at start-up: it runs once per database, in its own transaction, and
backups opened for restoring or adding classes go through the same migrations, so old backups are
split too. It is a new migration rather than an edit to 006, which had already run on databases
at version 6 and 7.

**Consequences:** no Rust code path and nothing at a normal start; names without a comma are
still never guessed. A whole-name column in an Excel import still lands in the first name, since
splitting it there would be permanent code; that can be a decision of its own.

**Status:** Done

## D11. The schema is checked for BCNF, table by table

**Context:** every schema must be in Boyce-Codd normal form: for every non-trivial dependency, its determinant is a superkey. Nothing wrote the check down, and `sheet_columns` has settings that depend on its `kind` (enforced by CHECK constraints), which needed an argument rather than an assumption. The check first ran on migrations `001_initial.sql` to `010_names_required.sql`, and found one violation, the rounded column's class copy. It is checked again below as the schema stands after `019_year_grade.sql`.

**Decision:** the check, table by table:

| Table | Candidate keys | Dependencies | Result |
|---|---|---|---|
| `classes(id, name, created_at, year_max_score, year_decimals, year_round_up_from, after_fail, after_pass, resits_shown)` | `id`; `name` (UNIQUE, 001) | `id →` every column; `name →` every column | BCNF: both determinants are keys. The year's settings (019) depend on the class alone, and no one of them decides another |
| `evaluations(id, class_id, position, title, weight, must_pass)` | `id` | `id → class_id, position, title, weight, must_pass` | BCNF. `weight` is only what was typed; the share an evaluation without one takes is worked out, never stored (D19). A UNIQUE `(class_id, position)` added later would be a second key, and the table would still be BCNF |
| `pupils(id, first_name, surname, created_at)` | `id` | `id → first_name, surname, created_at` | BCNF. `first_name` isn't a key, since two pupils may share a name and none is merged by guess |
| `class_pupils(class_id, pupil_id, position)` | `(class_id, pupil_id)` | `(class_id, pupil_id) → position` | BCNF. `position` depends on the whole key. A UNIQUE `(class_id, position)` added later would be a second key, and the table would still be BCNF |
| `cells(column_id, pupil_id, value)` | `(column_id, pupil_id)` | `(column_id, pupil_id) → value` | BCNF. In a rounded column `value` is the pupil's own limit (017, D17), which depends on the whole key as a mark does. Nothing reachable through `column_id → sheet_columns.evaluation_id → evaluations.class_id` is copied; "the pupil is in the column's class" is a trigger (003), not a dependency inside `cells` |
| `sheet_columns` | `id`. The partial UNIQUE `(evaluation_id, kind)` (007, 018) covers name rows only, so it is not a key of the table | `id →` every column | BCNF. The column's class is not stored beside `evaluation_id`: the evaluation decides it (D18). The rounding source is not stored here (see `round_sources`) |
| `round_sources(column_id, source_column_id)` | `column_id` (the primary key) | `column_id → source_column_id` | BCNF. `source_column_id` determines nothing in the table, and the evaluation of the two columns is not copied: triggers (011, 018) keep them in one evaluation |
| `group_parts(column_id, group_column_id)` | `column_id` (the primary key: a part is in one group) | `column_id → group_column_id` | BCNF, for the same reasons as `round_sources`: the part's and the group's evaluation is not copied, and triggers (014, 018) keep the two in one evaluation |
| `resits(evaluation_id, pupil_id, mark)` | `(evaluation_id, pupil_id)` | `(evaluation_id, pupil_id) → mark` | BCNF. The class isn't copied: that the pupil is in the evaluation's class is a trigger (019) |
| `year_exams(class_id, pupil_id, mark)` | `(class_id, pupil_id)` | `(class_id, pupil_id) → mark` | BCNF. The key is the pupil's place in the class (a foreign key to `class_pupils`), so the exam goes with it |
| `pupil_pictures(pupil_id, image)` | `pupil_id` (the primary key) | `pupil_id → image` | BCNF. A table of its own, since most pupils have no picture. `image` isn't a key: two pupils may be given the same photo |
| `class_pictures(class_id, image)` | `class_id` (the primary key) | `class_id → image` | BCNF, as `pupil_pictures` |

**The settings of `sheet_columns`.** `title`, `weight`, `max_score`, `decimals`, `bonus`, `width`, `parts_hidden` and `round_up_from` (016) each depend on `id` alone. The CHECK constraints tie `kind` to which of them are NULL (or `''` for a name column's title); for `round_up_from` two triggers of 016 do, since SQLite can add that column only without a table-wide CHECK. That is an applicability rule, not a dependency: `kind` doesn't determine a value, since two test columns hold different weights. A NULL means "this setting doesn't apply to this kind", so it is not a transitive dependency. Name columns hold no settings.

**The violation, now fixed.** Up to 010, a rounded column's source was a column of `sheet_columns`, and the triggers forced it into the same class. So for rounded rows `source_column_id → class_id` held, and `class_id` was reached only through a non-key column: a transitive dependency, so the table was not BCNF. The file also didn't stop a source from moving to another class, which left its rounded column pointing across classes.

**The fix (011).** The link has a table of its own, `round_sources`, keyed by the rounded column. Its triggers refuse a link unless the rounded column is `round` and the source is a test, final grade or average of the same class. The triggers on `sheet_columns` refuse a change to the class or kind of a linked column that would break its link. Deleting either column deletes the link. An old file may hold a link the new rules refuse, such as a source moved to another class before 011. The migration drops such a link, keeps the rounded column's decimals, and logs a warning, rather than failing to open the file.

**Status:** Check done; the schema is BCNF

## D12. The pupil view replaces the main screen

**Context:** a teacher wants to let a pupil see their own grades on the teacher's computer, with the app open, and nothing of anyone else's. Hiding parts of the sheet would leave every other way into it (shortcuts, menus, the update bar, what a screen reader reads) to be hidden one by one.

**Decision:** the view is a stage of the window (`PupilViewStage`: `off`, `menu`, `grades`, `pin`), and while it isn't `off` the window doesn't make the `Shell` (sidebar, sheet, Settings, update bar) at all. Only Rust (`src/pupil_view/ui.rs`) changes the stage, and each callback first checks the stage it belongs to, so no path skips the PIN. `src/pupil_view.rs` decides what a pupil sees by listing the column kinds one by one, so a new kind doesn't compile until it is decided on. The grades are put in the window when they are shown and cleared on every way out of the page; the list of names is cleared while a pupil looks. The PIN page is the lock screen's with another title, a way back to the list and no "Forgot the PIN?", and it shares the lock screen's `AttemptLimiter`, made in `app.rs`. The PIN is checked against the key in memory; the database stays open.

Where the PIN is asked, if there is one (the user, 2026-11-25):

| Step | Asks | Why |
|---|---|---|
| Sheet → list | no | the teacher is at the sheet, so the PIN was typed already |
| List → a pupil, also the same one again | yes | it is what opens someone's grades |
| A pupil → the next | yes | the same |
| A pupil, or the PIN page → list | no | the list holds names, numbers and pictures, no grades |
| List → sheet | yes | it opens everything |

So it is typed once per pupil, the fewest that still keeps a pupil left alone with the computer from any other's grades. It is the app's PIN and not a short code for the session: one secret to keep, and the same guess limit. With no PIN nothing is asked, and the list says what that means. Pupils go by their number, their place in the class by surname, which is worked out and never stored.

Locking ends the view. It doesn't start while an update downloads, because the restart would open the sheet when there is no PIN. The user also decided that the teacher picks in any order or goes by number, and that only the open class's grades show.

**Consequences:** the right PIN, or a database with no PIN, is the only way to a second pupil's grades. Whoever adds a page that should show over the main screen must decide whether it shows over the pupil view too.

**Status:** Done

## D13. Pupils' pictures live in the database, small and bare

**Context:** pupils may have a picture, shown on the sheet and in the pupil view. A photo of a minor is the most sensitive thing the app holds: it must be as protected as the marks, go wherever they go, and not carry more than a face.

**Decision:** a picture is a row of `pupil_pictures` (012), not a file in the data folder. So the PIN encrypts it, backups, data moves and clean shutdown need nothing new, and deleting the pupil deletes it. What is stored is the middle square of the photo, turned upright, 256 pixels to a side, as a JPEG made from the pixels alone: the photo's place, time and camera never reach the database, and a class of thirty usually weighs under a megabyte. The table refuses anything over 256 KiB. `gradebook/pictures.rs` reads JPEG, PNG and WebP (the `image` crate with those decoders only, all in Rust), refuses files over 50 MB and limits the size and memory of what they unpack to. A file's name is often a pupil's, so errors show it on screen but leave it out of the log.

A stored picture that can't be read is logged and the initials show instead: one bad row doesn't keep a class from opening. Adding a backup's classes never replaces a picture that is already here.

**Consequences:** a picture can't be taken back out at its first size. A new place that shows pupils has the round avatar (`ui/components/avatar.slint`) to show them with.

Classes' pictures (2026-11-29) follow the same rules in `class_pictures` (013): one per class, made the same way, gone with the class, copied by **Duplicate class** and by adding a backup's classes.

**Status:** Done

## D14. Grouped tests: a group's mark is the mean of its parts

**Context:** a teacher marks several projects, each on its own scale (out of 10, out of 100), and wants none of them to count towards the final grade on its own: only their mean counts, with the weight the teacher gives it. They also want to add projects quickly and to see only the combined mark when the sheet gets wide.

**Decision:** two column kinds (014). A **group** counts like a test: a weight, a maximum, maybe a bonus. Its mark isn't typed: it is the mean of its parts' marks, each taken as a share of its own maximum, scaled to the group's maximum (8/10 and 50/100 make 6.5 out of 10). A **part** is typed like a test but has only a maximum; it counts nowhere but in its group. Unmarked parts are left out of the mean, as the average column leaves out unmarked tests, so the group follows what has been marked so far; it is blank until a part is marked. Inside the final grade an unmarked group counts as 0, as an unmarked test does. The mean is not weighted: the user asked for each project to count the same.

- Which group a part is in is a link of its own, `group_parts`, keyed by the part, like `round_sources` (D11): storing the group in `sheet_columns` would make the part's class depend on it.
- A new group takes the weight still missing to reach 100 %, as a test does, and comes with its first part. **Add part** puts the next part right before the group, with the previous part's maximum and the group's title numbered ("Projects 3").
- A group and its parts are one block (0.14, migration 015): the parts side by side, then the group's own mark, under one band with the group's name, as merged cells in a spreadsheet. The user found loose parts confusing: 0.13 let a part, another column, a part and the group sit in any order. `gradebook/columns/blocks.rs` keeps the rule for every move in the model, never trusting the window: a group moves with its parts, a part only among its group's parts, any other column dropped inside a block goes to its nearer edge. Copies gather a source's scattered parts the same way, and 015 gathered those of existing files. The window gets the blocks as `Gradebook.header-blocks` and lays the band out over the block's headers, so the band's width follows every column's width, during a resize too. The group's own header reads *Mark*; its spoken label is "<title>: mark", so it isn't mistaken for the band. The band carries **+ Add part** and the fold button itself, because the settings panel was where teachers got lost; the panel keeps both too. The band's content follows the visible part of the sheet (the band gets the scroll position), so its buttons stay in reach on a block wider than the window, and **+ Add part** shrinks to **+** when the full label would squeeze out the name, which a folded, one-column band in French would. Each part counts the same by design: a group is for any number of similar pieces of work (book reviews, drawings) condensed into one share of the grade, where handing in more can lift the mark; parts that need weights of their own are ordinary tests.
- **Show the parts** (a switch in the group's panel, stored as `parts_hidden` so it lasts and travels with backups) folds the parts out of the sheet. The marks are still worked out from them; the Excel export, the pupil view and duplicates keep everything. The window only holds the shown columns, so `gradebook/ui/shown.rs` turns its places back into places among all columns: a drop before a group with hidden parts is a drop before its whole block.
- Deleting a group keeps its parts, with their marks, as tests weighing 0 %: nothing changes in the final grade, and no mark is lost. The question before the delete says so.
- A rounded column may round a group, not a part. The Excel columns tab names a part's group under "Part of".

**Consequences:** a part's group can't be changed, and an existing test can't be turned into a part: both are new columns. A part is a column of its own in the file, but never on its own on the sheet: it moves with its group's block. A part left without its group by a hand-edited file shows as a part that counts nowhere, and moves like any other column.

**Status:** Done

## D15. One crate per part, in a Cargo workspace

**Context:** the app is one crate. D1–D4 lay it out by feature (`src/<feature>/` with a `ui` submodule, `platform/`,
`window/`, `app/`), but only `tests/architecture.rs` keeps the layers apart, by reading `use` lines: the build
lets any file use any other. The user's rule for every project is a skeleton whose layers the build enforces
(`app`, `model`, `ui`, `platform`, `tools`), organised as a large project from the start. No skeleton existed for
Rust + Slint; this one was approved on 2026-12-10.

**Decision:** a virtual Cargo workspace, `members = ["crates/*/*"]`, `default-members` naming the app, shared
`[workspace.package]`, `[workspace.dependencies]` and `[workspace.lints]` (each member: `[lints] workspace = true`).

```
crates/
├── app/avalio-lite/                main.rs, startup, settings and setup wiring, window placement (src/app/)
├── model/avalio-lite-{backup,gradebook,licence,lock,pupil-view,shortcuts,signature,spreadsheet,state,update}/
├── ui/
│   ├── shared/        avalio-lite-ui-shared: the only build.rs with slint-build: every ui/*.slint, lang/,
│   │                  the generated window types re-exported
│   ├── texts/         avalio-lite-ui-texts: the Rust-side texts (src/i18n/), no Slint
│   ├── workspace/     avalio-lite-ui-workspace: the window kit (src/window/): dialogs, theme, language, worker
│   └── {about,backup,gradebook,licence,lock,pupil-view,shortcuts,spreadsheet,update}/
│                      avalio-lite-ui-<feature>: Rust wiring only
├── platform/avalio-lite-{config,db,error,logging,storage,windows}/   db holds migrations/
└── tools/avalio-lite-{asset-name,sign}/   the release tools
```

Every crate folder is exactly `crates/<layer>/<name>`, so `members = ["crates/*/*"]` finds it; the `ui` folders
use short names, their packages the full `avalio-lite-ui-<name>`.

Dependencies: `app` → all; `ui/<feature>` → `ui/workspace`, `ui/shared`, `ui/texts`, `model`, `platform`, never
another feature; `ui/workspace` → `ui/shared`, `ui/texts`, `model`, `platform`; `ui/shared` → `platform`, Slint;
`ui/texts` → `model` (it names model values, such as column kinds, in every language), `platform`; `model` → `model`, `platform`; `platform` → lower `platform` crates and OS crates; `tools` → `model`.

- **The platform crates sit in layers** (user, 2026-12-10), each using only the layers below it:
  `error` and `windows` use none of ours; `storage` uses `error`; `config`, `db` and `logging` use `error`
  and `storage`. The database, settings and log code all need storage's path helpers (`with_suffix`,
  `ensure_parent`), so "only `error`" would have meant copying them. Kept shallow for build speed: the
  three top crates build side by side. `LOG_FILE_NAME` lives in `logging`, so it doesn't use `config`.
  `tests/architecture.rs` checks the layers from `cargo metadata`.

- **The UI is split in Rust only.** Every `.slint` file still compiles once, in `ui/shared`, into one generated
  module; feature crates are Rust that wires their part of that window. Slint documents one `slint-build` per
  program; separate Slint builds per crate need the experimental `slint-build/experimental-module-builds`, which
  (KDAB) creates shared globals twice across a diamond of crates and gives each crate its own translation domain.
  The user chose this split over one `ui` crate (Slint's documented shape, boundaries kept by a test) and over one
  Slint build per crate.
- **The texts are their own crate** (user, 2026-12-10, for build speed). `src/i18n/` is the largest module
  (about 11,000 lines) and the Slint build the slowest compile (about 5,800 lines of `.slint` turned into Rust).
  Kept apart, they build side by side: fixing a text doesn't rerun `slint-build`, and changing a `.slint` file
  doesn't recompile every text.
- **The shared error type is `platform/avalio-lite-error`**, so "platform" widens to OS access and shared basics.
  Two things pointed the wrong way and changed with the move: `AppError` held the shortcut errors, and the saved
  settings named the interface language. `Language` is in `platform/avalio-lite-config` now, and the shortcut
  errors left `AppError` (below).
- **Win32 calls go to `platform/avalio-lite-windows`**, each a small function named after what it does:
  registry values (behind the uninstall entries of `update/windows.rs`), running as administrator (behind
  `update/elevated.rs`), the screens' work areas (behind `app/placement/work_area.rs`), opening with the
  default program (`window/dialogs.rs`) and the parent terminal (`app/lifecycle.rs`). What they mean stays
  where they are used: the uninstall entry as a `Record`, the UAC "no" as `PermissionDenied`, a monitor as
  the placement's `WorkArea`, since a platform crate can't name those types.
- **The shortcut errors left `AppError`** for the shortcuts code's `ShortcutChangeError` (`Shortcut`,
  `Invalid`, and `App` for a failed save), worded by the texts crate's `shortcut_error_message`.
- **What one feature needs of another goes through a port.** `Screens`, in `ui/workspace`, is what a feature asks
  of the app: show the database just opened, show the lock screen, redraw the sheet, run something on it. The app
  crate implements it with the features it takes, so none depends on another. What several features read of the
  open sheet (which class and evaluation, how a number reads) and the decoded pictures are in `ui/workspace`,
  which therefore uses the model crates too: it also holds the shared `AppState` handle.
- **The logic asks for words through ports**: `ColumnTitles` (gradebook) and `ExportTexts` (spreadsheet), answered
  by `Wording` in `ui/texts`. It is a type of its own because Rust doesn't let one crate implement another's trait
  for a third one's `Language`. A failed start carries its error, and the window words it.
- **Translations:** Slint names the bundled translation domain after the crate that compiles the `.slint` files,
  so `lang/<code>/LC_MESSAGES/avalio-lite.po` becomes `crates/ui/shared/lang/<code>/LC_MESSAGES/avalio-lite-ui-shared.po`.
- **Tests** go with their crate, one integration-test binary per crate (`tests/it/main.rs`); the desktop,
  rendered-UI and `desktop_real` groups stay separate binaries of the app crate, since only it puts every feature
  in one window. A model crate's tests may use the texts: the layers bind what a crate ships, not its tests.
  `i-slint-backend-testing` is internal and not semver-stable: pinned exactly, behind a `test-support` feature of `ui/shared`.
- `tests/architecture.rs` checks each crate's dependencies, read from `cargo metadata`, against the list above.

**Deviations:** the Cargo book advises a flat `crates/` folder; the layer folders inside it (`crates/model/…`)
are deliberate, so a reader sees the layer from the path (its own example uses such a nested glob). Slint's docs say
nothing on importing `.slint` files across crates in their stable reference; the split above avoids needing it.

**Consequences:** the build refuses a wrong-way dependency, and a change rebuilds only its crate and the crates
above it. A change to how something looks can touch two crates (`ui/shared` for the `.slint`, a feature crate
for the wiring), and every move changes import paths, log targets (`avalio_lite::gradebook` becomes
`avalio_lite_gradebook`) and the paths in `.cargo/mutants.toml`, `scripts/`, the CI and the docs.

**Status:** Done

## D16. Who passes: the rounded final grade decides, and the sheet can show only one side

**Context:** the summary counted passes from the final grade as it shows (two decimals), but a teacher who rounds the final grade for the report card passes or fails pupils by that rounded mark: 4.6 is a 5, a pass. The teacher also wants to see who passed, not only how many.

**Decision:** `gradebook::compute::standing` judges a pupil by the first rounded column whose source is the class's first final grade column, else by that final grade as it shows; at half the maximum they pass. The summary's counts (sheet and Home cards) use it; the class average stays the average of the final grades, which rounding would only blur. The counts are buttons: a click shows only those pupils (`view::show_sheet` leaves the others out of `Gradebook.rows`), a second click or **Show all pupils** brings everyone back, and a **Showing n of m** line says the sheet is filtered. The choice is a view preference, `sheet_filter` in `[preferences]`, remembered like every other; in a class with no final grade it does nothing.

- A row's cells are refreshed in place by pupil, not by place, since a filtered sheet holds only some pupils. A row whose grade changes while it is shown stays until the sheet is drawn again, as a spreadsheet's filter does: a row that vanished while it is typed in would lose the cell and the caret.
- Adding a pupil turns the filter off first, so the new, ungraded row isn't hidden as it is added. Pupils with no grade yet are neither passing nor failing.

- **Passing thanks to the rounding** (2026-12-20): `compute::passes_by_rounding`, a final grade that fails as it shows and a rounding that passes. Its count has a line of its own whenever the final grade is rounded, also at 0: the summary line is full in the longer languages at the minimum width, and a line that came with the first such pupil pushed the sheet down under the mark being typed. It filters like the other two (`by_rounding`), and in a class that doesn't round its final grade it does nothing.

- **Rounding starts from the number shown** (2026-12-20, the user's choice): `Rounding::round` rounds the grade to the two decimals the sheet shows before the column's own rounding, when the column keeps fewer. A teacher checks the rounding by eye, and 4.497 shows as 4.50. It never lowers a mark: the larger of the two numbers is rounded.

**Consequences:** the pass rule lives in one place for the pills, the counts and the filter. A class that rounds its final grade can count a pupil as passing whose final grade pill (4.6) is rose; the rounded column's own pill, green, is the one that decides.

**Status:** Done

## D17. A pupil's own rounding is the rounded column's cell

**Context:** a teacher wants to help one pupil up with a special rounding. Of three ways offered (round up or down by a click, an own limit, a typed mark), the user chose the pupil's own **Round up from** (2026-12-20).

**Decision:** the limit is a row of `cells`, the one for that pupil in the rounded column, in hundredths like the column's (`'1'` to `'99'`, kept by triggers of migration 17). It depends on the whole key (column, pupil) and on nothing else, as a typed mark does, so no new table is needed, and what already holds for marks holds for it: it goes with the column and with the pupil's place in the class, and comes along in backups, in a merged backup and in **Everything** copies of a class. `SheetRow::values` carries it, so every calculation uses it without another argument.

- `ColumnKind::holds_cells` still says no for a rounded column: it means marks and notes typed on the sheet, which an import may fill. `cells::set_own_round_up_from` is the only way to write one; `set_cell` refuses.
- It is typed in a small box under the mark, not in the cell, because the cell shows the result. "0" and "0." on the way to "0.4" are neither saved nor refused. What is refused is said inside the box, not in the page's banner, which would move the sheet under it.
- A popup gets the keys to itself, so the box, like every popup (`ui/popup.slint`), looks them up in the shortcuts and hands the action to the window (`Shortcuts.requested`).
- The cell shows it (outline and number), so a special rounding is never unseen. The pupil view says nothing about it, since a pupil may be beside others; the Excel export, which is the teacher's, says it in a note.

**Consequences:** a file with schema 17 can't be opened by older versions, as after every migration.

**Status:** Done

## D18. Evaluations: a class has several sheets over one list of pupils

**Context:** a school year has several evaluations (three, usually), each with its own tests and final grade, and a grade for the year made of them. A class was one sheet, so teachers duplicated the class for each evaluation, with nothing joining the copies. The user asked for the evaluations inside the class, any number of them, where a new one starts with the same tests, since most of the time they are graded alike.

**Decision:** an `evaluations` table (018) between a class and its columns. The pupils stay with the class (`class_pupils`), the columns belong to an evaluation, and the marks follow their columns.

- **Not a class per evaluation**, hidden behind its parent: the list of pupils would be kept once per evaluation, and adding or removing a pupil would have to change them all.
- **`sheet_columns.class_id` is gone**, not kept beside `evaluation_id`, which decides it: that would be the transitive dependency D11 rules out. What needs a column's class joins `evaluations`.
- Every class gets its first evaluation from the database, as every evaluation gets its two name columns, and a trigger keeps the last one from being deleted. An older file's classes each become one evaluation, so nothing looks different until a second one is added.
- A new evaluation copies the last one's columns with `copy_columns`, which class copies and backups already used. From then on the two share nothing: changing a weight in one never changes the other, since grades already given must not move.
- An empty title means "named by its place", worded in the interface language when it is shown, so it follows the language and the order.
- The evaluation open in each class is a view preference (`open_evaluations` in the settings file, by class). A class never opened shows its newest, the one being marked.
- Export, import and the pupil view work on the evaluation that is open. On the Final tab (D19), export and the pupil view give the year; there is no import.

**Consequences:** duplicating a class and adding a backup's classes go through `evaluations::copy_evaluations`, so a new kind of data kept by evaluation has one place to be copied. Files saved by this version can't be opened by older ones.

**Status:** Done

## D19. The year's grade is worked out from the evaluations, never stored

**Context:** the user asked for a Final view: each evaluation's actual final grade, their mean and its rounding, with weights, evaluations that must be passed, resits, and an exam for whoever fails the year.

**Decision:** `compute::year_of` works a pupil's year out from the evaluations' sheets (`gradebook::year` reads them). The file keeps only what is typed: the class's rules, the weights, the resits and the exams (019).

- **An evaluation counts once it is finished**, meaning every normal test with a weight is marked for someone. An unmarked test counts as 0 in a final grade, so a half-marked evaluation would pull every pupil's year down.
- **A weight left empty is an equal share of the rest**, worked out each time. Storing the shares when the first weight is typed doesn't work: fields save as they are typed, so the "4" on the way to "40" would share out 96 % among the others for good.
- **Weights that don't add up make the year provisional**, as tests' weights do in an evaluation, rather than being scaled to 100 % unnoticed. The mean so far does divide by the weights of what is finished, since the missing ones are only not there yet.
- **One pair of rules for resits and the year exam** (after a fail, after a pass), per class: both answer the same question, which mark counts when there are two.
- **A pupil held back by an evaluation that must be passed** has to pass the exam itself, not the mean of both, since their mean may be a pass already.
- **One rule tells a pass from a fail** (`compute::Measure`): what a grade is out of and the rounding that decides. An evaluation's sheet, what it counts after a resit and the year all use it, so the same grade can't pass in one and fail in another.
- **The Final tab is tab 0** (`FINAL_TAB`), beside the evaluations' ids, which start at 1. So what is open stays one number, in the window and in `open_evaluations`.
- The pupils stay in the sheet's own rows, and the marks go in rows of the tab's own (`YearSheet`), in the same order. Renaming a pupil, their panel and removing them are the same code on every tab.

**Status:** Done

## D20. One running app per settings folder

**Context:** every running copy keeps the settings in memory and saves the whole file, the database's path included. With two open, one moved the database and the other, saving its open class, pointed the settings back at the old file; later marks went to one or the other.

**Decision:** the first copy holds a lock on `avalio-lite.lock` in the settings folder until its database is closed (`storage::instance`), and writes its process number beside it. A second start brings that process's window to the front and ends (`app::instance`). One that finds the lock taken and no window waits 8 s, since a closing copy may still be stopping a download, and then says so.

- **A lock, not a mark:** the system frees it however the app ends, so a crash never leaves the app shut out.
- **Per settings folder,** so a scratch run (`AVALIO_LITE_CONFIG_DIR`) opens beside the real app.
- **Where locks don't work** (some network folders) the app logs it and runs without the guard: a teacher locked out of their marks is worse.

**Status:** Done
