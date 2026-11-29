// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/10/28 15:53:06.324440
//+ Revised: 	2026/11/28 21:41:43.919835
// -----------------------------------------------------------------------------

//! Helpers shared by the integration tests. Each test binary uses only some of them.
#![expect(dead_code, reason = "every test binary includes this module and uses only some of its helpers")]

pub mod controls;
pub mod event_loop;
pub mod http;
pub mod licence;
pub mod logo;
pub mod releases;
pub mod scratch;
pub mod win32;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};

use slint::ComponentHandle;

use avalio_lite::app::{self, Ports, Session};
use avalio_lite::i18n::Language;
use avalio_lite::platform::config::{ConfigStore, DATABASE_FILE_NAME};
use avalio_lite::platform::logging::FileLogger;
use avalio_lite::state::AppState;
use avalio_lite::update::source::{FixedRelease, SharedSource};
use avalio_lite::update::target::Build;
use avalio_lite::window::dialogs::{Dialogs, FileKind};
use avalio_lite::window::worker::{Done, InlineWorker, Job, Payload, Worker};
use clavren_client::Client;
use licence::FakeLicence;
use log::LevelFilter;
use releases::Running;
use tempfile::TempDir;

/// A scratch folder holding the settings, database and logs of one test.
pub struct Fixture {
    pub root: TempDir,
}

impl Fixture {
    pub fn new() -> Self {
        Self { root: scratch::scratch_dir() }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    pub fn store(&self) -> ConfigStore {
        ConfigStore::in_dir(&self.path("config"))
    }

    /// Automatic update checks off, for tests that run the real `launch`: it would otherwise ask
    /// the real GitHub, and no test touches the network.
    pub fn without_update_checks(&self) {
        let mut config = self.store().load().unwrap().unwrap();
        config.preferences.check_automatically = false;
        self.store().save(&config).unwrap();
    }

    /// Where `set_up` puts the database.
    pub fn database(&self) -> PathBuf {
        self.path("data").join(DATABASE_FILE_NAME)
    }

    pub fn state(&self) -> AppState {
        AppState::new(self.store(), leaked_logger())
    }

    /// A state with a fresh, unencrypted database in `data` and logs in `logs`.
    pub fn set_up(&self) -> AppState {
        let mut state = self.state();
        state.create_database(&self.path("data"), &self.path("logs")).unwrap();
        state
    }
}

/// Class "2º ESO A": five pupils with passing, failing and missing marks in two tests (60 % out
/// of 10, 40 % out of 5), a bonus project, a final grade, its rounding, and notes.
pub fn sample_class(connection: &rusqlite::Connection) -> i64 {
    use avalio_lite::gradebook::model::ColumnType;
    use avalio_lite::gradebook::{cells, classes, columns, pupils};
    let class = classes::create_class(connection, "2º ESO A").unwrap();
    let names =
        [("Ana", "Pérez"), ("Brais", "Otero"), ("Carla", "Iglesias"), ("Daniel", "Souto"), ("Uxía", "Fernández")];
    let marks = [["8", "4,5", "1"], ["6,5", "1", ""], ["9,5", "5", "1"], ["4", "2,5", ""], ["3", "", "0,5"]];
    let add = |kind, title: &str| {
        let id = columns::add_column(connection, class, kind, Language::English).unwrap();
        columns::rename_column(connection, id, title).unwrap();
        id
    };
    let exam = add(ColumnType::Test, "Exam 1");
    columns::set_weight(connection, exam, "60").unwrap();
    let lab = add(ColumnType::Test, "Lab report");
    columns::set_weight(connection, lab, "40").unwrap();
    columns::set_max_score(connection, lab, "5").unwrap();
    let project = add(ColumnType::Test, "Project");
    columns::set_weight(connection, project, "10").unwrap();
    columns::set_max_score(connection, project, "1").unwrap();
    columns::set_bonus(connection, project, true).unwrap();
    add(ColumnType::Weighted, "Final grade");
    add(ColumnType::Round, "Report card");
    let notes = add(ColumnType::Info, "Notes");
    for ((first_name, surname), row) in names.into_iter().zip(marks) {
        let pupil = pupils::add_new_pupil(connection, class, first_name, surname).unwrap();
        for (column, mark) in [exam, lab, project].into_iter().zip(row) {
            cells::set_cell(connection, column, pupil, mark).unwrap();
        }
    }
    let daniel = pupils::list_class_pupils(connection, class).unwrap()[3].id;
    cells::set_cell(connection, notes, daniel, "Resit in June").unwrap();
    class
}

/// The ids of class `class`'s first-name and surname columns.
pub fn name_columns(connection: &rusqlite::Connection, class: i64) -> (i64, i64) {
    use avalio_lite::gradebook::columns;
    use avalio_lite::gradebook::model::ColumnKind;
    let listed = columns::list_columns(connection, class).unwrap();
    let id = |kind: ColumnKind| listed.iter().find(|column| column.kind == kind).unwrap().id;
    (id(ColumnKind::FirstName), id(ColumnKind::Surname))
}

/// The widths of class `class`'s first-name and surname columns (`None` for the default).
pub fn name_widths(connection: &rusqlite::Connection, class: i64) -> (Option<u16>, Option<u16>) {
    use avalio_lite::gradebook::columns;
    let (first_name, surname) = name_columns(connection, class);
    let listed = columns::list_columns(connection, class).unwrap();
    let width = |id: i64| listed.iter().find(|column| column.id == id).unwrap().width;
    (width(first_name), width(surname))
}

/// Resizes class `class`'s first-name and surname columns.
pub fn set_name_widths(connection: &rusqlite::Connection, class: i64, first_name: u16, surname: u16) {
    use avalio_lite::gradebook::columns;
    let (first_name_column, surname_column) = name_columns(connection, class);
    columns::set_column_width(connection, first_name_column, Some(first_name)).unwrap();
    columns::set_column_width(connection, surname_column, Some(surname)).unwrap();
}

/// The Galician translation of a UI string, from the bundled `.po` file, so a test measures
/// whatever wording ships.
pub fn galician(msgid: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("lang/gl/LC_MESSAGES/avalio-lite.po");
    let source = std::fs::read_to_string(path).unwrap();
    let wanted = format!("msgid {msgid:?}");
    let mut lines = source.lines().map(str::trim_end);
    lines.by_ref().find(|line| *line == wanted).unwrap_or_else(|| panic!("no Galician entry for {msgid:?}"));
    let translated = lines.next().and_then(|line| line.strip_prefix("msgstr ")).unwrap();
    translated.trim_matches('"').to_owned()
}

/// Holds `path` open the way another program might: nobody else can open it at all.
pub fn hold_exclusively(path: &Path) -> File {
    use std::os::windows::fs::OpenOptionsExt;
    OpenOptions::new().read(true).share_mode(0).open(path).unwrap()
}

/// Holds `path` open shared for reading and writing but not deleting, so it can still be used
/// but not removed or renamed.
pub fn hold_against_removal(path: &Path) -> File {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    OpenOptions::new().read(true).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE).open(path).unwrap()
}

/// The key the tests sign releases with, in place of the real release key.
pub fn release_key() -> ed25519_dalek::SigningKey {
    ed25519_dalek::SigningKey::from_bytes(&[7; 32])
}

/// A logger of its own for each state; `AppState` needs a `'static` one.
pub fn leaked_logger() -> &'static FileLogger {
    Box::leak(Box::new(FileLogger::new(LevelFilter::Info)))
}

/// Answers the app's dialogs from a script and records what was asked.
#[derive(Default)]
pub struct FakeDialogs {
    pub folders: RefCell<VecDeque<Option<PathBuf>>>,
    pub files: RefCell<VecDeque<Option<PathBuf>>>,
    /// the kind of each Open dialog, in order
    pub file_kinds: RefCell<Vec<FileKind>>,
    pub saves: RefCell<VecDeque<Option<PathBuf>>>,
    /// the kind, start folder and proposed name of each Save dialog, in order
    pub save_requests: RefCell<Vec<(FileKind, PathBuf, String)>>,
    pub answers: RefCell<VecDeque<bool>>,
    pub questions: RefCell<Vec<String>>,
    pub folder_starts: RefCell<Vec<PathBuf>>,
    pub fatal: RefCell<Vec<String>>,
    /// the pages opened in the browser, in order
    pub links: RefCell<Vec<String>>,
    /// set: opening a page fails with this reason
    pub link_failure: RefCell<Option<String>>,
}

impl FakeDialogs {
    pub fn pick_folder_next(&self, folder: Option<&Path>) {
        self.folders.borrow_mut().push_back(folder.map(Path::to_path_buf));
    }

    pub fn pick_file_next(&self, file: Option<&Path>) {
        self.files.borrow_mut().push_back(file.map(Path::to_path_buf));
    }

    pub fn save_file_next(&self, file: Option<&Path>) {
        self.saves.borrow_mut().push_back(file.map(Path::to_path_buf));
    }

    #[expect(clippy::fn_params_excessive_bools, reason = "the scripted answer to a yes/no question")]
    pub fn answer_next(&self, yes: bool) {
        self.answers.borrow_mut().push_back(yes);
    }
}

impl Dialogs for FakeDialogs {
    fn pick_folder(&self, start: &Path) -> Option<PathBuf> {
        self.folder_starts.borrow_mut().push(start.to_path_buf());
        self.folders.borrow_mut().pop_front().expect("the test didn't script a folder picker")
    }

    fn pick_file(&self, kind: FileKind) -> Option<PathBuf> {
        self.file_kinds.borrow_mut().push(kind);
        self.files.borrow_mut().pop_front().expect("the test didn't script a file picker")
    }

    fn save_file(&self, kind: FileKind, start: &Path, file_name: &str) -> Option<PathBuf> {
        self.save_requests.borrow_mut().push((kind, start.to_path_buf(), file_name.to_owned()));
        self.saves.borrow_mut().pop_front().expect("the test didn't script a save dialog")
    }

    fn confirm(&self, question: &str) -> bool {
        self.questions.borrow_mut().push(question.to_owned());
        self.answers.borrow_mut().pop_front().expect("the test didn't script a confirmation")
    }

    fn show_fatal(&self, message: &str) {
        self.fatal.borrow_mut().push(message.to_owned());
    }

    fn open_link(&self, url: &str) -> Result<(), String> {
        self.links.borrow_mut().push(url.to_owned());
        self.link_failure.borrow().clone().map_or(Ok(()), Err)
    }
}

/// The interface language is process-wide, so UI tests that read or change texts take turns.
static UI_LOCK: Mutex<()> = Mutex::new(());

thread_local! {
    static HEADLESS: RefCell<bool> = const { RefCell::new(false) };
}

/// The tests' worker: runs each job at once, as `InlineWorker` does, until a test makes it refuse,
/// as when Windows won't give the app another thread, or hold its results back, as while the job is
/// still running on its thread.
#[derive(Default)]
pub struct TestWorker {
    pub refusing: std::cell::Cell<bool>,
    pub holding: std::cell::Cell<bool>,
    held: RefCell<Vec<(Done, Payload)>>,
}

impl TestWorker {
    /// The results held back so far, for a test that hands them over itself.
    pub fn take_held(&self) -> Vec<(Done, Payload)> {
        self.held.take()
    }

    /// Hands the results held back to `window`, in order, and holds no more.
    pub fn release(&self, window: &avalio_lite::ui::AppWindow) {
        self.holding.set(false);
        for (done, payload) in self.take_held() {
            done(window, payload);
        }
    }
}

impl Worker for TestWorker {
    fn start(&self, window: &avalio_lite::ui::AppWindow, job: Job, done: Done) -> std::io::Result<()> {
        if self.refusing.get() {
            return Err(std::io::Error::other("no more threads"));
        }
        if self.holding.get() {
            self.held.borrow_mut().push((done, job()));
            return Ok(());
        }
        InlineWorker.start(window, job, done)
    }

    fn join(&self) {
        InlineWorker.join();
    }
}

/// The real window, wired as in the app, on Slint's headless testing backend.
pub struct Ui {
    pub fixture: Fixture,
    pub dialogs: Rc<FakeDialogs>,
    /// the computer's licence and the fake Clavren behind it; activated unless the test chose
    pub licence: FakeLicence,
    /// what GitHub's latest release answers; nothing (a failed connection) until a test sets it
    pub releases: Arc<FixedRelease>,
    /// what GitLab's answers, the same way
    pub gitlab: Arc<FixedRelease>,
    /// runs background work at once; a test can make it refuse to start any
    pub worker: Rc<TestWorker>,
    pub session: Session,
    _turn: MutexGuard<'static, ()>,
}

impl Ui {
    /// Opens the app on `fixture`'s settings, as a fresh start would on an English Windows.
    pub fn open(fixture: Fixture) -> Self {
        Self::open_in(fixture, Language::English)
    }

    /// Like `open`, on a Windows set to `system_language`.
    pub fn open_in(fixture: Fixture, system_language: Language) -> Self {
        let licence = FakeLicence::activated();
        let client = licence.client();
        Self::open_licensed(fixture, system_language, licence, client)
    }

    /// Quits as the app does (the state shut down, the window gone) and starts it again on the same
    /// files, as the next start would.
    pub fn restart(mut self) -> Self {
        // the files stay; a blank fixture takes their place in the app being closed
        let fixture = std::mem::replace(&mut self.fixture, Fixture::new());
        drop(self);
        Self::open(fixture)
    }

    /// Opens the app on a computer that was never activated.
    pub fn open_unlicensed(fixture: Fixture) -> Self {
        let licence = FakeLicence::new();
        let client = licence.client();
        Self::open_licensed(fixture, Language::English, licence, client)
    }

    /// Opens the app with `client` for the licence of `licence`'s computer; background work runs at
    /// once, since the headless backend has no event loop.
    pub fn open_licensed(
        fixture: Fixture,
        system_language: Language,
        licence: FakeLicence,
        client: Arc<Client>,
    ) -> Self {
        Self::open_full(
            fixture,
            system_language,
            (licence, client),
            Running { build: Build::Release(releases::TARGET), exe: None, automatic: false },
        )
    }

    /// Opens the app as the release build at `exe` (a scratch exe, never the test's own), trusting
    /// updates signed with `release_key()`; downloads go to the fixture's `downloads` folder.
    pub fn open_release(fixture: Fixture, exe: PathBuf) -> Self {
        let licence = FakeLicence::activated();
        let client = licence.client();
        Self::open_full(
            fixture,
            Language::English,
            (licence, client),
            Running { build: Build::Release(releases::TARGET), exe: Some(exe), automatic: false },
        )
    }

    /// Opens the app as a release build that checks for updates by itself, on the timers `start`
    /// sets (tests move Slint's mock clock on).
    pub fn open_checking(fixture: Fixture) -> Self {
        let licence = FakeLicence::activated();
        let client = licence.client();
        let running = Running { build: Build::Release(releases::TARGET), exe: None, automatic: true };
        Self::open_full(fixture, Language::English, (licence, client), running)
    }

    /// Opens the app as a build from source, which never checks for updates.
    pub fn open_from_source(fixture: Fixture) -> Self {
        let licence = FakeLicence::activated();
        let client = licence.client();
        let running = Running { build: Build::Source, exe: None, automatic: true };
        Self::open_full(fixture, Language::English, (licence, client), running)
    }

    fn open_full_on_home(
        fixture: Fixture,
        system_language: Language,
        (licence, client): (FakeLicence, Arc<Client>),
        running: Running,
    ) -> Self {
        let turn = UI_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        HEADLESS.with(|ready| {
            if !*ready.borrow() {
                i_slint_backend_testing::init_no_event_loop();
                *ready.borrow_mut() = true;
            }
        });
        let dialogs = Rc::new(FakeDialogs::default());
        let (releases, gitlab) = (Arc::new(FixedRelease::named("GitHub")), Arc::new(FixedRelease::named("GitLab")));
        let sources: Vec<SharedSource> = vec![releases.clone(), gitlab.clone()];
        let worker = Rc::new(TestWorker::default());
        let updates = releases::updates_on(sources, running, fixture.path("downloads"), worker.clone());
        let ports = Ports { dialogs: dialogs.clone(), licence: client, worker: worker.clone(), updates };
        let session = app::open(fixture.store(), leaked_logger(), ports, system_language).unwrap();
        // the size the app opens at (its preferred size); headless windows otherwise get a default
        session.window.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
        Self { fixture, dialogs, licence, releases, gitlab, worker, session, _turn: turn }
    }

    /// Like `open_full_on_home`, then on the sheet. The app opens on the home page, but most tests
    /// are about the sheet, so they start where clicking the open class in the sidebar would take
    /// them (a locked app shows it once unlocked); the home page's own tests use `open_on_home`.
    fn open_full(
        fixture: Fixture,
        system_language: Language,
        licence: (FakeLicence, Arc<Client>),
        running: Running,
    ) -> Self {
        let ui = Self::open_full_on_home(fixture, system_language, licence, running);
        ui.session.window.set_section(avalio_lite::ui::Section::Sheet);
        ui
    }

    /// Opens the app as `open` does, on the page it really opens on: the home page.
    pub fn open_on_home(fixture: Fixture) -> Self {
        let licence = FakeLicence::activated();
        let client = licence.client();
        let running = Running { build: Build::Release(releases::TARGET), exe: None, automatic: false };
        Self::open_full_on_home(fixture, Language::English, (licence, client), running)
    }

    /// The app after first-run setup created a database in the fixture's `data` folder.
    pub fn with_database() -> Self {
        let fixture = Fixture::new();
        fixture.set_up().shutdown();
        Self::open(fixture)
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        // as the app quits: background work is waited for, then the state shuts down
        self.session.worker.join();
        self.session.state.borrow_mut().shutdown();
    }
}
