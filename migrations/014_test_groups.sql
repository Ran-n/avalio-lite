/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:12:31.987277
+ Revised: 	2026/12/02 09:12:31.987277
*/

-- Grouped tests: a group column counts towards the final grade like a test (a weight, a maximum, maybe
-- a bonus), but its mark isn't typed: it is the mean of its parts, each a mark out of its own maximum
-- that counts only through the group. A group can fold its parts away so the sheet shows the group
-- alone (`parts_hidden`).
--
-- Which group a part belongs to is a link of its own (`group_parts`), keyed by the part, as a rounded
-- column's source is (011): a `group_column_id` in `sheet_columns` would decide the part's class
-- through the group's, a transitive dependency, and the table would no longer be in BCNF (D11 in
-- docs/design-decisions.md).
--
-- SQLite can't change a CHECK in place, so `sheet_columns` is rebuilt the way 011 rebuilt it (create
-- the new table, copy, drop the old, rename). The runner turns foreign keys off around this file and
-- checks the references with `foreign_key_check` before committing. No row changes: no file has a
-- group or a part yet.

-- Triggers on other tables that name sheet_columns would fail the rename, and the ones on
-- sheet_columns go with the old table. All of them are made again below; the ones that list kinds
-- now list the new ones too.
DROP TRIGGER cells_keep_a_pupil_of_the_class;
DROP TRIGGER cells_need_a_pupil_of_the_class;
DROP TRIGGER cells_only_in_typed_columns_on_insert;
DROP TRIGGER cells_only_in_typed_columns_on_update;
DROP TRIGGER remove_cells_when_pupil_leaves_class;
DROP TRIGGER classes_get_their_name_columns;
DROP TRIGGER round_sources_on_insert;
DROP TRIGGER round_sources_on_update;

-- One column of a class's sheet. The settings that apply depend on the kind:
--   first_name, surname  the pupil's names, from `pupils`; no title (it follows the interface
--                        language), no settings, never cells; exactly one of each per class
--   info      free text, no settings
--   test      a score out of max_score, counting weight % towards the final grade
--   group     the mean of its parts' score / max (group_parts), shown out of max_score, counting
--             weight % towards the final grade like a test; parts_hidden folds its parts away
--   part      a score out of max_score that counts only through its group (group_parts)
--   weighted  final grade: sum of weight% x (score / max) of the tests and groups, out of max_score
--   average   mean of the graded tests' and groups' score / max, shown out of max_score
--   round     the source's value rounded to `decimals` places (round_sources)
-- Computed kinds (group, weighted, average, round) never store cells.
CREATE TABLE sheet_columns_new (
    id                INTEGER PRIMARY KEY,
    class_id          INTEGER NOT NULL REFERENCES classes (id) ON DELETE CASCADE,
    position          INTEGER NOT NULL,
    title             TEXT NOT NULL,
    kind              TEXT NOT NULL
        CHECK (kind IN ('first_name', 'surname', 'info', 'test', 'group', 'part', 'weighted', 'average', 'round')),
    weight            REAL,
    max_score         REAL,
    decimals          INTEGER,
    bonus             INTEGER NOT NULL DEFAULT 0
        CHECK (bonus IN (0, 1) AND (bonus = 0 OR kind IN ('test', 'group'))),
    width             INTEGER CHECK (width IS NULL OR width BETWEEN 72 AND 640),
    parts_hidden      INTEGER NOT NULL DEFAULT 0 CHECK (parts_hidden IN (0, 1) AND (parts_hidden = 0 OR kind = 'group')),
    CHECK (CASE kind
        WHEN 'first_name' THEN title = '' AND weight IS NULL AND max_score IS NULL
            AND decimals IS NULL
        WHEN 'surname' THEN title = '' AND weight IS NULL AND max_score IS NULL
            AND decimals IS NULL
        WHEN 'info' THEN weight IS NULL AND max_score IS NULL
            AND decimals IS NULL
        WHEN 'test' THEN weight IS NOT NULL AND weight >= 0
            AND max_score IS NOT NULL AND max_score > 0
            AND decimals IS NULL
        WHEN 'group' THEN weight IS NOT NULL AND weight >= 0
            AND max_score IS NOT NULL AND max_score > 0
            AND decimals IS NULL
        WHEN 'round' THEN weight IS NULL AND max_score IS NULL
            AND decimals IS NOT NULL AND decimals BETWEEN 0 AND 3
        ELSE weight IS NULL AND max_score IS NOT NULL AND max_score > 0
            AND decimals IS NULL
    END)
);

INSERT INTO sheet_columns_new (id, class_id, position, title, kind, weight, max_score, decimals, bonus, width)
SELECT id, class_id, position, title, kind, weight, max_score, decimals, bonus, width
FROM sheet_columns;

DROP TABLE sheet_columns;
ALTER TABLE sheet_columns_new RENAME TO sheet_columns;

CREATE INDEX idx_sheet_columns_class ON sheet_columns (class_id, position);
CREATE UNIQUE INDEX one_name_column_of_each_kind ON sheet_columns (class_id, kind)
    WHERE kind IN ('first_name', 'surname');

-- One link per part (its primary key), to a group of the same class. Deleting the group deletes the
-- link (the app first turns the parts into tests, so their marks stay); deleting the part deletes it too.
CREATE TABLE group_parts (
    column_id        INTEGER PRIMARY KEY REFERENCES sheet_columns (id) ON DELETE CASCADE,
    group_column_id  INTEGER NOT NULL REFERENCES sheet_columns (id) ON DELETE CASCADE
);

CREATE INDEX idx_group_parts_group ON group_parts (group_column_id);

CREATE TRIGGER group_parts_on_insert BEFORE INSERT ON group_parts
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns p JOIN sheet_columns g ON g.class_id = p.class_id
    WHERE p.id = NEW.column_id AND p.kind = 'part' AND g.id = NEW.group_column_id AND g.kind = 'group'
)
BEGIN
    SELECT RAISE(ABORT, 'a part must belong to a group of its own class');
END;

CREATE TRIGGER group_parts_on_update BEFORE UPDATE OF column_id, group_column_id ON group_parts
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns p JOIN sheet_columns g ON g.class_id = p.class_id
    WHERE p.id = NEW.column_id AND p.kind = 'part' AND g.id = NEW.group_column_id AND g.kind = 'group'
)
BEGIN
    SELECT RAISE(ABORT, 'a part must belong to a group of its own class');
END;

-- A part and its group stay in their class and keep their kinds while they are linked.
CREATE TRIGGER group_parts_keep_their_columns BEFORE UPDATE OF class_id, kind ON sheet_columns
WHEN (NEW.class_id <> OLD.class_id OR NEW.kind <> OLD.kind) AND EXISTS (
    SELECT 1 FROM group_parts WHERE column_id = OLD.id OR group_column_id = OLD.id
)
BEGIN
    SELECT RAISE(ABORT, 'a part and its group stay in their class and keep their kinds');
END;

-- The triggers of 009 that were on sheet_columns, as they were.
CREATE TRIGGER column_limits_on_insert BEFORE INSERT ON sheet_columns
WHEN (NEW.weight IS NOT NULL AND NEW.weight > 1000)
  OR (NEW.max_score IS NOT NULL AND NEW.max_score > 10000)
BEGIN
    SELECT RAISE(ABORT, 'a weight is at most 1000 and a maximum score at most 10000');
END;

CREATE TRIGGER column_limits_on_update BEFORE UPDATE OF weight, max_score ON sheet_columns
WHEN (NEW.weight IS NOT NULL AND NEW.weight > 1000)
  OR (NEW.max_score IS NOT NULL AND NEW.max_score > 10000)
BEGIN
    SELECT RAISE(ABORT, 'a weight is at most 1000 and a maximum score at most 10000');
END;

CREATE TRIGGER columns_have_titles_on_insert BEFORE INSERT ON sheet_columns
WHEN NEW.kind NOT IN ('first_name', 'surname') AND trim(NEW.title) = ''
BEGIN
    SELECT RAISE(ABORT, 'a column other than the names needs a title');
END;

CREATE TRIGGER columns_have_titles_on_update BEFORE UPDATE OF title, kind ON sheet_columns
WHEN NEW.kind NOT IN ('first_name', 'surname') AND trim(NEW.title) = ''
BEGIN
    SELECT RAISE(ABORT, 'a column other than the names needs a title');
END;

CREATE TRIGGER name_columns_stay BEFORE DELETE ON sheet_columns
WHEN OLD.kind IN ('first_name', 'surname') AND EXISTS (SELECT 1 FROM classes WHERE id = OLD.class_id)
BEGIN
    SELECT RAISE(ABORT, 'a class keeps its first-name and surname columns');
END;

CREATE TRIGGER name_columns_keep_their_kind BEFORE UPDATE OF kind ON sheet_columns
WHEN NEW.kind <> OLD.kind AND (OLD.kind IN ('first_name', 'surname') OR NEW.kind IN ('first_name', 'surname'))
BEGIN
    SELECT RAISE(ABORT, 'a name column stays a name column, and no other column becomes one');
END;

-- The triggers of 007 that name sheet_columns, as they were.
CREATE TRIGGER classes_get_their_name_columns AFTER INSERT ON classes
BEGIN
    INSERT INTO sheet_columns (class_id, position, title, kind) VALUES (NEW.id, 1, '', 'first_name');
    INSERT INTO sheet_columns (class_id, position, title, kind) VALUES (NEW.id, 2, '', 'surname');
END;

CREATE TRIGGER remove_cells_when_pupil_leaves_class AFTER DELETE ON class_pupils
BEGIN
    DELETE FROM cells
    WHERE pupil_id = OLD.pupil_id
      AND column_id IN (SELECT id FROM sheet_columns WHERE class_id = OLD.class_id);
END;

CREATE TRIGGER cells_need_a_pupil_of_the_class BEFORE INSERT ON cells
WHEN NOT EXISTS (
    SELECT 1 FROM class_pupils cp JOIN sheet_columns sc ON sc.class_id = cp.class_id
    WHERE sc.id = NEW.column_id AND cp.pupil_id = NEW.pupil_id
)
BEGIN
    SELECT RAISE(ABORT, 'a cell must belong to a pupil of its column''s class');
END;

CREATE TRIGGER cells_keep_a_pupil_of_the_class BEFORE UPDATE OF column_id, pupil_id ON cells
WHEN NOT EXISTS (
    SELECT 1 FROM class_pupils cp JOIN sheet_columns sc ON sc.class_id = cp.class_id
    WHERE sc.id = NEW.column_id AND cp.pupil_id = NEW.pupil_id
)
BEGIN
    SELECT RAISE(ABORT, 'a cell must belong to a pupil of its column''s class');
END;

-- Parts are typed in, as tests are.
CREATE TRIGGER cells_only_in_typed_columns_on_insert BEFORE INSERT ON cells
WHEN NOT EXISTS (SELECT 1 FROM sheet_columns WHERE id = NEW.column_id AND kind IN ('info', 'test', 'part'))
BEGIN
    SELECT RAISE(ABORT, 'only info, test and part columns hold typed cells');
END;

CREATE TRIGGER cells_only_in_typed_columns_on_update BEFORE UPDATE OF column_id ON cells
WHEN NOT EXISTS (SELECT 1 FROM sheet_columns WHERE id = NEW.column_id AND kind IN ('info', 'test', 'part'))
BEGIN
    SELECT RAISE(ABORT, 'only info, test and part columns hold typed cells');
END;

-- A rounded column may round a group too: it is a mark out of a maximum, as a test is.
CREATE TRIGGER round_sources_on_insert BEFORE INSERT ON round_sources
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns r JOIN sheet_columns s ON s.class_id = r.class_id
    WHERE r.id = NEW.column_id AND r.kind = 'round'
      AND s.id = NEW.source_column_id AND s.kind IN ('test', 'group', 'weighted', 'average')
)
BEGIN
    SELECT RAISE(ABORT, 'a rounded column must round a test, group, final grade or average of its own class');
END;

CREATE TRIGGER round_sources_on_update BEFORE UPDATE OF column_id, source_column_id ON round_sources
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns r JOIN sheet_columns s ON s.class_id = r.class_id
    WHERE r.id = NEW.column_id AND r.kind = 'round'
      AND s.id = NEW.source_column_id AND s.kind IN ('test', 'group', 'weighted', 'average')
)
BEGIN
    SELECT RAISE(ABORT, 'a rounded column must round a test, group, final grade or average of its own class');
END;

-- The trigger of 011 on sheet_columns, with groups among the kinds a source may have.
CREATE TRIGGER round_sources_keep_their_columns BEFORE UPDATE OF class_id, kind ON sheet_columns
WHEN (NEW.class_id <> OLD.class_id OR NEW.kind <> OLD.kind) AND (
    EXISTS (SELECT 1 FROM round_sources WHERE column_id = OLD.id)
    OR (EXISTS (SELECT 1 FROM round_sources WHERE source_column_id = OLD.id)
        AND (NEW.class_id <> OLD.class_id OR NEW.kind NOT IN ('test', 'group', 'weighted', 'average')))
)
BEGIN
    SELECT RAISE(ABORT, 'a rounded column and its source stay in their class, and keep the kinds their link needs');
END;
