use ratatui::{
    buffer::Buffer, layout::{Constraint, HorizontalAlignment::Center, Layout, Rect}, style::{Color, Style}, text::{Line, ToText}, widgets::{Block, Padding, Paragraph, StatefulWidget, Widget},
};

use crate::model::transient::cat::Cat;

pub struct CatDetails<'a> {
    cat: &'a Cat,
}

impl<'a> CatDetails<'a> {
    pub fn new(cat: &'a Cat) -> Self {
        Self { cat }
    }
}

impl StatefulWidget for CatDetails<'_> {
    fn render(self, area: Rect, buf: &mut Buffer, state: &mut CatDetailsWidgetState) {
        let [title_area, body_area] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);

        Line::raw(format!(
            "{} - LVL: {}",
            self.cat.name, self.cat.level
        ))
        .style(Style::new().fg(state.color))
        .centered()
        .render(title_area, buf);

        let lines = vec![
            Line::raw(format!(
                " HP: {}/{}",
                self.cat.health(),
                self.cat.max_health()
            )),
            Line::raw(format!(
                "ATK: {}",
                self.cat.attack()
            )),
            Line::raw(format!(
                "DEF: {}",
                self.cat.defense()
            )),
            Line::raw(format!(
                "SPE: {}",
                self.cat.special()
            )),
            Line::raw(format!(
                "RES: {}",
                self.cat.resistance()
            )),
            Line::raw(format!(
                "SPD: {}",
                self.cat.speed()
            )),
        ];

        Paragraph::new(lines)
            .block(Block::new().padding(Padding::new(2, 1, 1, 0)))
            .render(body_area, buf);
    }

    type State = CatDetailsWidgetState;
}

pub struct CatDetailsWidgetState {
    pub glyph: String,
    pub color: Color,
}
