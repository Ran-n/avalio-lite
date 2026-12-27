/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/02 22:29:57.630220
+ Revised: 	2026/12/27 13:26:50.071732
*/

//! The view preferences and keyboard shortcuts kept in the settings file.

use std::collections::BTreeMap;

use jiff::Timestamp;

use super::AppState;
use avalio_lite_config::{AppConfig, Language, Preferences, PupilViewPin, SheetFilter, ThemeChoice, WindowPlace};
use avalio_lite_error::Result;
use avalio_lite_shortcuts::{Action, KeyCombo, ShortcutChangeError, ShortcutProblem, Shortcuts};

impl AppState {
    pub fn shortcuts(&self) -> &Shortcuts {
        &self.shortcuts
    }

    /// Puts `action` on `combo`; refused (`Shortcut(Clash)`) when another action has those keys.
    pub fn set_shortcut(&mut self, action: Action, combo: KeyCombo) -> std::result::Result<(), ShortcutChangeError> {
        let changed = self.shortcuts.with_change(action, combo).map_err(ShortcutChangeError::Shortcut)?;
        Ok(self.save_shortcuts(changed)?)
    }

    /// Puts `action` back on its default keys, unless another action has them now.
    pub fn reset_shortcut(&mut self, action: Action) -> std::result::Result<(), ShortcutChangeError> {
        self.set_shortcut(action, Shortcuts::defaults().combo(action))
    }

    pub fn reset_all_shortcuts(&mut self) -> Result<()> {
        self.save_shortcuts(Shortcuts::defaults())
    }

    /// Writes only the differences from the defaults, and takes the new shortcuts only once they are
    /// saved, so a failed save changes nothing.
    fn save_shortcuts(&mut self, shortcuts: Shortcuts) -> Result<()> {
        // the new shortcuts take effect only once they are saved
        self.update_config(|config| config.shortcuts = shortcuts.to_config())?;
        self.shortcuts = shortcuts;
        Ok(())
    }

    /// The ignored shortcut entries, once: the list is empty afterwards, so the banner shows once.
    pub fn take_shortcut_problems(&mut self) -> Vec<ShortcutProblem> {
        std::mem::take(&mut self.shortcut_problems)
    }

    /// The current view preferences: those of the chosen database's settings, else those last read
    /// from the settings file (e.g. when its database went missing), else the defaults. A version
    /// skipped, and a language picked, before a database was chosen are in them too.
    pub fn preferences(&self) -> Preferences {
        let mut preferences = self.settings().map(|config| config.preferences.clone()).unwrap_or_default();
        if let Some(skipped) = &self.pending_skip {
            preferences.skipped_version.clone_from(skipped);
        }
        if self.pending_language.is_some() {
            preferences.language = self.pending_language;
        }
        preferences
    }

    /// The `[shortcuts]` entries to keep when the settings are written for a newly chosen database.
    pub(super) fn shortcut_overrides(&self) -> BTreeMap<String, String> {
        self.settings().map(|config| config.shortcuts.clone()).unwrap_or_default()
    }

    pub(super) fn settings(&self) -> Option<&AppConfig> {
        self.config.as_ref().or(self.read.as_ref())
    }

    /// Takes the shortcuts from `config`, logging and keeping (for the banner) each ignored entry.
    pub(super) fn adopt_shortcuts(&mut self, config: &AppConfig) {
        let (shortcuts, problems) = Shortcuts::from_config(&config.shortcuts);
        for problem in &problems {
            log::warn!("ignored keyboard shortcut in the settings file, using the default: {problem}");
        }
        self.shortcuts = shortcuts;
        self.shortcut_problems = problems;
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "the yes/no value being saved or shown, not a switch between two behaviours"
    )]
    pub fn set_show_column_settings(&mut self, show: bool) -> Result<()> {
        self.update_preferences(|preferences| preferences.show_column_settings = show)
    }

    pub fn set_pupil_view_pin(&mut self, pin: PupilViewPin) -> Result<()> {
        self.update_preferences(|preferences| preferences.pupil_view_pin = pin)
    }

    /// Which pupils the sheet shows; only written when it changed.
    pub fn set_sheet_filter(&mut self, filter: SheetFilter) -> Result<()> {
        if self.preferences().sheet_filter == filter {
            return Ok(());
        }
        self.update_preferences(|preferences| preferences.sheet_filter = filter)
    }

    pub fn set_theme(&mut self, theme: ThemeChoice) -> Result<()> {
        self.update_preferences(|preferences| preferences.theme = Some(theme))
    }

    /// Before a database is chosen the language goes into the settings file there is (its database went
    /// missing, say), or, with none, is kept in memory and saved with the settings the choice writes.
    pub fn set_language(&mut self, language: Language) -> Result<()> {
        if self.config.is_none() {
            if let Some(mut read) = self.read.clone() {
                read.preferences.language = Some(language);
                self.store.save(&read)?;
                self.read = Some(read);
            } else {
                log::info!("the language is kept until a database is chosen");
                self.pending_language = Some(language);
            }
            return Ok(());
        }
        self.update_preferences(|preferences| preferences.language = Some(language))
    }

    /// The class that was open when the app last showed this database, if any.
    pub fn last_class(&self) -> Option<i64> {
        self.config().and_then(|config| config.last_class)
    }

    /// The evaluation last open in each class of this database (class id -> evaluation id). An entry
    /// whose class isn't a number (a hand-edited file) is left out.
    pub fn open_evaluations(&self) -> BTreeMap<i64, i64> {
        let entries = self.config().map(|config| config.open_evaluations.iter()).into_iter().flatten();
        entries.filter_map(|(class, evaluation)| Some((class.parse().ok()?, *evaluation))).collect()
    }

    /// Notes the open class and its open evaluation, for the next start; only written when they
    /// changed.
    pub fn set_last_open(&mut self, class_id: i64, evaluation_id: i64) -> Result<()> {
        if self.last_class() == Some(class_id) && self.open_evaluations().get(&class_id) == Some(&evaluation_id) {
            return Ok(());
        }
        self.update_config(|config| {
            config.last_class = Some(class_id);
            config.open_evaluations.insert(class_id.to_string(), evaluation_id);
        })
    }

    /// Forgets the open class and evaluations, when the database's contents were replaced under the same file.
    pub(super) fn forget_last_class(&mut self) -> Result<()> {
        if self.last_class().is_none() {
            return Ok(());
        }
        self.update_config(|config| {
            config.last_class = None;
            config.open_evaluations.clear();
        })
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "the yes/no value being saved or shown, not a switch between two behaviours"
    )]
    pub fn set_sidebar_collapsed(&mut self, collapsed: bool) -> Result<()> {
        self.update_preferences(|preferences| preferences.sidebar_collapsed = collapsed)
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "the yes/no value being saved or shown, not a switch between two behaviours"
    )]
    pub fn set_check_automatically(&mut self, check: bool) -> Result<()> {
        self.update_preferences(|preferences| preferences.check_automatically = check)
    }

    /// Notes when a successful check ended; a failed one isn't noted.
    pub fn set_last_check(&mut self, at: Timestamp) -> Result<()> {
        self.update_preferences(|preferences| preferences.last_check = Some(at.as_second()))
    }

    /// Notes the version now running; returns the one that ran before, if it was another.
    pub fn note_version(&mut self, version: &str) -> Result<Option<String>> {
        let before = self.preferences().last_run_version;
        if before.as_deref() == Some(version) {
            return Ok(None);
        }
        self.update_preferences(|preferences| preferences.last_run_version = Some(version.to_owned()))?;
        Ok(before)
    }

    /// Keeps why the update couldn't start, for the next start to say (`None` clears it).
    pub fn set_update_failed(&mut self, reason: Option<String>) -> Result<()> {
        self.update_preferences(|preferences| preferences.update_failed = reason)
    }

    /// Skips `version` and older ones; a later version is offered again. `None` stops skipping. Before
    /// a database is chosen it is kept in memory, and saved with the settings the choice writes.
    pub fn set_skipped_version(&mut self, version: Option<&semver::Version>) -> Result<()> {
        let version = version.and_then(|version| avalio_lite_config::checked_version(&version.to_string()));
        if self.config.is_none() {
            log::info!("the choice about skipping a version is kept until a database is chosen");
            self.pending_skip = Some(version);
            return Ok(());
        }
        self.update_preferences(|preferences| preferences.skipped_version = version)
    }

    /// Notes where the window is, for the next start; only written when it moved or changed size.
    pub fn set_window_place(&mut self, place: WindowPlace) -> Result<()> {
        if self.preferences().window == Some(place) {
            return Ok(());
        }
        self.update_preferences(|preferences| preferences.window = Some(place))
    }

    /// Applies `change` to the view preferences and saves them; refused until a database has been chosen.
    pub(super) fn update_preferences(&mut self, change: impl FnOnce(&mut Preferences)) -> Result<()> {
        self.update_config(|config| change(&mut config.preferences))
    }
}
