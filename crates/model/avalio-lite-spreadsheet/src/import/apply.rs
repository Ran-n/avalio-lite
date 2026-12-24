/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/03 11:39:46.617467
+ Revised: 	2026/12/23 18:01:14.905918
*/

//! Writing a checked import plan into the class.

use rusqlite::Connection;

use super::plan::Target;
use super::{ImportPlan, ImportSummary};
use avalio_lite_error::Result;
use avalio_lite_gradebook::{cells, evaluations, pupils};

/// Writes the plan made for evaluation `evaluation_id`, in one transaction: any failure leaves the database as it was.
pub fn apply_import(connection: &Connection, evaluation_id: i64, plan: &ImportPlan) -> Result<ImportSummary> {
    let class_id = evaluations::class_of(connection, evaluation_id)?;
    let transaction = connection.unchecked_transaction()?;
    for pupil in &plan.pupils {
        let pupil_id = match &pupil.target {
            Target::InClass(pupil_id) => *pupil_id,
            Target::Enroll(pupil_id) => {
                pupils::add_existing_pupil(&transaction, class_id, *pupil_id)?;
                *pupil_id
            }
            Target::New { first_name, surname } => {
                pupils::insert_new_pupil(&transaction, class_id, first_name, surname)?
            }
        };
        for (column_id, value) in &pupil.writes {
            cells::set_cell(&transaction, *column_id, pupil_id, value)?;
        }
    }
    transaction.commit()?;
    let ImportSummary { pupils, new_pupils, marks, .. } = &plan.summary;
    log::info!("imported {pupils} pupils ({new_pupils} new) and {marks} values into evaluation {evaluation_id}");
    Ok(plan.summary.clone())
}
