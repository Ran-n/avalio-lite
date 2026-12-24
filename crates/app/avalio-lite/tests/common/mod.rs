/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 15:53:06.324440
+ Revised: 	2026/12/24 23:02:11.290264
*/

//! Helpers shared by the integration tests. Each test binary uses only some of them.
#![expect(dead_code, reason = "every test binary includes this module and uses only some of its helpers")]

pub mod controls;
pub mod event_loop;
pub mod logo;
pub mod releases;
pub mod win32;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};

use slint::ComponentHandle;

use avalio_lite::app::{self, Ports, Session};
use avalio_lite_licence::test_support::FakeLicence;
use avalio_lite_state::test_support::{Fixture, leaked_logger};
use avalio_lite_ui_texts::Language;
use avalio_lite_ui_workspace::dialogs::{Dialogs, FileKind};
use avalio_lite_ui_workspace::worker::{Done, InlineWorker, Job, Payload, Worker};
use avalio_lite_update::source::SharedSource;
use avalio_lite_update::target::Build;
use avalio_lite_update::test_support::fixed::FixedRelease;
use clavren_client::Client;
use releases::Running;

/// The Galician translation of a UI string, from the bundled `.po` file, so a test measures
/// whatever wording ships.
pub fn galician(msgid: &str) -> String {
    let path =
        Path::new(env!("AVALIO_LITE_REPO")).join("crates/ui/shared/lang/gl/LC_MESSAGES/avalio-lite-ui-shared.po");
    let source = std::fs::read_to_string(path).unwrap();
    let wanted = format!("msgid {msgid:?}");
    let mut lines = source.lines().map(str::trim_end);
    lines.by_ref().find(|line| *line == wanted).unwrap_or_else(|| panic!("no Galician entry for {msgid:?}"));
    let translated = lines.next().and_then(|line| line.strip_prefix("msgstr ")).unwrap();
    translated.trim_matches('"').to_owned()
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
    pub fn release(&self, window: &avalio_lite_ui_shared::ui::AppWindow) {
        self.holding.set(false);
        for (done, payload) in self.take_held() {
            done(window, payload);
        }
    }
}

impl Worker for TestWorker {
    fn start(&self, window: &avalio_lite_ui_shared::ui::AppWindow, job: Job, done: Done) -> std::io::Result<()> {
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

    /// Like `restart`, as a release build that checks for updates by itself.
    pub fn restart_checking(mut self) -> Self {
        let fixture = std::mem::replace(&mut self.fixture, Fixture::new());
        drop(self);
        Self::open_checking(fixture)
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
            Running {
                build: Build::Release(avalio_lite_update::test_support::releases::TARGET),
                exe: None,
                automatic: false,
            },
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
            Running {
                build: Build::Release(avalio_lite_update::test_support::releases::TARGET),
                exe: Some(exe),
                automatic: false,
            },
        )
    }

    /// Opens the app as a release build that checks for updates by itself, on the timers `start`
    /// sets (tests move Slint's mock clock on).
    pub fn open_checking(fixture: Fixture) -> Self {
        let licence = FakeLicence::activated();
        let client = licence.client();
        let running = Running {
            build: Build::Release(avalio_lite_update::test_support::releases::TARGET),
            exe: None,
            automatic: true,
        };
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
                avalio_lite_ui_shared::testing::init_no_event_loop();
                *ready.borrow_mut() = true;
            }
        });
        let dialogs = Rc::new(FakeDialogs::default());
        let (releases, gitlab) = (Arc::new(FixedRelease::named("GitHub")), Arc::new(FixedRelease::named("GitLab")));
        let sources: Vec<SharedSource> = vec![releases.clone(), gitlab.clone()];
        let worker = Rc::new(TestWorker::default());
        let updates = releases::updates_on(sources, running, fixture.path("downloads"), worker.clone());
        let ports =
            Ports { dialogs: dialogs.clone(), licence: client, worker: worker.clone(), updates, system_dark: false };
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
        ui.session.window.set_section(avalio_lite_ui_shared::ui::Section::Sheet);
        ui
    }

    /// Opens the app as `open` does, on the page it really opens on: the home page.
    pub fn open_on_home(fixture: Fixture) -> Self {
        let licence = FakeLicence::activated();
        let client = licence.client();
        let running = Running {
            build: Build::Release(avalio_lite_update::test_support::releases::TARGET),
            exe: None,
            automatic: false,
        };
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
