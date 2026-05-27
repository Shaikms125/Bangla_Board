use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length, Padding};

use crate::ui::Message;
use crate::ui::styles::mode_button_style;
use crate::ui::theme::*;

pub fn view(startup_enabled: bool, unicode_ref_after: bool) -> Element<'static, Message> {
    container(
        column![
            section_title("System Preferences"),
            Space::new().height(Length::Fixed(12.0)),
            setting_row("Run at startup", startup_enabled, Message::ToggleStartup),
            Space::new().height(Length::Fixed(24.0)),
            section_title("Unicode Preferences"),
            Space::new().height(Length::Fixed(12.0)),
            setting_row("Type Ref after consonant (like Classic)", unicode_ref_after, Message::ToggleUnicodeRef),
            Space::new().height(Length::Fixed(24.0)),
            section_title("About"),
            Space::new().height(Length::Fixed(12.0)),
            about_panel(),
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

fn section_title(label: &'static str) -> Element<'static, Message> {
    text(label.to_uppercase())
        .size(12)
        .font(JB_MONO_MEDIUM)
        .color(SECONDARY_TEXT)
        .into()
}

fn setting_row<F>(label: &'static str, enabled: bool, toggle_msg: F) -> Element<'static, Message>
where
    F: Fn(bool) -> Message + 'static,
{
    button(
        row![
            text(label)
                .size(13)
                .font(JB_MONO_MEDIUM)
                .color(PRIMARY_TEXT)
                .align_y(iced::alignment::Vertical::Center)
                .width(Length::Fill)
                .height(Length::Fill),
            toggle_switch_visual(enabled),
        ]
        .align_y(Alignment::Center)
        .height(Length::Fill),
    )
    .padding([0, 20])
    .height(Length::Fixed(48.0))
    .width(Length::Fill)
    .style(|_, status| mode_button_style(status, false))
    .on_press(toggle_msg(!enabled))
    .into()
}

fn toggle_switch_visual(enabled: bool) -> Element<'static, Message> {
    let thumb = container(
        Space::new()
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0)),
    )
    .width(Length::Fixed(14.0))
    .height(Length::Fixed(14.0))
    .style(|_: &iced::Theme| iced::widget::container::Style {
        text_color: None,
        background: Some(Background::Color(WINDOW_BG)),
        border: Border {
            color: WINDOW_BG,
            width: 0.0,
            radius: 7.0_f32.into(),
        },
        shadow: Default::default(),
        snap: false,
    });

    let track_bg = if enabled {
        PRIMARY_ACCENT
    } else {
        BORDER_LIGHT
    };
    let padding = if enabled {
        Padding {
            top: 3.0,
            right: 3.0,
            bottom: 3.0,
            left: 17.0,
        }
    } else {
        Padding {
            top: 3.0,
            right: 17.0,
            bottom: 3.0,
            left: 3.0,
        }
    };

    container(
        container(thumb)
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(20.0))
            .padding(padding)
            .style(move |_: &iced::Theme| iced::widget::container::Style {
                text_color: None,
                background: Some(Background::Color(track_bg)),
                border: Border {
                    color: track_bg,
                    width: 0.0,
                    radius: 10.0_f32.into(),
                },
                shadow: Default::default(),
                snap: false,
            }),
    )
    .width(Length::Fixed(34.0))
    .height(Length::Fixed(20.0))
    .into()
}

fn about_panel() -> Element<'static, Message> {
    container(
        row![
            row![
                container(text(">_").size(12).font(JB_MONO_MEDIUM).color(WINDOW_BG),)
                    .width(Length::Fixed(40.0))
                    .height(Length::Fixed(40.0))
                    .align_x(iced::alignment::Horizontal::Center)
                    .align_y(iced::alignment::Vertical::Center)
                    .style(|_: &iced::Theme| iced::widget::container::Style {
                        background: Some(Background::Color(PRIMARY_ACCENT)),
                        border: Border {
                            color: PRIMARY_ACCENT,
                            width: 0.0,
                            radius: RADIUS_COMP.into(),
                        },
                        ..Default::default()
                    }),
                Space::new().width(Length::Fixed(12.0)),
                column![
                    text("Bangla Utility")
                        .size(14)
                        .font(JB_MONO_MEDIUM)
                        .color(PRIMARY_TEXT),
                    Space::new().height(Length::Fixed(2.0)),
                    text("v1.0.4 (Build 42)")
                        .size(11)
                        .font(JB_MONO)
                        .color(MUTED_TEXT),
                ],
            ]
            .spacing(0)
            .align_y(Alignment::Center)
            .width(Length::Fill),
            button(
                text("Check for Updates")
                    .size(12)
                    .font(JB_MONO_MEDIUM)
                    .color(PRIMARY_TEXT),
            )
            .padding([8, 12])
            .height(Length::Fixed(32.0))
            .style(|_, status| about_button_style(status)),
        ]
        .align_y(Alignment::Center),
    )
    .padding(16)
    .height(Length::Fixed(64.0))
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

fn about_button_style(status: iced::widget::button::Status) -> iced::widget::button::Style {
    let background = if matches!(status, iced::widget::button::Status::Hovered) {
        ACTIVE_OVERLAY
    } else {
        TRANSPARENT
    };

    iced::widget::button::Style {
        background: Some(Background::Color(background)),
        text_color: PRIMARY_TEXT,
        border: Border {
            color: BORDER_LIGHT,
            width: 1.0,
            radius: RADIUS_COMP.into(),
        },
        shadow: Default::default(),
        snap: false,
    }
}
