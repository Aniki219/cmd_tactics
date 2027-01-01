use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Constraint, Layout},
    style::Color::Red,
};

use crate::{
    model::{
        common::{Coordinate, Layer::ForegroundUi},
        transient::{
            cat::ability::AbilityHotKey,
            entity::{EntityId, EntityKind},
            world::World,
        },
    },
    phases::{Payload, Phase, Transition, deal_damage::DealDamageState},
    ui::{
        cat_details::{CatDetails, CatDetailsWidgetState},
        hud::Hud,
        renderable::Renderable,
    },
};

pub struct PlayerAttackState {
    cat_id: EntityId, // EntityId of the cat
    origin: Coordinate,
    cursor: Renderable,
}

impl PlayerAttackState {
    pub fn new(cat_id: EntityId, origin: Coordinate, cursor_pos: Coordinate) -> Self {
        Self {
            cat_id,
            origin,
            cursor: Renderable {
                pos: cursor_pos,
                glyph: String::from("[]"),
                color: Red,
                layer: ForegroundUi,
                blink: true,
            },
        }
    }

    fn select_target(&mut self, dx: i32, dy: i32, world: &World) -> Transition {
        let dp = Coordinate(dx, dy);
        if world
            .at(self.origin.plus(dp))
            .any(|id| matches!(id.kind, EntityKind::Enemy(_)))
        {
            self.cursor.pos = self.origin.plus(dp)
        }
        Transition::None
    }
}

pub struct AttackPayload(pub Option<Coordinate>);
pub struct AbilityPayload {
    pub cursor_pos: Option<Coordinate>,
    pub hotkey: AbilityHotKey,
    pub cost: u32,
}

impl Phase for PlayerAttackState {
    fn handle_input(&mut self, key: KeyEvent, world: &mut World) -> Transition {
        match key.code {
            KeyCode::Char('a') => {
                let target_id = world
                    .at(self.cursor.pos)
                    .find(|id| matches!(id.kind, EntityKind::Enemy(_)))
                    .map(|e| e.id);

                if let Some(target_id) = target_id {
                    if let Some(cat) = world
                        .players
                        .get_mut(&self.cat_id)
                    {
                        cat.acted = true;
                    };
                    return Transition::Push(
                        Box::new(DealDamageState::new(
                            self.cat_id,
                            target_id,
                        )),
                        None,
                    );
                }
                Transition::None
            }
            KeyCode::Char('s') => Transition::Pop(Some(Payload::new(
                AttackPayload(None),
            ))),
            KeyCode::Left => self.select_target(-1, 0, world),
            KeyCode::Right => self.select_target(1, 0, world),
            KeyCode::Up => self.select_target(0, -1, world),
            KeyCode::Down => self.select_target(0, 1, world),
            _ => Transition::None,
        }
    }

    fn renderables(&self, _world: &World) -> Vec<Renderable> {
        vec![self.cursor.clone()]
    }

    fn render(
        &mut self,
        world: &World,
        frame: &mut ratatui::prelude::Frame,
        panels: &mut crate::ui::game_ui::Panels,
    ) {
        frame.render_widget(
            Hud::new(world),
            panels.hud_area(),
        );

        let [attacker_stats, target_stats] =
            Layout::vertical([Constraint::Fill(1), Constraint::Fill(1)]).areas(panels.menu_area());

        if let (Some(source_cat), Some(source_entity)) = (
            world.get_cat(self.cat_id),
            world.get(self.cat_id),
        ) {
            let (glyph, color) = source_entity.glyph_and_color();
            frame.render_stateful_widget(
                CatDetails::new(source_cat),
                attacker_stats,
                &mut CatDetailsWidgetState { glyph, color },
            );
        }

        if let Some((target_cat, target_entity)) = world
            .at(self.cursor.pos)
            .find_map(|e| {
                let cat = world.get_cat(e.id);
                let entity = world.get(e.id);
                cat.zip(entity)
            })
        {
            let (glyph, color) = target_entity.glyph_and_color();
            frame.render_stateful_widget(
                CatDetails::new(target_cat),
                target_stats,
                &mut CatDetailsWidgetState { glyph, color },
            );
        }
    }
}
