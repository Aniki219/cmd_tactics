use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Style}, widgets::{List, ListState, StatefulWidget, Widget}};

use crate::model::transient::cat::ability::AbilityHotKey;

pub struct SelectList {
    pub items: Vec<SelectListItem>,
    state: ListState,
    pub submitted: Option<String>
}

#[derive(Clone)]
pub struct SelectListItem {
    pub name: String,
    pub hotkey: Option<AbilityHotKey>,
    pub disabled: bool,
}

impl SelectListItem {
    pub fn new(name: impl Into<String>, hotkey: Option<AbilityHotKey>) -> Self {
        Self { name: name.into(), hotkey, disabled: false }
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}

impl<T: Into<String>> From<T> for SelectListItem {
    fn from(name: T) -> Self {
        Self::new(name, None)
    }
}

impl SelectList {
    pub fn new(items: Vec<SelectListItem>) -> Self {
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
            KeyCode::Char('a') => self.submit(self.selected().name),
            KeyCode::Char('s') => self.submit(String::from("Cancel")),
            KeyCode::Char(c) => if let Some((_key, name)) = self
                .items
                .iter()
                .filter_map(|s| {
                    if let Some(key) = s.hotkey {
                        Some((key, s.name.clone()))
                    } else { None }
                })
                .find(|(key, _name)| key.to_string().to_uppercase() == c.to_string().to_uppercase()) {
                    self.submit(name.clone());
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

    pub fn selected(&self) -> SelectListItem {
        self.items[self.state.selected().unwrap_or_default()].clone()
    }

    fn submit(&mut self, action: String) {
        self.submitted = Some(action);
    }
}

impl<'a> Widget for &mut SelectList {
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
                .highlight_symbol("> ")
                .highlight_style(Style::default().fg(Color::Yellow)),
            area,
            buf,
            &mut self.state,
        );
    }
}
