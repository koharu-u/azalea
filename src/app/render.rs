use std::fmt;

use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};
use image::{DynamicImage, GenericImageView as _, Rgba};

use crate::viewer::View;

#[derive(Debug)]
pub(super) enum RenderError {
    OutOfMemory,
    TextureTooLarge { size: [usize; 2], maximum: usize },
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfMemory => write!(f, "Could not allocate the image for display."),
            Self::TextureTooLarge {
                size: [width, height],
                maximum,
            } => write!(
                f,
                "Could not display the {width} × {height} image. This renderer supports up to {maximum} pixels per side."
            ),
        }
    }
}

pub(super) fn prepare(image: DynamicImage) -> Result<ColorImage, RenderError> {
    let size = [image.width() as usize, image.height() as usize];
    let mut pixels = Vec::new();
    // The decoder bounds the pixel count. Convert directly into the upload buffer.
    pixels
        .try_reserve_exact(size[0] * size[1])
        .map_err(|_| RenderError::OutOfMemory)?;
    pixels.extend(
        image
            .pixels()
            .map(|(_, _, Rgba([r, g, b, a]))| Color32::from_rgba_unmultiplied(r, g, b, a)),
    );
    Ok(ColorImage::new(size, pixels))
}

pub(super) struct DisplayedImage {
    texture: TextureHandle,
    pub(super) view: View,
}

impl DisplayedImage {
    pub(super) fn upload(ctx: &egui::Context, image: ColorImage) -> Result<Self, RenderError> {
        let maximum = ctx.input(|input| input.max_texture_side);
        let size = image.resolution();
        if size.iter().any(|&side| side > maximum) {
            return Err(RenderError::TextureTooLarge { size, maximum });
        }
        let texture = ctx.load_texture("image", image, TextureOptions::LINEAR);
        Ok(Self {
            texture,
            view: View::new(size),
        })
    }

    pub(super) fn paint(&self, ui: &egui::Ui, viewport: egui::Rect, pixels_per_point: f32) {
        let mut rect = egui::Rect::from_center_size(
            viewport.center() + self.view.translation() / pixels_per_point,
            self.view.size() / pixels_per_point,
        );
        if self.view.scale() == 1.0 {
            // Align texels with physical pixels even when the viewport center falls between them.
            let origin = (rect.min.to_vec2() * pixels_per_point).round() / pixels_per_point;
            rect = egui::Rect::from_min_size(origin.to_pos2(), rect.size());
        }
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        ui.painter()
            .with_clip_rect(viewport)
            .image(self.texture.id(), rect, uv, Color32::WHITE);
    }
}
