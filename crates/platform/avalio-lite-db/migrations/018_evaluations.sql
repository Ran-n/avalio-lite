/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:51.403267
+ Revised: 	2026/12/23 17:19:56.076959
*/

-- Evaluations: a class's year is split into evaluations (first, second, third...), each with a sheet of
-- its own. The pupils stay with the class, so every evaluation has the same ones; the columns move from
-- the class to the evaluation. Each class there is gets one evaluation, holding all its columns, so
-- nothing looks different until a second one is added.
--
-- `sheet_columns.class_id` goes rather than staying beside `evaluation_id`: the evaluation decides the
-- class, so keeping both would be a transitive dependency and the table would leave BCNF (D11 in
-- docs/design-decisions.md).
--
-- SQLite can't drop a column that a foreign key uses, so `sheet_columns` is rebuilt the way 014 rebuilt
-- it (create the new table, copy, drop the old, rename). The runner turns foreign keys off around this
-- file and checks the references before committing. No column, setting, link or mark changes.

-- Triggers on other tables that name sheet_columns would fail the rename, and the ones on
-- sheet_columns go with the old table. All of them are made again below.
DROP TRIGGER cells_keep_a_pupil_of_the_class;
DROP TRIGGER cells_need_a_pupil_of_the_class;
DROP TRIGGER cells_only_in_typed_columns_on_insert;
DROP TRIGGER cells_only_in_typed_columns_on_update;
DROP TRIGGER rounded_cells_hold_hundredths_on_insert;
DROP TRIGGER rounded_cells_hold_hundredths_on_update;
DROP TRIGGER remove_cells_when_pupil_leaves_class;
DROP TRIGGER classes_get_their_name_columns;
DROP TRIGGER round_sources_on_insert;
DROP TRIGGER round_sources_on_update;
DROP TRIGGER group_parts_on_insert;
DROP TRIGGER group_parts_on_update;

-- One evaluation of a class. An empty title means "named by its place", in the interface language
-- ("1st evaluation"), so it follows the language and the order until the teacher types one.
CREATE TABLE evaluations (
    id        INTEGER PRIMARY KEY,
    class_id  INTEGER NOT NULL REFERENCES classes (id) ON DELETE CASCADE,
    position  INTEGER NOT NULL,
    title     TEXT NOT NULL DEFAULT ''
);

CREATE INDEX idx_evaluations_class ON evaluations (class_id, position);

INSERT INTO evaluations (id, class_id, position) SELECT id, id, 1 FROM classes;

-- One column of an evaluation's sheet, as in 014 and 016 but for `evaluation_id`.
CREATE TABLE sheet_columns_new (
    id                INTEGER PRIMARY KEY,
    evaluation_id     INTEGER NOT NULL REFERENCES evaluations (id) ON DELETE CASCADE,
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
    round_up_from     INTEGER CHECK (round_up_from IS NULL OR round_up_from BETWEEN 1 AND 99),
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

-- a class's one evaluation has the class's own id here, so `class_id` is the evaluation's id
INSERT INTO sheet_columns_new
    (id, evaluation_id, position, title, kind, weight, max_score, decimals, bonus, width, parts_hidden, round_up_from)
SELECT id, class_id, position, title, kind, weight, max_score, decimals, bonus, width, parts_hidden, round_up_from
FROM sheet_columns;

DROP TABLE sheet_columns;
ALTER TABLE sheet_columns_new RENAME TO sheet_columns;

CREATE INDEX idx_sheet_columns_evaluation ON sheet_columns (evaluation_id, position);
CREATE UNIQUE INDEX one_name_column_of_each_kind ON sheet_columns (evaluation_id, kind)
    WHERE kind IN ('first_name', 'surname');

-- Every class has at least one evaluation, and every evaluation its two name columns.
CREATE TRIGGER evaluations_get_their_name_columns AFTER INSERT ON evaluations
BEGIN
    INSERT INTO sheet_columns (evaluation_id, position, title, kind) VALUES (NEW.id, 1, '', 'first_name');
    INSERT INTO sheet_columns (evaluation_id, position, title, kind) VALUES (NEW.id, 2, '', 'surname');
END;

CREATE TRIGGER classes_get_their_first_evaluation AFTER INSERT ON classes
BEGIN
    INSERT INTO evaluations (class_id, position) VALUES (NEW.id, 1);
END;

CREATE TRIGGER classes_keep_an_evaluation BEFORE DELETE ON evaluations
WHEN EXISTS (SELECT 1 FROM classes WHERE id = OLD.class_id)
    AND NOT EXISTS (SELECT 1 FROM evaluations WHERE class_id = OLD.class_id AND id <> OLD.id)
BEGIN
    SELECT RAISE(ABORT, 'a class keeps at least one evaluation');
END;

-- Its marks belong to the pupils of its class.
CREATE TRIGGER evaluations_stay_in_their_class BEFORE UPDATE OF class_id ON evaluations
WHEN NEW.class_id <> OLD.class_id
BEGIN
    SELECT RAISE(ABORT, 'an evaluation stays in its class');
END;

-- The triggers of 009, 010 and 014 on sheet_columns, the name columns' now by evaluation.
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
WHEN OLD.kind IN ('first_name', 'surname') AND EXISTS (SELECT 1 FROM evaluations WHERE id = OLD.evaluation_id)
BEGIN
    SELECT RAISE(ABORT, 'an evaluation keeps its first-name and surname columns');
END;

CREATE TRIGGER name_columns_keep_their_kind BEFORE UPDATE OF kind ON sheet_columns
WHEN NEW.kind <> OLD.kind AND (OLD.kind IN ('first_name', 'surname') OR NEW.kind IN ('first_name', 'surname'))
BEGIN
    SELECT RAISE(ABORT, 'a name column stays a name column, and no other column becomes one');
END;

-- The triggers of 016 and 017 on sheet_columns, as they were.
CREATE TRIGGER round_up_from_on_insert BEFORE INSERT ON sheet_columns
WHEN (NEW.kind = 'round') <> (NEW.round_up_from IS NOT NULL)
BEGIN
    SELECT RAISE(ABORT, 'every rounded column, and no other kind, says where it rounds up from');
END;

CREATE TRIGGER round_up_from_on_update BEFORE UPDATE OF kind, round_up_from ON sheet_columns
WHEN (NEW.kind = 'round') <> (NEW.round_up_from IS NOT NULL)
BEGIN
    SELECT RAISE(ABORT, 'every rounded column, and no other kind, says where it rounds up from');
END;

CREATE TRIGGER columns_with_cells_keep_what_they_mean BEFORE UPDATE OF kind ON sheet_columns
WHEN NEW.kind <> OLD.kind
    AND (OLD.kind = 'round' OR NEW.kind NOT IN ('info', 'test', 'part'))
    AND EXISTS (SELECT 1 FROM cells WHERE column_id = OLD.id)
BEGIN
    SELECT RAISE(ABORT, 'a column with cells can''t become one whose cells mean something else');
END;

-- Linked columns stay in their evaluation: a rounding or a group never reaches into another one.
CREATE TRIGGER group_parts_keep_their_columns BEFORE UPDATE OF evaluation_id, kind ON sheet_columns
WHEN (NEW.evaluation_id <> OLD.evaluation_id OR NEW.kind <> OLD.kind) AND EXISTS (
    SELECT 1 FROM group_parts WHERE column_id = OLD.id OR group_column_id = OLD.id
)
BEGIN
    SELECT RAISE(ABORT, 'a part and its group stay in their evaluation and keep their kinds');
END;

CREATE TRIGGER round_sources_keep_their_columns BEFORE UPDATE OF evaluation_id, kind ON sheet_columns
WHEN (NEW.evaluation_id <> OLD.evaluation_id OR NEW.kind <> OLD.kind) AND (
    EXISTS (SELECT 1 FROM round_sources WHERE column_id = OLD.id)
    OR (EXISTS (SELECT 1 FROM round_sources WHERE source_column_id = OLD.id)
        AND (NEW.evaluation_id <> OLD.evaluation_id OR NEW.kind NOT IN ('test', 'group', 'weighted', 'average')))
)
BEGIN
    SELECT RAISE(ABORT, 'a rounded column and its source stay in their evaluation, and keep the kinds their link needs');
END;

CREATE TRIGGER group_parts_on_insert BEFORE INSERT ON group_parts
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns p JOIN sheet_columns g ON g.evaluation_id = p.evaluation_id
    WHERE p.id = NEW.column_id AND p.kind = 'part' AND g.id = NEW.group_column_id AND g.kind = 'group'
)
BEGIN
    SELECT RAISE(ABORT, 'a part must belong to a group of its own evaluation');
END;

CREATE TRIGGER group_parts_on_update BEFORE UPDATE OF column_id, group_column_id ON group_parts
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns p JOIN sheet_columns g ON g.evaluation_id = p.evaluation_id
    WHERE p.id = NEW.column_id AND p.kind = 'part' AND g.id = NEW.group_column_id AND g.kind = 'group'
)
BEGIN
    SELECT RAISE(ABORT, 'a part must belong to a group of its own evaluation');
END;

CREATE TRIGGER round_sources_on_insert BEFORE INSERT ON round_sources
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns r JOIN sheet_columns s ON s.evaluation_id = r.evaluation_id
    WHERE r.id = NEW.column_id AND r.kind = 'round'
      AND s.id = NEW.source_column_id AND s.kind IN ('test', 'group', 'weighted', 'average')
)
BEGIN
    SELECT RAISE(ABORT, 'a rounded column must round a test, group, final grade or average of its own evaluation');
END;

CREATE TRIGGER round_sources_on_update BEFORE UPDATE OF column_id, source_column_id ON round_sources
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns r JOIN sheet_columns s ON s.evaluation_id = r.evaluation_id
    WHERE r.id = NEW.column_id AND r.kind = 'round'
      AND s.id = NEW.source_column_id AND s.kind IN ('test', 'group', 'weighted', 'average')
)
BEGIN
    SELECT RAISE(ABORT, 'a rounded column must round a test, group, final grade or average of its own evaluation');
END;

-- Leaving a class takes the pupil's marks in all its evaluations.
CREATE TRIGGER remove_cells_when_pupil_leaves_class AFTER DELETE ON class_pupils
BEGIN
    DELETE FROM cells
    WHERE pupil_id = OLD.pupil_id
      AND column_id IN (
          SELECT sc.id FROM sheet_columns sc JOIN evaluations e ON e.id = sc.evaluation_id
          WHERE e.class_id = OLD.class_id
      );
END;

CREATE TRIGGER cells_need_a_pupil_of_the_class BEFORE INSERT ON cells
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns sc
    JOIN evaluations e ON e.id = sc.evaluation_id
    JOIN class_pupils cp ON cp.class_id = e.class_id
    WHERE sc.id = NEW.column_id AND cp.pupil_id = NEW.pupil_id
)
BEGIN
    SELECT RAISE(ABORT, 'a cell must belong to a pupil of its column''s class');
END;

CREATE TRIGGER cells_keep_a_pupil_of_the_class BEFORE UPDATE OF column_id, pupil_id ON cells
WHEN NOT EXISTS (
    SELECT 1 FROM sheet_columns sc
    JOIN evaluations e ON e.id = sc.evaluation_id
    JOIN class_pupils cp ON cp.class_id = e.class_id
    WHERE sc.id = NEW.column_id AND cp.pupil_id = NEW.pupil_id
)
BEGIN
    SELECT RAISE(ABORT, 'a cell must belong to a pupil of its column''s class');
END;

-- The triggers of 017 on cells, as they were.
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
