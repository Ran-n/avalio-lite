/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:54.189679
+ Revised: 	2026/12/24 13:14:56.912972
*/

//! Classes, their evaluations, pupils and each evaluation's sheet: storage and grade calculation. The logic has no UI
//! code; `avalio-lite-ui-gradebook` wires it to the window.

pub mod cells;
pub mod classes;
pub mod columns;
pub mod compute;
pub mod evaluations;
pub mod model;
pub mod pictures;
pub mod pupils;
pub mod sheet;
#[cfg(feature = "test-support")]
pub mod test_support;
pub mod year;

use rusqlite::{Connection, Params};

use avalio_lite_error::{AppError, Result};

/// Runs a write that must hit exactly the one row it targets; a missing row is `NotEditable`
/// rather than a silent no-op.
fn update_one(connection: &Connection, sql: &str, parameters: impl Params) -> Result<()> {
    if connection.execute(sql, parameters)? == 0 {
        return Err(AppError::NotEditable);
    }
    Ok(())
}
