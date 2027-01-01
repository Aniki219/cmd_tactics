use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style},
    widgets::Paragraph,
};

use crate::{
    log, phases::{Payload, Phase, Transition}, ui::{
        game_ui::UiTheme,
        renderable::Renderable,
        select_list::{SelectList, SelectListItem},
    },
};

#[derive(Clone)]
pub enum ConfirmationActions {
    Accept,
    Cancel,
}

pub struct MenuPayload<T> {
    pub action: T,
}

pub struct CancelPayload;

pub struct MenuState<T> {
    pub list: SelectList<T>,
    pub header: String,
    pub theme: UiTheme,
    pub renderables: Vec<Renderable>,
}

impl<T: Clone> MenuState<T> {
    pub fn new(header: String, list: Vec<SelectListItem<T>>) -> Self {
        Self {
            list: SelectList::new(list),
            header: header.clone(),
            theme: UiTheme::default(),
            renderables: Vec::new(),
        }
    }

    pub fn theme(mut self, theme: UiTheme) -> Self {
        self.theme = theme;
        self
    }
    pub fn with_renderables(mut self, renderables: Vec<Renderable>) -> Self {
        self.renderables = renderables;
        self
    }
}

impl<T: Clone + 'static> Phase for MenuState<T> {
    fn handle_input(
        &mut self,
        key: crossterm::event::KeyEvent,
        _world: &mut crate::model::transient::world::World,
    ) -> Transition {
        if key.code == KeyCode::Char('s') {
            return Transition::Pop(Some(Payload::new(CancelPayload)));
        }

        if let Some(action) = self.list.handle_input(key) {
            return Transition::Pop(Some(Payload::new(
                MenuPayload::<T> { action },
            )));
        }

        Transition::None
    }

    fn renderables(&self, _world: &crate::model::transient::world::World) -> Vec<Renderable> {
        self.renderables.clone()
    }

    fn render(
        &mut self,
        _world: &crate::model::transient::world::World,
        frame: &mut ratatui::prelude::Frame,
        panels: &mut crate::ui::game_ui::Panels,
    ) {
        panels.menu(|area| {
            let [header_area, list_area] =
                Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(area);

            frame.render_widget(
                Paragraph::new(self.header.clone()).style(Style::default().fg(Color::White)),
                header_area,
            );

            frame.render_widget(&mut self.list, list_area);
        });
    }
}
