use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Alignment, Length};

use crate::ui::theme::*;
use crate::ui::Message;
use crate::ui::styles::mode_button_style;

pub fn view(blacklist: &[String]) -> iced::Element<'_, Message> {
    let mut entries = column![].spacing(8);

    if blacklist.is_empty() {
        entries = entries.push(
            text("No applications blacklisted. BanglaType will hook in all apps.")
                .size(14)
                .color(SECONDARY_TEXT)
        );
    } else {
        for (i, exe) in blacklist.iter().enumerate() {
            let entry_row = row![
                text(exe).size(14).font(JB_MONO).color(PRIMARY_TEXT),
                Space::new().width(Length::Fill),
                button(text("Remove").size(12).color(RED))
                    .style(move |_, status| {
                        let is_hovered = matches!(status, iced::widget::button::Status::Hovered);
                        iced::widget::button::Style {
                            background: if is_hovered { Some(iced::Background::Color(RED_BG)) } else { Some(iced::Background::Color(TRANSPARENT)) },
                            text_color: RED,
                            border: iced::Border {
                                color: if is_hovered { RED } else { BORDER_STANDARD },
                                width: 1.0,
                                radius: RADIUS_BASE.into(),
                            },
                            shadow: Default::default(),
                            snap: false,
                        }
                    })
                    .padding([4, 8])
                    .on_press(Message::RemoveBlacklistEntry(i))
            ]
            .align_y(Alignment::Center)
            .padding(12);

            let entry_container = container(entry_row)
                .style(|_: &iced::Theme| container::Style {
                    background: Some(iced::Background::Color(SIDEBAR_BG)),
                    border: iced::Border {
                        color: BORDER_STANDARD,
                        width: 1.0,
                        radius: RADIUS_BASE.into(),
                    },
                    ..Default::default()
                });

            entries = entries.push(entry_container);
        }
    }

    let add_btn = button(
        text("Add Executable")
            .size(14)
            .font(JB_MONO_MEDIUM)
            .color(PRIMARY_TEXT)
    )
    .style(|_, status| mode_button_style(status, false))
    .padding([8, 16])
    .on_press(Message::AddBlacklistEntry);

    let content = column![
        text("Blacklist")
            .size(20)
            .font(JB_MONO_MEDIUM)
            .color(PRIMARY_TEXT),
        Space::new().height(Length::Fixed(8.0)),
        text("When these applications are in the foreground, BanglaType will completely unhook itself to avoid anti-cheat interference.")
            .size(13)
            .color(SECONDARY_TEXT),
        Space::new().height(Length::Fixed(16.0)),
        scrollable(entries).height(Length::Fill),
        Space::new().height(Length::Fixed(16.0)),
        add_btn,
    ]
    .spacing(8)
    .padding(24);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
