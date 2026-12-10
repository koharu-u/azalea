mod controls;
mod loading;
mod render;

use std::path::PathBuf;

use eframe::egui;

use crate::viewer::{Collection, Direction};

use self::controls::{Action, Zoom};
use self::loading::{Loading, ViewingError};
use self::render::DisplayedImage;

pub(crate) struct AzaleaApp {
    collection: Collection,
    loading: Option<Loading>,
    display: Option<Result<DisplayedImage, ViewingError>>,
}

impl AzaleaApp {
    pub(crate) fn new(paths: Vec<PathBuf>) -> Self {
        Self {
            collection: Collection::new(paths),
            loading: None,
            display: None,
        }
    }

    fn update_image(&mut self, ctx: &egui::Context) {
        let Some((index, path)) = self.collection.selected() else {
            return;
        };
        if let Some(loading) = &self.loading {
            let Some(result) = loading.poll() else {
                return;
            };
            let decoded_index = loading.index;
            self.loading = None;
            if index == decoded_index {
                self.display = Some(result.and_then(|image| {
                    DisplayedImage::upload(ctx, image).map_err(ViewingError::Render)
                }));
            }
            // A stale result is dropped here before any new work starts.
        }
        if self.display.is_none() {
            match Loading::start(index, path.to_owned(), ctx.clone()) {
                Ok(loading) => self.loading = Some(loading),
                Err(error) => self.display = Some(Err(error)),
            }
        }
    }

    fn apply_window_actions(&mut self, ctx: &egui::Context, actions: &[Action]) {
        let initial_fullscreen = ctx.input(|input| input.viewport().fullscreen.unwrap_or(false));
        let mut fullscreen = initial_fullscreen;
        for &action in actions {
            match action {
                Action::Navigate(direction) => {
                    self.select_neighbor(direction);
                }
                Action::ToggleFullscreen => fullscreen = !fullscreen,
                Action::ExitFullscreen => fullscreen = false,
                Action::Zoom(_) => {}
            }
        }
        if fullscreen != initial_fullscreen {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(fullscreen));
        }
    }

    fn select_neighbor(&mut self, direction: Direction) {
        if self.collection.select_neighbor(direction) {
            self.display = None;
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        egui::Panel::bottom("controls").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (direction, label) in
                    [(Direction::Previous, "Previous"), (Direction::Next, "Next")]
                {
                    if ui
                        .add_enabled(
                            self.collection.can_move(direction),
                            egui::Button::new(label),
                        )
                        .clicked()
                    {
                        self.select_neighbor(direction);
                    }
                }
                let ready = matches!(self.display, Some(Ok(_)));
                for (zoom, label) in [
                    (Zoom::Out, "−"),
                    (Zoom::In, "+"),
                    (Zoom::Fit, "Fit"),
                    (Zoom::ActualSize, "100%"),
                ] {
                    if ui.add_enabled(ready, egui::Button::new(label)).clicked() {
                        actions.push(Action::Zoom(zoom));
                    }
                }
                if let Some((index, path)) = self.collection.selected() {
                    ui.label(format!("{} / {}", index + 1, self.collection.len()));
                    let name = path.file_name().unwrap_or(path.as_os_str());
                    ui.add(egui::Label::new(name.to_string_lossy()).truncate())
                        .on_hover_text(path.to_string_lossy());
                }
            });
        });
    }
}

impl eframe::App for AzaleaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut actions = controls::shortcuts(ui.ctx());
        self.apply_window_actions(ui.ctx(), &actions);
        if self.collection.selected().is_some() {
            self.toolbar(ui, &mut actions);
        }
        self.update_image(ui.ctx());

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(0))
            .show(ui, |ui| match &mut self.display {
                Some(Ok(image)) => {
                    let viewport = ui.max_rect();
                    let pixels_per_point = ui.pixels_per_point();
                    if viewport.is_positive() {
                        image.view.resize(viewport.size() * pixels_per_point);
                        for &action in &actions {
                            if let Action::Zoom(zoom) = action {
                                zoom.apply(&mut image.view);
                            }
                        }
                        controls::mouse(ui, viewport, pixels_per_point, &mut image.view);
                        image.paint(ui, viewport, pixels_per_point);
                    }
                }
                status => {
                    egui::Frame::new().inner_margin(12).show(ui, |ui| {
                        if let Some((_, path)) = self.collection.selected() {
                            if let Some(Err(error)) = status {
                                ui.heading("Image unavailable");
                                ui.label(path.to_string_lossy());
                                ui.label(error.to_string());
                            } else {
                                ui.label("Loading image…");
                            }
                        } else {
                            ui.heading("Phase 0 — Project Foundation");
                            ui.label("Open files with azalea IMAGE …");
                        }
                    });
                }
            });
    }
}

#[cfg(test)]
mod viewer_tests;

#[cfg(test)]
mod tests {
    use super::{AzaleaApp, egui};
    use eframe::App as _;

    fn assert_visible_phase_heading(ctx: &egui::Context, app: &mut AzaleaApp, size: egui::Vec2) {
        let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let input = egui::RawInput {
            screen_rect: Some(viewport),
            ..Default::default()
        };
        let mut frame = eframe::Frame::_new_kittest();
        let output = ctx.run_ui(input, |ui| app.ui(ui, &mut frame));

        let heading_is_visible = output.shapes.iter().any(|clipped| {
            let egui::Shape::Text(text) = &clipped.shape else {
                return false;
            };
            text.galley.text() == "Phase 0 — Project Foundation"
                && viewport
                    .intersect(clipped.clip_rect)
                    .contains_rect(text.visual_bounding_rect())
        });
        output.drop_without_applying_deltas();
        assert!(heading_is_visible, "phase heading is missing or clipped");
    }

    #[test]
    fn phase_heading_is_visible_on_startup() {
        assert_visible_phase_heading(
            &egui::Context::default(),
            &mut AzaleaApp::new(vec![]),
            egui::vec2(800.0, 600.0),
        );
    }

    #[test]
    fn phase_heading_remains_visible_after_resize() {
        let ctx = egui::Context::default();
        let mut app = AzaleaApp::new(vec![]);
        assert_visible_phase_heading(&ctx, &mut app, egui::vec2(800.0, 600.0));
        assert_visible_phase_heading(&ctx, &mut app, egui::vec2(240.0, 120.0));
    }
}
