use iced::widget::svg;

pub static APPS_SVG: once_cell::sync::Lazy<svg::Handle> = once_cell::sync::Lazy::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/icons/apps.svg"))
});

pub static SETTINGS_SVG: once_cell::sync::Lazy<svg::Handle> = once_cell::sync::Lazy::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/icons/settings.svg"))
});

pub static EXIT_SVG: once_cell::sync::Lazy<svg::Handle> = once_cell::sync::Lazy::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/icons/exit.svg"))
});

pub static SHIELD_SVG: once_cell::sync::Lazy<svg::Handle> = once_cell::sync::Lazy::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/icons/shield.svg"))
});
