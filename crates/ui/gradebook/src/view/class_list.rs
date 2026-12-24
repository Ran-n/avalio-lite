/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:12:32.632207
+ Revised: 	2026/12/24 23:02:58.738214
*/

//! The class list of the sidebar and the home page: every class with its picture and figures, and the open
//! one's name and figures kept up to date in place.

use avalio_lite_ui_workspace::avatars::{Size, class_avatar, class_initials};
use avalio_lite_ui_workspace::sheet::{current_class_id, number, ui_id};
use rusqlite::Connection;
use slint::{ComponentHandle, Model};

use super::{keep_the_keyboard, update_same};
use crate::items::short_class_name;
use avalio_lite_error::Result;
use avalio_lite_gradebook::compute::{DISPLAY_DECIMALS, GradeSummary, grade_summary, round_to};
use avalio_lite_gradebook::model::ClassSummary;
use avalio_lite_gradebook::year::load_year;
use avalio_lite_gradebook::{classes, evaluations, sheet};
use avalio_lite_ui_shared::ui::{AppWindow, ClassItem, Gradebook, KeyboardArea};
use avalio_lite_ui_workspace::view::model;

/// The list, with every class's figures worked out anew.
pub fn show_class_list(window: &AppWindow, connection: &Connection) -> Result<Vec<ClassSummary>> {
    let class_list = classes::list_classes(connection)?;
    let items = class_list.iter().map(|class| class_item(connection, class)).collect::<Result<Vec<ClassItem>>>()?;
    let gradebook = window.global::<Gradebook>();
    if !update_same(&gradebook.get_classes(), &items, |class| class.id) {
        gradebook.set_classes(model(items));
        keep_the_keyboard(window, KeyboardArea::Classes);
    }
    Ok(class_list)
}

/// The open class's figures in the list after its year changed, whose own are `summary`; the other
/// classes' didn't change, and working them all out took long on every key.
pub fn refresh_open_class(window: &AppWindow, connection: &Connection, summary: Option<GradeSummary>) -> Result<()> {
    let class_id = current_class_id(window);
    let summary = summary.map_or_else(|| latest_summary(connection, class_id), |summary| Ok(Some(summary)))?;
    let shown = window.global::<Gradebook>().get_classes();
    let listed = shown.iter().enumerate().find(|(_, item)| item.id == ui_id(class_id));
    if let Some((index, item)) = listed {
        let wanted = with_figures(item.clone(), summary.as_ref());
        if wanted != item {
            shown.set_row_data(index, wanted);
        }
    }
    Ok(())
}

/// One class as the sidebar and the home page show it, with its average and pass / fail counts.
fn class_item(connection: &Connection, class: &ClassSummary) -> Result<ClassItem> {
    let item = ClassItem {
        picture: class_avatar(connection, class.id, Size::Card)?,
        initials: class_initials(&class.name).into(),
        id: ui_id(class.id),
        name: class.name.as_str().into(),
        short_name: short_class_name(&class.name).into(),
        pupil_count: i32::try_from(class.pupil_count).unwrap_or(i32::MAX),
        ..ClassItem::default()
    };
    Ok(with_figures(item, latest_summary(connection, class.id)?.as_ref()))
}

/// `item` with the class's figures, or with none while there are no final grades.
fn with_figures(item: ClassItem, summary: Option<&GradeSummary>) -> ClassItem {
    let count = |count: usize| i32::try_from(count).unwrap_or(i32::MAX);
    let average = summary.map(|summary| number(round_to(summary.average, DISPLAY_DECIMALS)));
    ClassItem {
        has_summary: summary.is_some(),
        average: average.unwrap_or_default().into(),
        passing: summary.map_or(0, |summary| count(summary.passing)),
        failing: summary.map_or(0, |summary| count(summary.failing)),
        ..item
    }
}

/// The figures of the class's year so far once it has several evaluations, else (or while none of them
/// counts yet) those of its newest one that has final grades.
fn latest_summary(connection: &Connection, class_id: i64) -> Result<Option<GradeSummary>> {
    let listed = evaluations::list_evaluations(connection, class_id)?;
    if listed.len() > 1
        && let Some(summary) = load_year(connection, class_id)?.summary()
    {
        return Ok(Some(summary));
    }
    for evaluation in listed.iter().rev() {
        let loaded = sheet::load_sheet(connection, evaluation.id)?;
        let values: Vec<Vec<String>> = loaded.rows.into_iter().map(|row| row.values).collect();
        if let Some(summary) = grade_summary(&loaded.columns, &values) {
            return Ok(Some(summary));
        }
    }
    Ok(None)
}

/// The typed-in name field already shows the new name; this updates what the rest of the window
/// knows it by. (Typing broke the field's binding, so this never moves its caret.)
pub fn show_class_name(window: &AppWindow, connection: &Connection) -> Result<()> {
    let name = classes::class_name(connection, current_class_id(window))?;
    show_renamed_class(window, connection, &name)?;
    window.global::<Gradebook>().set_class_initials(class_initials(&name).into());
    window.global::<Gradebook>().set_class_name(name.into());
    Ok(())
}

/// The open class under its new `name` in the class list, which is in the order of the names. A name
/// changes no figures, so every item keeps its own: this runs on each key typed in the name.
fn show_renamed_class(window: &AppWindow, connection: &Connection, name: &str) -> Result<()> {
    let gradebook = window.global::<Gradebook>();
    let renamed = gradebook.get_current_class_id();
    let shown = gradebook.get_classes();
    let order: Vec<i32> = classes::list_classes(connection)?.iter().map(|class| ui_id(class.id)).collect();
    let named = |item: ClassItem| {
        if item.id != renamed {
            return item;
        }
        ClassItem {
            name: name.into(),
            short_name: short_class_name(name).into(),
            initials: class_initials(name).into(),
            ..item
        }
    };
    let items: Vec<ClassItem> =
        order.iter().filter_map(|id| shown.iter().find(|item| item.id == *id)).map(named).collect();
    if items.len() != order.len() {
        // a class the list doesn't show yet
        return show_class_list(window, connection).map(|_| ());
    }
    if shown.iter().map(|item| item.id).eq(order) {
        for (index, item) in items.into_iter().enumerate().filter(|(_, item)| item.id == renamed) {
            shown.set_row_data(index, item);
        }
    } else {
        gradebook.set_classes(model(items));
    }
    Ok(())
}
