CREATE TABLE cells (
    column_id  INTEGER NOT NULL REFERENCES sheet_columns (id) ON DELETE CASCADE,
    pupil_id   INTEGER NOT NULL REFERENCES pupils (id) ON DELETE CASCADE,
    value      TEXT NOT NULL CHECK (value <> ''),
    PRIMARY KEY (column_id, pupil_id)
);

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

CREATE TABLE class_pictures (
    class_id  INTEGER PRIMARY KEY REFERENCES classes (id) ON DELETE CASCADE,
    image     BLOB NOT NULL CHECK (typeof(image) = 'blob' AND length(image) BETWEEN 1 AND 262144)
);

CREATE TABLE class_pupils (
    class_id  INTEGER NOT NULL REFERENCES classes (id) ON DELETE CASCADE,
    pupil_id  INTEGER NOT NULL REFERENCES pupils (id) ON DELETE CASCADE,
    position  INTEGER NOT NULL,
    PRIMARY KEY (class_id, pupil_id)
);

CREATE TABLE classes (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
, year_max_score REAL NOT NULL DEFAULT 10
    CHECK (year_max_score > 0 AND year_max_score <= 10000), year_decimals INTEGER NOT NULL DEFAULT 0
    CHECK (year_decimals BETWEEN 0 AND 3), year_round_up_from INTEGER NOT NULL DEFAULT 50
    CHECK (year_round_up_from BETWEEN 1 AND 99), after_fail TEXT NOT NULL DEFAULT 'new_mark'
    CHECK (after_fail IN ('new_mark', 'higher', 'average', 'higher_up_to_pass')), after_pass TEXT NOT NULL DEFAULT 'higher'
    CHECK (after_pass IN ('higher', 'new_mark', 'average')), resits_shown INTEGER NOT NULL DEFAULT 0
    CHECK (resits_shown IN (0, 1)));

CREATE TRIGGER classes_get_their_first_evaluation AFTER INSERT ON classes
BEGIN
    INSERT INTO evaluations (class_id, position) VALUES (NEW.id, 1);
END;

CREATE TRIGGER classes_have_names_on_insert BEFORE INSERT ON classes
WHEN trim(NEW.name) = ''
BEGIN
    SELECT RAISE(ABORT, 'a class needs a name');
END;

CREATE TRIGGER classes_have_names_on_update BEFORE UPDATE OF name ON classes
WHEN trim(NEW.name) = ''
BEGIN
    SELECT RAISE(ABORT, 'a class needs a name');
END;

CREATE TRIGGER classes_keep_an_evaluation BEFORE DELETE ON evaluations
WHEN EXISTS (SELECT 1 FROM classes WHERE id = OLD.class_id)
    AND NOT EXISTS (SELECT 1 FROM evaluations WHERE class_id = OLD.class_id AND id <> OLD.id)
BEGIN
    SELECT RAISE(ABORT, 'a class keeps at least one evaluation');
END;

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

CREATE TRIGGER columns_with_cells_keep_what_they_mean BEFORE UPDATE OF kind ON sheet_columns
WHEN NEW.kind <> OLD.kind
    AND (OLD.kind = 'round' OR NEW.kind NOT IN ('info', 'test', 'part'))
    AND EXISTS (SELECT 1 FROM cells WHERE column_id = OLD.id)
BEGIN
    SELECT RAISE(ABORT, 'a column with cells can''t become one whose cells mean something else');
END;

CREATE TABLE evaluations (
    id        INTEGER PRIMARY KEY,
    class_id  INTEGER NOT NULL REFERENCES classes (id) ON DELETE CASCADE,
    position  INTEGER NOT NULL,
    title     TEXT NOT NULL DEFAULT ''
, weight REAL
    CHECK (weight IS NULL OR weight BETWEEN 0 AND 1000), must_pass INTEGER NOT NULL DEFAULT 0
    CHECK (must_pass IN (0, 1)));

CREATE TRIGGER evaluations_get_their_name_columns AFTER INSERT ON evaluations
BEGIN
    INSERT INTO sheet_columns (evaluation_id, position, title, kind) VALUES (NEW.id, 1, '', 'first_name');
    INSERT INTO sheet_columns (evaluation_id, position, title, kind) VALUES (NEW.id, 2, '', 'surname');
END;

CREATE TRIGGER evaluations_stay_in_their_class BEFORE UPDATE OF class_id ON evaluations
WHEN NEW.class_id <> OLD.class_id
BEGIN
    SELECT RAISE(ABORT, 'an evaluation stays in its class');
END;

CREATE TABLE group_parts (
    column_id        INTEGER PRIMARY KEY REFERENCES sheet_columns (id) ON DELETE CASCADE,
    group_column_id  INTEGER NOT NULL REFERENCES sheet_columns (id) ON DELETE CASCADE
);

CREATE TRIGGER group_parts_keep_their_columns BEFORE UPDATE OF evaluation_id, kind ON sheet_columns
WHEN (NEW.evaluation_id <> OLD.evaluation_id OR NEW.kind <> OLD.kind) AND EXISTS (
    SELECT 1 FROM group_parts WHERE column_id = OLD.id OR group_column_id = OLD.id
)
BEGIN
    SELECT RAISE(ABORT, 'a part and its group stay in their evaluation and keep their kinds');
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

CREATE INDEX idx_cells_pupil ON cells (pupil_id);

CREATE INDEX idx_class_pupils_pupil ON class_pupils (pupil_id);

CREATE INDEX idx_evaluations_class ON evaluations (class_id, position);

CREATE INDEX idx_group_parts_group ON group_parts (group_column_id);

CREATE INDEX idx_resits_pupil ON resits (pupil_id);

CREATE INDEX idx_round_sources_source ON round_sources (source_column_id);

CREATE INDEX idx_sheet_columns_evaluation ON sheet_columns (evaluation_id, position);

CREATE TRIGGER name_columns_keep_their_kind BEFORE UPDATE OF kind ON sheet_columns
WHEN NEW.kind <> OLD.kind AND (OLD.kind IN ('first_name', 'surname') OR NEW.kind IN ('first_name', 'surname'))
BEGIN
    SELECT RAISE(ABORT, 'a name column stays a name column, and no other column becomes one');
END;

CREATE TRIGGER name_columns_stay BEFORE DELETE ON sheet_columns
WHEN OLD.kind IN ('first_name', 'surname') AND EXISTS (SELECT 1 FROM evaluations WHERE id = OLD.evaluation_id)
BEGIN
    SELECT RAISE(ABORT, 'an evaluation keeps its first-name and surname columns');
END;

CREATE UNIQUE INDEX one_name_column_of_each_kind ON sheet_columns (evaluation_id, kind)
    WHERE kind IN ('first_name', 'surname');

CREATE TABLE pupil_pictures (
    pupil_id  INTEGER PRIMARY KEY REFERENCES pupils (id) ON DELETE CASCADE,
    image     BLOB NOT NULL CHECK (typeof(image) = 'blob' AND length(image) BETWEEN 1 AND 262144)
);

CREATE TABLE pupils (
    id          INTEGER PRIMARY KEY,
    first_name        TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
, surname TEXT NOT NULL DEFAULT '');

CREATE TRIGGER pupils_have_first_names_on_insert BEFORE INSERT ON pupils
WHEN trim(NEW.first_name) = ''
BEGIN
    SELECT RAISE(ABORT, 'a pupil needs a first name');
END;

CREATE TRIGGER pupils_have_first_names_on_update BEFORE UPDATE OF first_name ON pupils
WHEN trim(NEW.first_name) = ''
BEGIN
    SELECT RAISE(ABORT, 'a pupil needs a first name');
END;

CREATE TRIGGER remove_cells_when_pupil_leaves_class AFTER DELETE ON class_pupils
BEGIN
    DELETE FROM cells
    WHERE pupil_id = OLD.pupil_id
      AND column_id IN (
          SELECT sc.id FROM sheet_columns sc JOIN evaluations e ON e.id = sc.evaluation_id
          WHERE e.class_id = OLD.class_id
      );
END;

CREATE TRIGGER remove_resits_when_pupil_leaves_class AFTER DELETE ON class_pupils
BEGIN
    DELETE FROM resits
    WHERE pupil_id = OLD.pupil_id
      AND evaluation_id IN (SELECT id FROM evaluations WHERE class_id = OLD.class_id);
END;

CREATE TABLE resits (
    evaluation_id  INTEGER NOT NULL REFERENCES evaluations (id) ON DELETE CASCADE,
    pupil_id       INTEGER NOT NULL REFERENCES pupils (id) ON DELETE CASCADE,
    mark           TEXT NOT NULL CHECK (trim(mark) <> ''),
    PRIMARY KEY (evaluation_id, pupil_id)
);

CREATE TRIGGER resits_keep_a_pupil_of_the_class BEFORE UPDATE OF evaluation_id, pupil_id ON resits
WHEN NOT EXISTS (
    SELECT 1 FROM evaluations e JOIN class_pupils cp ON cp.class_id = e.class_id
    WHERE e.id = NEW.evaluation_id AND cp.pupil_id = NEW.pupil_id
)
BEGIN
    SELECT RAISE(ABORT, 'a resit must belong to a pupil of its evaluation''s class');
END;

CREATE TRIGGER resits_need_a_pupil_of_the_class BEFORE INSERT ON resits
WHEN NOT EXISTS (
    SELECT 1 FROM evaluations e JOIN class_pupils cp ON cp.class_id = e.class_id
    WHERE e.id = NEW.evaluation_id AND cp.pupil_id = NEW.pupil_id
)
BEGIN
    SELECT RAISE(ABORT, 'a resit must belong to a pupil of its evaluation''s class');
END;

CREATE TABLE round_sources (
    column_id         INTEGER PRIMARY KEY REFERENCES sheet_columns (id) ON DELETE CASCADE,
    source_column_id  INTEGER NOT NULL REFERENCES sheet_columns (id) ON DELETE CASCADE
);

CREATE TRIGGER round_sources_keep_their_columns BEFORE UPDATE OF evaluation_id, kind ON sheet_columns
WHEN (NEW.evaluation_id <> OLD.evaluation_id OR NEW.kind <> OLD.kind) AND (
    EXISTS (SELECT 1 FROM round_sources WHERE column_id = OLD.id)
    OR (EXISTS (SELECT 1 FROM round_sources WHERE source_column_id = OLD.id)
        AND (NEW.evaluation_id <> OLD.evaluation_id OR NEW.kind NOT IN ('test', 'group', 'weighted', 'average')))
)
BEGIN
    SELECT RAISE(ABORT, 'a rounded column and its source stay in their evaluation, and keep the kinds their link needs');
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

CREATE TABLE "sheet_columns" (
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

CREATE TABLE year_exams (
    class_id  INTEGER NOT NULL,
    pupil_id  INTEGER NOT NULL,
    mark      TEXT NOT NULL CHECK (trim(mark) <> ''),
    PRIMARY KEY (class_id, pupil_id),
    FOREIGN KEY (class_id, pupil_id) REFERENCES class_pupils (class_id, pupil_id) ON DELETE CASCADE
);
