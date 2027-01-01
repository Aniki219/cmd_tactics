use ratatui::style::Color;

use crate::ui::{game_ui::UiTheme, menu::{ConfirmationActions, MenuState}, select_list::SelectListItem};

pub struct ConfirmationMenu;

impl ConfirmationMenu {
    pub fn new(header: String) -> MenuState<ConfirmationActions> {
        MenuState::<ConfirmationActions>::new(
            header,
            vec![
                SelectListItem::new(
                    String::from("Accept"),
                    ConfirmationActions::Accept,
                ),
                SelectListItem::new(
                    String::from("Cancel"),
                    ConfirmationActions::Cancel,
                ),
            ],
        )
        .theme(UiTheme {
            field_color: Color::White,
            menu_color: Color::Yellow,
            ..Default::default()
        })
    }
}
    