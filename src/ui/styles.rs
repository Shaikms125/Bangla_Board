use iced::Background;
use iced::widget::button;

use crate::ui::theme::{
    ACTIVE_OVERLAY, BORDER_LIGHT, BORDER_STANDARD, HOVER_OVERLAY, PRIMARY_ACCENT, PRIMARY_TEXT,
    RADIUS_BASE, TRANSPARENT,
};

pub fn mode_button_style(status: button::Status, selected: bool) -> button::Style {
    let background = if selected {
        ACTIVE_OVERLAY
    } else if matches!(status, button::Status::Hovered) {
        HOVER_OVERLAY
    } else {
        TRANSPARENT
    };

    let border_color = if selected {
        PRIMARY_ACCENT
    } else if matches!(status, button::Status::Hovered) {
        BORDER_STANDARD
    } else {
        BORDER_LIGHT
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: PRIMARY_TEXT,
        border: iced::Border {
            color: border_color,
            width: 1.0,
            radius: RADIUS_BASE.into(),
        },
        shadow: Default::default(),
        snap: false,
    }
}
