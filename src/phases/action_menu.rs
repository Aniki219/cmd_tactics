use std::{collections::HashMap, iter::once};

use ratatui::style::Color;
use strum::Display;
use tracing::warn;

use crate::{
    log, model::{
        common::Layer::BackgroundUi,
        transient::{
            cat::ability::{
                AbilityHotKey::{self},
                CatAbility,
            },
            entity::{EntityId, EntityKind},
            world::World,
        },
    }, phases::{
        Phase, Transition, UiTheme, action_menu::ActionMenuItems::*, menu::{CancelPayload, MenuPayload, MenuState}, player_attack::{AttackPayload, PlayerAttackState}, player_turn::PlayerTurnState,
    }, ui::{
        renderable::Renderable,
        select_list::SelectListItem,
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
    attacked: bool,
}

impl ActionMenuState {
    pub fn new(cat_id: EntityId) -> Self {
        Self {
            cat_id,
            attacked: false,
        }
    }

    pub fn open_menu(&self, world: &World) -> Transition {
        let (Some(cat), Some(entity)) = world.cat_entity(self.cat_id) else {
            return Transition::Pop(None);
        };

        let actions = Self::create_action_menu(&cat.abilities, self.attacked);

        Transition::Push(Box::new(
            MenuState::<ActionMenuItems>::new(cat.name.clone(), actions)
                .theme(UiTheme {
                    field_color: Color::White,
                    menu_color: Color::Yellow,
                    ..Default::default()
                })
                .with_renderables(vec![Renderable {
                    pos: entity.prev_pos,
                    glyph: "X ".to_string(),
                    color: Color::Red,
                    layer: BackgroundUi,
                    blink: false,
                }]),
        ))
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
                        .details(vec![
                            ability.description.clone(),
                        ])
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

    pub fn handle_action(&self, action: ActionMenuItems, world: &mut World) -> Transition {
        let Some(entity_pos) = world.get(self.cat_id).map(|entity| entity.pos) else {
            return Transition::Pop(None);
        };
        let Some(cat) = world.cat_mut(self.cat_id) else {
            return Transition::Pop(None);
        };
        log!("ActionMenu: {}", action);
        match action {
            Attack => {
                let Some(first_target_pos) = world
                    .get_cats_in_range(
                        entity_pos,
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
                        entity_pos,
                        first_target_pos,
                    ),
                ));
            },
            // Action => {
            //     return Transition::Push(Box::new(
            //         Blink::new(5)
            //     ))
            // }
            End => {
                cat.acted = true;
                return Transition::Reset(Box::new(
                    PlayerTurnState::new(entity_pos),
                ));
            }
            _ => {
                warn!("No ActionMenu Handler for: {action}");
            }
        }
        Transition::None
    }
}

impl Phase for ActionMenuState {
    fn on_enter(&mut self, world: &mut World) -> Transition {
        return self.open_menu(world);
    }

    fn on_resume(&mut self, world: &mut World, payload: Option<super::Payload>) -> Transition {
        let Some(p) = payload else {
            return self.open_menu(world);
        };

        // Handle menu action payload
        let p = match p.take::<MenuPayload<ActionMenuItems>>() {
            Ok(menu) => return self.handle_action(menu.action, world),
            Err(p) => p,
        };

        let p = match p.take::<AttackPayload>() {
            Ok(attack) => {
                self.attacked = attack.0.is_some();
                return self.open_menu(world);
            },
            Err(p) => p
        };

        let p = match p.take::<CancelPayload>() {
            Ok(_) => {
                return Transition::Pop(None);
            },
            Err(p) => p
        };
        
        warn!(
            "Phase {}: Received payload with no hook: {}",
            self.name(),
            p.name()
        );

        Transition::None
    }
}
