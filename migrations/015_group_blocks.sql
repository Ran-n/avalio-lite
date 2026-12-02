/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:11:33.224051
+ Revised: 	2026/12/02 09:11:33.224051
*/

-- A group and its parts are one block on the sheet: the parts side by side, right before the
-- group's own mark, with nothing else between them. 0.13 let the parts and the group be moved one
-- by one, so a file may have them apart. Every class's columns are numbered again with each
-- group's parts gathered right before it, in their own order; every other column keeps its place
-- among the rest. No row, setting or link changes, only `position`.
--
-- The new places are worked out into a table first, so the update never reads positions it has
-- already changed.
CREATE TEMP TABLE column_places AS
SELECT c.id AS id,
       ROW_NUMBER() OVER (
           PARTITION BY c.class_id
           ORDER BY COALESCE(g.position, c.position),
                    CASE WHEN g.id IS NULL THEN 1 ELSE 0 END,
                    c.position,
                    c.id
       ) AS place
FROM sheet_columns c
LEFT JOIN group_parts gp ON gp.column_id = c.id
LEFT JOIN sheet_columns g ON g.id = gp.group_column_id;

UPDATE sheet_columns SET position = (SELECT place FROM column_places WHERE column_places.id = sheet_columns.id);

DROP TABLE column_places;
