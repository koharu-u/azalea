use eframe::egui;

pub(crate) struct AzaleaApp;

impl eframe::App for AzaleaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Phase 0 — Project Foundation");
        });
    }
}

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
            &mut AzaleaApp,
            egui::vec2(800.0, 600.0),
        );
    }

    #[test]
    fn phase_heading_remains_visible_after_resize() {
        let ctx = egui::Context::default();
        let mut app = AzaleaApp;
        assert_visible_phase_heading(&ctx, &mut app, egui::vec2(800.0, 600.0));
        assert_visible_phase_heading(&ctx, &mut app, egui::vec2(240.0, 120.0));
    }
}
