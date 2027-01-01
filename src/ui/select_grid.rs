use crossterm::event::KeyCode;
use ratatui::style::Color::White;

use crate::{
    model::{
        common::{Coordinate, Layer::BackgroundUi, MOVE_TILE},
        transient::{entity::EntityId, world::World},
    },
    ui::{cursor::Cursor, renderable::Renderable, select_grid::SelectGridPayload::Cancel},
};

pub struct SelectGrid {
    pub origin: Coordinate,
    pub size: i32,
    cursor: Cursor,
}

impl SelectGrid {
    pub fn new(origin: Coordinate, size: i32) -> Self {
        Self {
            origin,
            size,
            cursor: Cursor::new(origin),
        }
    }

    pub fn set_cursor(&mut self, pos: Coordinate) {
        self.cursor.pos = pos;
    }

    pub fn tiles(&self) -> Vec<Coordinate> {
        let mut tiles = Vec::<Coordinate>::new();
        let Self { origin, size, .. } = *self;

        for i in -size..=size {
            for j in -size..=size {
                if i.abs() + j.abs() < size {
                    tiles.push(origin.plus(Coordinate(i, j)));
                }
            }
        }
        tiles
    }

    pub fn render(&self) -> Vec<Renderable> {
        self.tiles()
            .iter()
            .map(|t| {
                Renderable::new(
                    *t,
                    String::from(MOVE_TILE),
                    White,
                    BackgroundUi,
                    false,
                )
            })
            .chain(vec![self.cursor.render()])
            .collect()
    }

    pub fn confirm(&mut self, world: &mut World) -> Option<SelectGridPayload> {
        if self
            .tiles()
            .iter()
            .any(|t| *t == self.cursor.pos)
        {
            if let Some(e) = world
                .at(self.cursor.pos)
                .last()
            {
                return Some(SelectGridPayload::Entity(e.id, self.cursor.pos));
            } else {
                return Some(SelectGridPayload::Tile(self.cursor.pos));
            }
        }
        None
    }

    pub fn handle_input(
        &mut self,
        key_code: KeyCode,
        world: &mut World,
    ) -> Option<SelectGridPayload> {
        self.cursor
            .handle_input(key_code);

        match key_code {
            KeyCode::Char('a') => self.confirm(world),
            KeyCode::Char('s') => Some(Cancel),
            _ => None,
        }
    }
}

pub enum SelectGridPayload {
    Tile(Coordinate),
    Entity(EntityId, Coordinate),
    Cancel,
}
