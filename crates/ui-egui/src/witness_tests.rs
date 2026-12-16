use super::*;
use crate::scenario::Harness;

fn witness() -> Harness {
    let mut h = Harness::new();
    h.app.run("view.layout", json!({"mode": "witness"})).unwrap();
    for _ in 0..4 {
        h.frame();
    }
    h
}

/// The layout brings its look and Blender's navigation where the user has the defaults, keeps a
/// choice the user made, and puts back only what it changed.
#[test]
fn the_layout_brings_its_navigation_and_gives_it_back() {
    let mut h = Harness::new();
    let before = h.app.preferences.clone();
    h.app.run("view.layout", json!({"mode": "witness"})).unwrap();
    assert_eq!((h.app.ui.layout, h.app.preferences.layout), (LayoutMode::Witness, LayoutMode::Witness));
    assert_eq!((h.app.preferences.nav.as_str(), h.app.preferences.keyboard_profile.as_str()), ("blender", "blender"));
    assert_eq!(h.app.preferences.theme, THEME);
    assert!(crate::theme_files::find(THEME, &[]).is_some(), "the theme is built in");
    assert!(crate::fonts::ui_font(&h.app.preferences.ui_font).is_some(), "the font is built in");
    h.app.run("view.layout", json!({"mode": "floating"})).unwrap();
    assert_eq!(h.app.preferences.nav, before.nav);
    assert_eq!(h.app.preferences.keyboard_profile, before.keyboard_profile);
    assert_eq!((&h.app.preferences.theme, &h.app.preferences.ui_font), (&before.theme, &before.ui_font));

    h.app.preferences.nav = "solidworks".into();
    h.app.preferences.theme = "nord".into();
    h.app.run("view.layout", json!({"mode": "witness"})).unwrap();
    h.app.run("view.layout", json!({"mode": "compact"})).unwrap();
    assert_eq!((h.app.preferences.nav.as_str(), h.app.preferences.theme.as_str()), ("solidworks", "nord"), "the user's own choices stay");
}

/// The whole ribbon opens from the row, in every size of window the three cards stay apart, and
/// the cards are what the view keeps clear of.
#[test]
fn the_row_keeps_its_cards_apart_and_opens_every_tool() {
    for width in [760.0, 1024.0, 1440.0, 2560.0] {
        let row = row(Rect::from_min_size(pos2(0.0, 40.0), vec2(width, 700.0)));
        assert!(row.tools.right() <= row.stages.left() && row.stages.right() <= row.views.left(), "{width}");
        assert!(row.views.right() <= width, "{width}");
    }
    let mut h = witness();
    assert!(h.app.shell.cards.len() >= 3);
    h.app.ui.ribbon_open = true;
    h.frame();
    assert!(crate::scenario::rect_of("ribbon:open").is_some(), "the ribbon is drawn over the view");
}

/// One click gives one, two and four views.
#[test]
fn the_row_shows_one_two_and_four_views() {
    let mut h = witness();
    for (layout, count) in [("layout.side_by_side", 2), ("layout.grid", 4), ("layout.single", 1)] {
        let ctx = h.ctx.clone();
        crate::design_view_ui::handle(&mut h.app, &ctx, crate::app_bar::TabAction::LayoutMenu { id: layout.to_owned() });
        h.frame();
        assert_eq!(crate::documents::current_layout(&h.app), layout);
        assert_eq!(crate::documents::visible_view_ids(&h.app).len(), count, "{layout}");
    }
}

/// An installation with no saved settings starts in the layout; one whose organization set the
/// layout keeps that.
#[test]
fn a_new_installation_starts_in_the_layout() {
    let mut h = Harness::new();
    first_run(&mut h.app);
    assert_eq!((h.app.ui.layout, h.app.preferences.layout), (LayoutMode::Witness, LayoutMode::Witness));
    let mut managed = Harness::new();
    managed.app.policy = crate::policy::Policy::from_json(r#"{"Layout": "compact"}"#);
    first_run(&mut managed.app);
    assert_ne!(managed.app.preferences.layout, LayoutMode::Witness);
}
