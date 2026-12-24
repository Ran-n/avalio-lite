/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:52.882316
+ Revised: 	2026/12/24 23:02:30.005626
*/

//! The class list: opening, adding, renaming, duplicating and deleting a class, the last after asking,
//! and the open class's picture. The
//! rules are in `gradebook::classes`.

use avalio_lite_ui_workspace::sheet::current_class_id;
use slint::{ComponentHandle, SharedString};

use super::items::from_ui_contents;
use super::view::{self, Refresh};
use super::{SharedState, confirmed, run};
use avalio_lite_gradebook::{classes, pictures};
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook};
use avalio_lite_ui_texts::{self as i18n, Message, SheetMessage};
use avalio_lite_ui_workspace::dialogs::FileKind;
use avalio_lite_ui_workspace::{SharedDialogs, alive, report_failure, with_window, with_window1};

/// Wires the class callbacks of the sheet's sidebar.
pub fn wire(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    wire_select_class(window, state);
    wire_refresh_classes(window, state);
    wire_select_adjacent_class(window, state);
    wire_create_class(window, state);
    wire_rename_class(window, state);
    wire_duplicate_class(window, state);
    wire_delete_class(window, state, dialogs);
    wire_choose_class_picture(window, state, dialogs);
    wire_remove_class_picture(window, state, dialogs);
}

/// Asks for a photo and makes it the open class's picture.
fn wire_choose_class_picture(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    let (shared, dialogs) = (state.clone(), dialogs.clone());
    window.global::<Gradebook>().on_choose_class_picture(with_window(window, move |window| {
        let Some(path) = dialogs.pick_file(FileKind::Picture) else { return };
        let class_id = current_class_id(window);
        run(window, &shared, "set class picture", |connection| {
            pictures::set_class_picture(connection, class_id, &pictures::from_file(&path)?)?;
            Ok(Refresh::All { select: Some(class_id) })
        });
    }));
}

/// Deletes the open class's picture, once confirmed.
fn wire_remove_class_picture(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    let (shared, dialogs) = (state.clone(), dialogs.clone());
    window.global::<Gradebook>().on_remove_class_picture(with_window(window, move |window| {
        let name = window.global::<Gradebook>().get_class_name();
        let question = Message::Sheet(SheetMessage::ConfirmRemovePicture { name: &name });
        if !confirmed(window, &dialogs, &i18n::text(i18n::current(), &question)) {
            return;
        }
        let class_id = current_class_id(window);
        run(window, &shared, "remove class picture", |connection| {
            pictures::remove_class_picture(connection, class_id)?;
            Ok(Refresh::All { select: Some(class_id) })
        });
    }));
}

/// Opens the class the sidebar was clicked on.
fn wire_select_class(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_select_class(with_window1(window, move |window, class_id| {
        run(window, &shared, "open class", |_| Ok(Refresh::All { select: Some(i64::from(class_id)) }));
    }));
}

/// Works out the figures the home page shows of every class again. Only reads, so unlike an
/// action it leaves the page's message (an error at start, say) where it is.
fn wire_refresh_classes(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_refresh_classes(with_window(window, move |window| {
        let state = shared.borrow();
        let Some(connection) = state.connection() else {
            return;
        };
        if let Err(error) = view::apply(window, connection, Refresh::Classes, &state.open_evaluations()) {
            report_failure!(window, "showing the classes", &error);
        }
    }));
}

/// Opens the class before or after the open one, by `delta`.
fn wire_select_adjacent_class(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_select_adjacent_class(with_window1(window, move |window, delta| {
        let current = current_class_id(window);
        run(window, &shared, "switch class", |connection| {
            let list = classes::list_classes(connection)?;
            let here = list.iter().position(|class| class.id == current);
            match classes::adjacent_index(list.len(), here, delta) {
                Some(index) => Ok(Refresh::All { select: Some(list[index].id) }),
                None => Ok(Refresh::Nothing),
            }
        });
    }));
}

/// Creates a class with the name typed and opens it.
fn wire_create_class(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    let weak = window.as_weak();
    window.global::<Gradebook>().on_create_class(move |name: SharedString| {
        alive(&weak).is_some_and(|window| {
            run(&window, &shared, "create class", |connection| {
                let class_id = classes::create_class(connection, &name)?;
                Ok(Refresh::All { select: Some(class_id) })
            })
        })
    });
}

/// Renames the open class.
fn wire_rename_class(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_rename_class(with_window1(window, move |window, name: SharedString| {
        let class_id = current_class_id(window);
        run(window, &shared, "rename class", |connection| {
            classes::rename_class(connection, class_id, &name)?;
            Ok(Refresh::ClassName)
        });
    }));
}

/// Makes a copy of the open class, with the contents the sheet asked for, and opens the copy.
fn wire_duplicate_class(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_duplicate_class(with_window1(window, move |window, contents| {
        let class_id = current_class_id(window);
        run(window, &shared, "duplicate class", |connection| {
            let copy = classes::duplicate_class(connection, class_id, from_ui_contents(contents))?;
            Ok(Refresh::All { select: Some(copy) })
        });
    }));
}

/// Deletes the open class, once confirmed.
fn wire_delete_class(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    let (shared, dialogs) = (state.clone(), dialogs.clone());
    window.global::<Gradebook>().on_delete_class(with_window(window, move |window| {
        let name = window.global::<Gradebook>().get_class_name();
        let question = i18n::text(i18n::current(), &Message::Sheet(SheetMessage::ConfirmDeleteClass { class: &name }));
        if !confirmed(window, &dialogs, &question) {
            return;
        }
        let class_id = current_class_id(window);
        run(window, &shared, "delete class", |connection| {
            classes::delete_class(connection, class_id)?;
            Ok(Refresh::All { select: None })
        });
    }));
}
