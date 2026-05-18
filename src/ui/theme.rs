use iced::Color;
use iced::font::{self, Font};

// === Dark Theme — Neutral Precision Palette ===

pub const WINDOW_BG: Color = Color::from_rgb8(0x18, 0x18, 0x1B);
pub const SIDEBAR_BG: Color = Color::from_rgb8(0x11, 0x11, 0x13);
pub const PRIMARY_TEXT: Color = Color::from_rgb8(0xFF, 0xFF, 0xFF);
pub const SECONDARY_TEXT: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.5);
pub const MUTED_TEXT: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.3);

pub const PRIMARY_ACCENT: Color = Color::from_rgb8(0xFF, 0xFF, 0xFF);
pub const BORDER_LIGHT: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.05);
pub const BORDER_STANDARD: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.1);
pub const HOVER_OVERLAY: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.02);
pub const ACTIVE_OVERLAY: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.05);

pub const RED: Color = Color::from_rgb8(0xEF, 0x44, 0x44);
pub const RED_BG: Color = Color::from_rgba(239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0, 0.1);

pub const TRANSPARENT: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.0);

pub const RADIUS_BASE: f32 = 12.0;
pub const RADIUS_COMP: f32 = 8.0;

// === Typography ===

pub const JB_MONO: Font = Font {
    family: font::Family::Name("JetBrains Mono"),
    weight: font::Weight::Normal,
    stretch: font::Stretch::Normal,
    style: font::Style::Normal,
};

pub const JB_MONO_MEDIUM: Font = Font {
    family: font::Family::Name("JetBrains Mono"),
    weight: font::Weight::Medium,
    stretch: font::Stretch::Normal,
    style: font::Style::Normal,
};
