use std::{collections::HashMap, iter::once};

use crossterm::event::KeyCode;
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Style},
    widgets::Paragraph,
};
use strum::Display;
use tracing::warn;

use crate::{
    log,
    model::{
        common::{Coordinate, Layer::BackgroundUi},
        transient::{
            cat::ability::{
                AbilityHotKey::{self, E, Q, W},
                CatAbility,
            },
            entity::{EntityId, EntityKind},
            world::World,
        },
    },
    phases::{
        Phase, Transition, UiTheme,
        action_menu::ActionMenuItems::*,
        player_attack::{AttackPayload, PlayerAttackState},
        player_turn::PlayerTurnState,
    },
    ui::{
        game_ui::Panels,
        renderable::Renderable,
        select_list::{SelectList, SelectListItem},
    },
};

#[derive(Display, Clone, PartialEq, Eq)]
pub enum ActionMenuItems {
    Attack,
    Ability(String),
    End,
}

pub struct ActionMenuState {
    cat_id: EntityId, // EntityId of the cat performing the action
    menu: SelectList<ActionMenuItems>,

    attacked: bool,
}

impl ActionMenuState {
    pub fn new(cat_id: EntityId, world: &World) -> Result<Self, &'static str> {
        let Some(abilities) = world
            .get_cat(&cat_id)
            .map(|c| &c.abilities)
        else {
            return Err("Failed to create ActionMenuState");
        };

        let actions = Self::create_action_menu(abilities, false);

        Ok(Self {
            cat_id,
            menu: SelectList::new(actions),
            attacked: false,
        })
    }

    fn create_action_menu(
        abilities: &HashMap<AbilityHotKey, CatAbility>,
        attacked: bool,
    ) -> Vec<SelectListItem<ActionMenuItems>> {
        let ability_items = [AbilityHotKey::Q, AbilityHotKey::W, AbilityHotKey::E]
            .iter()
            .filter_map(|&slot| {
                abilities
                    .get(&slot)
                    .map(|ability| {
                        SelectListItem::new(
                            ability.name.clone(),
                            ActionMenuItems::Ability(ability.name.clone()),
                        )
                        .hotkey(slot)
                        .cooldown(ability.current_cd, ability.cd)
                        .cost(ability.cost)
                        .details(vec![ability.description.clone()])
                    })
            });

        once(
            SelectListItem::new(
                "Attack".to_string(),
                ActionMenuItems::Attack,
            )
            .cost(1)
            .disabled(attacked),
        )
        .chain(ability_items)
        .chain(once(SelectListItem::new(
            "End".to_string(),
            ActionMenuItems::End,
        )))
        .collect()
    }
}

impl Phase for ActionMenuState {
    fn handle_input(&mut self, key: crossterm::event::KeyEvent, world: &mut World) -> Transition {
        self.menu.handle_input(key);
        let Some(pos) = world
            .get(self.cat_id)
            .map(|e| e.pos)
        else {
            return Transition::Reset(Box::new(
                PlayerTurnState::new(Coordinate::center()),
            ));
        };
        let Some(cat) = world
            .players
            .get_mut(&self.cat_id)
        else {
            return Transition::Reset(Box::new(
                PlayerTurnState::new(pos),
            ));
        };

        match key.code {
            KeyCode::Char('s') => return Transition::Pop(None),
            _ => {}
        };

        if let Some(action) = self.menu.submitted.take() {
            log!("ActionMenu: {}", action);
            match action {
                Attack => {
                    let Some(first_target_pos) = world
                        .get_cats_in_range(
                            pos,
                            Some(EntityKind::Enemy(0)),
                        )
                        .iter()
                        .find_map(|cat| {
                            world
                                .get(cat.id)
                                .map(|e| e.pos)
                        })
                    else {
                        return Transition::None;
                    };
                    return Transition::Push(Box::new(
                        PlayerAttackState::new(
                            self.cat_id,
                            pos,
                            first_target_pos,
                        ),
                    ));
                }
                End => {
                    cat.acted = true;
                    return Transition::Reset(Box::new(
                        PlayerTurnState::new(pos),
                    ));
                }
                _ => {
                    warn!("No ActionMenu Handler for: {action}")
                }
            }
        }
        Transition::None
    }

    fn on_resume(&mut self, _world: &mut World, payload: Option<super::Payload>) -> Transition {
        let Some(p) = payload else {
            return Transition::None;
        };

        if let Ok(attack) = p.take::<AttackPayload>() {
            self.attacked = attack.0.is_some();
        }

        warn!(
            "Phase {}: Received payload with no hook",
            self.name()
        );

        Transition::None
    }

    fn renderables(&self, world: &World) -> Vec<Renderable> {
        let Some(cat) = world.get(self.cat_id) else {
            return Vec::<Renderable>::new();
        };
        vec![Renderable {
            pos: cat.prev_pos,
            glyph: "X ".to_string(),
            color: Color::Red,
            layer: BackgroundUi,
            blink: false,
        }]
    }

    fn render(&mut self, world: &World, frame: &mut Frame, panels: &mut Panels) {
        let Some(cat) = world
            .players
            .get(&self.cat_id)
        else {
            return;
        };
        panels.menu(|area| {
            let [name_area, list_area] =
                Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(area);

            frame.render_widget(
                Paragraph::new(cat.name.clone()).style(Style::default().fg(Color::White)),
                name_area,
            );

            frame.render_widget(&mut self.menu, list_area);
        });
    }

    fn theme(&self) -> UiTheme {
        UiTheme {
            field_color: Color::White,
            menu_color: Color::Yellow,
            ..Default::default()
        }
    }
}
