use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use crate::app::TypingMode;
use crate::ui::Message;
use crate::ui::styles::mode_button_style;
use crate::ui::theme::*;

pub fn view(current_mode: TypingMode) -> Element<'static, Message> {
    container(
        column![
            column![
                text("SELECT TYPING MODE")
                    .size(20)
                    .font(JB_MONO)
                    .color(PRIMARY_TEXT),
                Space::new().height(Length::Fixed(4.0)),
                text("Use unicode or bijoy classic to type in Bangla.")
                    .size(12)
                    .font(JB_MONO)
                    .color(SECONDARY_TEXT),
            ],
            Space::new().height(Length::Fixed(24.0)),
            column![
                mode_card(
                    TypingMode::English,
                    current_mode,
                    "E",
                    "English",
                    "CTRL ALT E",
                ),
                mode_card(
                    TypingMode::Unicode,
                    current_mode,
                    "U",
                    "Unicode",
                    "CTRL ALT V",
                ),
                mode_card(
                    TypingMode::Classic,
                    current_mode,
                    "B",
                    "Bijoy Classic",
                    "CTRL ALT B",
                ),
            ]
            .spacing(8)
            .width(Length::Fill),
            Space::new().height(Length::Fixed(24.0)),
            info_notice(
                "Notice",
                "Bijoy Classic requires ANSI compatible fonts installed on your system.",
            ),
        ]
        .spacing(0)
        .width(Length::Fill),
    )
    .padding(24)
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_: &iced::Theme| iced::widget::container::Style {
        background: Some(Background::Color(WINDOW_BG)),
        ..Default::default()
    })
    .into()
}

fn mode_card(
    mode: TypingMode,
    current: TypingMode,
    icon_letter: &'static str,
    label: &'static str,
    shortcut: &'static str,
) -> Element<'static, Message> {
    let selected = mode == current;

    button(
        row![
            row![
                mode_icon(icon_letter, selected),
                Space::new().width(Length::Fixed(12.0)),
                text(label)
                    .size(14)
                    .font(JB_MONO_MEDIUM)
                    .color(PRIMARY_TEXT),
            ]
            .spacing(0)
            .align_y(Alignment::Center)
            .width(Length::Fill),
            row![
                shortcut_chip(shortcut, selected),
                Space::new().width(Length::Fixed(12.0)),
                if selected {
                    active_indicator()
                } else {
                    Space::new().width(Length::Fixed(18.0)).into()
                },
            ]
            .spacing(0)
            .align_y(Alignment::Center),
        ]
        .align_y(Alignment::Center),
    )
    .padding(iced::Padding::from([14.0_f32, 16.0]))
    .height(Length::Fixed(52.0))
    .width(Length::Fill)
    .style(move |_, status| mode_button_style(status, selected))
    .on_press(Message::SetMode(mode))
    .into()
}

fn mode_icon(letter: &'static str, selected: bool) -> Element<'static, Message> {
    container(
        text(letter)
            .size(12)
            .font(JB_MONO_MEDIUM)
            .color(if selected {
                PRIMARY_ACCENT
            } else {
                SECONDARY_TEXT
            }),
    )
    .width(Length::Fixed(24.0))
    .height(Length::Fixed(24.0))
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .style(move |_| iced::widget::container::Style {
        background: Some(Background::Color(if selected {
            ACTIVE_OVERLAY
        } else {
            TRANSPARENT
        })),
        border: Border {
            color: BORDER_LIGHT,
            width: 1.0,
            radius: RADIUS_COMP.into(),
        },
        ..Default::default()
    })
    .into()
}

fn shortcut_chip(label: &'static str, active: bool) -> Element<'static, Message> {
    let bg = if active { TRANSPARENT } else { ACTIVE_OVERLAY };

    container(text(label).size(11).font(JB_MONO_MEDIUM).color(MUTED_TEXT))
        .padding([6, 10])
        .height(Length::Fixed(26.0))
        .style(move |_| iced::widget::container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: BORDER_LIGHT,
                width: 1.0,
                radius: RADIUS_COMP.into(),
            },
            ..Default::default()
        })
        .into()
}

fn active_indicator() -> Element<'static, Message> {
    container(
        container(
            Space::new()
                .width(Length::Fixed(10.0))
                .height(Length::Fixed(10.0)),
        )
        .width(Length::Fixed(10.0))
        .height(Length::Fixed(10.0))
        .style(|_: &iced::Theme| iced::widget::container::Style {
            text_color: None,
            background: Some(Background::Color(PRIMARY_ACCENT)),
            border: Border {
                color: PRIMARY_ACCENT,
                width: 0.0,
                radius: 5.0_f32.into(),
            },
            shadow: Default::default(),
            snap: false,
        }),
    )
    .width(Length::Fixed(18.0))
    .height(Length::Fixed(18.0))
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .style(|_: &iced::Theme| iced::widget::container::Style {
        text_color: None,
        background: Some(Background::Color(iced::Color::from_rgba(
            PRIMARY_ACCENT.r,
            PRIMARY_ACCENT.g,
            PRIMARY_ACCENT.b,
            0.1,
        ))),
        border: Border {
            color: iced::Color::from_rgba(
                PRIMARY_ACCENT.r,
                PRIMARY_ACCENT.g,
                PRIMARY_ACCENT.b,
                0.0,
            ),
            width: 0.0,
            radius: 9.0_f32.into(),
        },
        shadow: Default::default(),
        snap: false,
    })
    .into()
}

fn info_notice(title: &'static str, body: &'static str) -> Element<'static, Message> {
    container(
        row![
            container(text("i").size(20).font(JB_MONO).color(PRIMARY_TEXT),)
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center),
            Space::new().width(Length::Fixed(12.0)),
            column![
                text(title)
                    .size(13)
                    .font(JB_MONO_MEDIUM)
                    .color(PRIMARY_TEXT),
                Space::new().height(Length::Fixed(2.0)),
                text(body)
                    .size(12)
                    .font(JB_MONO_MEDIUM)
                    .color(SECONDARY_TEXT),
            ],
        ]
        .align_y(Alignment::Start),
    )
    .padding(16)
    .width(Length::Fill)
    .style(|_: &iced::Theme| iced::widget::container::Style {
        background: Some(Background::Color(ACTIVE_OVERLAY)),
        border: Border {
            color: BORDER_LIGHT,
            width: 1.0,
            radius: RADIUS_BASE.into(),
        },
        ..Default::default()
    })
    .into()
}
