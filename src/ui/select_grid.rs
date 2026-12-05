use ratatui::style::Color::White;

use crate::{
    model::common::{Coordinate, Layer::BackgroundUi, MOVE_TILE},
    ui::renderable::Renderable,
};

pub struct SelectGrid {
    pub origin: Coordinate,
    pub size: i32,
}

impl SelectGrid {
    pub fn new(origin: Coordinate, size: i32) -> Self {
        Self { origin, size }
    }

    pub fn tiles(&self) -> Vec<Coordinate> {
        let mut tiles = Vec::<Coordinate>::new();
        let Self { origin, size } = *self;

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
            .collect()
    }
}
