use eframe::egui::vec2;

use super::*;

fn view(image: [usize; 2], viewport: Vec2) -> View {
    let mut view = View::new(image);
    view.resize(viewport);
    view
}

fn assert_vec(actual: Vec2, expected: Vec2) {
    assert!(
        (actual - expected).length() < 0.005,
        "{actual:?} ≉ {expected:?}"
    );
}

#[test]
fn navigating_empty_and_single_image_collections_leaves_selection_unchanged() {
    for paths in [vec![], vec!["one.png".into()]] {
        let mut collection = Collection::new(paths.clone());
        for direction in [Direction::Previous, Direction::Next] {
            assert!(!collection.can_move(direction));
            assert!(!collection.select_neighbor(direction));
            assert_eq!(
                collection.selected().map(|(index, _)| index),
                paths.first().map(|_| 0)
            );
        }
    }
}

#[test]
fn navigates_in_argument_order_and_stops_at_both_ends() {
    let paths = ["z.png", "missing.gif", "z.png"];
    let mut collection = Collection::new(paths.map(PathBuf::from).into());
    assert!(!collection.select_neighbor(Direction::Previous));
    for (index, path) in paths.iter().enumerate() {
        assert_eq!(collection.selected(), Some((index, Path::new(path))));
        assert_eq!(collection.select_neighbor(Direction::Next), index < 2);
    }
    for index in (0..2).rev() {
        assert!(collection.select_neighbor(Direction::Previous));
        assert_eq!(
            collection.selected(),
            Some((index, Path::new(paths[index])))
        );
    }
    assert!(!collection.select_neighbor(Direction::Previous));
}

#[test]
fn fits_landscape_and_portrait_images_and_refits_after_resizing() {
    let mut landscape = view([1600, 800], vec2(400.0, 600.0));
    assert_vec(landscape.size(), vec2(400.0, 200.0));
    landscape.resize(vec2(800.0, 200.0));
    assert_vec(landscape.size(), vec2(400.0, 200.0));

    let mut portrait = view([800, 1600], vec2(400.0, 600.0));
    assert_vec(portrait.size(), vec2(300.0, 600.0));
    portrait.resize(vec2(200.0, 800.0));
    assert_vec(portrait.size(), vec2(200.0, 400.0));
}

#[test]
fn fit_centers_tiny_images_without_enlarging_and_resets_pan() {
    let mut tiny = view([1, 2], vec2(800.0, 600.0));
    assert_vec(tiny.size(), vec2(1.0, 2.0));
    tiny.pan(vec2(800.0, 600.0));
    assert_vec(tiny.translation(), Vec2::ZERO);

    let mut large = view([1600, 1200], vec2(400.0, 300.0));
    large.actual_size();
    large.pan(vec2(500.0, 500.0));
    assert!(large.translation().length() > 0.0);
    large.fit();
    assert_vec(large.translation(), Vec2::ZERO);
    assert_vec(large.size(), vec2(400.0, 300.0));
}

#[test]
fn actual_size_maps_source_pixels_to_display_pixels_after_resizing() {
    let mut view = view([800, 600], vec2(400.0, 300.0));
    view.actual_size();
    assert_vec(view.size(), vec2(800.0, 600.0));
    view.resize(vec2(200.0, 100.0));
    assert_vec(view.size(), vec2(800.0, 600.0));
}

#[test]
fn zoom_preserves_the_source_point_under_the_cursor_and_reverses_cleanly() {
    let mut view = view([1000, 1000], vec2(250.0, 300.0));
    view.actual_size();
    view.pan(vec2(-100.0, 100.0));
    let original_translation = view.translation();
    let anchor = vec2(50.0, -20.0);
    let target = (anchor - view.translation()) / view.scale();
    view.zoom(1.0, anchor);
    assert_vec((anchor - view.translation()) / view.scale(), target);
    assert!((view.scale() - 1.25).abs() < f32::EPSILON);
    view.zoom(-1.0, anchor);
    assert_vec(view.translation(), original_translation);
}

#[test]
fn clamps_zoom_in_both_directions_including_fit_below_the_normal_floor() {
    let mut view = view([8192, 8192], vec2(1.0, 2.0));
    let initial = view.scale();
    view.zoom(-99.0, Vec2::ZERO);
    assert_eq!(view.scale(), initial);
    for _ in 0..100 {
        view.zoom(1.0, Vec2::ZERO);
    }
    assert_eq!(view.scale(), MAX_ZOOM);
    for _ in 0..100 {
        view.zoom(-1.0, Vec2::ZERO);
    }
    assert_eq!(view.scale(), initial);
    view.resize(vec2(200.0, 200.0));
    view.actual_size();
    for _ in 0..100 {
        view.zoom(-1.0, Vec2::ZERO);
    }
    assert_eq!(view.scale(), MIN_ZOOM);
}

#[test]
fn pans_only_overflowing_axes_and_clamps_both_edges() {
    let mut view = view([800, 200], vec2(400.0, 300.0));
    view.actual_size();
    view.pan(vec2(8_000.0, -500.0));
    assert_vec(view.translation(), vec2(200.0, 0.0));
    view.pan(vec2(-8_000.0, 500.0));
    assert_vec(view.translation(), vec2(-200.0, 0.0));
    view.zoom(-8.0, Vec2::ZERO);
    assert_vec(view.translation(), Vec2::ZERO);
}

#[test]
fn pan_is_preserved_where_possible_and_clamped_when_the_window_grows() {
    let mut view = view([800, 600], vec2(400.0, 300.0));
    view.actual_size();
    view.pan(vec2(80.0, -80.0));
    view.resize(vec2(300.0, 300.0));
    assert_vec(view.translation(), vec2(80.0, -80.0));
    view.resize(vec2(700.0, 750.0));
    assert_vec(view.translation(), vec2(50.0, 0.0));
}

#[test]
fn ignores_non_finite_input_and_bounds_even_extreme_finite_deltas() {
    let mut view = view([800, 600], vec2(400.0, 300.0));
    view.actual_size();
    view.zoom(f32::NAN, Vec2::ZERO);
    view.zoom(1.0, vec2(f32::INFINITY, 0.0));
    view.pan(vec2(f32::INFINITY, 0.0));
    view.resize(vec2(0.0, -1.0));
    assert_eq!(view.scale(), 1.0);
    assert_vec(view.translation(), Vec2::ZERO);
    view.pan(vec2(f32::MAX, f32::MIN));
    assert_vec(view.translation(), vec2(200.0, -150.0));
    view.zoom(1.0, vec2(f32::MAX, f32::MIN));
    assert_vec(view.translation(), vec2(-300.0, 225.0));
}
