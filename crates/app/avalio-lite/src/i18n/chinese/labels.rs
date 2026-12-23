/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:22.398565
+ Revised: 	2026/12/23 19:51:55.439430
*/

//! The fixed words in Chinese: an exported workbook's headers, column kinds, new columns' titles
//! and the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "名",
    surname: "姓",
    sheet: "工作表",
    columns_tab: "列",
    resit: "补考",
    year_exam: "学年考试",
    column_headers: ["列", "类型", "权重 %", "满分", "加分", "取整", "小数位数", "向上取整起点", "所属分组"],
    yes: "是",
};

/// The Shift key's name on this language's keyboards.
pub(in crate::i18n) const SHIFT: &str = "Shift";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "信息",
        ColumnType::Test => "测验",
        ColumnType::Group => "分组",
        ColumnType::Part => "部分",
        ColumnType::Weighted => "总评成绩",
        ColumnType::Average => "平均分",
        ColumnType::Round => "取整",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "备注".to_owned(),
        ColumnType::Test => format!("测验 {number}"),
        ColumnType::Group => "分组".to_owned(),
        ColumnType::Part => format!("部分 {number}"),
        ColumnType::Weighted => "总评成绩".to_owned(),
        ColumnType::Average => "平均分".to_owned(),
        ColumnType::Round => "取整".to_owned(),
    }
}

/// What the shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "锁定",
        Action::ToggleTheme => "切换浅色和深色",
        Action::ToggleColumnSettings => "显示或隐藏权重和比例",
        Action::ToggleSidebar => "收起或展开侧边栏",
        Action::OpenSettings => "打开设置",
        Action::NextClass => "下一个班级",
        Action::PreviousClass => "上一个班级",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("第 {number} 次评估")
}
