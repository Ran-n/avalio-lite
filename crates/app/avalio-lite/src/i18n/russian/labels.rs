/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:36.475473
+ Revised: 	2026/12/23 19:52:06.260971
*/

//! The fixed words in Russian: an exported workbook's headers, column kinds, new columns' titles
//! and the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Имя",
    surname: "Фамилия",
    sheet: "Лист",
    columns_tab: "Столбцы",
    resit: "Пересдача",
    year_exam: "Годовой экзамен",
    column_headers: [
        "Столбец",
        "Тип",
        "Вес %",
        "Максимум",
        "Бонус",
        "Округление",
        "Знаков",
        "Вверх от",
        "Часть группы",
    ],
    yes: "Да",
};

/// The Shift key's name on this language's keyboards.
pub(in crate::i18n) const SHIFT: &str = "Shift";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Информация",
        ColumnType::Test => "Контрольная",
        ColumnType::Group => "Группа",
        ColumnType::Part => "Часть",
        ColumnType::Weighted => "Итоговая оценка",
        ColumnType::Average => "Среднее",
        ColumnType::Round => "Округление",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Примечания".to_owned(),
        ColumnType::Test => format!("Контрольная {number}"),
        ColumnType::Group => "Группа".to_owned(),
        ColumnType::Part => format!("Часть {number}"),
        ColumnType::Weighted => "Итоговая оценка".to_owned(),
        ColumnType::Average => "Среднее".to_owned(),
        ColumnType::Round => "Округление".to_owned(),
    }
}

/// What the shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Заблокировать",
        Action::ToggleTheme => "Переключить светлую и тёмную тему",
        Action::ToggleColumnSettings => "Показать или скрыть веса и шкалы",
        Action::ToggleSidebar => "Свернуть или развернуть боковую панель",
        Action::OpenSettings => "Открыть настройки",
        Action::NextClass => "Следующий класс",
        Action::PreviousClass => "Предыдущий класс",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("{number}-я аттестация")
}
