use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Frame, style::Color::White};

use crate::{
    model::{
        common::{Coordinate, Layer::ForegroundUi},
        transient::{
            entity::{EntityId, EntityKind},
            world::World,
        },
    },
    phases::{
        CursorPayload, Payload, Phase, Transition,
        end_turn::{EndTurnState, Turn},
        field_menu::FieldMenuState,
        player_selected::PlayerSelectedState,
    },
    ui::{
        cat_details::{CatDetails, CatDetailsWidgetState},
        game_ui::Panels,
        hud::Hud,
        renderable::Renderable,
    },
    warn,
};

pub struct PlayerTurnState {
    pub cursor: Renderable,
}

impl PlayerTurnState {
    pub fn new(cursor_pos: Coordinate) -> Self {
        Self {
            cursor: Renderable {
                pos: cursor_pos,
                glyph: String::from("[]"),
                color: White,
                layer: ForegroundUi,
                blink: false,
            },
        }
    }

    pub fn set_cursor(&mut self, pos: Coordinate, world: &World) {
        self.cursor.pos = pos;
        // If the cursor moves ontop of an Entity it should blink
        self.cursor.blink = world
            .at(self.cursor.pos)
            .any(|_| true);
    }

    fn select(&mut self, world: &World) -> Transition {
        let pos = self.cursor.pos;
        world
            .at(pos)
            .map(|e| e.id)
            .find(|id| {
                world
                    .players
                    .get(id)
                    .is_some_and(|p| !p.acted)
            })
            .map_or(
                Transition::Push(
                    Box::new(FieldMenuState::new()),
                    None,
                ),
                |id| {
                    Transition::Push(
                        Box::new(PlayerSelectedState::new(
                            pos, id,
                        )),
                        None,
                    )
                },
            )
    }
}

impl Phase for PlayerTurnState {
    fn handle_input(&mut self, key: KeyEvent, world: &mut World) -> Transition {
        let mut move_cursor = |x, y| {
            self.set_cursor(
                self.cursor
                    .pos
                    .plus(Coordinate(x, y)),
                world,
            );
            return Transition::None;
        };

        match key.code {
            KeyCode::Char('a') => self.select(world),

            KeyCode::Char(c) if c.is_ascii_digit() => {
                if let Some(digit) = c.to_digit(10) {
                    let id = EntityId(digit as i32);
                    if let Some(to) = world.get(id).map(|e| e.pos) {
                        self.cursor.pos = to;
                        return Transition::Push(
                            Box::new(PlayerSelectedState::new(
                                self.cursor.pos,
                                id,
                            )),
                            None,
                        );
                    }
                }
                Transition::None
            }

            KeyCode::Left => move_cursor(-1, 0),
            KeyCode::Right => move_cursor(1, 0),
            KeyCode::Up => move_cursor(0, -1),
            KeyCode::Down => move_cursor(0, 1),
            _ => Transition::None,
        }
    }

    fn on_enter(&mut self, world: &mut World, payload: Option<Payload>) -> Transition {
        if !world
            .players
            .iter()
            .any(|(_, cat)| !cat.acted)
        {
            return Transition::Reset(
                Box::new(EndTurnState::new(
                    Turn::Player,
                )),
                None,
            );
        }
        Transition::None
    }

    fn on_resume(&mut self, world: &mut World, payload: Option<Payload>) -> Transition {
        let Some(p) = payload else {
            return Transition::None;
        };

        if let Ok(cursor) = p.take::<CursorPayload>() {
            self.set_cursor(cursor.0, world);
        }

        warn!(
            "Phase {}: No receiver for payload",
            self.name()
        );
        Transition::None
    }

    fn render(&mut self, world: &World, frame: &mut Frame, panels: &mut Panels) {
        frame.render_widget(
            Hud::new(world),
            panels.hud_area(),
        );

        if let Some(hover) = world
            .at(self.cursor.pos)
            .find(|e| {
                matches!(e.kind, EntityKind::Cat(_)) || matches!(e.kind, EntityKind::Enemy(_))
            })
        {
            if let (Some(cat), Some(entity)) = (
                world.get_cat(hover.id),
                world.get(hover.id),
            ) {
                let (glyph, color) = entity.glyph_and_color();
                frame.render_stateful_widget(
                    CatDetails::new(cat),
                    panels.menu_area(),
                    &mut CatDetailsWidgetState { glyph, color },
                );
            }
        }
    }

    fn renderables(&self, _world: &World) -> Vec<Renderable> {
        vec![self.cursor.clone()]
    }
}
