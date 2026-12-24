/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/03 11:39:46.853714
+ Revised: 	2026/12/23 19:51:45.353850
*/

//! Adding a backup's classes to the open database, keeping all that is there.

use std::collections::{HashMap, HashSet};

use rusqlite::Connection;

use avalio_lite_error::Result;
use avalio_lite_gradebook::model::{ClassSummary, Pupil, name_match_key};
use avalio_lite_gradebook::{cells, classes, evaluations, pictures, pupils, year};

/// What adding a backup's classes did, for the status line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AddSummary {
    /// the new classes, in the order they were added
    pub class_ids: Vec<i64>,
    /// pupils of the backup now in the new classes, counting those who were already here
    pub pupils: usize,
    /// of those, the ones matched to a pupil already here
    pub existing_pupils: usize,
    /// classes whose name was taken: (name in the backup, name given here)
    pub renamed: Vec<(String, String)>,
}

/// Copies every class of `source` (its picture, evaluations with their columns, pupils with their pictures, and typed marks) into `target`, keeping all
/// that is there. A taken class name gets the lowest free " (n)". A backup pupil joins the one
/// pupil already here with the same full name; with none or several, a new pupil is made. A pupil the
/// backup shares between classes stays one pupil. All or nothing: one transaction.
pub fn add_classes(target: &Connection, source: &Connection) -> Result<AddSummary> {
    let transaction = target.unchecked_transaction()?;
    let mut adding = Adding { here: pupils::pupils_by_name(&transaction)?, ..Adding::default() };
    for class in classes::list_classes(source)? {
        let added = adding.add_class(&transaction, source, &class)?;
        if let Some(picture) = pictures::class_picture(source, class.id)? {
            pictures::set_class_picture(&transaction, added, &picture)?;
        }
    }
    copy_pictures(&transaction, source, &adding.pupils)?;
    transaction.commit()?;
    let summary = adding.summary;
    let (classes, pupils, existing) = (summary.class_ids.len(), summary.pupils, summary.existing_pupils);
    log::info!("added {classes} classes and {pupils} pupils ({existing} already here) from a backup");
    Ok(summary)
}

/// Brings the added pupils' pictures. A pupil who was already here keeps the picture they have.
fn copy_pictures(target: &Connection, source: &Connection, pupils: &HashMap<i64, i64>) -> Result<()> {
    for (&there, &here) in pupils {
        if pictures::picture(target, here)?.is_none()
            && let Some(picture) = pictures::picture(source, there)?
        {
            pictures::set_picture(target, here, &picture)?;
        }
    }
    Ok(())
}

#[derive(Default)]
struct Adding {
    summary: AddSummary,
    /// backup pupil id -> pupil id here, so a shared pupil is matched once
    pupils: HashMap<i64, i64>,
    /// pupils here that already stand for a backup pupil, never matched by name again
    claimed: HashSet<i64>,
    /// the pupils that were here before the add, by name (`pupils_by_name`); the ones it makes are
    /// claimed at once, so they never need to be found by name
    here: HashMap<String, Vec<i64>>,
}

impl Adding {
    /// Adds the class and returns its id here.
    fn add_class(&mut self, connection: &Connection, source: &Connection, class: &ClassSummary) -> Result<i64> {
        let free = classes::free_class_name(connection, &class.name)?;
        if free != class.name {
            self.summary.renamed.push((class.name.clone(), free.clone()));
        }
        let class_id = classes::create_class(connection, &free)?;
        self.summary.class_ids.push(class_id);
        let copies = evaluations::copy_evaluations(connection, class_id, source, class.id)?;
        // the pupils once, whatever the number of evaluations: backup pupil id -> pupil id here
        let mut enrolled = HashMap::new();
        for pupil in pupils::list_class_pupils(source, class.id)? {
            enrolled.insert(pupil.id, self.pupil(connection, class_id, &pupil)?);
        }
        for copy in &copies {
            for row in &copy.original.rows {
                let marks = (copy.original.columns.as_slice(), row.values.as_slice());
                cells::copy_row_marks(connection, marks, &copy.columns, enrolled[&row.pupil.id])?;
            }
        }
        year::copy_year_marks(connection, class_id, (source, class.id), &enrolled)?;
        Ok(class_id)
    }

    /// The pupil here for a backup pupil, put into the new class.
    fn pupil(&mut self, connection: &Connection, class_id: i64, pupil: &Pupil) -> Result<i64> {
        if let Some(&id) = self.pupils.get(&pupil.id) {
            pupils::add_existing_pupil(connection, class_id, id)?;
            return Ok(id);
        }
        self.summary.pupils += 1;
        // a pupil here already stands for another backup pupil (one made during this add, or
        // the namesake joined for an earlier one), so two backup pupils never become one
        let key = name_match_key(&pupil.full_name());
        let here: Vec<i64> = self
            .here
            .get(&key)
            .map(|ids| ids.iter().copied().filter(|id| !self.claimed.contains(id)).collect())
            .unwrap_or_default();
        let id = match here.as_slice() {
            [only] => {
                pupils::add_existing_pupil(connection, class_id, *only)?;
                self.summary.existing_pupils += 1;
                *only
            }
            _ => pupils::insert_new_pupil(connection, class_id, &pupil.first_name, &pupil.surname)?,
        };
        self.pupils.insert(pupil.id, id);
        self.claimed.insert(id);
        Ok(id)
    }
}
