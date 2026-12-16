use iced::widget::{button, container, progress_bar, scrollable, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

/// Matte Dark palette matching the HyprShell visual specification.
pub struct MattePalette;

impl MattePalette {
    pub const BASE: Color = Color::from_rgb(0.102, 0.106, 0.118); // #1A1B1E
    pub const SURFACE: Color = Color::from_rgb(0.137, 0.141, 0.157); // #232428
    pub const RAISED: Color = Color::from_rgb(0.173, 0.176, 0.196); // #2C2D32
    pub const TEXT: Color = Color::from_rgb(0.902, 0.902, 0.914); // #E6E6E9
    pub const MUTED: Color = Color::from_rgb(0.545, 0.553, 0.580); // #8B8D94
    pub const ACCENT: Color = Color::from_rgb(0.561, 0.659, 0.584); // #8FA895
    pub const ON_ACCENT: Color = Color::from_rgb(0.078, 0.094, 0.082); // #141815
    pub const BORDER: Color = Color::from_rgb(0.204, 0.212, 0.239); // #34363D

    pub const SUCCESS: Color = Color::from_rgb(0.180, 0.435, 0.306); // #2E6F4E
    pub const WARNING: Color = Color::from_rgb(0.549, 0.384, 0.122); // #8C621F
    pub const ERROR: Color = Color::from_rgb(0.620, 0.231, 0.231); // #9E3B3B

    pub const SCRIM: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.32);
    pub const TRANSPARENT: Color = Color::TRANSPARENT;
}

/// Root Wayland surface style — strictly TRANSPARENT so iced never paints an opaque white backdrop.
pub fn transparent_window_style(_theme: &Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: MattePalette::TEXT,
    }
}

pub fn matte_surface_style(_theme: &Theme, radius: f32, accent_border: bool) -> container::Style {
    container::Style {
        background: Some(Background::Color(MattePalette::SURFACE)),
        text_color: Some(MattePalette::TEXT),
        border: Border {
            color: if accent_border {
                MattePalette::ACCENT
            } else {
                MattePalette::BORDER
            },
            width: if accent_border { 1.5 } else { 1.0 },
            radius: radius.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.52),
            offset: Vector::new(0.0, 10.0),
            blur_radius: 22.0,
        },
        ..Default::default()
    }
}

pub fn matte_card_style(_theme: &Theme, radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(MattePalette::BASE)),
        text_color: Some(MattePalette::TEXT),
        border: Border {
            color: MattePalette::BORDER,
            width: 1.0,
            radius: radius.into(),
        },
        ..Default::default()
    }
}

pub fn hub_circle_style(_theme: &Theme, morphed: bool) -> container::Style {
    container::Style {
        background: Some(Background::Color(MattePalette::SURFACE)),
        text_color: Some(MattePalette::TEXT),
        border: Border {
            color: MattePalette::ACCENT,
            width: if morphed { 1.5 } else { 1.0 },
            radius: 9999.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.54),
            offset: Vector::new(0.0, 12.0),
            blur_radius: 26.0,
        },
        ..Default::default()
    }
}

pub fn pill_button_style(active: bool, focused: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let bg = if active {
            MattePalette::ACCENT
        } else if focused || hovered {
            MattePalette::RAISED
        } else {
            MattePalette::BASE
        };

        let text_color = if active {
            MattePalette::ON_ACCENT
        } else {
            MattePalette::TEXT
        };

        let border_color = if active || focused || hovered {
            MattePalette::ACCENT
        } else {
            MattePalette::BORDER
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 9999.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn tile_button_style(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if selected {
                MattePalette::RAISED
            } else if hovered {
                Color::from_rgba(0.173, 0.176, 0.196, 0.85)
            } else {
                MattePalette::BASE
            })),
            text_color: MattePalette::TEXT,
            border: Border {
                color: if selected || hovered {
                    MattePalette::ACCENT
                } else {
                    MattePalette::BORDER
                },
                width: 1.0,
                radius: 12.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn launcher_row_style(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: (selected || hovered).then_some(Background::Color(MattePalette::RAISED)),
            text_color: MattePalette::TEXT,
            border: Border {
                color: if selected {
                    MattePalette::ACCENT
                } else {
                    Color::TRANSPARENT
                },
                radius: 8.0.into(),
                width: 1.0,
            },
            ..Default::default()
        }
    }
}

pub fn matte_progress_style(_theme: &Theme) -> progress_bar::Style {
    progress_bar::Style {
        background: Background::Color(MattePalette::RAISED),
        bar: Background::Color(MattePalette::ACCENT),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 9999.0.into(),
        },
    }
}

pub fn matte_input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    text_input::Style {
        background: Background::Color(MattePalette::BASE),
        border: Border {
            color: if focused {
                MattePalette::ACCENT
            } else {
                MattePalette::BORDER
            },
            width: 1.0,
            radius: 9999.0.into(),
        },
        icon: MattePalette::MUTED,
        placeholder: MattePalette::MUTED,
        value: MattePalette::TEXT,
        selection: Color::from_rgba(0.561, 0.659, 0.584, 0.35),
    }
}

pub fn matte_scrollable_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let mut style = scrollable::default(theme, status);
    style.vertical_rail.background = None;
    style.vertical_rail.scroller.background = Background::Color(MattePalette::BORDER);
    style.vertical_rail.scroller.border.radius = 9999.0.into();
    style
}
