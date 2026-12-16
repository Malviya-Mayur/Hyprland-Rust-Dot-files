mod smooth_scroll;

use chrono::{Datelike, Local, NaiveDate};
use hyprshell_core::{
    HubTab, IslandMode, LauncherKind, MediaCommand, PlaybackState, PowerAction, ShellMessage,
    ShellState,
};
use hyprshell_theme::{
    MattePalette, launcher_row_style, matte_card_style, matte_input_style, matte_progress_style,
    matte_scrollable_style, matte_surface_style, pill_button_style, tile_button_style,
};
use iced::alignment::{Horizontal, Vertical};
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry, Path};
use iced::widget::{
    Space, button, column, container, progress_bar, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Length, Point, Rectangle, Renderer, Size, Theme};

/// Stable widget ID focused automatically via `operation::focus` when Super opens the launcher.
pub const SEARCH_INPUT_ID: &str = "hyprshell_search_input";

const RESULTS_ID: &str = "hyprshell_launcher_results";
const RESULT_HEIGHT: f32 = 48.0;
const ROWS_PER_PAGE: usize = 5;

pub fn scroll_to_offset<Message>(offset: f32) -> iced::Task<Message> {
    use iced::widget::operation::{scroll_to, AbsoluteOffset};
    scroll_to(RESULTS_ID, AbsoluteOffset { x: 0.0, y: offset })
}

pub fn scroll_limit(item_count: usize) -> f32 {
    (item_count as f32 * RESULT_HEIGHT - RESULT_HEIGHT * ROWS_PER_PAGE as f32).max(0.0)
}

pub fn selection_scroll_target(idx: usize, offset: f32) -> f32 {
    let top = idx as f32 * RESULT_HEIGHT;
    let bottom = top + RESULT_HEIGHT;
    offset
        .min(top)
        .max(bottom - RESULT_HEIGHT * ROWS_PER_PAGE as f32)
}

pub fn view<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    view_mode(state, state.island_mode)
}

pub fn view_mode<'a>(state: &'a ShellState, mode: IslandMode) -> Element<'a, ShellMessage> {
    let island: Element<'a, ShellMessage> = match mode {
        IslandMode::Idle => view_idle(state),
        IslandMode::Hub => view_hub(state),
        IslandMode::Search => view_search(state),
    };

    container(island)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Bottom)
        .padding(iced::padding::bottom(14))
        .into()
}

fn view_idle<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let content: Element<'a, ShellMessage> = if state.any_media_playing() {
        Canvas::new(WaveformCanvas {
            phase: state.anim.wave_phase,
        })
        .width(36)
        .height(18)
        .into()
    } else {
        text(Local::now().format("%H:%M").to_string())
            .font(iced::Font::MONOSPACE)
            .size(16)
            .into()
    };
    let clock = button(
        container(content)
            .width(104)
            .height(34)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .padding(0)
    .style(pill_button_style(false, false))
    .on_press(ShellMessage::ToggleHub);
    container(clock)
        .style(|t| matte_surface_style(t, 24.0, false))
        .into()
}

fn view_hub<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let tabs = row![
        tab_btn("Calendar", HubTab::Calendar, state.hub_tab),
        tab_btn("Media", HubTab::Media, state.hub_tab),
        tab_btn("Monitor", HubTab::Monitor, state.hub_tab),
        tab_btn("Power", HubTab::Power, state.hub_tab),
    ]
    .spacing(6);

    let actions = row![
        button(text("×").size(13))
            .padding([4, 9])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SetIslandMode(IslandMode::Idle)),
    ]
    .spacing(6);

    let header = row![tabs, Space::new().width(Length::Fill), actions].align_y(Alignment::Center);

    let body: Element<'a, ShellMessage> = match state.hub_tab {
        HubTab::Calendar => render_calendar(state),
        HubTab::Media => render_media(state),
        HubTab::Monitor => render_monitor(state),
        HubTab::Power => render_power(),
    };

    let w = 472.0;

    container(column![header, body].spacing(12))
        .width(Length::Fixed(w))
        .padding(14)
        .style(|t| matte_surface_style(t, 20.0, true))
        .into()
}

fn tab_btn<'a>(label: &'a str, tab: HubTab, current: HubTab) -> Element<'a, ShellMessage> {
    button(text(label).size(12))
        .padding([5, 11])
        .style(pill_button_style(tab == current, false))
        .on_press(ShellMessage::SetHubTab(tab))
        .into()
}

fn render_calendar<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let now = Local::now();
    let month_name = NaiveDate::from_ymd_opt(state.cal_year, state.cal_month, 1)
        .map(|d| d.format("%B %Y").to_string())
        .unwrap_or_else(|| format!("{}-{}", state.cal_year, state.cal_month));

    let top = row![
        column![
            text(now.format("%H:%M").to_string())
                .size(20)
                .color(MattePalette::TEXT),
            text(now.format("%A, %b %d, %Y").to_string())
                .size(12)
                .color(MattePalette::ACCENT),
        ]
        .spacing(2),
        Space::new().width(Length::Fill),
        row![
            button(text("‹").size(13))
                .padding([4, 9])
                .style(pill_button_style(false, false))
                .on_press(ShellMessage::CalendarPrevMonth),
            text(month_name).size(12).color(MattePalette::TEXT),
            button(text("›").size(13))
                .padding([4, 9])
                .style(pill_button_style(false, false))
                .on_press(ShellMessage::CalendarNextMonth),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .align_y(Alignment::Center);

    let first = NaiveDate::from_ymd_opt(state.cal_year, state.cal_month, 1)
        .unwrap_or_else(|| now.date_naive());
    let next_month = if state.cal_month == 12 {
        NaiveDate::from_ymd_opt(state.cal_year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(state.cal_year, state.cal_month + 1, 1)
    }
    .unwrap_or(first);
    let days_in_month = (next_month - first).num_days().max(28) as u32;
    let offset = first.weekday().num_days_from_sunday() as usize;

    let mut grid = column![].spacing(4);
    let mut weekday_row = row![].spacing(4);
    for day in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
        weekday_row = weekday_row.push(
            container(text(day).size(11).color(MattePalette::MUTED))
                .width(Length::Fill)
                .height(Length::Fixed(20.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        );
    }
    grid = grid.push(weekday_row);

    let mut week = row![].spacing(4);
    let mut col_idx = 0usize;
    for _ in 0..offset {
        week = week.push(Space::new().width(Length::Fill));
        col_idx += 1;
    }

    for day in 1..=days_in_month {
        let is_today = state.cal_year == now.year()
            && state.cal_month == now.month()
            && day == now.day();
        // Fixed 28px height preserved with align_x/align_y (no center_y(Length::Fill) stretch!)
        let cell = container(
            text(format!("{day}"))
                .size(12)
                .color(if is_today {
                    MattePalette::ON_ACCENT
                } else {
                    MattePalette::TEXT
                }),
        )
        .width(Length::Fill)
        .height(Length::Fixed(28.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(move |_| container::Style {
            background: if is_today {
                Some(iced::Background::Color(MattePalette::ACCENT))
            } else {
                None
            },
            border: iced::Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });
        week = week.push(cell);
        col_idx += 1;
        if col_idx == 7 {
            grid = grid.push(week);
            week = row![].spacing(4);
            col_idx = 0;
        }
    }
    if col_idx > 0 {
        while col_idx < 7 {
            week = week.push(Space::new().width(Length::Fill));
            col_idx += 1;
        }
        grid = grid.push(week);
    }

    column![top, grid].spacing(10).into()
}

fn render_media<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let Some(player) = state.active_media_player() else {
        return container(
            text("No active browser or media player detected on MPRIS")
                .size(12)
                .color(MattePalette::MUTED),
        )
        .padding([16, 8])
        .into();
    };

    let playing = player.status == PlaybackState::Playing;
    let progress = if player.duration_secs > 0 {
        (player.position_secs as f32 / player.duration_secs as f32).clamp(0.0, 1.0)
    } else if playing {
        0.55
    } else {
        0.25
    };

    let mut player_switcher = row![].spacing(6);
    if state.media_players.len() > 1 {
        for (idx, p) in state.media_players.iter().enumerate() {
            player_switcher = player_switcher.push(
                button(text(p.source_label.clone()).size(11))
                    .padding([3, 9])
                    .style(pill_button_style(idx == state.active_player_idx, false))
                    .on_press(ShellMessage::SelectMediaPlayer(idx)),
            );
        }
    }

    let info_row = row![
        column![
            text(player.title.clone()).size(14).color(MattePalette::TEXT),
            text(format!("{} · {}", player.artist, player.source_label))
                .size(12)
                .color(MattePalette::MUTED),
        ]
        .spacing(2),
        Space::new().width(Length::Fill),
        text(if playing { "Playing" } else { "Paused" })
            .size(12)
            .color(MattePalette::ACCENT),
    ]
    .align_y(Alignment::Center);

    let controls = row![
        text(format_mmss(player.position_secs))
            .size(11)
            .color(MattePalette::MUTED),
        Space::new().width(Length::Fill),
        button(text("⏮").size(13))
            .padding([6, 10])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::MediaControl(MediaCommand::Previous)),
        button(text(if playing { "⏸" } else { "▶" }).size(14))
            .padding([7, 13])
            .style(pill_button_style(true, false))
            .on_press(ShellMessage::MediaControl(MediaCommand::PlayPause)),
        button(text("⏭").size(13))
            .padding([6, 10])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::MediaControl(MediaCommand::Next)),
        Space::new().width(Length::Fill),
        text(format_mmss(player.duration_secs))
            .size(11)
            .color(MattePalette::MUTED),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut content = column![].spacing(10);
    if state.media_players.len() > 1 {
        content = content.push(player_switcher);
    }
    content = content
        .push(info_row)
        .push(
            progress_bar(0.0..=1.0, progress)
                .girth(Length::Fixed(5.0))
                .style(matte_progress_style),
        )
        .push(controls);

    content.into()
}

fn render_monitor<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let m = &state.metrics;
    let ram_pct = (m.ram_used_gb / m.ram_total_gb).clamp(0.0, 1.0);
    let disk_pct = (m.disk_used_gb as f32 / m.disk_total_gb.max(1) as f32).clamp(0.0, 1.0);

    let cpu_card = container(
        column![
            row![
                text("CPU").size(12).color(MattePalette::MUTED),
                Space::new().width(Length::Fill),
                text(format!("{}%", m.cpu_percent))
                    .size(12)
                    .color(MattePalette::TEXT),
            ],
            progress_bar(0.0..=100.0, m.cpu_percent as f32)
                .girth(Length::Fixed(5.0))
                .style(matte_progress_style),
        ]
        .spacing(6),
    )
    .padding(10)
    .width(Length::Fill)
    .style(|t| matte_card_style(t, 12.0));

    let ram_card = container(
        column![
            row![
                text("RAM").size(12).color(MattePalette::MUTED),
                Space::new().width(Length::Fill),
                text(format!("{:.1}/{:.0}G", m.ram_used_gb, m.ram_total_gb))
                    .size(12)
                    .color(MattePalette::TEXT),
            ],
            progress_bar(0.0..=1.0, ram_pct)
                .girth(Length::Fixed(5.0))
                .style(matte_progress_style),
        ]
        .spacing(6),
    )
    .padding(10)
    .width(Length::Fill)
    .style(|t| matte_card_style(t, 12.0));

    let net_card = container(
        column![
            row![
                text("Network").size(12).color(MattePalette::MUTED),
                Space::new().width(Length::Fill),
                text(m.net_iface.clone())
                    .size(12)
                    .color(MattePalette::ACCENT),
            ],
            row![
                text(format!("↓ {}", m.net_down_label))
                    .size(12)
                    .color(MattePalette::TEXT),
                Space::new().width(Length::Fill),
                text(format!("↑ {}", m.net_up_label))
                    .size(12)
                    .color(MattePalette::MUTED),
            ],
        ]
        .spacing(6),
    )
    .padding(10)
    .width(Length::Fill)
    .style(|t| matte_card_style(t, 12.0));

    let disk_card = container(
        column![
            row![
                text("Disk").size(12).color(MattePalette::MUTED),
                Space::new().width(Length::Fill),
                text(format!("{}/{}G", m.disk_used_gb, m.disk_total_gb))
                    .size(12)
                    .color(MattePalette::TEXT),
            ],
            progress_bar(0.0..=1.0, disk_pct)
                .girth(Length::Fixed(5.0))
                .style(matte_progress_style),
        ]
        .spacing(6),
    )
    .padding(10)
    .width(Length::Fill)
    .style(|t| matte_card_style(t, 12.0));

    column![
        row![cpu_card, ram_card].spacing(8),
        row![net_card, disk_card].spacing(8),
        text(format!("Hyprland · {}°C", m.temp_celsius))
            .size(11)
            .color(MattePalette::MUTED),
    ]
    .spacing(8)
    .into()
}

/// All 5 Power Menu buttons share identical fixed height (54px), equal width, and single-line labels.
fn render_power<'a>() -> Element<'a, ShellMessage> {
    let actions = [
        ("Lock", PowerAction::Lock),
        ("Sleep", PowerAction::Sleep),
        ("Log Out", PowerAction::Logout),
        ("Restart", PowerAction::Restart),
        ("Shutdown", PowerAction::Shutdown),
    ];

    let mut grid = row![].spacing(6).align_y(Alignment::Center);
    for (label, act) in actions {
        let cell = container(
            text(label)
                .size(12)
                .color(MattePalette::TEXT)
                .wrapping(text::Wrapping::None),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

        grid = grid.push(
            button(cell)
                .width(Length::Fill)
                .height(Length::Fixed(52.0))
                .padding(0)
                .style(tile_button_style(false))
                .on_press(ShellMessage::TriggerPowerAction(act)),
        );
    }
    grid.into()
}

fn view_search<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let items = state.filtered_launcher_entries();
    let mut list_col = column![];
    if items.is_empty() {
        list_col = list_col.push(
            container(
                text("No matches. Try a shorter search.")
                    .size(12)
                    .color(MattePalette::MUTED),
            )
            .width(Length::Fill)
            .padding([20, 8])
            .align_x(Horizontal::Center),
        );
    } else {
        for (idx, item) in items.into_iter().enumerate() {
            let selected = idx == state.search_selected_idx;
            let hint = match (item.kind, selected) {
                (LauncherKind::Calculator, _) => "Copy".into(),
                (_, true) => "↵".into(),
                (LauncherKind::App, _) => "App".into(),
                (LauncherKind::Command, _) => item.shortcut_hint,
            };
            let row_btn = button(
                row![
                    column![
                        text(item.name)
                            .size(15)
                            .height(20)
                            .wrapping(text::Wrapping::None),
                        text(item.description)
                            .size(12)
                            .height(16)
                            .wrapping(text::Wrapping::None)
                            .color(MattePalette::MUTED),
                    ]
                    .width(Length::Fill)
                    .clip(true),
                    text(hint).size(12).color(MattePalette::ACCENT),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .height(RESULT_HEIGHT)
            .padding([5, 12])
            .style(launcher_row_style(selected))
            .on_press(ShellMessage::SearchExecute(idx));
            list_col = list_col.push(row_btn);
        }
    }

    let input = text_input(
        "Search apps, > commands, or = calculations",
        &state.search_query,
    )
    .id(SEARCH_INPUT_ID)
    .size(16)
    .padding([10, 14])
    .style(matte_input_style)
    .on_input(ShellMessage::SearchQueryChanged)
    .on_submit(ShellMessage::SearchExecute(state.search_selected_idx));

    let search_bar = row![
        input,
        button(text(">_").size(12))
            .padding([8, 12])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SearchPrefixCommand),
        button(text("×").size(16))
            .padding([8, 10])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SetIslandMode(IslandMode::Idle)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let w = 560.0;

    container(
        column![
            search_bar,
            Element::new(smooth_scroll::SmoothScroll::new(
                scrollable(list_col)
                    .id(RESULTS_ID)
                    .height(RESULT_HEIGHT * ROWS_PER_PAGE as f32)
                    .on_scroll(|viewport| ShellMessage::SearchScrollPosition(
                        viewport.absolute_offset().y
                    ))
                    .style(matte_scrollable_style)
                    .into(),
            )),
        ]
        .spacing(10),
    )
    .width(Length::Fixed(w))
    .padding(12)
    .style(|t| matte_surface_style(t, 20.0, true))
    .into()
}

fn format_mmss(total_secs: u64) -> String {
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins:02}:{secs:02}")
}

/// Animated 5-bar sage waveform rendered in the Idle Dynamic Island when audio is playing.
struct WaveformCanvas {
    phase: f32,
}

impl canvas::Program<ShellMessage> for WaveformCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let bar_w = 2.0;
        let gap = 2.0;
        let total_w = 5.0 * bar_w + 4.0 * gap;
        let start_x = (bounds.width - total_w) * 0.5;
        let mid_y = bounds.height * 0.5;
        let max_heights = [14.0_f32, 16.0, 12.0, 16.0, 11.0];

        for (i, max_h) in max_heights.iter().enumerate() {
            let wave = 0.35 + 0.65 * (0.5 + 0.5 * (self.phase + i as f32 * 0.85).sin());
            let h = (max_h * wave).max(4.0);
            let x = start_x + i as f32 * (bar_w + gap);
            let rect = Path::rounded_rectangle(
                Point::new(x, mid_y - h * 0.5),
                Size::new(bar_w, h),
                2.0.into(),
            );
            frame.fill(&rect, MattePalette::ACCENT);
        }

        vec![frame.into_geometry()]
    }
}
