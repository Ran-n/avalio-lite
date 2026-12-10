/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:50:56.577336
+ Revised: 	2026/12/07 15:50:59.349364
*/

-- Where a rounded column starts rounding up, as hundredths of its last decimal place: 50 rounds
-- 4.5 up to 5 (half up, the only way before), 60 rounds 4.5 down to 4 and 4.6 up to 5. Every
-- rounded column has one, from 1 to 99; no other kind has one. Rounded columns made before keep
-- rounding half up (50).
--
-- Added in place rather than by rebuilding the table: the range is a CHECK on the new column, and
-- "every rounded column has one, no other kind" is kept by triggers, as 009's rules are, because
-- SQLite tests an added CHECK against the rows already there and these get their value only after.

ALTER TABLE sheet_columns ADD COLUMN round_up_from INTEGER
    CHECK (round_up_from IS NULL OR round_up_from BETWEEN 1 AND 99);

UPDATE sheet_columns SET round_up_from = 50 WHERE kind = 'round';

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
