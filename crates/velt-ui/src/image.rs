//! Bild-Element: zeigt RGBA-Pixel oder PNG-Dateien über den Farb-Atlas an.

use std::sync::Arc;
use velt_core::{Color, Size};

use crate::element::{Element, Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ImageFit {
    #[default]
    Cover,
    Contain,
    Fill,
}

#[derive(Clone)]
pub struct ImageSpec {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<Vec<u8>>,
    pub fit: ImageFit,
    pub tint: Color,
}

/// Bild aus RGBA8-Bytes erstellen.
pub fn image_rgba(id: u64, width: u32, height: u32, rgba: Arc<Vec<u8>>) -> Element {
    Element::new(Kind::Image(ImageSpec { id, width, height, rgba, fit: ImageFit::Cover, tint: Color::WHITE }))
}

pub(crate) fn intrinsic_size(spec: &ImageSpec, avail: Size) -> Size {
    let (w, h) = (spec.width as f32, spec.height as f32);
    if avail.w.is_finite() && w > 0.0 && h > 0.0 && w > avail.w {
        Size::new(avail.w, avail.w * (h / w))
    } else {
        Size::new(w, h)
    }
}
