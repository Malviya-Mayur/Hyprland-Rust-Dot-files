use chrono::{Datelike, Local, NaiveDate};
use hyprshell_core::{
    HubTab, IslandMode, MediaCommand, PlaybackState, PowerAction, SearchTab, ShellMessage,
    ShellState,
};
use hyprshell_theme::{
    MattePalette, matte_card_style, matte_input_style, matte_scrollable_style, matte_surface_style,
    pill_button_style, tile_button_style,
};
use iced::widget::{Space, button, column, container, progress_bar, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length};

pub fn view<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let island: Element<'a, ShellMessage> = match state.island_mode {
        IslandMode::Idle => view_idle(state),
        IslandMode::Hub => view_hub(state),
        IslandMode::Search => view_search(state),
    };

    container(island)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Bottom)
        .padding([0, 0, 20, 0])
        .into()
}

fn view_idle<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let now_str = Local::now().format("%H:%M").to_string();
    let label = if state.any_media_playing() {
        let src = state
            .active_media_player()
            .map(|p| p.source_label.as_str())
            .unwrap_or("Audio");
        format!("▮▮▮ {src}")
    } else {
        now_str
    };

    let pill = button(
        text(label)
            .size(12)
            .color(if state.any_media_playing() {
                MattePalette::ACCENT
            } else {
                MattePalette::TEXT
            }),
    )
    .padding([8, 18])
    .style(pill_button_style(false, false))
    .on_press(ShellMessage::ToggleHub);

    container(pill)
        .style(|t| matte_surface_style(t, 9999.0, false))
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
        button(text("Super").size(11))
            .padding([5, 10])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SetIslandMode(IslandMode::Search)),
        button(text("×").size(13))
            .padding([4, 9])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SetIslandMode(IslandMode::Idle)),
    ]
    .spacing(6);

    let header = row![tabs, Space::with_width(Length::Fill), actions]
        .align_y(Alignment::Center);

    let body: Element<'a, ShellMessage> = match state.hub_tab {
        HubTab::Calendar => render_calendar(state),
        HubTab::Media => render_media(state),
        HubTab::Monitor => render_monitor(state),
        HubTab::Power => render_power(),
    };

    container(column![header, body].spacing(12))
        .width(Length::Fixed(452.0))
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
        Space::with_width(Length::Fill),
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
                .center_x(Length::Fill),
        );
    }
    grid = grid.push(weekday_row);

    let mut week = row![].spacing(4);
    let mut col_idx = 0usize;
    for _ in 0..offset {
        week = week.push(Space::with_width(Length::Fill));
        col_idx += 1;
    }

    for day in 1..=days_in_month {
        let is_today = state.cal_year == now.year()
            && state.cal_month == now.month()
            && day == now.day();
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
        .height(Length::Fixed(26.0))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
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
            week = week.push(Space::with_width(Length::Fill));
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
        Space::with_width(Length::Fill),
        text(if playing { "Playing" } else { "Paused" })
            .size(12)
            .color(MattePalette::ACCENT),
    ]
    .align_y(Alignment::Center);

    let controls = row![
        text(format_mmss(player.position_secs))
            .size(11)
            .color(MattePalette::MUTED),
        Space::with_width(Length::Fill),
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
        Space::with_width(Length::Fill),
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
        .push(progress_bar(0.0..=1.0, progress).height(Length::Fixed(5.0)))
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
                Space::with_width(Length::Fill),
                text(format!("{}%", m.cpu_percent))
                    .size(12)
                    .color(MattePalette::TEXT),
            ],
            progress_bar(0.0..=100.0, m.cpu_percent as f32).height(Length::Fixed(5.0)),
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
                Space::with_width(Length::Fill),
                text(format!("{:.1}/{:.0}G", m.ram_used_gb, m.ram_total_gb))
                    .size(12)
                    .color(MattePalette::TEXT),
            ],
            progress_bar(0.0..=1.0, ram_pct).height(Length::Fixed(5.0)),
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
                Space::with_width(Length::Fill),
                text(m.net_iface.clone())
                    .size(12)
                    .color(MattePalette::ACCENT),
            ],
            row![
                text(format!("↓ {}", m.net_down_label))
                    .size(12)
                    .color(MattePalette::TEXT),
                Space::with_width(Length::Fill),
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
                Space::with_width(Length::Fill),
                text(format!("{}/{}G", m.disk_used_gb, m.disk_total_gb))
                    .size(12)
                    .color(MattePalette::TEXT),
            ],
            progress_bar(0.0..=1.0, disk_pct).height(Length::Fixed(5.0)),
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

fn render_power<'a>() -> Element<'a, ShellMessage> {
    let actions = [
        ("Lock", PowerAction::Lock),
        ("Sleep", PowerAction::Sleep),
        ("Log Out", PowerAction::Logout),
        ("Restart", PowerAction::Restart),
        ("Shut Down", PowerAction::Shutdown),
    ];

    let mut grid = row![].spacing(6);
    for (label, act) in actions {
        grid = grid.push(
            button(
                container(text(label).size(12).color(MattePalette::TEXT))
                    .center_x(Length::Fill)
                    .padding([8, 4]),
            )
            .width(Length::Fill)
            .style(tile_button_style(false))
            .on_press(ShellMessage::TriggerPowerAction(act)),
        );
    }
    grid.into()
}

fn view_search<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let items = state.filtered_launcher_entries();
    let is_cmd = state.search_query.trim().starts_with('>');

    let tabs = row![
        search_tab_btn("All", SearchTab::All, state.search_tab, is_cmd),
        search_tab_btn("Apps", SearchTab::Apps, state.search_tab, is_cmd),
        search_tab_btn("Commands", SearchTab::Commands, state.search_tab, is_cmd),
        Space::with_width(Length::Fill),
        text(Local::now().format("%a, %b %d · %H:%M").to_string())
            .size(11)
            .color(MattePalette::MUTED),
        button(text("×").size(13))
            .padding([3, 8])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SetIslandMode(IslandMode::Idle)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let mut list_col = column![].spacing(4);
    if items.is_empty() {
        list_col = list_col.push(
            container(
                text("No matching apps, commands, or math expressions")
                    .size(12)
                    .color(MattePalette::MUTED),
            )
            .padding([20, 8])
            .center_x(Length::Fill),
        );
    } else {
        for (idx, item) in items.iter().take(12).enumerate() {
            let selected = idx == state.search_selected_idx;
            let row_btn = button(
                row![
                    column![
                        text(item.name.clone()).size(13).color(MattePalette::TEXT),
                        text(item.description.clone())
                            .size(11)
                            .color(MattePalette::MUTED),
                    ]
                    .spacing(2),
                    Space::with_width(Length::Fill),
                    text(item.shortcut_hint.clone())
                        .size(11)
                        .color(MattePalette::ACCENT),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(tile_button_style(selected))
            .on_press(ShellMessage::SearchExecute(idx));
            list_col = list_col.push(row_btn);
        }
    }

    let input = text_input("Type \">\" for commands or math (e.g. 24 * 18)", &state.search_query)
        .size(13)
        .padding([11, 14])
        .style(matte_input_style)
        .on_input(ShellMessage::SearchQueryChanged)
        .on_submit(ShellMessage::SearchExecute(state.search_selected_idx));

    let search_bar = row![
        input,
        button(text(">_").size(12))
            .padding([8, 12])
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SearchPrefixCommand),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(
        column![
            tabs,
            scrollable(list_col)
                .height(Length::Fixed(248.0))
                .style(matte_scrollable_style),
            search_bar,
        ]
        .spacing(10),
    )
    .width(Length::Fixed(560.0))
    .padding(12)
    .style(|t| matte_surface_style(t, 20.0, true))
    .into()
}

fn search_tab_btn<'a>(
    label: &'a str,
    tab: SearchTab,
    current: SearchTab,
    force_cmd: bool,
) -> Element<'a, ShellMessage> {
    let active = if force_cmd {
        tab == SearchTab::Commands
    } else {
        tab == current
    };
    button(text(label).size(12))
        .padding([4, 11])
        .style(pill_button_style(active, false))
        .on_press(ShellMessage::SetSearchTab(tab))
        .into()
}

fn format_mmss(total_secs: u64) -> String {
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins:02}:{secs:02}")
}
