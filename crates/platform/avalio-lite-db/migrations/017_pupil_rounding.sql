/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 15:46:34.208415
+ Revised: 	2026/12/21 00:42:31.219769
*/

-- A pupil may have their own place to round up from in a rounded column, instead of the column's:
-- the cell a teacher fills in there, kept like every other typed cell, so it goes with the column,
-- with the pupil's place in the class, and into every copy. It is written as 016's are, in
-- hundredths of the last decimal place, as text from '1' to '99' and nothing else.

DROP TRIGGER cells_only_in_typed_columns_on_insert;
DROP TRIGGER cells_only_in_typed_columns_on_update;

CREATE TRIGGER cells_only_in_typed_columns_on_insert BEFORE INSERT ON cells
WHEN NOT EXISTS (SELECT 1 FROM sheet_columns WHERE id = NEW.column_id AND kind IN ('info', 'test', 'part', 'round'))
BEGIN
    SELECT RAISE(ABORT, 'only info, test, part and rounded columns hold typed cells');
END;

CREATE TRIGGER cells_only_in_typed_columns_on_update BEFORE UPDATE OF column_id ON cells
WHEN NOT EXISTS (SELECT 1 FROM sheet_columns WHERE id = NEW.column_id AND kind IN ('info', 'test', 'part', 'round'))
BEGIN
    SELECT RAISE(ABORT, 'only info, test, part and rounded columns hold typed cells');
END;

CREATE TRIGGER rounded_cells_hold_hundredths_on_insert BEFORE INSERT ON cells
WHEN NEW.value NOT GLOB '[1-9]' AND NEW.value NOT GLOB '[1-9][0-9]'
    AND EXISTS (SELECT 1 FROM sheet_columns WHERE id = NEW.column_id AND kind = 'round')
BEGIN
    SELECT RAISE(ABORT, 'a rounded column''s cell says where it rounds up from, 1 to 99 hundredths');
END;

CREATE TRIGGER rounded_cells_hold_hundredths_on_update BEFORE UPDATE OF column_id, value ON cells
WHEN NEW.value NOT GLOB '[1-9]' AND NEW.value NOT GLOB '[1-9][0-9]'
    AND EXISTS (SELECT 1 FROM sheet_columns WHERE id = NEW.column_id AND kind = 'round')
BEGIN
    SELECT RAISE(ABORT, 'a rounded column''s cell says where it rounds up from, 1 to 99 hundredths');
END;

-- A cell means something else in a rounded column than in a typed one, and nothing in the others.
CREATE TRIGGER columns_with_cells_keep_what_they_mean BEFORE UPDATE OF kind ON sheet_columns
WHEN NEW.kind <> OLD.kind
    AND (OLD.kind = 'round' OR NEW.kind NOT IN ('info', 'test', 'part'))
    AND EXISTS (SELECT 1 FROM cells WHERE column_id = OLD.id)
BEGIN
    SELECT RAISE(ABORT, 'a column with cells can''t become one whose cells mean something else');
END;
