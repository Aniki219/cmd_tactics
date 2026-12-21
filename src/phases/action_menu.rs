use std::{collections::HashMap, iter::once};

use ratatui::style::Color;
use strum::Display;
use tracing::warn;

use crate::{
    log,
    model::{
        common::Layer::BackgroundUi,
        transient::{
            cat::ability::{
                AbilityHotKey::{self},
                CatAbility,
            },
            entity::{EntityId, EntityKind},
            world::World,
        },
    },
    phases::{
        Phase, Transition, UiTheme,
        ability_actions::blink::Blink,
        action_menu::ActionMenuItems::*,
        player_attack::{AttackPayload, PlayerAttackState},
        player_turn::PlayerTurnState,
    },
    ui::{
        menu::{CancelPayload, MenuPayload, MenuState},
        renderable::Renderable,
        select_list::SelectListItem,
    },
    util::payload_router::PayloadRouter,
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
        let Some(entity_pos) = world
            .get(self.cat_id)
            .map(|e| e.pos)
        else {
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
            }
            Ability(_) => {
                log!("Ability");
                return Transition::Push(Box::new(Blink::new(
                    self.cat_id,
                    entity_pos,
                    5,
                )));
            }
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
        let payload_name = payload.as_ref().map_or("Unamed Payload", |p| p.name());
        
        PayloadRouter::new(payload)
            .on_empty(|| self.open_menu(world))
            .on(|m: MenuPayload<ActionMenuItems>| self.handle_action(m.action, world))
            .on(|a: AttackPayload| {
                self.attacked = a.0.is_some();
                self.open_menu(world)
            })
            .on(|_: CancelPayload| Transition::Pop(None))
            .otherwise(|| {
                warn!(
                    "Phase {}: Received payload {} with no hook",
                    self.name(), payload_name
                );
                Transition::None
            })
        //.warn_on_miss(self.name())
    }
}
