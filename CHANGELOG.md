<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 19:34:10.315159
+ Revised: 	2026/12/29 10:03:02.384934
-->

# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Clavren's client and protocol are pinned to the commit that replaced the old one when Clavren's history was rewritten, so the app can still be built from source. Their code is the same, and nothing in the app changes

## [0.19.0] - 2026-12-28

### Added

- The language can be changed on the first-run, PIN and licence screens, from the flag in the top right corner

### Changed

- The app looks for a new version two seconds after every start and then every hour, instead of once a day, so a new version shows as soon as the app is opened; a check that failed is made again after 15 minutes
- On the first-run, PIN and licence screens the app looks for a new version even with the automatic check off, and offers a skipped one, since Settings can't be opened there
- The flags in the list of languages have a clearer edge, so the white ones stand out on a light page
- The README picture of the backup settings shows the new text about updates
- Tests cover a version newer than the skipped one on the lock screen, a language chosen after a start with an error, and newer data met by a build from source. Nothing in the app changes
- The upgrade tests start from 0.6.0 too, the oldest release with an updater
- field-offset 0.3.8, which Slint brings in, in place of 0.3.7, withdrawn because safe code could use freed memory through it. Nothing in the app changes
- zbus 5.19.1 (RUSTSEC-2026-0724, a message that cuts a program off from D-Bus). Only Slint's Linux backend uses it, so it was never in the Windows app

### Fixed

- Changing the language while the licence was being checked let a second check start
- **Skip this version** and **Stop skipping**, pressed while a check for updates was running, were undone by its answer
- When setting a PIN or restoring a backup failed because another program held the database's file, a database without a PIN could end behind the lock screen, which called every PIN wrong until a restart
- When a restore or a PIN change failed and another program held both files, the next open or the next change could delete the only copy of the data, set aside as `.previous`
- Importing an Excel file with a space above or beside its table took the wrong row for the headers, so it added a pupil called "First name" and left out the marks
- A skipped version offered because a database needs it went away again at the next automatic check
- The first run logged false warnings about the last check for updates and the version that ran
- The README said the check for updates can be turned off, though the first-run, PIN and licence screens always make it

## [0.18.0] - 2026-12-25

### Added

- **Check for updates now** on the PIN, licence and first-run screens, which also offers a skipped version
- **Check again** on the licence screen
- The installer in Galician, Catalan, German, Spanish, French, Italian, Portuguese and Russian, besides English

### Changed

- The Excel export's **Columns** tab heads the kinds with **Type**, as the column's panel does
- The installer installs for all users by default, and *only for me* is the second choice
- The bar at the top says **Installing…** while a new version goes in place, and the window keeps responding
- The updater and the licence check trust the certificates Windows trusts, so they work on school networks that inspect HTTPS
- Tests share one way to know the first evaluation of a class, private functions are private, and the test-only ones are left out of the app. Nothing in it changes
- Opening the app while it is open brings its window to the front: two copies running at once could point the settings back at a database one of them had moved
- Columns of one evaluation can no longer be given the same title, which an import and a rounded column couldn't tell apart
- The license is now PBL v2.1; earlier releases stay under v2.0
- Upgrades from old releases can be tested before a release, in every way of installing and upgrading, on GitHub's machines (`gh workflow run upgrades.yml`, which tests the setup by itself too; see the development guide, which names the old releases that fail it for bugs fixed since). Nothing changes in the app
- The licence check uses Clavren's client 0.8, which uses `jiff`, and `chrono`, which is unmaintained (RUSTSEC-2026-0543), is no longer a direct dependency; Slint still brings it in
- The release tools are their own crates under `crates/tools/`, and a test checks the layer rules from the crates' dependencies (D15). Nothing changes in the app
- The window's wiring is split into one crate per feature under `crates/ui/`, over one crate that compiles the window and a shared window kit (D15). Nothing changes in the app
- The gradebook, backup, update and other rules are now their own crates under `crates/model/`, and the texts written in Rust one under `crates/ui/texts/` (D15). Nothing changes in the app
- The development guide says what the real mouse and keyboard tests need from the computer (an unlocked screen, nothing else coming to the front), and how to look at a draft release's files before signing them. Nothing in the app changes
- The sheet and the class list no longer decode every picture again on each redraw, and renaming a class no longer works out every class's figures again on each key, so filtering, moving columns and renaming are faster in large classes with pictures

### Fixed

- The box for a pupil's own rounding kept saying a number was wrong after it was put right
- The licence screen shown after 30 days without internet goes away by itself once the licence is renewed, instead of waiting for **Check again**
- A cancelled update whose connection then failed still showed that failure
- A window moved to another screen and maximised there opened maximised on the first one the next time
- On a screen with another scale than the main one (150 % beside 100 %, say), the window opened too large, past the edge of the screen
- In Chinese, the maximums were called proportions, and rounding to decimals was called rounding to whole numbers. A few wrong sentences in Latin and High Valyrian
- Saying no to Windows when removing an old copy showed a technical message in English in every language
- The sheet went on saying "Not saved" after the panel with the refused value had gone
- A power cut while the database was being moved left a copy in the new folder, or the original in the old one, for good, readable by anyone when there was no PIN. It is now deleted the next time the database opens
- A warning that the licence ends soon replaced the message about a wrong keyboard shortcut in the settings file
- A drop-down list with many options opened at the top instead of at the one in use
- Adding several pupils in a row while a column's panel was open put the second name in the column's title
- In Latin, the question before restoring a backup says that the backup replaces what is in the app; it said the opposite
- On the lock screen, a failed update says why after a wrong PIN, and the PIN can be typed right after closing the update bar with the keyboard
- The pupil view doesn't open while an update is being put in place, which ends in a restart
- The licence key can be typed when the licence screen appears while a shortcut is being changed, and an update can be installed from it after a pupil view
- Several classes can be typed in a row from the home page and from Settings
- A column's side panel shows what is saved after a visit to Settings, instead of the values it was opened with
- Turning the mouse wheel over a list in a side panel no longer changes how the year is graded or which column is rounded; those lists also let the shortcuts through while they are open
- With a PIN set, the warning that the licence ends soon or needs the internet is shown once the sheet is unlocked; it was only said behind the lock screen
- An update of a copy several people share no longer fails while one of them still has the version before last open; uninstalling is refused then too
- A copy installed for one user by 0.6.0 to 0.10.0 updates itself when another is installed for all users beside it, instead of upgrading that one
- The warning on the weights shows enough decimals to tell a total from 100 %: 99.999, no longer "100 %, not 100 %"
- Restoring or adding from a database file rescued after a crash brings its latest changes too, which are in the `-wal` file beside it
- The list of third-party licences names OpenSSL and SQLCipher, which are inside the app, and shows SQLCipher's licence in full
- The **Bonus test** and **Bonus group** switches show as on once pressed, and a second press turns them off
- Locking takes the sheet's last message away: the PIN screen showed it, and it could name a pupil
- A name half typed in the row for new pupils no longer goes along to another class
- The Final tab of a class with no final grade shows every pupil, whatever filter another class left on
- The line of figures under the class name fits the smallest window in every language: *Saves as you type* goes under them when there is no room
- Enter in a field of a settings panel leaves the panel its keys, so Escape closes it
- With **The higher counts, up to a bare pass**, a resit that passes always lifts the grade to a pass: out of 5 and rounded up from 0.6, it stopped at 2.5, which rounds down to a fail
- When a PIN change fails and the old database can't be put back, the file the message names is no longer deleted at the next start
- Moving the database never leaves half a copy under its name after a power cut, nor deletes a database set aside in the new folder
- Creating a database can be tried again after it failed; the empty file it left was refused as not being a database
- Another program's encrypted database is left alone when the PIN typed opens it, instead of being turned into avalio lite's
- An error cell in the first column of an imported file is counted once
- When someone else on the computer has updated the copy you share, **Update and restart** opens the new version instead of saying the file is in use
- **Remove the old copy** is no longer offered for a copy installed for all users on purpose, only for those the setups of 0.11.0 to 0.13.0 left behind
- Uninstalling while the app is open asks to close it first, instead of leaving the program behind
- The class title shows the open class after a rename; it kept the renamed one's name over the next class, and typing there renamed the wrong class
- Keyboard shortcuts, locking included, keep working with a menu open, and after a side panel closes, Enter leaves a field or whatever had the keyboard goes away
- Typing a pupil's name with their panel open no longer moves the keyboard to the panel
- An evaluation can be deleted with the keyboard
- The focus outline shows on filled buttons and on switches that are on
- Windows' questions and file pickers no longer go behind the app's window
- The bar about an old copy fits the smallest window
- The first-run, PIN and licence screens scroll on small screens, where their last buttons were cut off
- Some texts of the light theme, the dark theme's column tags and the small × and ‹ › on coloured bars had too little contrast
- A PIN typed in Settings no longer stays there after leaving the page
- A pupil who fails because of an evaluation that must be passed is marked with a ✗ and in words, not only by colour, and with a note in the exported year
- The Final tab and the pupil's page show an evaluation's grade as provisional while its test weights don't add up to 100 %
- Typing on the Final tab no longer works out every class again on each key
- The tab of the open evaluation is always in view, however many there are
- The **Rounds** list of a rounded column has a name for screen readers
- An update that was offered is offered again at the next start, not a day later
- A last update check dated in the future no longer stops the automatic ones
- The search for the version a newer database needs is tried again until it gets an answer
- A licence check that fails no longer locks a licensed app
- An ended or cancelled licence leaves the field to type a new key
- Licence warnings and dates are refreshed every hour, instead of staying as they were at the start
- Quitting waits at most 5 s for the licence server, instead of up to 15
- The licence screen, the README and the user guide say where to ask for a licence key; it doesn't come by email
- A sheet exported in Catalan can be imported again: its **Nom** header, French for surname, swapped the names
- An evaluation is passed or failed after a resit by its own rounding, as on its sheet: a pass at 4.6, rounded to 5, became a fail after a better resit of 4.8
- A resit just under half of a maximum other than 10 no longer passes
- Pupils are numbered by surname and then first name, so Pérez, Bea comes before Pérez López, Ana
- Names typed with any accent as a separate mark (ș, ă, č, å, ễ) match and sort as the same name typed normally
- Shortcut names in the settings file are read whatever their capitals, as their keys are
- The log no longer holds the name of a pupil an import found twice in the class, nor a class name, column title or number that was refused
- The copy of a database left by an interrupted PIN change is no longer deleted after a new database is created beside it: it is put back, or kept under a name of its own
- Another program's database is refused as not being avalio lite's, whatever version number it carries
- A backup file marked read-only can be restored and added from
- Two pupils of the same name in a backup are both added as new when there is one of that name here; one of them was joined to that pupil by the order they were read in
- The exported year says on its **Final grade** header that the grades can still change, as the screen does
- Importing a sheet exported while its weights didn't add up to 100 % no longer adds the note under the marks as a pupil
- A cell shown as a percentage in an .xlsx file is imported as the number it shows, 85 for 85 %, instead of 0.85
- A stray value in a workbook's last rows no longer makes an import use gigabytes of memory
- The user guide names the settings, messages and files as the app does, and the development guide's commands and paths match the crates
- Wrong or odd wording in ten languages, among them Galician, German, Portuguese and Basque; notes have one name in each language; French no longer breaks a line before its punctuation; the German shortcuts say **Strg**
- With `AVALIO_LITE_CONFIG_DIR` set, the licence is kept in that folder too, as the development guide says, so trying the app or running its tests no longer touches the real one
- The licence works with a wrong computer clock: a clock set ahead no longer locks the app, and one set back gains no extra days offline
- The page of a public Wi-Fi or a proxy, answering in the licence server's place, no longer removes the saved licence
- Two copies of the app open at once no longer overwrite each other's licence
- One very long note no longer stops a class from being exported to Excel: a text over Excel's limit of 32,767 characters is cut in the file, and the message says how many were cut and where the first one is
- **Skip this version** on the first-run screen no longer shows an error, and the skip is kept once a database is chosen

### Security

- The step of an update that runs as administrator checks the download before writing it beside the program, so it can't be led to show a file only administrators may read
- The step of an update that runs as administrator replaces only avalio lite itself, and only with a newer version whose signature it checks
- The release script checks which workflow, tag and commit built each file before signing it

## [0.17.0] - 2026-12-24

### Added

- A class can have several **evaluations**, shown as tabs over its sheet. **+ Evaluation** adds the next one with the same pupils, columns, weights and settings and empty marks, and each can then be changed on its own, named or deleted. The classes you have become one evaluation each, with nothing changed. Duplicating a class and adding classes from a backup bring all their evaluations. Files saved by this version can't be opened by older ones
- A **Final** tab, in classes with two or more evaluations, with each evaluation's final grade, the year's grade (their mean, or the mean so far) and its rounding. Each evaluation can have its own weight, and can be one that **must be passed** for the year to be
- **Resits** of an evaluation and a **year exam**, in columns shown from the Final tab's settings. The teacher chooses what counts after a fail (the new mark by default) and after a pass (the higher by default)
- Exporting to Excel and showing a pupil their grades work on the Final tab too, with the year's grades

### Changed

- The file name offered for an Excel export includes the open tab's name once a class has several evaluations
- A class's card on Home shows the year's average and counts once it has several evaluations
- The checks CI runs (Clippy, formatting, the default tests on Windows, and cargo audit) are one script, `scripts/ci.sh`, which runs on the PC before each push; GitHub runs it only for pull requests and by hand. Nothing in the app changes
- The README's screenshots show the row of evaluation tabs over the sheet
- Releases are published on GitHub and GitLab only, no longer on Codeberg: the README, the guides and `scripts/release.ps1` name only those two. The app's update check, which never asked Codeberg, is unchanged
- The tests that use the real mouse and keyboard can also run on a GitHub Windows machine, started by hand (`.github/workflows/real-input.yml`). Nothing in the app changes

## [0.16.1] - 2026-12-21

### Changed

- Tests cover the window kept hidden until its first frame (a paint while hidden, a second paint, a window closed or out of reach), Russian plurals from 11 to 14 and the user names the screenshot guard looks for, so branch coverage stays above its 92 % gate. Nothing changes in the app

### Fixed

- On a Windows set to dark, the first-run screen opens dark too, and so does every screen until you pick a look in Settings: the app asked the window before it was on the screen, which always said light
- The window no longer flashes white for a moment as it opens: it stays hidden until its first frame is drawn, at most two seconds

## [0.16.0] - 2026-12-21

### Added

- **N pass thanks to rounding** under the class name counts the pupils whose final grade fails but whose rounded one passes; click it to show only them
- A pupil can have their own **Round up from**: click their mark in a Rounded column and type it, such as 0.4, to help one pupil up without changing the column. The mark is outlined with that number beside it, and an Excel export puts it in a note. It is kept in backups and in class copies with marks. Files saved by this version can't be opened by older ones
- Click **N passing** or **N failing** under the class name to show only those pupils; **Show all pupils**, or a second click, brings everyone back. The choice is remembered between classes and runs

### Changed

- Who passes is decided by the rounded final grade when the class has a rounded column of its final grade (with rounding to whole marks, a 4.6 passes), on the sheet and on the Home cards. The class average stays the average of the final grades
- The rendered desktop tests run at 100 % display scale only: the 125 % and 150 % screenshots, `AVALIO_TEST_SCALE` and their two runs in the release check are gone. Nothing changes in the app
- Dates and times are handled by jiff instead of chrono, which is no longer maintained (RUSTSEC-2026-0543). Nothing looks different: the same dates, log times and backup names. chrono stays only where the licence check hands over its times, until Clavren moves too
- A Rounded column rounds the number its source shows: a grade shown as 4.50 goes up to 5, also when it is 4.497 behind the two decimals. No mark goes down by this
- Two classes can't have names that differ only in capitals or spaces (*1A* and *1a*), as pupils' names already worked. Such classes made before stay
- An import from Excel is refused when a name in the file is shared by several pupils of the class, instead of filling in the marks of one of them
- **Ctrl+PageDown** and the other shortcuts work while the rounding box is open
- The grey small print is darker (lighter in the dark look), easier to read
- The licence's dates are written as each language writes them, such as 30 June 2027 or 30.06.2027
- The release workflow runs fixed versions of its tools
- The code is a Cargo workspace: the app is the crate `crates/app/avalio-lite`, the first step of splitting it into one crate per part (decision D15). Nothing changes in the app
- The platform layer is its own crates (D15): the error type, file moves, settings, database, log and Win32 calls, under `crates/platform/`. Run every crate's tests with `cargo test --workspace`. Nothing changes in the app
- Tests cover a sheet without a final grade, a one-column export, a start with no database chosen and a migration run without recording its version, so branch coverage stays above its 92 % gate. Nothing changes in the app

### Fixed

- If the computer stopped in the middle of setting, changing or removing the PIN, or of restoring a backup, the next start said the database was missing although it was whole beside its place. It is put back by itself now
- A database brought up to date over several versions is updated in one go: a failure halfway leaves the file as it was
- Keyboard shortcuts stopped after the sheet was drawn again with the cursor in a cell, for example after changing class twice with Ctrl+PageDown
- The *showing only* filter stays on when adding a pupil or importing fails
- Buttons in Settings ran past their card in several languages; they continue on a second line
- The lock screen shows the app's own messages, such as a shortcut that couldn't be saved
- Screen readers say which theme, language and PIN choice is in use, which page is open, and which pupil, shortcut or folder a repeated button is for
- Wordings corrected in most languages: among others, *group* texts use the language's own word for a test, and adding classes from a backup in Chinese and Russian says *pupils* were already here, not classes
- Uninstalling removes the old program file an in-app update could leave in the app's folder

### Security

- The update of a copy installed for all users is checked, with administrator rights, against the hash its signature proved, not one read again from the downloaded file
- A setup for all users started by an old version opens the app as you, not as administrator

## [0.15.0] - 2026-12-09

### Added

- **Round up from** in a rounded column's settings: the part of the last place from which a mark goes up. It starts at 0.5 (4.5 → 5, as before); set 0.6 and 4.5 becomes 4 while 4.6 becomes 5. The header shows it when it isn't 0.5, and the Excel export lists it on the Columns tab. Rounded columns made before keep rounding half up

### Changed

- The rendered desktop tests run at 100 %, 125 % and 150 % display scale without changing the display's own: `AVALIO_TEST_SCALE` draws the app at the scale given. The release check runs all three
- The window is sized at its screen's own scale when it opens, so it fits the work area even when drawn at another scale

### Security

- Importing a crafted `.xls`, `.xlsb` or `.ods` file can no longer crash the app or use up its memory (calamine 0.39, RUSTSEC-2026-0628)
- serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659)

## [0.14.0] - 2026-12-02

### Changed

- A **group** shows as one block, like merged cells in a spreadsheet: the group's name on a band across its parts and its own mark, which now reads *Mark* and comes after the parts. The block moves as one (drag the band, or **Move left** / **Move right** on the group), a part moves only among its group's parts, and another column dropped inside a block lands at its edge, so nothing ends up between a group's columns. The band has its own **+ Add part**, and **‹** / **›** to fold the parts away so only the mark shows and back, without opening the settings; they stay in view on a group wider than the window. Files from 0.13 get their groups' parts gathered right before each group when they open; no mark changes
- *Updated to avalio lite X.Y.Z.* now shows in the bar across the top of the window, where new versions are offered, with a × to close it, instead of on the home page

### Fixed

- Clicking a mark that is already in view no longer scrolls the sheet sideways and hides the pupils' names

### Security

- Updated curve25519-dalek to 5.1.0 (RUSTSEC-2026-0620, wrong results in its AVX-512 backend, used by the update signature check) and url to 2.5.9 (RUSTSEC-2026-0592)

## [0.13.1] - 2026-12-01

### Fixed

- A copy installed **for all users** (offered by the installers up to 0.10.0) is upgraded in place again. The installers of 0.11.0 to 0.13.0 put a second copy for one Windows account beside it instead and left the old one, so its icons kept opening the old version, which then asked where to keep the data and couldn't open the newer database. The installer asks *for me only* or *for all users* again, *for me only* first
- **Update and restart** works for a copy installed for all users too: when the program's folder needs administrator rights, Windows asks for them, and the update is checked again against its verified hash before it is put in place. Until now it stopped with *its folder can't be written to*
- A database made by a newer version (on the PIN screen, at start, in setup or a restore) makes the app look for that version at once, even with automatic checks off or the version skipped, so the bar above every screen offers **Update and restart** without opening anything
- The copy that was put beside an old all-users one finds it at start and offers **Remove the old copy**, which runs its uninstaller (Windows asks for administrator rights first). Your classes and marks are never in the program's folder and stay as they are

## [0.13.0] - 2026-11-30

### Added

- **Group** columns, for marks made of several parts such as projects: each part is marked out of its own maximum (one out of 10, another out of 100), and the group's mark is the mean of the marked parts, shown out of the group's own maximum. Only the group counts towards the final grade, with the % you give it, like a test (it can be a bonus too). **+ Add part** in the group's settings adds one more next to it, and **Show the parts** folds them away so the sheet shows only the group. Deleting a group keeps its parts and their marks as tests weighing 0 %. Excel exports list each part's group
- A **✓** button at the start of the row for adding a pupil, shown once a name is typed: it adds the pupil as Enter in the surname does

### Changed

- In a window too low for all of a column's settings, the settings panel scrolls them and fades out at the bottom; **Move** and **Delete** stay in view

## [0.12.0] - 2026-11-29

### Added

- A **Home** page, where the app now opens: a card for each class with its pupils, class average and how many pass or fail, and a **New class** card. With no classes yet, it shows three steps to get started. **Home** is always at the top of the sidebar
- Classes can have a picture: the round button before the class name on the sheet chooses, changes or removes it. It shows on the class's Home card and in the sidebar, and the class's initials show when there is none. Class pictures are kept in the database like pupils' pictures, are copied when a class is duplicated, and come along when classes are added from a backup
- A **✓** button on the cell being typed in finishes the edit and says everything is saved, or that the last change wasn't
- **Settings → PIN and encryption → Showing pupils their grades**: ask for the PIN before each pupil (as before), or only to go back to the sheet
- Spanish, Catalan, Basque, Portuguese, French, Italian, German, Russian, Chinese, Esperanto, Latin and High Valyrian. The new translations are machine-made and await review by native speakers
- **Settings → Language** opens a list of the languages, each with its flag
- The **Light** and **Dark** buttons in Settings show a sun and a moon

### Changed

- The update bar is at the very top of the window, above every screen

### Removed

- The "no class" page; Home takes its place

## [0.11.0] - 2026-11-26

### Added

- **⋯ → Show a pupil their grades…**: pick a pupil from a list that shows each one's picture, number and name, and the whole window shows only that pupil's own marks and grades in the class. **Next pupil** goes on by number and **Back to the list** lets you pick anyone. With a PIN, it is asked before each pupil's grades and before going back to the sheet, and never to go back to the list
- Pupils can have a picture: the round button at the start of each row opens a panel to choose, change or remove it. Pictures are kept in the database (encrypted with the PIN, and in backups), as a small square without the photo's location or camera details
- Added a Troubleshooting section to the user guide
- The app asks GitHub and GitLab for new versions at the same time, so one of them being down or slow no longer stops updates
- **Settings → Updates** shows the running version and what the last check found, with the time; **Stop skipping** offers a skipped version again
- While an update downloads, the bar shows how far it has come, and **Cancel** stops it
- `avalio-lite --version` prints the version
- **Settings → About**: the version, who makes the app (Breren), its licence, the licences of the code it is built with, and links to the source, all versions, what's new and support
- The window opens where it was when the app last closed, at the same size, maximised if it was; a place no longer on any screen falls back to the centre of the screen
- Releases are built by CI from the tag, with build provenance, and each file has a `.b3` checksum next to it

### Changed

- The update bar's buttons are **Update and restart**, **Skip this version** and × (hidden until the next start); **What's new** is gone, and the release page is named in any error instead
- Installed and portable copies update the same way: the new program takes the running one's place and opens again, and an installed copy keeps its entry in Windows' installed apps at the new version
- Release files are named `avalio-lite-<version>-windows-x86_64-portable.exe` and `-setup.exe`; the old names are still published until 2027-05-15, so copies from 0.6.0 to 0.10.0 can update themselves to this version
- The settings file lives in `%APPDATA%\Breren\avalio-lite`, beside the licence; the first start moves it there from `%APPDATA%\avalio-lite`, and keeps using the old folder if the move fails
- The installer and Windows' installed apps name Breren as the publisher
- The installer installs for the current user only, never asks for administrator rights, and leaves the desktop shortcut unticked
- The name shown in Windows' installed apps, the Start menu, the title bar, messages, `--version` and release titles is **avalio lite**; program and file names stay `avalio-lite`, and an upgrade removes the old hyphen-named shortcuts
- Release signatures are in minisign's format (`.minisig`), so a download can be checked with `minisign -Vm`; the README lists the two release keys. The older-named copies keep their `.sig` for 0.6.0 to 0.10.0
- The column a rounded column takes its number from is kept in a table of its own; the first start after this update keeps a copy of the database as it was, and a rounding linked to a column it may not round shows no value until it is linked again
- The first automatic check is a minute after the app opens; after a failed one the next is an hour later, not a day
- Every README screenshot follows the reader's light or dark mode, the Galician one too, on GitHub, GitLab and Codeberg alike
- The desktop tests keep the app's window hidden, off the screen, the taskbar and Alt+Tab, unless `AVALIO_LITE_SHOW_TEST_WINDOW=1` asks to see it

### Fixed

- A debug build no longer prints hundreds of linker warnings about OpenSSL's missing debug file (LNK4099)

### Security

- An update's checksum and signature are checked before the update itself is downloaded, and the signature now covers the version too, so an older genuine release can't be passed off as a newer one
- A second, backup release key is built in, so a lost or stolen key can be replaced by an update
- Removed a leaked licence key from the repository history (test screenshots); the key is revoked

## [0.10.0] - 2026-11-15

### Added

- The sheet says **✓ Saved** under the class name after every change, or **Not saved** if one failed, and Ctrl+S confirms that everything is saved

### Changed

- The database itself now refuses a class without a name or a pupil without a first name, as the app always has; the first start after this update keeps a copy of the database as it was (`avalio-lite.db.before-update`)

### Fixed

- Choosing the database the app is using as a backup to restore or add classes from is refused with a message, instead of putting back an older state of it and losing what was typed since the app opened
- The daily check for updates no longer switches **Update now** back on while an update is downloading
- A release whose page isn't an `https://` web address is refused, so **What's new** can only ever open a web page

### Security

- Dependencies updated to their latest compatible versions

## [0.9.1] - 2026-11-13

### Changed

- The bar that says a new version is out sits across the top of the window, like other programs' notification bars, instead of above the marks

### Fixed

- Checking for updates in Settings shows the new version's bar there at once, not only after going back to a class

## [0.9.0] - 2026-11-12

### Added

- Pupils typed surname first, as in "Pérez López, Ana", get their first name and surname in the right columns when you update, also in older backups you restore or add from; other names stay as they were
- The first start after an update that changes the database keeps a copy of it as it was (`avalio-lite.db.before-update`)
- Importing a file with one name column splits names written surname first ("Pérez López, Ana"), so they find their pupil instead of making a second one
- The import report says how many rows were skipped for having no first name
- The class you had open is open again at the next start

### Changed

- Error messages about updates, the licence, opening a web page and background work are worded for you in your language; the technical details go to the log
- A new column of any kind gets a title no other column has ("Final grade 2"), so the rounded column's list can tell them apart
- Switching the language rewords the update bar and the licence card straight away
- A screen reader hears which folder each Browse… button is for, and when a mark isn't valid
- The log also keeps errors reported by the libraries the app uses
- The database itself keeps the limits on weights and maximum scores, and keeps every class's name columns

### Fixed

- Closing the app during an update download no longer keeps it running unseen for up to 10 minutes, and a portable copy's exe is only swapped right before it restarts
- Work in the background that failed unexpectedly no longer leaves a button greyed out for good
- A failed or cut-off update download is deleted instead of left next to the app; the installer is checked again just before it runs
- A failed portable update that couldn't put the old exe back says where it is, so it can be renamed back
- Copies a crash could leave while a PIN was being changed or a backup restored are deleted the next time the database opens
- Settings are flushed to the disk before they replace the old file, so a power cut can't leave them empty
- An update check that fails by itself no longer shows an error banner, and one noted in the future (a clock once set ahead) no longer stops the daily check
- GitHub refusing a request is no longer reported as "asks to wait"
- A database moved to another folder whose old copy couldn't be deleted is no longer reported as not moved
- A folder typed without its drive is refused instead of putting the database wherever the app was started from
- A database file that can't be read is no longer reported as having a wrong PIN
- Import reads a sheet whose table doesn't start at A1
- Export names a file after a class like "NUL.x" so Windows can save it
- Adding classes from a large backup no longer slows down with each pupil
- Number of decimals no longer accepts "+2"
- Panics are written to the log
- Two security fixes in the libraries for reading Excel files and for the database: calamine 0.38 (RUSTSEC-2026-0436, a crash and runaway memory on a malformed .xls) and SQLCipher 4.20 with SQLite 3.54.1 (RUSTSEC-2026-0502)

## [0.8.0] - 2026-11-12

### Added

- Pupils have a first name and a surname, in two columns you edit and resize separately; menus list them by surname, and Excel export and import keep the two apart (a file with one name column still imports)
- First name and Surname move like any other column, in each class on its own; the remove button now sits at the start of each row
- Drag a column's header to move it anywhere in the sheet

## [0.7.0] - 2026-11-10

### Added

- Drag a column's edge to set its width (double-click resets it, Shift+← / Shift+→ on a focused header steps it); each class keeps its widths, in duplicates and backups too
- Enter in a mark moves to the next pupil's cell in the same column; Enter in a name or setting ends the editing

### Fixed

- Long text in a field scrolls to keep the cursor in view, shows its start again when you leave it, and the cursor again when you come back to the window
- A class without columns has a header row again, so its pupil column can be resized
- A cell taking the focus on a sheet wider than the window scrolls fully into view: the focus border of a cell in the last column, and a pupil's remove button, no longer stay hidden past the sheet's edge
- A desktop test whose window never shows closes the app instead of leaving it open, which kept the test run from finishing

## [0.6.0] - 2026-11-09

### Added

- avalio-lite now needs a licence key: enter it once and the app works offline for up to 30 days between checks. While it is locked you can still back up your data
- The app confirms its licence once a day in the background, warns a few days before it would lock, and shows the licence in Settings → Licence
- The app looks for a new version once a day and says so in a bar above the sheet, with **What's new** and **Hide**; Settings → Updates turns this off, and its **Check now** looks straight away
- **Update now** downloads the new version, checks its signature, and installs it (installed copy) or replaces the exe (portable copy), then opens the app again; the next start says which version it is now
- Every release file comes with a `.sig` signature, which the app checks before using a download

### Changed

- Messages on the Settings page stay above the cards, so a result from a card further down is seen without scrolling up
- The desktop tests tell the window it is the active one before each capture, so a window brought to the front during a run no longer changes the images
- The desktop tests type text from the app's own thread, so no typed character is lost, and wait for a closed Windows dialog to go instead of a fixed half second
- Desktop test baselines re-recorded at 125 % and 150 % for the licence, update and Settings screens

### Fixed

- A copy set up and updated in the same session now says "Updated to …" at its next start

## [0.5.0] - 2026-11-03

### Added

- ⋯ → Duplicate class, with or without its pupils and marks; the copy is named e.g. "1A (2)" and opens at once
- The sidebar folds to a narrow strip of icons with the « button or Ctrl+B, giving the sheet more width; the choice is remembered
- ‹ and › in a column's settings panel, and Alt+← / Alt+→, open the next or previous column's settings without closing the panel
- Ctrl+← and Ctrl+→ move a column left or right while its settings panel is open
- Desktop test baselines for 125 % and 150 % display scaling

### Changed

- The app's core state moved out of the UI code and was split by concern; no visible change
- Source reorganised by feature; no visible change
- Tests strengthened after mutation testing: every mutant in the grade calculation, columns, cells, migrations, file moves, PIN rules, languages and app state is caught
- The desktop tests open the window on the primary monitor, so the display scale they test no longer depends on where the mouse is; a test also guards the module dependency rules

### Fixed

- The sheet's menus no longer stay open, partly cut off, when the window is resized
- Escape now closes a column's settings panel after a click in it and from every one of its fields
- The window no longer opens partly off-screen on smaller or scaled displays: it opens centred on the current screen, sized to fit, and maximised when the screen is too small

## [0.4.0] - 2026-11-02

### Added

- A pupil who is in no class (they left their last class, or their only class was deleted) is marked "no class" in **⋯ → Add from another class**, with × to delete them for good after a confirmation
- Menus work from the keyboard: the first option is focused when one opens, arrows move, Enter picks, Esc closes; a column's settings panel focuses its title when it opens and closes with Esc
- Enter in the Repeat PIN field of Settings sets or changes the PIN, like the button
- Screen readers read calculated marks (and whether they are provisional)
- The log is set aside as `avalio-lite.log.1` once it passes 5 MB, when the app starts

### Changed

- Calculated marks are shown rounded half up (6.125 shows 6.13, as a rounded column does), and pass or fail by the mark shown: a final grade that shows as 5 out of 10 passes
- Scores, weights and maximums accept only plain numbers (digits with one decimal point or comma, and a minus sign); `1e1` or `+5` no longer count as numbers
- A test's weight goes up to 1000 %, a maximum up to 10 000
- Classes, and the pupils offered in **Add from another class**, are listed alphabetically ignoring accents and case ("Álvaro" with the A's, Ñ after N); a class's own pupils keep their order. Names in another case ("ÁLVARO", "álvaro"), or with accents stored as separate marks, are recognised as the same name in imports and backups
- Errors are told in plain words in the app's language, without the technical text behind them (which goes to the log), and show on the page that is open
- Percentages are written "50 %" in Galician

### Fixed

- Changing, setting or removing the PIN, or restoring a backup, deleted the previous database even when the new one then failed to open; the previous one is now put back, or, if another program holds the files, kept aside and named in the message
- A database file that was empty, cut short or not an avalio-lite database was set up as a new, empty one; it is now reported, and choosing such a file changes nothing
- A settings file that couldn't be read was overwritten; it is now kept as `config.toml.bad`
- Moving the logs could leave the log and the settings pointing at different folders when saving the settings failed; the log is now moved back (if even that fails, the log says where it is). Moving a large log no longer leaves the old `.1` log behind
- A move that failed part way left a partial copy behind; a copy is now checked before the original is deleted
- Adding classes from a backup failed when it had two pupils with the same name as one pupil already here, and could join two of its pupils into one
- A backup copy cut short (a full disk) was left next to the database
- Imported times of day became the date 1899-12-31, negative durations read "-1:-30:-05", and numbers worked out by Excel formulas kept their binary noise (7.299999999999999)
- A workbook that made the reader fail inside would have closed the app; it is now reported as a file that can't be read
- After deleting "Test 1", the next new test was called "Test 2" a second time
- A damaged plain database said "Wrong PIN"
- Deleting a class, column or pupil that was already gone reported success
- After restoring a backup or opening another database, an open column panel could attach to an unrelated column of the new file
- A name that was briefly empty or taken while being retyped left the field out of step with what was saved; leaving the field now puts the saved name back
- A new class or pupil name that was refused was cleared from the field
- Some errors and hints (Ctrl+L without a PIN, a failed theme change from the sheet) were shown on a page that wasn't open
- Galician messages for one class or pupil used the plural verb

## [0.3.0] - 2026-11-01

### Added

- Keyboard shortcuts for the theme (Ctrl+Shift+D), weights and scales (Ctrl+H), Settings (Ctrl+,) and switching classes (Ctrl+PageDown/PageUp), alongside Ctrl+L to lock; listed in Settings and changeable in config.toml under `[shortcuts]`, with bad entries reported and replaced by their defaults
- Keyboard shortcuts can be changed (press Change, then the new keys) and reset, one or all, in Settings; plain letters, Ctrl+Alt (AltGr), the text-editing keys Ctrl+A/C/V/X/Y/Z and keys another shortcut has are refused with the reason
- Settings → Backup → Export everything…: saves the whole database to one .avalio file, encrypted with the PIN when there is one
- Settings → Backup → Restore from a backup…: replaces the app's data with an .avalio backup, keeping the current PIN; a backup made with another PIN asks for it in the card
- Settings → Backup → Add classes from a backup…: copies another backup's classes into the app, with their pupils and marks; a taken class name gets " (2)", and a pupil already here with the same name is joined
- The avalio-lite logo (a marking tick on the accent tile) in the sidebar, first-run and lock screens, the window and taskbar, the program file, the installer and the README
- Export to Excel… in the sheet's ⋯ menu: saves the sheet as an .xlsx workbook, marks as numbers, with a second tab listing each column's settings and a note when the final grades are provisional
- Import from Excel… in the sheet's ⋯ menu: adds the pupils of an .xlsx, .xls or .ods file to the class and fills the marks under columns with the same titles, asking before it replaces any

### Changed

- Line coverage raised to 98 % and the gate with it; the coverage script lists the few lines left uncovered on purpose, and a desktop test now runs the real exe with its Windows dialogs
- The coverage gate checks branches (92 %) as well as lines, on the nightly toolchain; release.ps1 runs both, and the coverage script's -Branches mode, which never worked, now does
- Tests strengthened after mutation testing (cargo-mutants, configured in `.cargo/mutants.toml`)

### Fixed

- When the database had gone missing, finishing setup saved the default language and theme over the chosen ones; the settings file's preferences (and shortcuts) are now kept
- A greyed-out button could still be pressed through a screen reader

## [0.2.1] - 2026-10-29

### Fixed

- Screen readers couldn't press the lock screen's on-screen keys (numbers, letters, symbols, erase, unlock)

### Changed

- The README links the release downloads on GitHub, GitLab and Codeberg and lists publishing them as a release step

## [0.2.0] - 2026-10-29

### Added

- Letter and symbol keys on the lock screen: "ABC" switches the on-screen keypad to a letter keyboard (with ñ, capitals and space) and "#+=" to two pages of symbols, so password PINs can be clicked too; "123" switches back; the unlock button now sits next to the PIN field
- "Forgot the PIN?" on the lock screen: leaves it for the setup screen to open another database or start a new one, leaving the locked file untouched; "Back to the lock screen" returns, and a running guess wait keeps running
- The database file itself refuses typed values in final grade, average and rounded columns, and drops any already there (migration 004)

### Fixed

- A PIN change that couldn't finish swapping the files could leave the database renamed aside and open an empty one in its place; the original is now always put back, and the app never creates a file when reopening after a re-key
- A PIN change that succeeded but couldn't delete the old file was reported as failed and left the app asking for the old PIN; it now opens with the new PIN and reports only the leftover file
- Unlocking a database whose file has gone (e.g. on an unplugged drive) repeated "doesn't exist" forever; it now shows the setup screen, as a restart would
- After renaming a pupil or a class, the remove and delete questions (and the screen-reader label of the pupil's cells) still used the old name

## [0.1.0] - 2026-10-28

### Added

- Native Windows app (Rust + Slint): one spreadsheet-style sheet per class, rows = pupils, saved as you type
- Pupils shared between classes: renaming applies everywhere, removing from one class deletes only its marks
- Column kinds: info, test (score out of a maximum, weight %, optional bonus), final grade, average, rounded
- Weight check: final grades turn provisional with a warning while normal tests don't add up to 100 %
- Class summary: pupil count, class average, passing and failing
- Column settings panel, hideable weights and scales, "+ Add pupil" / "+ Add column" / "⋯" menus
- Light and dark theme, following Windows until chosen
- Galician and English interface, following Windows until chosen; decimal comma in Galician
- Optional PIN (4–128 characters, digits or letters) that encrypts the whole database with SQLCipher; lock screen, Ctrl+L, guess limiting; the PIN is wiped from memory on lock, quit and change
- User-chosen database and log folders, movable later (copy, verify, switch, delete); open another database
- The database file itself enforces that cells belong to pupils of their class and that rounded columns round a column of their own class (migration 003)
- Keyboard access: Tab reaches every button, Enter or Space presses it; screen readers can press them too
- Portable exe and per-user Inno Setup installer, both versioned, from `scripts/release.ps1`
