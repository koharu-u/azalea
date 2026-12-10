use eframe::egui::{self, Event, Key, MouseWheelUnit};

use crate::viewer::{Direction, View};

#[derive(Clone, Copy)]
pub(super) enum Action {
    Navigate(Direction),
    Zoom(Zoom),
    ToggleFullscreen,
    ExitFullscreen,
}

#[derive(Clone, Copy)]
pub(super) enum Zoom {
    In,
    Out,
    Fit,
    ActualSize,
}

impl Zoom {
    pub(super) fn apply(self, view: &mut View) {
        match self {
            Self::In => view.zoom(1.0, egui::Vec2::ZERO),
            Self::Out => view.zoom(-1.0, egui::Vec2::ZERO),
            Self::Fit => view.fit(),
            Self::ActualSize => view.actual_size(),
        }
    }
}

pub(super) fn shortcuts(ctx: &egui::Context) -> Vec<Action> {
    let mut actions = Vec::new();
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            let Event::Key {
                key,
                pressed: true,
                repeat,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            if modifiers.alt || modifiers.ctrl || modifiers.command || modifiers.mac_cmd {
                return true;
            }
            let action = match key {
                Key::ArrowLeft => Action::Navigate(Direction::Previous),
                Key::ArrowRight => Action::Navigate(Direction::Next),
                Key::Plus => Action::Zoom(Zoom::In),
                Key::Equals if modifiers.shift => Action::Zoom(Zoom::In),
                Key::Minus => Action::Zoom(Zoom::Out),
                Key::Num0 => Action::Zoom(Zoom::Fit),
                Key::Num1 => Action::Zoom(Zoom::ActualSize),
                Key::F => Action::ToggleFullscreen,
                Key::Escape => Action::ExitFullscreen,
                _ => return true,
            };
            if !repeat || !matches!(action, Action::ToggleFullscreen | Action::ExitFullscreen) {
                actions.push(action);
            }
            false
        });
    });
    actions
}

pub(super) fn mouse(ui: &egui::Ui, viewport: egui::Rect, pixels_per_point: f32, view: &mut View) {
    let response = ui.interact(viewport, ui.scope_id().with("image"), egui::Sense::drag());
    if let Some(cursor) = response.hover_pos() {
        let steps = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| {
                    if let Event::MouseWheel {
                        unit,
                        delta,
                        modifiers,
                        ..
                    } = event
                        && !(modifiers.ctrl
                            || modifiers.command
                            || modifiers.mac_cmd
                            || modifiers.alt)
                        && delta.y.is_finite()
                    {
                        return Some(match unit {
                            MouseWheelUnit::Point => delta.y / 50.0,
                            MouseWheelUnit::Line | MouseWheelUnit::Page => delta.y,
                        });
                    }
                    None
                })
                .sum()
        });
        view.zoom(steps, (cursor - viewport.center()) * pixels_per_point);
    }

    let middle = egui::PointerButton::Middle;
    let dragging = response.dragged_by(middle) && !response.drag_started_by(middle);
    if dragging || response.drag_stopped_by(middle) {
        view.pan(ui.input(|input| input.pointer.delta()) * pixels_per_point);
    }
    if response.dragged_by(middle) {
        response.on_hover_and_drag_cursor(egui::CursorIcon::Grabbing);
    }
}
