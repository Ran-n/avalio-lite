<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 19:34:10.260648
+ Revised: 	2026/12/27 20:41:27.724098
-->

<div align="center">

<img src="assets/logo.svg" alt="avalio lite logo" width="160">

# avalio lite

### Your class marks in one simple, private app.

A gradebook for teachers that works like a spreadsheet, does the maths for you, and keeps everything on your own computer.

</div>

<p align="center">
  <a href="https://github.com/Ran-n/avalio-lite/releases/latest"><img src="assets/badges/download-windows.svg" alt="Download for Windows" height="40"></a>
</p>

<p align="center">
  <a href="https://github.com/Ran-n/avalio-lite/releases"><img src="assets/badges/github-releases.svg" alt="GitHub releases"></a>
  <a href="https://gitlab.com/Ran-n/avalio-lite/-/releases"><img src="assets/badges/gitlab-releases.svg" alt="GitLab releases"></a>
</p>

<p align="center">
  <a href="CHANGELOG.md"><img src="https://img.shields.io/github/v/release/Ran-n/avalio-lite?label=version&color=2f54d6" alt="Latest version"></a>
  <img src="assets/badges/platform.svg" alt="Platform: Windows">
  <img src="assets/badges/languages.svg" alt="Languages: 14, Galician, English and Spanish among them">
  <a href="LICENSE"><img src="assets/badges/license.svg" alt="License: PayBack License v2.1"></a>
</p>

<p align="center">
  <img src="assets/screenshots/sheet.svg" alt="A class sheet: pupils as rows, with first-name and surname columns, test and final-grade columns; passing and failing marks in green and rose" width="900">
</p>

<p align="center">
  <a href="#why-avalio-lite">Why</a> ·
  <a href="#a-closer-look">Screenshots</a> ·
  <a href="#download-and-install">Download</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="#how-grades-are-worked-out">Grades</a> ·
  <a href="#your-data-stays-with-you">Privacy</a> ·
  <a href="#questions">Questions</a> ·
  <a href="#run-from-source">From source</a> ·
  <a href="#technical-details">Docs</a>
</p>

---

## Why avalio lite?

- **As easy as a spreadsheet.** Each class is one sheet: pupils down the side, your tests and notes across the top. Type a mark and you're done. Everything saves as you type, and the sheet tells you so; the ✓ beside a mark you are typing confirms it.
- **The maths is done for you.** Give each test a weight and a maximum, and the app works out final grades, averages and roundings straight away. Extra-credit tests are supported, and passing and failing marks are colour-coded.
- **The whole year in one place.** Split a class into evaluations, each with its own tests, and the **Final** tab makes the year's grade from them, with weights, resits and a year exam.
- **Private by design.** No cloud, no tracking. Your marks live in one file in a folder you choose; add a PIN and the file is encrypted. The app goes online only to check its licence and to look for a new version.
- **Show a pupil their grades.** Let a pupil come to the computer: the whole window shows only their own grades, and your PIN guards everyone else's.
- **Pictures.** Give each pupil and each class a picture, kept with your data and encrypted with your PIN.
- **Works with Excel.** Export a class to Excel, or bring pupils and marks in from a spreadsheet.
- **Easy to back up.** Save everything to a single file, then restore it later or on another computer.
- **Feels at home.** Opens on a home page with all your classes, in 14 languages (Galician, English, Spanish, Catalan, Basque, Portuguese, French, Italian, German, Russian, Chinese and more), with light and dark themes and keyboard shortcuts.

---

## A closer look

<table>
  <tr>
    <td width="50%">
      <img src="assets/screenshots/column-panel.svg" alt="The settings panel for a test column: title, weight, maximum and bonus switch">
      <p align="center"><b>Set up each test</b><br>Weight, maximum mark, extra credit</p>
    </td>
    <td width="50%">
      <img src="assets/screenshots/sheet-menu.svg" alt="The class menu: hide weights and scales, export to Excel, import from Excel, delete class">
      <p align="center"><b>Excel in and out</b><br>Export a class, or import pupils and marks</p>
    </td>
  </tr>
  <tr>
    <td>
      <img src="assets/screenshots/lock.svg" alt="The lock screen with a PIN field and on-screen number keys">
      <p align="center"><b>Lock it with a PIN</b><br>Your file is encrypted with it</p>
    </td>
    <td>
      <img src="assets/screenshots/setup.svg" alt="First launch: choose the folder for your marks">
      <p align="center"><b>Your folder, your data</b><br>You choose where your marks are kept</p>
    </td>
  </tr>
  <tr>
    <td>
      <img src="assets/screenshots/settings-backup.svg" alt="Settings: database location, backup and logs">
      <p align="center"><b>One-click backups</b><br>Export everything, restore, or merge in classes</p>
    </td>
    <td>
      <img src="assets/screenshots/settings.svg" alt="Settings: appearance, language and keyboard shortcuts">
      <p align="center"><b>Make it yours</b><br>Light or dark theme, language, shortcuts</p>
    </td>
  </tr>
  <tr>
    <td colspan="2">
      <p align="center">
        <img src="assets/screenshots/sheet-gl.svg" alt="The class sheet in Galician" width="70%">
      </p>
      <p align="center"><b>En galego tamén</b> · Also in Galician, with decimal commas</p>
    </td>
  </tr>
</table>

---

## How grades are worked out

Each test counts for the share of the final grade you give it. Here is Ana's row from the screenshot above, with a final grade out of 10:

| Test | Her mark | Counts for | Adds to the final grade |
|---|---|---|---|
| Exam 1 | 8 / 10 | 60 % | 0.8 × 60 % × 10 = **4.8** |
| Lab report | 4.5 / 5 | 40 % | 0.9 × 40 % × 10 = **3.6** |
| Project *(extra credit)* | 1 / 1 | +10 % | 1.0 × 10 % × 10 = **1.0** |
| **Final grade** | | | **9.4**, a pass (green) |

- The normal tests' shares should add up to 100 %. Until they do, the app shows a warning and greys out the final grades.
- Extra-credit tests add on top, but a final grade never goes above its maximum.
- A test with no mark yet counts as 0.
- A **group** gathers several parts, such as projects, each marked out of its own maximum (8 / 10 and 50 / 100 make 6.5 out of 10). Only the group counts, with its own share. The group shows as one block under its name, like merged cells in a spreadsheet, and moves as one; its parts can be folded away so the sheet shows the group alone.
- You can also add an **average** column, or a **rounded** column for report cards (9.4 → 9), where you choose from what a mark goes up (half up, or 4.5 → 4 if you prefer).
- A pupil passes at half the final grade's maximum; when you round the final grade, the rounded mark decides (4.6 → 5 passes). Click **passing** or **failing** under the class name to see just those pupils; **pass thanks to rounding** lists the ones the rounding lifted.
- To help one pupil up, click their rounded mark and give them their own **Round up from**.

---

## Download and install

avalio lite is a **Windows** app (64-bit). Download the latest release from [GitHub](https://github.com/Ran-n/avalio-lite/releases) or [GitLab](https://gitlab.com/Ran-n/avalio-lite/-/releases); both have the same files. Pick one:

| File | Choose it if… |
|---|---|
| `avalio-lite-<version>-windows-x86_64-setup.exe` | **The installer. Pick this one on Windows.** You want a normal install, with a Start-menu entry, an optional desktop icon and an uninstaller. It installs for everyone on the computer, so Windows asks for administrator permission; choose *only for me* to install without it. |
| `avalio-lite-<version>-windows-x86_64-portable.exe` | You want one file you can run from anywhere, even a USB stick, without installing anything. |

Each file comes with a `.b3` checksum and a `.minisig` signature. The app uses them to check its own updates; you don't need to download either.

<details>
<summary>Check that a download is genuine</summary>

Put the `.b3` and `.minisig` next to the file, then run any of these:

```sh
b3sum --check avalio-lite-<version>-windows-x86_64-setup.exe.b3
gh attestation verify avalio-lite-<version>-windows-x86_64-setup.exe --repo Ran-n/avalio-lite
minisign -Vm avalio-lite-<version>-windows-x86_64-setup.exe -P RWTgZZhUtvqZL/G/J/VKoP+fkXhy1G6eccny+h8HVYGDV4iUHT9FHsea
```

`b3sum` checks the file arrived whole, `gh attestation verify` that GitHub's release workflow built it, and `minisign` that it was signed with the release key. The release keys are:

- signing key: `RWTgZZhUtvqZL/G/J/VKoP+fkXhy1G6eccny+h8HVYGDV4iUHT9FHsea` <!-- public key, published on purpose; gitleaks:allow -->
- backup key, used only if the signing key is ever lost: `RWQJcw/FBR95FRwpZVK+JzG7k5BMSrRbSIFe4kkK7Wb/8emw1uELWU0e` <!-- public key, published on purpose; gitleaks:allow -->

The two older-named copies (`avalio-lite-<version>-setup.exe` and `-portable.exe`) carry a `.sig` instead, for copies of 0.10.0 and earlier.

</details>

> [!NOTE]
> The app is free, but it isn't in an app store, and its files aren't code-signed for Windows (each carries a `.minisig` signature that the app checks itself). If Windows shows **"Windows protected your PC"**, click **More info → Run anyway**. Alternatively, right-click the file → **Properties** → tick **Unblock**.

---

## Getting started

1. **Choose a folder** for your marks when the app first opens (`Documents\avalio-lite` is suggested).
2. **Enter your licence key**, which looks like `BRN-…` ([ask for one](https://breren.com/avalio-lite/)), and press **Activate**.
3. **Add a class:** type its name in **+ New class** and press Enter.
4. **Add pupils:** in the last row, type the first name, press Enter, type the surname and press Enter again.
5. **Add columns** with **+ Add column**, for example two tests and a final grade. Click a column's header to set its weight and maximum mark.
6. **Type marks.** The final grade, the class average and the pass/fail count update straight away.

The **[user guide](docs/user-guide.md)** explains every feature in detail: column types and how grades are calculated, Excel import, keyboard shortcuts, backups and PINs.

---

## Your data stays with you

- Everything is kept in **one file, in a folder you choose**. You can move it later from Settings.
- The app connects to the internet **only to check its licence** (with Clavren, Breren's licence server) **and to look for a new version on GitHub and GitLab**. You can turn that look off in Settings; the first-run, PIN and licence screens always do it, since Settings can't be opened there. Your marks never leave your computer, and there is no tracking.
- With a **PIN**, the file is encrypted with AES-256 (via [SQLCipher](https://www.zetetic.net/sqlcipher/)). Without the PIN, nobody can read it.
- **Uninstalling never deletes your marks.**

> [!WARNING]
> **If you forget your PIN, your marks can't be recovered, by anyone, including the developer.** Keep the PIN somewhere safe, and make a backup now and then (**Settings → Backup → Export everything…**).

---

## Questions

<details>
<summary><b>Is it free?</b></summary>

Yes, for personal and non-commercial use, such as a teacher keeping their own classes. Commercial use, such as a company selling it or building it into a product, needs a revenue-share agreement. See the [PayBack License (PBL) v2.1](LICENSE).
</details>

<details>
<summary><b>Do I need a licence?</b></summary>

Yes. The app asks for a licence key (it looks like `BRN-XXXX-XXXX-XXXX-XXXX`) the first time it opens. It needs the internet to activate the key; after that, it checks once a day when the computer is online, and works offline for up to 30 days at a time. A key works on one computer (one Windows account) at a time. To move it to a new computer, write to support.avalio.lite@breren.com. Without a valid licence the app stays locked, but **Back up my data** still saves all your marks.
</details>

<details>
<summary><b>How do I update?</b></summary>

The app looks for a new version each time it opens, and every hour while it stays open, and shows a bar across the top of the window when one is out. Press **Update and restart**: it downloads the new version, checks that it really comes from avalio lite, puts it in place and opens again. **Skip this version** waits for the next one. Your marks and settings stay as they were. **Settings → Updates** turns these checks off once you are in the app, or looks straight away.
</details>

<details>
<summary><b>Does it work on Mac, Linux, tablets or phones?</b></summary>

No. avalio lite is a Windows app only.
</details>

<details>
<summary><b>Can I use it on two computers?</b></summary>

Yes. Put the portable version and your database folder on a USB stick, or export a backup on one computer and restore it on the other. **Open another database…** in Settings also opens a database file copied from elsewhere. The data moves freely, but a licence key works on one computer at a time, so each computer needs a key of its own.
</details>

<details>
<summary><b>How are final grades calculated?</b></summary>

See [How grades are worked out](#how-grades-are-worked-out) for a worked example, and the [user guide](docs/user-guide.md#columns) for every column type.
</details>

<details>
<summary><b>Can I bring my marks in from Excel?</b></summary>

Yes. **⋯ → Import from Excel…** reads pupils from an .xlsx, .xls or .ods file (by its **First name** and **Surname** headers, or from the first column when it has neither) and fills in marks under columns with matching titles. It asks before replacing marks already there.
</details>

<details>
<summary><b>Windows says it protected my PC when I open the app. Is that normal?</b></summary>

Yes, the first time you run a downloaded copy. The files aren't code-signed for Windows, so Windows warns. Click **More info → Run anyway**. The [user guide's Troubleshooting](docs/user-guide.md#troubleshooting) lists this and the other problems you might meet at first.
</details>

<details>
<summary><b>I found a bug or have an idea.</b></summary>

Open an issue on [GitHub](https://github.com/Ran-n/avalio-lite/issues) or [GitLab](https://gitlab.com/Ran-n/avalio-lite/-/issues). [CONTRIBUTING.md](CONTRIBUTING.md) says what to include.
</details>

---

## Run from source

You need Windows with the MSVC C++ build tools, [Rust](https://rustup.rs/) and [Strawberry Perl](https://strawberryperl.com/), plus [Inno Setup 6](https://jrsoftware.org/isinfo.php) if you also want the installer. Clone into a short path (OpenSSL's build fails on long ones), then, in PowerShell:

```powershell
git clone https://github.com/Ran-n/avalio-lite.git C:\src\avalio-lite
cd C:\src\avalio-lite
. .\scripts\use-perl.ps1   # Strawberry Perl first on PATH for this session
```

**Run it** straight from the source:

```powershell
cargo run --release        # builds (the first time compiles OpenSSL and takes a while), then opens the app
```

**Test it** with the default suite (the desktop tests are separate, see the development guide):

```powershell
cargo test --workspace     # logic, database, files and the headless UI, every crate
```

**Build it** once, then use the result like the portable release:

```powershell
cargo build --release      # writes target\release\avalio-lite.exe
```

`target\release\avalio-lite.exe` is the whole app in one file: run it from there or copy it anywhere. To get an installer instead, see [Building from source](docs/development.md#building-from-source), which also has the exact install commands for each tool.

---

## Contributing

Contributions are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to report a bug, suggest a feature or submit a change. Contributors are recorded in [CONTRIBUTORS](CONTRIBUTORS), which is also the license's revenue-share record.

---

## Technical details

The full technical documentation lives in separate files:

| Document | What's in it |
|---|---|
| [User guide](docs/user-guide.md) | Every feature in detail: column types and the grade formulas, accepted marks and limits, Excel import/export, keyboard shortcuts and `config.toml`, data and log locations, backups, PIN encryption (SQLCipher, AES-256) and how strong a PIN to choose, the licence and updates |
| [Development](docs/development.md) | Building from source (Rust, Strawberry Perl, Inno Setup), the test suites (headless UI, desktop pixel tests, golden files, coverage and mutation testing), the source layout, translations, schema migrations and releasing |
| [Design decisions](docs/design-decisions.md) | Why the code is laid out as it is: feature folders, the dependency rules, file sizes, the schema's normal form |
| [Contributing](CONTRIBUTING.md) | Reporting bugs, suggesting features, submitting changes and the commit style |
| [Contributors](CONTRIBUTORS) | Who has contributed, and the revenue shares the license records |
| [Changelog](CHANGELOG.md) | What changed in each version |
| [To do](TODO.md) | What is planned next |
| [Backlog](BACKLOG.md) | Ideas nobody plans yet |

**Built with:** [Rust](https://www.rust-lang.org/), [Slint](https://slint.dev/) 1.18 for the desktop UI, and [SQLite](https://sqlite.org/) through `rusqlite`, encrypted with [SQLCipher](https://www.zetetic.net/sqlcipher/) when a PIN is set. Dependency versions are defined in [Cargo.toml](Cargo.toml).

**Credits:** Slint is used under its Royalty-free Desktop, Mobile, and Web Applications License 2.0 (see Settings › About in the app); the icons are drawn for the app; the badges are from [shields.io](https://shields.io), with logos from [Simple Icons](https://simpleicons.org) (CC0); the installer's Galician texts are [Inno Setup's unofficial translation](https://jrsoftware.org/files/istrans/) by Julio Mojón Fuentes and Lorena García, modified, under the Inno Setup licence; the licence of every crate it is built with is listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

---

## License

[PayBack License (PBL) v2.1](LICENSE): free for personal and non-commercial use.

---

<div align="center">

<a href="https://breren.com"><img src="assets/breren-logo.svg" alt="Breren logo" width="56"></a>

Made by **[Breren](https://breren.com)**

</div>
