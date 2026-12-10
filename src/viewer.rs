use std::path::{Path, PathBuf};

use eframe::egui::Vec2;

#[derive(Clone, Copy)]
pub(crate) enum Direction {
    Previous,
    Next,
}

pub(crate) struct Collection {
    paths: Vec<PathBuf>,
    index: usize,
}

impl Collection {
    pub(crate) fn new(paths: Vec<PathBuf>) -> Self {
        Self { paths, index: 0 }
    }

    pub(crate) fn selected(&self) -> Option<(usize, &Path)> {
        self.paths
            .get(self.index)
            .map(|path| (self.index, path.as_path()))
    }

    pub(crate) fn len(&self) -> usize {
        self.paths.len()
    }

    fn neighbor(&self, direction: Direction) -> Option<usize> {
        let index = match direction {
            Direction::Previous => self.index.checked_sub(1),
            Direction::Next => self.index.checked_add(1),
        }?;
        (index < self.paths.len()).then_some(index)
    }

    pub(crate) fn can_move(&self, direction: Direction) -> bool {
        self.neighbor(direction).is_some()
    }

    pub(crate) fn select_neighbor(&mut self, direction: Direction) -> bool {
        if let Some(index) = self.neighbor(direction) {
            self.index = index;
            true
        } else {
            false
        }
    }
}

const ZOOM_STEP: f32 = 1.25;
const MIN_ZOOM: f32 = 1.0 / 64.0;
const MAX_ZOOM: f32 = 16.0;

/// Geometry is in physical display pixels. The offset is stored in source image pixels
/// so viewport and DPI changes keep the same part of the image centered when it still fits.
pub(crate) struct View {
    image: Vec2,
    viewport: Vec2,
    manual_zoom: Option<f32>,
    offset: Vec2,
}

impl View {
    pub(crate) fn new(size: [usize; 2]) -> Self {
        Self {
            image: Vec2::new(size[0] as f32, size[1] as f32),
            viewport: Vec2::ZERO,
            manual_zoom: None,
            offset: Vec2::ZERO,
        }
    }

    pub(crate) fn resize(&mut self, viewport: Vec2) {
        if viewport.x.is_finite() && viewport.y.is_finite() && viewport.x > 0.0 && viewport.y > 0.0
        {
            self.viewport = viewport.max(Vec2::splat(1.0));
            self.constrain_offset();
        }
    }

    fn fitted_scale(&self) -> f32 {
        let available = self.viewport / self.image;
        if available.min_elem() > 0.0 {
            available.min_elem().min(1.0)
        } else {
            1.0
        }
    }

    pub(crate) fn scale(&self) -> f32 {
        self.manual_zoom.unwrap_or_else(|| self.fitted_scale())
    }

    pub(crate) fn fit(&mut self) {
        self.manual_zoom = None;
        self.offset = Vec2::ZERO;
    }

    pub(crate) fn actual_size(&mut self) {
        self.manual_zoom = Some(1.0);
        self.constrain_offset();
    }

    pub(crate) fn zoom(&mut self, steps: f32, anchor: Vec2) {
        if !steps.is_finite() || !anchor.x.is_finite() || !anchor.y.is_finite() {
            return;
        }
        let previous = self.scale();
        let minimum = MIN_ZOOM.min(self.fitted_scale()).min(previous);
        let next = (previous * ZOOM_STEP.powf(steps.clamp(-8.0, 8.0))).clamp(minimum, MAX_ZOOM);
        if next == previous {
            return;
        }

        // Keep the same source point under the anchor unless an image edge clamps the offset.
        self.offset += anchor * (next.recip() - previous.recip());
        self.manual_zoom = Some(next);
        self.constrain_offset();
    }

    pub(crate) fn pan(&mut self, delta: Vec2) {
        if delta.x.is_finite() && delta.y.is_finite() {
            self.offset += delta / self.scale();
            self.constrain_offset();
        }
    }

    pub(crate) fn size(&self) -> Vec2 {
        self.image * self.scale()
    }

    pub(crate) fn translation(&self) -> Vec2 {
        self.offset * self.scale()
    }

    fn constrain_offset(&mut self) {
        let scale = self.scale();
        // Work in display pixels first to avoid dividing a very large viewport by a small zoom.
        let limit = (self.size() - self.viewport).max(Vec2::ZERO) * 0.5 / scale;
        self.offset = self.offset.clamp(-limit, limit);
    }
}

#[cfg(test)]
mod tests;
