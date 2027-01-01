/*
ActionMenu -(Ability)> Blink -> Confirm -(CursorPayload|CancelPayload)-> ActionMenu
*/

use crossterm::event::KeyEvent;
use ratatui::style::Color;

use crate::{
    log,
    model::{
        common::{Coordinate, Layer::BackgroundUi},
        transient::{cat::ability::AbilityHotKey, entity::EntityId, world::World},
    },
    phases::{
        CursorPayload, Payload, Phase, Transition, action_menu::ActionMenuState,
        player_attack::AbilityPayload,
    },
    ui::{
        confirmation_menu::ConfirmationMenu,
        game_ui::UiTheme,
        menu::{
            CancelPayload,
            ConfirmationActions::{self},
            MenuPayload, MenuState,
        },
        renderable::Renderable,
        select_grid::{SelectGrid, SelectGridPayload},
        select_list::SelectListItem,
    },
    util::payload_router::PayloadRouter,
};

pub struct Blink {
    cat_id: EntityId,
    steps: i32,
    cost: u32,
    hotkey: AbilityHotKey,
    prev_pos: Coordinate,
    select_grid: SelectGrid,
}

impl Blink {
    pub fn new(
        cat_id: EntityId,
        pos: Coordinate,
        steps: i32,
        cost: u32,
        hotkey: AbilityHotKey,
    ) -> Self {
        log!("New Blink");
        Self {
            steps,
            cat_id,
            cost,
            hotkey,
            prev_pos: pos,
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
            let pos = match confirm {
                SelectGridPayload::Entity(id, pos) if id == self.cat_id => Some(pos),
                SelectGridPayload::Tile(pos) => Some(pos),
                SelectGridPayload::Cancel => {
                    world.move_to(self.cat_id, self.prev_pos);
                    return Transition::Pop(None); // ActionMenuState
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

                return Transition::Push(
                    Box::new(
                        ConfirmationMenu::new(String::from(
                            "Blink to this location?",
                        ))
                        .with_renderables(vec![Renderable {
                            pos: self.prev_pos,
                            glyph: "X ".to_string(),
                            color: Color::Yellow,
                            layer: BackgroundUi,
                            blink: false,
                        }]),
                    ),
                    None,
                );
            }
        }

        Transition::None
    }

    fn on_resume(&mut self, world: &mut World, payload: Option<Payload>) -> Transition {
        let Some(pos) = world
            .get(self.cat_id)
            .map(|e| e.pos)
        else {
            return Transition::None;
        };

        PayloadRouter::new(payload)
            .on(
                |m: MenuPayload<ConfirmationActions>| match m.action {
                    ConfirmationActions::Accept => Transition::Reset(
                        Box::new(ActionMenuState::new(
                            self.cat_id,
                            pos,
                        )),
                        Some(Payload::new(AbilityPayload {
                            cursor_pos: Some(pos),
                            hotkey: self.hotkey,
                            cost: self.cost,
                        })),
                    ),

                    // Canceling requires reverting position
                    ConfirmationActions::Cancel => {
                        world.move_to(self.cat_id, self.prev_pos);
                        Transition::None
                    }
                },
            )
            .on(|c: CancelPayload| match c {
                CancelPayload => {
                    world.move_to(self.cat_id, self.prev_pos);
                    Transition::None
                }
            })
            .warn_on_miss(self.name())
    }

    fn renderables(&self, _world: &World) -> Vec<crate::ui::renderable::Renderable> {
        self.select_grid.render()
    }
}
