use ratatui::style::Color::White;

use crate::{model::{common::{Coordinate, Layer::ForegroundUi}, transient::{entity::{Entity, EntityId}, world::World}}, ui::renderable::Renderable};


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

    pub fn move_by(&mut self, x: i32, y: i32) {   
        self.pos = self.pos.plus(Coordinate(x, y));
    }

    pub fn check_entity(&mut self, world: &World) -> Option<EntityId> {
        let entity_id = world.at(self.pos).next().map(|e| e.id);
        // If the cursor moves ontop of an Entity it should blink
        self.blink = entity_id.is_some();
        entity_id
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
