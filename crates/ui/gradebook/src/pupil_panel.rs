/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 09:47:16.851540
+ Revised: 	2026/12/24 23:02:30.743462
*/

//! The pupil panel: one pupil's picture, name and number in the open class. Opened from the start of
//! their row, it takes the place of the column panel and the other way round.

use avalio_lite_ui_workspace::avatars::{Size, initials, pupil_avatar};
use avalio_lite_ui_workspace::sheet::{current_class_id, ui_id};
use rusqlite::Connection;
use slint::{ComponentHandle, Model, SharedString};

use super::view::Refresh;
use super::{SharedState, confirmed, panel, run};
use avalio_lite_error::Result;
use avalio_lite_gradebook::{pictures, pupils};
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook, PupilPanelItem};
use avalio_lite_ui_texts::{self as i18n, Message, SheetMessage};
use avalio_lite_ui_workspace::dialogs::FileKind;
use avalio_lite_ui_workspace::view::model;
use avalio_lite_ui_workspace::{SharedDialogs, with_window, with_window1};

pub fn wire(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    wire_open(window, state);
    wire_choose_picture(window, state, dialogs);
    wire_remove_picture(window, state, dialogs);
    window.global::<Gradebook>().on_close_pupil_panel(with_window(window, close));
}

fn wire_open(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_open_pupil_panel(with_window1(window, move |window, pupil_id| {
        run(window, &shared, "open pupil panel", |connection| {
            panel::close(window);
            show(window, connection, pupil_id)?;
            Ok(Refresh::Nothing)
        });
    }));
}

/// Asks for a photo and makes it the pupil's picture.
fn wire_choose_picture(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    let (shared, dialogs) = (state.clone(), dialogs.clone());
    window.global::<Gradebook>().on_choose_picture(with_window1(window, move |window, pupil_id| {
        let Some(path) = dialogs.pick_file(FileKind::Picture) else { return };
        run(window, &shared, "set picture", |connection| {
            pictures::set_picture(connection, i64::from(pupil_id), &pictures::from_file(&path)?)?;
            Ok(Refresh::Sheet)
        });
    }));
}

/// Deletes the pupil's picture, once confirmed.
fn wire_remove_picture(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    let (shared, dialogs) = (state.clone(), dialogs.clone());
    window.global::<Gradebook>().on_remove_picture(with_window1(window, move |window, pupil_id| {
        let name: SharedString =
            shown(window).filter(|pupil| pupil.id == pupil_id).map(|pupil| pupil.full_name).unwrap_or_default();
        let question = Message::Sheet(SheetMessage::ConfirmRemovePicture { name: &name });
        if !confirmed(window, &dialogs, &i18n::text(i18n::current(), &question)) {
            return;
        }
        run(window, &shared, "remove picture", |connection| {
            pictures::remove_picture(connection, i64::from(pupil_id))?;
            Ok(Refresh::Sheet)
        });
    }));
}

/// The pupil the panel is open on.
fn shown(window: &AppWindow) -> Option<PupilPanelItem> {
    window.global::<Gradebook>().get_panel_pupil().row_data(0)
}

/// Opens the panel on the pupil, or closes it when they aren't in the open class. The one-item model is
/// replaced for another pupil, so the panel is made anew and takes the keyboard; for the same one it is only
/// updated, so a name being typed in the sheet keeps the keyboard.
fn show(window: &AppWindow, connection: &Connection, pupil_id: i32) -> Result<()> {
    let listed = pupils::class_list(connection, current_class_id(window))?;
    let found = listed.iter().zip(1..).find(|(pupil, _)| ui_id(pupil.id) == pupil_id);
    let Some((pupil, number)) = found else {
        close(window);
        return Ok(());
    };
    let item = PupilPanelItem {
        id: pupil_id,
        full_name: pupil.full_name().into(),
        initials: initials(pupil).into(),
        number,
        avatar: pupil_avatar(connection, pupil.id, Size::Panel)?,
    };
    if shown(window).is_some_and(|open| open.id == pupil_id) {
        window.global::<Gradebook>().get_panel_pupil().set_row_data(0, item);
    } else {
        window.global::<Gradebook>().set_panel_pupil(model(vec![item]));
    }
    Ok(())
}

/// Closes the panel. The keyboard was in it, so the window takes it, or no shortcut would work.
pub fn close(window: &AppWindow) {
    let was_open = shown(window).is_some();
    window.global::<Gradebook>().set_panel_pupil(model(Vec::new()));
    if was_open {
        window.invoke_take_keyboard();
    }
}

/// After the sheet or a name changed: the same pupil, with their name, number and picture as they
/// are now.
pub fn keep_in_sync(window: &AppWindow, connection: &Connection) -> Result<()> {
    shown(window).map_or(Ok(()), |pupil| show(window, connection, pupil.id))
}
