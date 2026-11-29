// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:41:42.383888
//+ Revised: 	2026/11/29 00:22:39.263968
// -----------------------------------------------------------------------------

//! The home page in the real window: its class cards and the new-class card in light and dark, at
//! both sizes and in Galician, with no class yet too, and a card clicked for real.

use crate::desktop_support::{self, App};

use super::fixtures::{config, with_database, with_sample_class};
use super::screens::{assert_on_screen, every_look, galician_dark_look, galician_look};

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_home_page_looks_right_in_light_and_dark_and_in_galician() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_on_home(&config(&fixture), "en");
    every_look(&mut app, "home", |app, image, _dark, _size| {
        assert_on_screen(image, app.located("Create class"), "Create class");
        assert_on_screen(image, app.located("Home"), "Home in the sidebar");
    });
    app.quit();

    let mut app = App::start_on_home(&config(&fixture), "gl");
    let image = galician_look(&mut app, "home");
    assert_on_screen(&image, app.located("Crear clase"), "Crear clase");
    let image = galician_dark_look(&mut app, "home");
    assert_on_screen(&image, app.located("Crear clase"), "Crear clase");
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn with_no_class_the_home_page_shows_how_to_start() {
    let _turn = desktop_support::turn();
    let fixture = with_database();
    let mut app = App::start_on_home(&config(&fixture), "en");
    every_look(&mut app, "home-empty", |app, image, _dark, _size| {
        assert_on_screen(image, app.located_text("Start with a class"), "the title");
        assert_on_screen(image, app.located("Create class"), "Create class");
    });
    app.quit();
}

/// Chinese needs a font of its own (`ui/app-window.slint`): every character drawn, none a box.
#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_home_page_in_chinese() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_on_home(&config(&fixture), "zh");
    super::screens::galician_window(&mut app);
    let image = app.snapshot("home-zh-1000x600");
    assert_on_screen(&image, app.located("首页"), "首页");
    app.quit();
}

/// A class with a picture: on its home card, in the sidebar and before its name on the sheet.
#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn a_class_picture_shows_on_its_card_in_the_sidebar_and_on_its_sheet() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let photo = fixture.path("class.png");
    image::RgbImage::from_fn(90, 60, |x, y| image::Rgb([40 + (x * 2) as u8, 120, 200 - (y * 2) as u8]))
        .save(&photo)
        .unwrap();
    {
        let connection = avalio_lite::platform::db::open(&fixture.database(), None).unwrap();
        let class = avalio_lite::gradebook::classes::list_classes(&connection).unwrap()[0].id;
        let picture = avalio_lite::gradebook::pictures::from_file(&photo).unwrap();
        avalio_lite::gradebook::pictures::set_class_picture(&connection, class, &picture).unwrap();
    }
    let mut app = App::start_on_home(&config(&fixture), "en");
    every_look(&mut app, "home-picture", |app, image, _dark, _size| {
        assert_on_screen(image, app.located("Create class"), "Create class");
    });
    app.click("2º ESO A");
    every_look(&mut app, "sheet-picture", |app, image, _dark, _size| {
        assert_on_screen(image, app.located("Class picture"), "the class's picture");
    });
    app.quit();
}
