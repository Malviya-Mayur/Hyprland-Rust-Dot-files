use hyprshell_core::{ShellMessage, ShellState};
use hyprshell_theme::MattePalette;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, mouse_area};
use iced::{Alignment, Background, Border, Element, Length};

/// Zero-footprint right-edge vertical pill displaying strictly 5 smoothly animated workspace dots.
/// Supports click switching, hover + Super + scroll cycling, and slides cleanly
/// when switching to workspaces 6..=9 via Super + 6..9.
pub fn view<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let mut dots = column![].spacing(6).align_x(Alignment::Center);

    let total = state.workspaces.len();
    let visible_count = 5usize.min(total);
    let active_idx = state
        .workspaces
        .iter()
        .position(|w| w.id == state.active_workspace)
        .unwrap_or(0);
    let start = if total <= visible_count {
        0
    } else if active_idx < 3 {
        0
    } else if active_idx + 2 >= total {
        total - visible_count
    } else {
        active_idx - 2
    };

    for ws in &state.workspaces[start..start + visible_count] {
        let is_active = ws.id == state.active_workspace;
        let idx = ((ws.id - 1).clamp(0, 8)) as usize;
        let dot_height = state.anim.ws_dot_heights[idx].clamp(6.0, 14.0);
        let dot_color = if is_active {
            MattePalette::ACCENT
        } else if ws.occupied {
            MattePalette::MUTED
        } else {
            MattePalette::BORDER
        };

        let dot = container("")
            .width(Length::Fixed(6.0))
            .height(Length::Fixed(dot_height))
            .style(move |_| container::Style {
                background: Some(Background::Color(dot_color)),
                border: Border {
                    radius: 9999.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });

        let btn = button(dot)
            .padding([2, 3])
            .style(|_, _| button::Style {
                background: None,
                ..Default::default()
            })
            .on_press(ShellMessage::SwitchWorkspace(ws.id));

        dots = dots.push(btn);
    }

    let pill = container(dots)
        .padding([8, 4])
        .style(move |_| container::Style {
            background: Some(Background::Color(iced::Color {
                a: 0.90,
                ..MattePalette::SURFACE
            })),
            border: Border {
                color: if state.workspace_hovered {
                    MattePalette::ACCENT
                } else {
                    MattePalette::BORDER
                },
                width: 1.0,
                radius: 9999.0.into(),
            },
            ..Default::default()
        });

    let interactive = mouse_area(pill)
        .on_enter(ShellMessage::WorkspaceHovered(true))
        .on_exit(ShellMessage::WorkspaceHovered(false));

    container(interactive)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Right)
        .align_y(Vertical::Center)
        .padding(iced::padding::right(8))
        .into()
}
