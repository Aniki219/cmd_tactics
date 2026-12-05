use ratatui::style::Color::White;

use crate::{model::{common::{Coordinate, Layer::ForegroundUi}, transient::world::World}, ui::renderable::Renderable};


pub struct Cursor {
    pub pos: Coordinate,
    pub blink: bool,
}

impl Cursor {
    pub fn new(pos: Coordinate) -> Self {
        Self {
            pos,
            blink:false,
        }
    }

    pub fn move_by(&mut self, x: i32, y: i32, world: &World) {   
        self.pos = self.pos.plus(Coordinate(x, y));

        // If the cursor moves ontop of an Entity it should blink
        self.blink = world.at(self.pos).any(|_| true);
    }

    pub fn render(&self) -> Renderable {
        Renderable {
            pos: self.pos,
            glyph: String::from("[]"),
            color: White,
            layer: ForegroundUi,
            blink: self.blink,
        }
    }
}
