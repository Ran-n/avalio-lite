/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 09:47:16.443698
+ Revised: 	2026/12/24 13:15:14.818910
*/

//! Pupils' and classes' pictures as Slint images, and the initials shown where there is none. A picture
//! is turned into an image once per size and kept for the next redraw: opening the JPEGs of a large class
//! takes far longer than everything else a redraw does.

use std::cell::RefCell;
use std::collections::HashMap;

use rusqlite::Connection;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

use avalio_lite_error::Result;
use avalio_lite_gradebook::model::Pupil;
use avalio_lite_gradebook::pictures;

/// The pixels an avatar is drawn from, at least twice its size on screen so it stays sharp when
/// Windows scales the display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Size {
    /// the start of a sheet's row
    Row,
    /// the pupil view's menu and page
    Card,
    /// the pupil panel
    Panel,
}

impl Size {
    fn pixels(self) -> u32 {
        match self {
            Self::Row => 64,
            Self::Card => 128,
            Self::Panel => pictures::PICTURE_SIDE,
        }
    }
}

/// The most memory the kept images take; past it they are all dropped and made again as they are shown.
/// A row's avatar is 16 KB, so this holds the pictures of far more pupils than a teacher has.
const KEPT_BYTES: usize = 64 * 1024 * 1024;

/// The images made so far. Each is kept under the hash of the picture it was made from, not under whose
/// it is, so a picture that changed, or the same id in another database, can never find an old one.
#[derive(Default)]
struct Kept {
    images: HashMap<(blake3::Hash, Size), Image>,
    bytes: usize,
}

thread_local! {
    // Slint's images stay on the thread that draws them
    static KEPT: RefCell<Kept> = RefCell::default();
}

/// Drops the kept images: when the database is locked or another one opens, no picture of the one left
/// stays in memory for longer.
pub fn forget_all() {
    KEPT.take();
}

/// The avatars of a class's pupils who have a picture, by pupil id.
pub fn class_avatars(connection: &Connection, class_id: i64, size: Size) -> Result<HashMap<i64, Image>> {
    let pictures = pictures::class_pictures(connection, class_id)?;
    let avatars = pictures
        .into_iter()
        .map(|(pupil_id, picture)| (pupil_id, avatar(&format!("pupil {pupil_id}"), &picture, size)));
    Ok(avatars.collect())
}

/// The pupil's avatar; an empty image when they have no picture.
pub fn pupil_avatar(connection: &Connection, pupil_id: i64, size: Size) -> Result<Image> {
    let picture = pictures::picture(connection, pupil_id)?;
    Ok(picture.map(|picture| avatar(&format!("pupil {pupil_id}"), &picture, size)).unwrap_or_default())
}

/// The class's own avatar; an empty image when it has no picture.
pub fn class_avatar(connection: &Connection, class_id: i64, size: Size) -> Result<Image> {
    let picture = pictures::class_picture(connection, class_id)?;
    Ok(picture.map(|picture| avatar(&format!("class {class_id}"), &picture, size)).unwrap_or_default())
}

/// The avatar made from `picture`, kept from an earlier redraw or made now.
fn avatar(whose: &str, picture: &[u8], size: Size) -> Image {
    let key = (blake3::hash(picture), size);
    if let Some(image) = KEPT.with_borrow(|kept| kept.images.get(&key).cloned()) {
        return image;
    }
    let image = decode(whose, picture, size);
    KEPT.with_borrow_mut(|kept| {
        let bytes = 4 * size.pixels() as usize * size.pixels() as usize;
        if kept.bytes + bytes > KEPT_BYTES {
            *kept = Kept::default();
        }
        kept.images.insert(key, image.clone());
        kept.bytes += bytes;
    });
    image
}

/// A stored picture that can't be read (a damaged file) leaves the initials, and is logged; `whose`
/// says in the log whose it is ("pupil 7"), never their name.
fn decode(whose: &str, picture: &[u8], size: Size) -> Image {
    #[cfg(test)]
    tests::DECODED.set(tests::DECODED.get() + 1);
    match pictures::avatar(picture, size.pixels()) {
        Ok(pixels) => {
            let (width, height) = pixels.dimensions();
            let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pixels.as_raw(), width, height);
            Image::from_rgba8(buffer)
        }
        Err(error) => {
            log::error!("the stored picture of {whose} can't be shown: {error}");
            Image::default()
        }
    }
}

/// "AP" for Ana Pérez, "A" without a surname.
pub fn initials(pupil: &Pupil) -> String {
    [&pupil.first_name, &pupil.surname]
        .into_iter()
        .filter_map(|name| name.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

/// A class's initials: the first character of its first two words, "2E" for "2º ESO A", or the
/// first two of a one-word name, "1A" for "1A", "MA" for "Maths".
pub fn class_initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let letters: String = match words.as_slice() {
        [only] => only.chars().take(2).collect(),
        _ => words.iter().filter_map(|word| word.chars().next()).take(2).collect(),
    };
    letters.chars().flat_map(char::to_uppercase).collect()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::time::Instant;

    use rusqlite::Connection;
    use slint::Image;
    use tempfile::TempDir;

    use super::{KEPT, KEPT_BYTES, Kept, Size, class_avatar, class_avatars, forget_all, pupil_avatar};
    use avalio_lite_gradebook::{classes, pictures, pupils};

    thread_local! {
        /// how many pictures this test's thread has decoded
        pub(super) static DECODED: Cell<usize> = const { Cell::new(0) };
    }

    /// How many pictures `task` decodes.
    fn decoded(task: impl FnOnce()) -> usize {
        let before = DECODED.get();
        task();
        DECODED.get() - before
    }

    /// A stored picture of one colour.
    fn picture(folder: &TempDir, color: [u8; 3]) -> Vec<u8> {
        let path = folder.path().join("photo.png");
        image::RgbImage::from_pixel(256, 256, image::Rgb(color)).save(&path).unwrap();
        pictures::from_file(&path).unwrap()
    }

    /// A class of `count` pupils, each with a picture of their own.
    fn class_with_pictures(count: u8) -> (TempDir, Connection, i64, Vec<i64>) {
        let folder = tempfile::tempdir().unwrap();
        let connection = avalio_lite_db::open(&folder.path().join("test.db"), None).unwrap();
        let class = classes::create_class(&connection, "1A").unwrap();
        let ids = (0..count).map(|number| {
            let pupil = pupils::add_new_pupil(&connection, class, &format!("Pupil {number}"), "").unwrap();
            // far enough apart that no two become the same JPEG
            let color = [number, number.wrapping_mul(37), 40];
            pictures::set_picture(&connection, pupil, &picture(&folder, color)).unwrap();
            pupil
        });
        let ids = ids.collect();
        (folder, connection, class, ids)
    }

    fn red_in_the_middle(image: &Image) -> u8 {
        let pixels = image.to_rgba8().unwrap();
        let middle = pixels.width() / 2 * (pixels.width() + 1);
        pixels.as_slice()[middle as usize].r
    }

    #[test]
    fn a_picture_is_decoded_once_for_each_size() {
        let (_folder, connection, class, ids) = class_with_pictures(3);
        let rows = || drop(class_avatars(&connection, class, Size::Row).unwrap());
        assert_eq!(decoded(rows), 3);
        assert_eq!(decoded(rows), 0, "a redraw decodes nothing");
        let panel = || drop(pupil_avatar(&connection, ids[0], Size::Panel).unwrap());
        assert_eq!((decoded(panel), decoded(panel)), (1, 0), "another size is another image");
    }

    #[test]
    fn a_changed_or_removed_picture_never_shows_the_old_one() {
        let (folder, connection, class, ids) = class_with_pictures(2);
        class_avatars(&connection, class, Size::Row).unwrap();
        pictures::set_picture(&connection, ids[0], &picture(&folder, [220, 90, 40])).unwrap();
        let mut changed = None;
        let redraw = || changed = class_avatars(&connection, class, Size::Row).unwrap().remove(&ids[0]);
        assert_eq!(decoded(redraw), 1, "only the one that changed");
        assert!(red_in_the_middle(&changed.unwrap()) > 200);
        pictures::remove_picture(&connection, ids[0]).unwrap();
        assert!(!class_avatars(&connection, class, Size::Row).unwrap().contains_key(&ids[0]));
    }

    #[test]
    fn the_same_id_in_another_database_shows_its_own_picture() {
        let (folder, first, class, _) = class_with_pictures(0);
        let (_other, second, same_class, _) = class_with_pictures(0);
        assert_eq!(class, same_class);
        pictures::set_class_picture(&first, class, &picture(&folder, [20, 90, 40])).unwrap();
        pictures::set_class_picture(&second, class, &picture(&folder, [220, 90, 40])).unwrap();
        assert!(red_in_the_middle(&class_avatar(&first, class, Size::Card).unwrap()) < 60);
        assert!(red_in_the_middle(&class_avatar(&second, class, Size::Card).unwrap()) > 200);
    }

    #[test]
    fn a_damaged_picture_leaves_the_initials() {
        let (_folder, connection, class, ids) = class_with_pictures(1);
        pictures::set_picture(&connection, ids[0], b"not a picture").unwrap();
        assert_eq!(class_avatars(&connection, class, Size::Row).unwrap()[&ids[0]].size().width, 0);
    }

    #[test]
    fn nothing_stays_after_forgetting_or_past_the_most_that_is_kept() {
        let (_folder, connection, class, _) = class_with_pictures(2);
        let rows = || drop(class_avatars(&connection, class, Size::Row).unwrap());
        rows();
        forget_all();
        assert_eq!(KEPT.with_borrow(|kept| (kept.images.len(), kept.bytes)), (0, 0));
        KEPT.set(Kept { bytes: KEPT_BYTES, ..Kept::default() });
        rows();
        assert_eq!(KEPT.with_borrow(|kept| (kept.images.len(), kept.bytes)), (2, 2 * 64 * 64 * 4), "started over");
    }

    /// Not a check: prints what a redraw of a large class costs with nothing kept, and after.
    /// `cargo test --lib avatars -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn time_the_avatars_of_a_large_class() {
        let (_folder, connection, class, _) = class_with_pictures(200);
        for run in ["nothing kept", "kept"] {
            let start = Instant::now();
            let avatars = class_avatars(&connection, class, Size::Row).unwrap();
            println!("{run}: {} avatars in {:?}", avatars.len(), start.elapsed());
        }
    }
}
