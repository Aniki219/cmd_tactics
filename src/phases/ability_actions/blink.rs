use crate::{model::{common::Coordinate, transient::entity::EntityId}, phases::{Phase, Transition}, ui::{cursor::Cursor, select_grid::SelectGrid}};

pub struct Blink {
    pub steps: i32,
    source: EntityId,
    cursor: Cursor,
    select_grid: SelectGrid,
}

// impl Blink {
//     pub fn new(cat_id: EntityId, pos: Coordinate, steps: i32) -> Self {
//         Self {
//             steps,
//             source: cat_id,
//             cursor: Cursor::new(pos),
//             select_grid: SelectGrid { origin: pos, size: steps }
//         }
//     }
// }

// impl Phase for Blink {
//     fn handle_input(&mut self, _key: crossterm::event::KeyEvent, _world: &mut crate::model::transient::world::World) -> Transition {
//         self.cursor
//         Transition::None
//     }
// }