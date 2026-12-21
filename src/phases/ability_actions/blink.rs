/*
ActionMenu -(Ability)> Blink -> Confirm -(CursorPayload|CancelPayload)-> ActionMenu
*/

use crossterm::event::KeyEvent;
use ratatui::style::Color;

use crate::{
    log, model::{
        common::{Coordinate, Layer::BackgroundUi},
        transient::{entity::EntityId, world::World},
    }, phases::{CursorPayload, Payload, Phase, Transition}, ui::{
        game_ui::UiTheme,
        menu::{
            CancelPayload,
            ConfirmationActions::{self},
            MenuPayload, MenuState,
        },
        renderable::Renderable,
        select_grid::{SelectGrid, SelectGridPayload},
        select_list::SelectListItem,
    }, util::payload_router::PayloadRouter,
};

pub struct Blink {
    pub steps: i32,
    cat_id: EntityId,
    select_grid: SelectGrid,
}

impl Blink {
    pub fn new(cat_id: EntityId, pos: Coordinate, steps: i32) -> Self {
        log!("New Blink");
        Self {
            steps,
            cat_id,
            select_grid: SelectGrid::new(pos, steps),
        }
    }
}

impl Phase for Blink {
    fn handle_input(&mut self, key: KeyEvent, world: &mut World) -> Transition {
        if let Some(confirm) = self
            .select_grid
            .handle_input(key.code, world)
        {
            log!("Selected Something in Blink");
            let pos = match confirm {
                SelectGridPayload::Entity(id, pos) if id == self.cat_id => Some(pos),
                SelectGridPayload::Tile(pos) => {
                    Some(pos) // Invalid tile returns to cat turn
                }
                SelectGridPayload::Cancel => {
                    return Transition::Pop(Some(Payload::new(
                        CancelPayload,
                    )));
                }
                _ => None,
            };

            // If a position on the grid was selected, open the confirmation menu
            if let Some(pos) = pos {
                if self
                    .select_grid
                    .tiles()
                    .iter()
                    .any(|t| *t == pos)
                {
                    world.move_to(self.cat_id, pos);
                }

                return Transition::Push(Box::new(
                    MenuState::<ConfirmationActions>::new(
                        String::from("Blink to this location?"),
                        vec![
                            SelectListItem::new(
                                String::from("Accept"),
                                ConfirmationActions::Accept,
                            ),
                            SelectListItem::new(
                                String::from("Cancel"),
                                ConfirmationActions::Cancel,
                            ),
                        ],
                    )
                    .theme(UiTheme {
                        field_color: Color::White,
                        menu_color: Color::Yellow,
                        ..Default::default()
                    })
                    .with_renderables(vec![Renderable {
                        pos: pos,
                        glyph: "X ".to_string(),
                        color: Color::Red,
                        layer: BackgroundUi,
                        blink: false,
                    }]),
                ));
            }
        }

        Transition::None
    }

    fn on_resume(&mut self, world: &mut World, payload: Option<Payload>) -> Transition {
        log!("Blink resume");
        let Some(pos) = world
            .get(self.cat_id)
            .map(|e| e.pos)
        else {
            return Transition::None;
        };

        PayloadRouter::new(payload)
            .on(
                |m: MenuPayload<ConfirmationActions>| match m.action {
                    ConfirmationActions::Accept => Transition::Pop(Some(Payload::new(
                        CursorPayload(pos),
                    ))),

                    // Canceling requires reverting position
                    ConfirmationActions::Cancel => {
                        // TODO: We cant hold prev_pos on the entity
                        // anymore, it must be on the phase
                        // (stacking multiple movements)
                        world.revert_position(self.cat_id);

                        Transition::Pop(Some(Payload::new(
                            CancelPayload,
                        )))
                    }
                },
            )
            .warn_on_miss(self.name())
    }

    fn renderables(&self, _world: &World) -> Vec<crate::ui::renderable::Renderable> {
        self.select_grid.render()
    }
}
