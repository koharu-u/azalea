use std::ops::Deref;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use eframe::App as _;
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Rect, Vec2, ViewportCommand};
use image::{Rgba, RgbaImage};

use super::AzaleaApp;
use crate::images::tests::TestDir;

struct Harness {
    app: AzaleaApp,
    ctx: egui::Context,
    input: egui::RawInput,
}

struct TestFrame(egui::FullOutput);

impl Deref for TestFrame {
    type Target = egui::FullOutput;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Drop for TestFrame {
    fn drop(&mut self) {
        // This harness inspects texture commands without a GPU backend.
        self.0.textures_delta.clear();
    }
}

impl Harness {
    fn new(paths: Vec<PathBuf>) -> Self {
        Self {
            app: AzaleaApp::new(paths),
            ctx: egui::Context::default(),
            input: egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                ..Default::default()
            },
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> TestFrame {
        let mut input = self.input.clone();
        input.events = events;
        TestFrame(self.ctx.run_ui(input, |ui| {
            self.app.ui(ui, &mut eframe::Frame::_new_kittest())
        }))
    }

    fn settled(&mut self) -> TestFrame {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let output = self.frame(vec![]);
            if self.app.display.is_some() {
                return output;
            }
            assert!(Instant::now() < deadline, "worker did not finish");
            thread::sleep(Duration::from_millis(2));
        }
    }

    fn viewport(&mut self) -> &mut egui::ViewportInfo {
        self.input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
    }
}

fn png(dir: &TestDir, name: &str, (width, height): (u32, u32), color: [u8; 4]) -> PathBuf {
    let path = dir.path().join(name);
    RgbaImage::from_pixel(width, height, Rgba(color))
        .save(&path)
        .unwrap();
    path
}

fn key(key: Key, modifiers: Modifiers, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

fn press(key_code: Key) -> Event {
    key(key_code, Modifiers::NONE, true)
}

fn image_rect(output: &egui::FullOutput) -> Option<(Rect, Rect)> {
    output.shapes.iter().find_map(|shape| match &shape.shape {
        egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
            Some((mesh.calc_bounds(), shape.clip_rect))
        }
        _ => None,
    })
}

fn has_text(output: &egui::FullOutput, expected: &str) -> bool {
    output.shapes.iter().any(|shape| {
        matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text().contains(expected))
    })
}

fn dimensions(output: &egui::FullOutput) -> Vec2 {
    image_rect(output).expect("no painted image").0.size()
}

fn assert_size(actual: Vec2, expected: Vec2) {
    assert!(
        (actual - expected).length() < 0.05,
        "{actual:?} ≉ {expected:?}"
    );
}

#[test]
fn renders_at_physical_actual_size_and_refits_with_the_window() {
    let dir = TestDir::new();
    let mut ui = Harness::new(vec![png(
        &dir,
        "large.png",
        (1600, 400),
        [190, 40, 20, 255],
    )]);
    ui.viewport().native_pixels_per_point = Some(2.0);
    assert_size(dimensions(&ui.settled()), egui::vec2(400.0, 100.0));

    let actual = ui.frame(vec![press(Key::Num1)]);
    assert_size(dimensions(&actual), egui::vec2(800.0, 200.0));
    let (image, clip) = image_rect(&actual).unwrap();
    assert!(!clip.contains_rect(image));
    assert!(clip.contains(image.center()));

    ui.input.screen_rect = Some(Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(240.0, 250.0),
    ));
    let fit = ui.frame(vec![press(Key::Num0)]);
    assert_size(dimensions(&fit), egui::vec2(240.0, 60.0));
}

#[test]
fn actual_size_aligns_texels_with_physical_pixels_on_odd_dimensions() {
    let dir = TestDir::new();
    let mut ui = Harness::new(vec![png(&dir, "odd.png", (15, 25), [90, 190, 10, 255])]);
    ui.viewport().native_pixels_per_point = Some(2.0);
    let (rect, _) = image_rect(&ui.settled()).unwrap();
    assert_size(rect.size() * 2.0, egui::vec2(15.0, 25.0));
    assert_eq!((rect.min.to_vec2() * 2.0).round(), rect.min.to_vec2() * 2.0);
}

#[test]
fn actual_size_aligns_both_mesh_edges_at_fractional_dpi() {
    let dir = TestDir::new();
    for (pixels_per_point, window, (width, height)) in [
        (1.2, egui::vec2(767.0, 479.0), (1001, 601)),
        (1.25, egui::vec2(799.0, 499.0), (1000, 600)),
    ] {
        let path = png(&dir, "fractional.png", (width, height), [90, 190, 10, 255]);
        let mut ui = Harness::new(vec![path]);
        ui.viewport().native_pixels_per_point = Some(pixels_per_point);
        ui.input.screen_rect = Some(Rect::from_min_size(
            egui::Pos2::ZERO,
            window / pixels_per_point,
        ));
        let source_size = egui::vec2(width as f32, height as f32);
        let fit = ui.settled();
        assert!(dimensions(&fit).x * pixels_per_point < source_size.x);

        let actual = ui.frame(vec![press(Key::Num1)]);
        let (rect, clip) = image_rect(&actual).unwrap();
        assert!(rect.contains_rect(clip));
        let min = rect.min.to_vec2() * pixels_per_point;
        let max = rect.max.to_vec2() * pixels_per_point;
        assert!((min - min.round()).length() < 0.001, "{min:?}");
        assert!((max - max.round()).length() < 0.001, "{max:?}");
        assert!((max - min - source_size).length() < 0.001, "{rect:?}");
    }
}

#[test]
fn fit_keeps_original_texels_and_uses_the_full_texture() {
    let dir = TestDir::new();
    for (width, height) in [(513, 257), (256, 514)] {
        let source = RgbaImage::from_fn(width, height, |x, y| {
            let green = if (x + y) % 2 == 0 { 32 } else { 224 };
            Rgba([(x % 256) as u8, green, (y % 256) as u8, 255])
        });
        let path = dir.path().join("pattern.png");
        source.save(&path).unwrap();
        let mut ui = Harness::new(vec![path]);
        let frame = ui.settled();
        let mesh = frame
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                    Some(mesh)
                }
                _ => None,
            })
            .expect("no painted image");
        let size = mesh.calc_bounds().size();
        assert!(size.x < width as f32 && size.y < height as f32);

        let deltas = &frame.textures_delta.set[&mesh.texture_id];
        assert_eq!(deltas.len(), 1);
        assert_eq!(deltas[0].pos, None);
        let egui::ImageData::Color(texture) = &deltas[0].image;
        assert_eq!(texture.resolution(), [width as usize, height as usize]);
        assert!(
            texture
                .pixels()
                .iter()
                .map(|pixel| pixel.to_array())
                .eq(source.pixels().map(|pixel| pixel.0)),
            "upload texels differ from the source"
        );

        for (position, uv) in [
            (mesh.calc_bounds().left_top(), egui::pos2(0.0, 0.0)),
            (mesh.calc_bounds().right_top(), egui::pos2(1.0, 0.0)),
            (mesh.calc_bounds().left_bottom(), egui::pos2(0.0, 1.0)),
            (mesh.calc_bounds().right_bottom(), egui::pos2(1.0, 1.0)),
        ] {
            assert!(mesh.vertices.iter().any(|vertex| {
                vertex.pos == position && vertex.uv == uv && vertex.color == egui::Color32::WHITE
            }));
        }
    }
}

#[test]
fn toolbar_buttons_zoom_and_navigate_via_mouse_clicks() {
    let dir = TestDir::new();
    let first = png(&dir, "first.png", (40, 30), [230, 180, 15, 255]);
    let second = png(&dir, "second.png", (60, 35), [5, 100, 240, 255]);
    let mut ui = Harness::new(vec![first, second]);
    ui.settled();

    fn click(ui: &mut Harness, label: &str) -> TestFrame {
        let output = ui.frame(vec![]);
        let center = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            })
            .expect("toolbar label must be visible");
        let button_event = |pressed| Event::PointerButton {
            pos: center,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        ui.frame(vec![Event::PointerMoved(center), button_event(true)]);
        ui.frame(vec![button_event(false)])
    }

    assert_size(dimensions(&click(&mut ui, "+")), egui::vec2(50.0, 37.5));
    assert!(has_text(&click(&mut ui, "Next"), "2 / 2"));
    assert_size(dimensions(&ui.settled()), egui::vec2(60.0, 35.0));
    assert_size(dimensions(&click(&mut ui, "Next")), egui::vec2(60.0, 35.0));
    assert!(has_text(&click(&mut ui, "Previous"), "1 / 2"));
    assert_size(dimensions(&ui.settled()), egui::vec2(40.0, 30.0));
}

#[test]
fn keyboard_and_mouse_zoom_and_only_middle_drag_pans() {
    let dir = TestDir::new();
    let mut ui = Harness::new(vec![png(&dir, "wide.png", (700, 200), [0, 110, 20, 255])]);
    ui.settled();
    let plus = ui.frame(vec![key(Key::Equals, Modifiers::SHIFT, true)]);
    assert_size(dimensions(&plus), egui::vec2(500.0, 142.857_15));

    let cursor = egui::pos2(200.0, 150.0);
    ui.frame(vec![Event::PointerMoved(cursor)]);
    let wheel = ui.frame(vec![Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, 1.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    }]);
    assert_size(dimensions(&wheel), egui::vec2(625.0, 178.571_43));
    let center = image_rect(&wheel).unwrap().0.center();

    for (button, expected_dx) in [(PointerButton::Primary, 0.0), (PointerButton::Middle, 50.0)] {
        let button_event = |pos, pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        ui.frame(vec![
            Event::PointerMoved(cursor),
            button_event(cursor, true),
        ]);
        let moved = cursor + egui::vec2(50.0, 0.0);
        let drag = ui.frame(vec![Event::PointerMoved(moved)]);
        assert!((image_rect(&drag).unwrap().0.center().x - center.x - expected_dx).abs() < 0.05);
        ui.frame(vec![button_event(moved, false)]);
    }
    let minus = ui.frame(vec![press(Key::Minus)]);
    assert_size(dimensions(&minus), egui::vec2(500.0, 142.857_15));
}

#[test]
fn invalid_entry_displays_an_error_and_can_be_left_in_either_direction() {
    let dir = TestDir::new();
    let first = png(&dir, "first.png", (10, 20), [250, 0, 0, 255]);
    let last = png(&dir, "last.png", (20, 10), [0, 0, 250, 255]);
    let mut ui = Harness::new(vec![first, dir.path().join("missing image.png"), last]);
    assert_size(dimensions(&ui.settled()), egui::vec2(10.0, 20.0));

    let loading = ui.frame(vec![press(Key::ArrowRight)]);
    assert!(image_rect(&loading).is_none());
    assert!(has_text(&loading, "2 / 3"));
    assert!(
        loading
            .textures_delta
            .free
            .iter()
            .any(|&id| id != egui::TextureId::default())
    );
    let error = ui.settled();
    assert!(has_text(&error, "Image unavailable"));
    assert!(has_text(&error, "missing image.png"));
    assert!(has_text(&error, "Could not read the image file"));

    ui.frame(vec![
        key(Key::ArrowRight, Modifiers::NONE, false),
        press(Key::ArrowRight),
    ]);
    assert_size(dimensions(&ui.settled()), egui::vec2(20.0, 10.0));
    ui.frame(vec![press(Key::ArrowLeft)]);
    assert!(has_text(&ui.settled(), "Image unavailable"));
    ui.frame(vec![
        key(Key::ArrowLeft, Modifiers::NONE, false),
        press(Key::ArrowLeft),
    ]);
    assert_size(dimensions(&ui.settled()), egui::vec2(10.0, 20.0));
}

#[test]
fn rapid_navigation_drops_obsolete_worker_results_before_uploading() {
    let dir = TestDir::new();
    let first = png(&dir, "first.png", (10, 20), [250, 0, 0, 255]);
    let last = png(&dir, "last.png", (40, 30), [0, 0, 250, 255]);
    let mut ui = Harness::new(vec![first, dir.path().join("missing.png"), last]);
    ui.frame(vec![]);
    let jump = ui.frame(vec![press(Key::ArrowRight), press(Key::ArrowRight)]);
    assert!(image_rect(&jump).is_none());
    assert!(has_text(&jump, "3 / 3"));
    assert_size(dimensions(&ui.settled()), egui::vec2(40.0, 30.0));
}

#[test]
fn renderer_refuses_oversize_textures_and_accepts_the_inclusive_limit() {
    let dir = TestDir::new();
    let too_wide = png(&dir, "oversize.png", (1025, 1), [200, 100, 50, 120]);
    let fits = png(&dir, "fits.png", (1, 1024), [200, 100, 50, 120]);
    let mut ui = Harness::new(vec![too_wide, fits]);
    ui.input.max_texture_side = Some(1024);
    let error = ui.settled();
    assert!(image_rect(&error).is_none());
    assert!(has_text(&error, "renderer supports up to 1024 pixels"));
    ui.frame(vec![press(Key::ArrowRight)]);

    let frame = ui.settled();
    let color = egui::Color32::from_rgba_unmultiplied(200, 100, 50, 120);
    assert!(frame.textures_delta.set.iter().any(|(id, deltas)| {
        *id != egui::TextureId::default()
            && deltas.iter().any(|delta| {
                let egui::ImageData::Color(image) = &delta.image;
                image.resolution() == [1, 1024]
                    && image.pixels().iter().all(|&pixel| pixel == color)
            })
    }));
}

#[test]
fn fullscreen_ignores_modifiers_and_repeat_and_escape_leaves_the_window_open() {
    let mut ui = Harness::new(vec![]);
    let commands = |output: &egui::FullOutput| {
        output.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .filter(|command| {
                matches!(
                    command,
                    ViewportCommand::Fullscreen(_) | ViewportCommand::Close
                )
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(commands(&ui.frame(vec![key(Key::F, Modifiers::ALT, true)])).is_empty());
    ui.frame(vec![key(Key::F, Modifiers::ALT, false)]);

    let entering = ui.frame(vec![press(Key::F)]);
    assert!(matches!(
        commands(&entering).as_slice(),
        [ViewportCommand::Fullscreen(true)]
    ));
    ui.viewport().fullscreen = Some(true);
    assert!(commands(&ui.frame(vec![press(Key::F)])).is_empty());
    let leaving = ui.frame(vec![press(Key::Escape)]);
    assert!(matches!(
        commands(&leaving).as_slice(),
        [ViewportCommand::Fullscreen(false)]
    ));
    ui.viewport().fullscreen = Some(false);
    assert!(commands(&ui.frame(vec![press(Key::Escape)])).is_empty());
}
