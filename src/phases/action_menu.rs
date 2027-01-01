use std::{collections::HashMap, iter::once};

use ratatui::style::Color;
use strum::Display;
use tracing::warn;

use crate::{
    log,
    model::{
        common::{Coordinate, Layer::BackgroundUi},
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
        Payload, Phase, PopFailure, Transition, UiTheme,
        ability_actions::blink::Blink,
        action_menu::ActionMenuItems::*,
        player_attack::{AbilityPayload, AttackPayload, PlayerAttackState},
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
    Ability {
        name: String,
        cost: u32,
        hotkey: AbilityHotKey,
    },
    End,
}

pub struct ActionMenuState {
    cat_id: EntityId, // EntityId of the cat performing the action
    prev_pos: Coordinate,
    attacked: bool,
    action_points: u32,
}

impl ActionMenuState {
    pub fn new(cat_id: EntityId, prev_pos: Coordinate) -> Self {
        Self {
            cat_id,
            prev_pos,
            attacked: false,
            action_points: 0,
        }
    }

    pub fn open_menu(&self, world: &World) -> Transition {
        self.open_menu_to(world, None)
    }

    pub fn open_menu_to(&self, world: &World, item_name: Option<String>) -> Transition {
        let (Some(cat), Some(entity)) = world.cat_entity(self.cat_id) else {
            warn!("Failed to open menu");
            return Transition::Pop(None);
        };

        let actions = Self::create_action_menu(&cat.abilities, self.attacked);
        let mut menu = MenuState::<ActionMenuItems>::new(cat.name.clone(), actions)
            .theme(UiTheme {
                field_color: Color::White,
                menu_color: Color::Yellow,
                ..Default::default()
            })
            .with_renderables(vec![Renderable {
                pos: self.prev_pos,
                glyph: "X ".to_string(),
                color: Color::Red,
                layer: BackgroundUi,
                blink: false,
            }]);

            if let Some(item_name) = item_name {
                let i = menu.list.items.iter().position(|item| item.name == item_name);
                menu.list.state.select(i);
            }
        Transition::Push(Box::new(menu), None)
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
                            ActionMenuItems::Ability {
                                name: ability.name.clone(),
                                cost: ability.cost,
                                hotkey: slot,
                            },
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
                return Transition::Push(
                    Box::new(PlayerAttackState::new(
                        self.cat_id,
                        entity_pos,
                        first_target_pos,
                    )),
                    None,
                );
            }
            Ability { hotkey, cost, .. } => {
                return Transition::Push(
                    Box::new(Blink::new(
                        self.cat_id,
                        entity_pos,
                        5,
                        cost,
                        hotkey,
                    )),
                    None,
                );
            }
            End => {
                cat.acted = true;
                return Transition::Reset(
                    Box::new(PlayerTurnState::new(
                        entity_pos,
                    )),
                    None,
                );
            }
            _ => {
                warn!("No ActionMenu Handler for: {action}");
            }
        }
        Transition::None
    }
}

impl Phase for ActionMenuState {
    fn on_enter(&mut self, world: &mut World, payload: Option<Payload>) -> Transition {
        let Some(cat) = world.cat_mut(self.cat_id) else {
            return Transition::None;
        };

        self.action_points = 5; //TODO: cat.action_points
        return self.open_menu(world);
    }

    fn on_resume(&mut self, world: &mut World, payload: Option<super::Payload>) -> Transition {
        let Some(pos) = world
            .get(self.cat_id)
            .map(|e| e.pos)
        else {
            return Transition::None;
        };

        let payload_name = payload
            .as_ref()
            .map_or("Unamed Payload", |p| p.name());

        PayloadRouter::new(payload)
            .on_empty(|| self.open_menu(world))
            .on(|m: MenuPayload<ActionMenuItems>| self.handle_action(m.action, world))
            .on(|a: AttackPayload| {
                self.attacked = a.0.is_some();
                self.prev_pos = pos;
                self.open_menu(&world)
            })
            .on(|a: AbilityPayload| {
                if let Some(cat) = world.cat_mut(self.cat_id) {
                    cat.abilities
                        .get_mut(&a.hotkey)
                        .and_then(|ca| {
                            ca.current_cd = ca.cd;
                            self.action_points -= ca.cost;
                            return Some(ca);
                        });
                }
                self.prev_pos = pos;
                self.open_menu(&world)
            })
            .on(|_: CancelPayload| Transition::Pop(None))
            .on(|_: PopFailure| {
                self.open_menu_to(&world, Some(String::from("End")))
            })
            .otherwise(|| {
                warn!(
                    "Phase {}: Received payload {} with no hook",
                    self.name(),
                    payload_name
                );
                self.open_menu(&world)
            })
        //.warn_on_miss(self.name())
    }
}
