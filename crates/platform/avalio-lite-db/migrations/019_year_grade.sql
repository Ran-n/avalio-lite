/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:51.694796
+ Revised: 	2026/12/23 19:52:31.797690
*/

-- The year's grade: the mean of a class's evaluations, with resits and a year exam. The grade itself is
-- calculated, never stored, as every other final grade; what is kept is how each class works it out and
-- the marks typed for it.

-- How a class works out its year. Each setting depends on the class alone, and every class has all of
-- them, so they are columns of `classes`:
--   year_max_score      what the year's grade is out of
--   year_decimals       the rounded grade's decimals
--   year_round_up_from  where it rounds up from, in hundredths of its last place (016)
--   after_fail          what counts when a pupil who had failed takes a resit or the year exam
--   after_pass          the same for a pupil who had passed and wants a better grade
--   resits_shown        whether the year's sheet shows the resits and the year exam
ALTER TABLE classes ADD COLUMN year_max_score REAL NOT NULL DEFAULT 10
    CHECK (year_max_score > 0 AND year_max_score <= 10000);
ALTER TABLE classes ADD COLUMN year_decimals INTEGER NOT NULL DEFAULT 0
    CHECK (year_decimals BETWEEN 0 AND 3);
ALTER TABLE classes ADD COLUMN year_round_up_from INTEGER NOT NULL DEFAULT 50
    CHECK (year_round_up_from BETWEEN 1 AND 99);
ALTER TABLE classes ADD COLUMN after_fail TEXT NOT NULL DEFAULT 'new_mark'
    CHECK (after_fail IN ('new_mark', 'higher', 'average', 'higher_up_to_pass'));
ALTER TABLE classes ADD COLUMN after_pass TEXT NOT NULL DEFAULT 'higher'
    CHECK (after_pass IN ('higher', 'new_mark', 'average'));
ALTER TABLE classes ADD COLUMN resits_shown INTEGER NOT NULL DEFAULT 0
    CHECK (resits_shown IN (0, 1));

-- What an evaluation counts towards the year, in %; NULL for an equal
-- share of what the others leave, so a class with none counts them all the same.
ALTER TABLE evaluations ADD COLUMN weight REAL
    CHECK (weight IS NULL OR weight BETWEEN 0 AND 1000);
-- Failing it fails the year, whatever the mean.
ALTER TABLE evaluations ADD COLUMN must_pass INTEGER NOT NULL DEFAULT 0
    CHECK (must_pass IN (0, 1));

-- A pupil's resit of an evaluation, out of the maximum of its final grade; as typed, like a cell. Only
-- non-empty values are stored.
CREATE TABLE resits (
    evaluation_id  INTEGER NOT NULL REFERENCES evaluations (id) ON DELETE CASCADE,
    pupil_id       INTEGER NOT NULL REFERENCES pupils (id) ON DELETE CASCADE,
    mark           TEXT NOT NULL CHECK (trim(mark) <> ''),
    PRIMARY KEY (evaluation_id, pupil_id)
);

CREATE INDEX idx_resits_pupil ON resits (pupil_id);

CREATE TRIGGER resits_need_a_pupil_of_the_class BEFORE INSERT ON resits
WHEN NOT EXISTS (
    SELECT 1 FROM evaluations e JOIN class_pupils cp ON cp.class_id = e.class_id
    WHERE e.id = NEW.evaluation_id AND cp.pupil_id = NEW.pupil_id
)
BEGIN
    SELECT RAISE(ABORT, 'a resit must belong to a pupil of its evaluation''s class');
END;

CREATE TRIGGER resits_keep_a_pupil_of_the_class BEFORE UPDATE OF evaluation_id, pupil_id ON resits
WHEN NOT EXISTS (
    SELECT 1 FROM evaluations e JOIN class_pupils cp ON cp.class_id = e.class_id
    WHERE e.id = NEW.evaluation_id AND cp.pupil_id = NEW.pupil_id
)
BEGIN
    SELECT RAISE(ABORT, 'a resit must belong to a pupil of its evaluation''s class');
END;

CREATE TRIGGER remove_resits_when_pupil_leaves_class AFTER DELETE ON class_pupils
BEGIN
    DELETE FROM resits
    WHERE pupil_id = OLD.pupil_id
      AND evaluation_id IN (SELECT id FROM evaluations WHERE class_id = OLD.class_id);
END;

-- A pupil's year exam, out of the class's `year_max_score`; as typed. The key is the pupil's place in
-- the class, so it goes when they leave.
CREATE TABLE year_exams (
    class_id  INTEGER NOT NULL,
    pupil_id  INTEGER NOT NULL,
    mark      TEXT NOT NULL CHECK (trim(mark) <> ''),
    PRIMARY KEY (class_id, pupil_id),
    FOREIGN KEY (class_id, pupil_id) REFERENCES class_pupils (class_id, pupil_id) ON DELETE CASCADE
);
