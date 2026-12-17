use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;

use crate::{
    model::{
        common::{Coordinate, Layer::{self}}, transient::{
            entity::EntityId, world::World,
        },
    }, phases::{
        CursorPayload, Payload, Phase, Transition, action_menu::ActionMenuState
    }, ui::{cat_details::{CatDetails, CatDetailsWidgetState}, cursor::Cursor, game_ui::Panels, hud::Hud, renderable::Renderable, select_grid::{ConfirmPayload, SelectGrid}},
};

pub struct PlayerSelectedState {
    cat_id: EntityId,
    select_grid: SelectGrid,
}

impl PlayerSelectedState {
    pub fn new(cursor_pos: Coordinate, cat_id: EntityId) -> Self {
        Self {
            select_grid: SelectGrid::new(cursor_pos, 0),
            cat_id
        }
    }
}

impl Phase for PlayerSelectedState {
    fn on_enter(&mut self, world: &mut World) -> Transition {
        let Some(_origin) = world.get(self.cat_id).map(|e| e.pos) else {
            return Transition::None;
        };
        let Some(cat) = world.players.get(&self.cat_id) else {
            return Transition::None;
        };

        self.select_grid.size = cat.speed();

        Transition::None
    }

    fn on_resume(&mut self, world: &mut World, payload: Option<Payload>) -> Transition {
        let Some(to) = world.get(self.cat_id).map(|p| p.prev_pos) else {
            return Transition::None;
        };
        world.move_to(self.cat_id, to);

        let Some(p) = payload else { return Transition::None };

        if let Ok(cursor_payload) = p.take::<CursorPayload>() {
            self.select_grid.set_cursor(cursor_payload.0);
        }
        Transition::None
    }

    fn handle_input(&mut self, key: KeyEvent, world: &mut World) -> Transition {
        if let Some(confirm) = self.select_grid.handle_input(key.code, world) {
            match confirm {
                ConfirmPayload::Entity(id, _) => {
                    if id == self.cat_id {
                        return Transition::Push(Box::new(ActionMenuState::new(self.cat_id)));
                    }
                },
                ConfirmPayload::Tile(pos) => {
                    if self.select_grid.tiles().iter().any(|t| *t == pos) {
                        world.move_to(self.cat_id, pos);
                        return Transition::Push(Box::new(ActionMenuState::new(self.cat_id)));
                    } else {
                        return Transition::Pop(Some(Payload::new(CursorPayload(pos)))); // Invalid tile returns to cat turn
                    }
                },
                ConfirmPayload::Cancel => {
                    return Transition::Pop(None)
                }
            }
        }

        Transition::None
    }

    fn render(&mut self, world: &World, frame: &mut Frame, panels: &mut Panels) {
        frame.render_widget(Hud::new(world), panels.hud_area());

        if let (Some(cat), Some(entity)) = (world.get_cat(self.cat_id), world.get(self.cat_id)) {
            let (glyph, color) = entity.glyph_and_color();
            frame.render_stateful_widget(
                CatDetails::new(&cat),
                panels.menu_area(),
                &mut CatDetailsWidgetState { glyph, color },
            );
        }
    }

    fn renderables(&self, _world: &World) -> Vec<Renderable> {
        self.select_grid.render()
            .iter()
            .map(|t| t.clone())
            .collect()
    }
}
