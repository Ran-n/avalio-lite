/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:12:31.875809
+ Revised: 	2026/12/02 09:12:31.875809
*/

-- A class's picture, one at most, shown on its home card, in the sidebar and over its sheet. Like a
-- pupil's (012), a small square JPEG the app makes, kept in the database so it is encrypted and
-- backed up with the marks; its key is the class, the only determinant, so it is in BCNF.
CREATE TABLE class_pictures (
    class_id  INTEGER PRIMARY KEY REFERENCES classes (id) ON DELETE CASCADE,
    image     BLOB NOT NULL CHECK (typeof(image) = 'blob' AND length(image) BETWEEN 1 AND 262144)
);
