
use ratatui::style::Color;

use crate::model::{common::{Coordinate, Layer}, transient::entity::Entity};

#[derive(Clone)]
pub struct Renderable {
    pub pos: Coordinate,
    pub glyph: String,
    pub color: Color,
    pub layer: Layer,
    pub blink: bool,
}

impl From<&Entity> for Renderable {
    fn from(e: &Entity) -> Self {
        let (glyph, color) = e.glyph_and_color();
        Renderable::new(
            e.pos,
            glyph,
            color,
            e.layer,
            false
        )
    }
}

impl Renderable {
    pub fn new(pos: Coordinate, glyph: String, color: Color, layer: Layer, blink: bool) -> Self {
        Self {
            pos,
            glyph,
            color,
            layer,
            blink,
        }
    }
}
