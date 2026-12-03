use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph, StatefulWidget,
        Widget, Wrap,
    },
};

use crate::model::transient::cat::ability::AbilityHotKey;

pub struct SelectList<T> {
    pub items: Vec<SelectListItem<T>>,
    state: ListState,
    pub submitted: Option<T>,
}

#[derive(Clone, Copy)]
pub struct Cooldown {
    pub remaining: u32,
    pub max: u32,
}

#[derive(Clone)]
pub struct SelectListItem<T> {
    pub name: String,
    pub action: T,
    pub disabled: bool,
    pub hotkey: Option<AbilityHotKey>,
    pub cost: Option<u32>,
    pub cooldown: Option<Cooldown>,
    pub details: Vec<String>,
}

impl<T> SelectListItem<T> {
    pub fn new(name: String, action: T) -> Self {
        Self {
            name,
            action,
            disabled: false,
            hotkey: None,
            cost: None,
            cooldown: None,
            details: vec![],
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn hotkey(mut self, key: AbilityHotKey) -> Self {
        self.hotkey = Some(key);
        self
    }
    pub fn cost(mut self, cost: u32) -> Self {
        self.cost = Some(cost);
        self
    }
    pub fn cooldown(mut self, remaining: u32, max: u32) -> Self {
        self.cooldown = Some(Cooldown { remaining, max });
        self
    }
    pub fn details(mut self, details: Vec<String>) -> Self {
        self.details = details;
        self
    }

    /// Footer text for this item (empty for plain items).
    fn footer_lines(&self) -> Vec<String> {
        let mut lines = vec![];
        if let Some(cd) = self.cooldown {
            lines.push(format!(
                "Cooldown: {}",
                cd.max
            ));
        }
        if let Some(cost) = self.cost {
            lines.push(format!(
                "Cost: {}",
                cost
            ));
        }
        lines.extend(self.details.iter().cloned());
        lines
    }
}

impl<T: Clone> SelectList<T> {
    pub fn new(items: Vec<SelectListItem<T>>) -> Self {
        Self {
            items,
            state: ListState::default().with_selected(Some(0)),
            submitted: None,
        }
    }
    pub fn handle_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up => self.prev(),
            KeyCode::Down => self.next(),
            KeyCode::Char('a') => self.submit(self.selected().action),
            KeyCode::Char(c) => {
                if let Some((_key, action)) = self
                    .items
                    .iter()
                    .filter_map(|s| {
                        if let Some(key) = s.hotkey {
                            Some((key, s.action.clone()))
                        } else {
                            None
                        }
                    })
                    .find(|(key, _name)| {
                        key.to_string().to_uppercase() == c.to_string().to_uppercase()
                    })
                {
                    self.submit(action);
                }
            }
            _ => (),
        }
    }

    fn next(&mut self) {
        let n = self.items.len();
        if n == 0 {
            return;
        };
        let i = self
            .state
            .selected()
            .unwrap_or(0);
        self.state
            .select(Some((i + 1) % n));
    }

    fn prev(&mut self) {
        let n = self.items.len();
        if n == 0 {
            return;
        };
        let i = self
            .state
            .selected()
            .unwrap_or(0);
        self.state
            .select(Some((i + n - 1) % n));
    }

    pub fn selected(&self) -> SelectListItem<T> {
        self.items[self
            .state
            .selected()
            .unwrap_or_default()]
        .clone()
    }

    fn submit(&mut self, action: T) {
        self.submitted = Some(action);
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    s.chars().take(max).collect()
}

fn build_row<T>(item: &SelectListItem<T>, prefix: &str, width: usize) -> ListItem<'static> {
    // Remaining cooldown replaces the cost while cooling down.
    let (right, right_style) = match (item.cooldown, item.cost) {
        (Some(cd), _) if cd.remaining > 0 => (
            format!("cd {}", cd.remaining),
            Style::default().fg(Color::DarkGray),
        ),
        (_, Some(cost)) => (
            format!("({})", cost),
            Style::default(),
        ),
        _ => (
            String::new(),
            Style::default(),
        ),
    };

    let gap = usize::from(!right.is_empty());
    let left_max = width.saturating_sub(right.chars().count() + gap);
    let left = truncate(
        &format!("{prefix}{}", item.name),
        left_max,
    );
    let pad = width.saturating_sub(left.chars().count() + right.chars().count());

    ListItem::new(Line::from(vec![
        Span::raw(left),
        Span::raw(" ".repeat(pad)),
        Span::styled(right, right_style),
    ]))
}

impl<T> Widget for &mut SelectList<T> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let width = area.width.saturating_sub(1) as usize; // 1 col for ">"
        let any_hotkey = self
            .items
            .iter()
            .any(|i| i.hotkey.is_some());

        let rows: Vec<ListItem> = self
            .items
            .iter()
            .map(|item| {
                let prefix = match item.hotkey {
                    Some(k) => format!("[{k}] "),
                    None if any_hotkey => "    ".to_string(),
                    None => String::new(),
                };
                build_row(item, &prefix, width)
            })
            .collect();

        // Description box: only for the selected item, only if it has content.
        let footer: Vec<Line> = self
            .state
            .selected()
            .and_then(|i| self.items.get(i))
            .map(|item| {
                item.footer_lines()
                    .into_iter()
                    .map(Line::from)
                    .collect()
            })
            .unwrap_or_default();
        let paragraph = Paragraph::new(footer).wrap(Wrap { trim: false });

        // Count without the block so we control the +1 for the divider ourselves
        let footer_h = if paragraph.line_count(area.width) == 0 {
            0
        } else {
            paragraph.line_count(area.width) as u16 + 1
        };

        // One line per item, so the list height is just the item count.
        let list_h = (rows.len() as u16 + 1).min(
            area.height
                .saturating_sub(footer_h),
        );
        let [list_area, footer_area, _] = Layout::vertical([
            Constraint::Length(list_h),
            Constraint::Length(footer_h),
            Constraint::Min(0),
        ])
        .areas(area);

        StatefulWidget::render(
            List::new(rows)
                .style(Style::default().fg(Color::White))
                .highlight_symbol(">")
                .highlight_spacing(HighlightSpacing::Always)
                .highlight_style(Style::default().fg(Color::Yellow)),
            list_area,
            buf,
            &mut self.state,
        );

        if footer_h > 0 {
            paragraph
                .block(Block::default().borders(Borders::TOP))
                .render(footer_area, buf);
        }
    }
}
