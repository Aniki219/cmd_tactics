use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Style}, widgets::{List, ListState, StatefulWidget, Widget}};

use crate::model::transient::cat::ability::AbilityHotKey;

pub struct SelectList<T> {
    pub items: Vec<SelectListItem<T>>,
    state: ListState,
    pub submitted: Option<T>
}

#[derive(Clone)]
pub struct SelectListItem<T> {
    pub name: String,
    pub action: T,
    pub hotkey: Option<AbilityHotKey>,
    pub disabled: bool,
}

impl<T> SelectListItem<T> {
    pub fn new(name: impl Into<String>, action: T) -> Self {
        Self { name: name.into(), action, hotkey: None, disabled: false }
    }

    pub fn hotkey(mut self, hotkey: Option<AbilityHotKey>) -> Self {
        self.hotkey = hotkey;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Clone> SelectList<T> {
    pub fn new(items: Vec<SelectListItem<T>>) -> Self {
        Self {
            items,
            state: ListState::default().with_selected(Some(0)),
            submitted: None
        }
    }
    pub fn handle_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up => self.prev(),
            KeyCode::Down => self.next(),
            KeyCode::Char('a') => self.submit(self.selected().action),
            KeyCode::Char(c) => if let Some((_key, action)) = self
                .items
                .iter()
                .filter_map(|s| {
                    if let Some(key) = s.hotkey {
                        Some((key, s.action.clone()))
                    } else { None }
                })
                .find(|(key, _name)| key.to_string().to_uppercase() == c.to_string().to_uppercase()) {
                    self.submit(action);
                },
            _ => (),
        }
    }

    fn next(&mut self) {
        let n = self.items.len();
        if n == 0 {
            return;
        };
        let i = self.state.selected().unwrap_or(0);
        self.state.select(Some((i + 1) % n));
    }

    fn prev(&mut self) {
        let n = self.items.len();
        if n == 0 {
            return;
        };
        let i = self.state.selected().unwrap_or(0);
        self.state.select(Some((i + n - 1) % n));
    }

    pub fn selected(&self) -> SelectListItem<T> {
        self.items[self.state.selected().unwrap_or_default()].clone()
    }

    fn submit(&mut self, action: T) {
        self.submitted = Some(action);
    }
}

impl<T> Widget for &mut SelectList<T> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        StatefulWidget::render(
            List::new(
                self
                    .items
                    .iter().map(|item| {
                        match item.hotkey {
                            Some(key) => format!("[{}] {}", key, item.name),
                            None => item.name.clone()
                        }
                    }))
                .style(Style::default().fg(Color::White))
                .highlight_symbol(">")
                .highlight_style(Style::default().fg(Color::Yellow)),
            area,
            buf,
            &mut self.state,
        );
    }
}
