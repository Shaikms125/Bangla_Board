use iced::widget::{Space, button, column, container, mouse_area, row, svg, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, window};

use crate::ui::icons::{APPS_SVG, EXIT_SVG, SETTINGS_SVG, SHIELD_SVG};
use crate::ui::theme::*;
use crate::ui::{Message, Page};

pub fn vertical_divider() -> Element<'static, Message> {
    container(Space::new().width(Length::Fixed(1.0)).height(Length::Fill))
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(|_: &iced::Theme| iced::widget::container::Style {
            background: Some(Background::Color(BORDER_LIGHT)),
            ..Default::default()
        })
        .into()
}

pub fn side_nav(active: Page, id: window::Id) -> Element<'static, Message> {
    container(
        column![
            mouse_area(
                container(
                    text("BanglaType")
                        .size(15)
                        .font(JB_MONO_MEDIUM)
                        .color(PRIMARY_TEXT),
                )
                .padding(Padding {
                    top: 16.0,
                    right: 16.0,
                    bottom: 32.0,
                    left: 16.0,
                })
                .width(Length::Fill)
            )
            .on_press(Message::DragWindow(id)),
            container(
                column![
                    nav_item(Page::Main, active, "Typing Modes", &APPS_SVG),
                    nav_item(Page::Blacklist, active, "Blacklist", &SHIELD_SVG),
                    nav_item(Page::Settings, active, "Settings", &SETTINGS_SVG),
                ]
                .spacing(4)
                .width(Length::Fill)
            )
            .padding(Padding {
                top: 0.0,
                right: 12.0,
                bottom: 0.0,
                left: 12.0,
            })
            .width(Length::Fill),
            Space::new().height(Length::Fill),
            container(exit_button())
                .padding(Padding {
                    top: 0.0,
                    right: 12.0,
                    bottom: 0.0,
                    left: 12.0,
                })
                .width(Length::Fill),
        ]
        .spacing(0),
    )
    .padding(Padding {
        top: 0.0,
        right: 0.0,
        bottom: 24.0,
        left: 0.0,
    })
    .width(Length::Fixed(180.0))
    .height(Length::Fill)
    .style(|_: &iced::Theme| iced::widget::container::Style {
        background: Some(Background::Color(SIDEBAR_BG)),
        ..Default::default()
    })
    .into()
}

fn nav_item(
    page: Page,
    active: Page,
    label: &'static str,
    icon: &'static svg::Handle,
) -> Element<'static, Message> {
    let selected = page == active;
    let icon_color = if selected {
        PRIMARY_TEXT
    } else {
        SECONDARY_TEXT
    };

    button(
        row![
            if selected {
                active_nav_indicator()
            } else {
                Space::new().width(Length::Fixed(2.0)).into()
            },
            Space::new().width(Length::Fixed(14.0)),
            svg(icon.clone())
                .width(Length::Fixed(16.0))
                .height(Length::Fixed(16.0))
                .style(move |_theme, _status| svg::Style {
                    color: Some(icon_color),
                }),
            Space::new().width(Length::Fixed(10.0)),
            text(label)
                .size(13)
                .font(if selected { JB_MONO_MEDIUM } else { JB_MONO }),
            Space::new().width(Length::Fill),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .padding(0)
    .height(Length::Fixed(36.0))
    .width(Length::Fill)
    .style(move |_, status| nav_button_style(status, selected))
    .on_press(Message::Navigate(page))
    .into()
}

fn active_nav_indicator() -> Element<'static, Message> {
    container(
        Space::new()
            .width(Length::Fixed(2.0))
            .height(Length::Fixed(16.0)),
    )
    .width(Length::Fixed(2.0))
    .height(Length::Fixed(16.0))
    .style(|_: &iced::Theme| iced::widget::container::Style {
        background: Some(Background::Color(PRIMARY_TEXT)),
        border: Border {
            color: PRIMARY_TEXT,
            width: 0.0,
            radius: 1.0_f32.into(),
        },
        ..Default::default()
    })
    .into()
}

fn nav_button_style(
    status: iced::widget::button::Status,
    selected: bool,
) -> iced::widget::button::Style {
    let is_hovered = matches!(status, iced::widget::button::Status::Hovered);

    let background = if selected {
        Color::from_rgba(1.0, 1.0, 1.0, 0.05)
    } else if is_hovered {
        Color::from_rgba(1.0, 1.0, 1.0, 0.02)
    } else {
        TRANSPARENT
    };

    let text_color = if selected {
        PRIMARY_TEXT
    } else if is_hovered {
        Color::from_rgba(1.0, 1.0, 1.0, 0.8)
    } else {
        Color::from_rgba(1.0, 1.0, 1.0, 0.5)
    };

    iced::widget::button::Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border {
            color: TRANSPARENT,
            width: 0.0,
            radius: 6.0_f32.into(),
        },
        shadow: Default::default(),
        snap: false,
    }
}

pub fn title_bar(id: window::Id) -> Element<'static, Message> {
    mouse_area(
        container(
            row![
                Space::new().width(Length::Fill),
                button(
                    text("-")
                        .size(14)
                        .font(JB_MONO_MEDIUM)
                        .color(SECONDARY_TEXT)
                        .align_y(iced::alignment::Vertical::Center),
                )
                .padding([0, 14])
                .height(Length::Fixed(36.0))
                .style(|_, status| title_button_style(status))
                .on_press(Message::MinimizeWindow(id)),
                button(
                    text("\u{00D7}")
                        .size(16)
                        .font(JB_MONO_MEDIUM)
                        .color(SECONDARY_TEXT)
                        .align_y(iced::alignment::Vertical::Center),
                )
                .padding([0, 14])
                .height(Length::Fixed(36.0))
                .style(|_, status| close_button_style(status))
                .on_press(Message::CloseWindow(id)),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(36.0))
        .style(|_: &iced::Theme| iced::widget::container::Style {
            text_color: None,
            background: Some(Background::Color(WINDOW_BG)),
            border: Border {
                color: TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        }),
    )
    .on_press(Message::DragWindow(id))
    .into()
}

fn close_button_style(status: iced::widget::button::Status) -> iced::widget::button::Style {
    let hovered = matches!(status, iced::widget::button::Status::Hovered);
    let background = if hovered {
        Some(Background::Color(RED))
    } else {
        None
    };
    let text_color = if hovered {
        PRIMARY_TEXT
    } else {
        SECONDARY_TEXT
    };
    iced::widget::button::Style {
        background,
        text_color,
        border: Border::default(),
        shadow: Default::default(),
        snap: false,
    }
}

fn title_button_style(status: iced::widget::button::Status) -> iced::widget::button::Style {
    let background = if matches!(status, iced::widget::button::Status::Hovered) {
        Some(Background::Color(ACTIVE_OVERLAY))
    } else {
        None
    };
    let text_color = if matches!(status, iced::widget::button::Status::Hovered) {
        PRIMARY_TEXT
    } else {
        SECONDARY_TEXT
    };
    iced::widget::button::Style {
        background,
        text_color,
        border: Border::default(),
        shadow: Default::default(),
        snap: false,
    }
}

fn exit_button() -> Element<'static, Message> {
    button(
        row![
            Space::new().width(Length::Fixed(16.0)),
            svg(EXIT_SVG.clone())
                .width(Length::Fixed(16.0))
                .height(Length::Fixed(16.0))
                .style(|_theme, _status| svg::Style { color: Some(RED) }),
            Space::new().width(Length::Fixed(10.0)),
            text("Exit").size(13).font(JB_MONO_MEDIUM),
            Space::new().width(Length::Fill),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .padding(0)
    .height(Length::Fixed(36.0))
    .width(Length::Fill)
    .style(|_, status| exit_button_style(status))
    .on_press(Message::Exit)
    .into()
}

fn exit_button_style(status: iced::widget::button::Status) -> iced::widget::button::Style {
    let hovered = matches!(status, iced::widget::button::Status::Hovered);

    let background = if hovered { RED_BG } else { TRANSPARENT };

    let text_color = RED;

    iced::widget::button::Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border {
            color: TRANSPARENT,
            width: 0.0,
            radius: 6.0_f32.into(),
        },
        shadow: Default::default(),
        snap: false,
    }
}
