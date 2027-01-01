use ratatui::{Frame, style::Color};
use strum::Display;

use crate::{
    model::transient::world::World,
    phases::{
        Phase, Transition, UiTheme,
        end_turn::{EndTurnState, Turn},
        field_menu::FieldMenuItems::*,
    },
    ui::{
        game_ui::Panels,
        select_list::{SelectList, SelectListItem},
    },
};

#[derive(Display, Clone, PartialEq, Eq)]
enum FieldMenuItems {
    Cats,
    Yield,
    EndTurn,
}

pub struct FieldMenuState {
    menu: SelectList<FieldMenuItems>,
}

impl FieldMenuState {
    pub fn new() -> Self {
        Self {
            menu: SelectList::new(
                vec![Cats, Yield, EndTurn]
                    .iter()
                    .map(|action| {
                        SelectListItem::new(
                            action.to_string(),
                            action.clone(),
                        )
                    })
                    .collect(),
            ),
        }
    }
}

impl Phase for FieldMenuState {
    fn handle_input(&mut self, key: crossterm::event::KeyEvent, _world: &mut World) -> Transition {
        if let Some(action) = self.menu.handle_input(key) {
            match action {
                EndTurn => {
                    return Transition::Reset(
                        Box::new(EndTurnState::new(
                            Turn::Player,
                        )),
                        None,
                    );
                }
                _ => {}
            }
        }
        Transition::None
    }

    fn render(&mut self, _world: &World, frame: &mut Frame, panels: &mut Panels) {
        frame.render_widget(
            &mut self.menu,
            panels.menu_area(),
        );
    }

    fn theme(&self) -> UiTheme {
        UiTheme {
            field_color: Color::White,
            menu_color: Color::Yellow,
            ..Default::default()
        }
    }
}
