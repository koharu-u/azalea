use std::fmt;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui::{ColorImage, Context};

use super::render::{self, RenderError};
use crate::images::{self, LoadError};

#[derive(Debug)]
pub(super) enum ViewingError {
    Load(LoadError),
    Render(RenderError),
    WorkerStart(io::Error),
    WorkerStopped,
}

impl fmt::Display for ViewingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(error) => write!(f, "{error}"),
            Self::Render(error) => write!(f, "{error}"),
            Self::WorkerStart(error) => write!(f, "Could not start image loading ({error})."),
            Self::WorkerStopped => write!(f, "Image loading stopped unexpectedly."),
        }
    }
}

pub(super) struct Loading {
    pub(super) index: usize,
    result: Receiver<Result<ColorImage, ViewingError>>,
}

impl Loading {
    pub(super) fn start(index: usize, path: PathBuf, ctx: Context) -> Result<Self, ViewingError> {
        let (sender, result) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("azalea-image".into())
            .spawn(move || {
                // A codec panic must still wake the UI and deliver a failure for this entry.
                let decoded = std::panic::catch_unwind(|| {
                    let image = images::load(&path).map_err(ViewingError::Load)?;
                    render::prepare(image).map_err(ViewingError::Render)
                })
                .unwrap_or(Err(ViewingError::WorkerStopped));
                if sender.send(decoded).is_ok() {
                    ctx.request_repaint();
                }
                // A dropped receiver means the viewer has closed.
            })
            .map_err(ViewingError::WorkerStart)?;
        Ok(Self { index, result })
    }

    pub(super) fn poll(&self) -> Option<Result<ColorImage, ViewingError>> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(ViewingError::WorkerStopped)),
        }
    }
}
