use hyprshell_core::{
    BluetoothSubView, PowerProfile, ShellMessage, ShellState, Wedge, WifiSubView,
};
use hyprshell_theme::{
    MattePalette, hub_circle_style, matte_input_style, matte_scrollable_style, pill_button_style,
};
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry, Path, Stroke, Text as CanvasText};
use iced::widget::{button, column, container, row, scrollable, stack, text, text_input};
use iced::{Alignment, Element, Length, Point, Rectangle, Renderer, Theme};
use std::f32::consts::PI;

const RING_SIZE: f32 = 640.0;
const INNER_RADIUS: f32 = 75.0;
const OUTER_RADIUS: f32 = 210.0;
const VALUE_ARC_RADIUS: f32 = 217.0;
const SUBARC_INNER: f32 = 224.0;
const SUBARC_OUTER: f32 = 292.0;

/// Renders the 640×640 Matte Radial Control Ring + morphing circular Center Hub.
pub fn view<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let canvas_layer = Canvas::new(RingCanvas { state })
        .width(Length::Fixed(RING_SIZE))
        .height(Length::Fixed(RING_SIZE));

    let center_hub = container(render_hub(state))
        .width(Length::Fixed(RING_SIZE))
        .height(Length::Fixed(RING_SIZE))
        .center_x(Length::Fill)
        .center_y(Length::Fill);

    let ring = stack![canvas_layer, center_hub];

    container(ring)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|_| container::Style {
            background: Some(iced::Background::Color(MattePalette::SCRIM)),
            ..Default::default()
        })
        .into()
}

fn render_hub<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    match state.active_wedge {
        None => {
            let content = column![
                text(state.focused_wedge.short_label())
                    .size(12)
                    .color(MattePalette::ACCENT),
                text("Enter / Click")
                    .size(11)
                    .color(MattePalette::MUTED),
            ]
            .spacing(4)
            .align_x(Alignment::Center);

            container(content)
                .width(Length::Fixed(110.0))
                .height(Length::Fixed(110.0))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(|t| hub_circle_style(t, false))
                .into()
        }
        Some(Wedge::Dnd) => {
            let content = column![
                text(if state.dnd_enabled { "DND On" } else { "DND Off" })
                    .size(12)
                    .color(if state.dnd_enabled {
                        MattePalette::ACCENT
                    } else {
                        MattePalette::TEXT
                    }),
                text(if state.dnd_enabled {
                    "Silenced"
                } else {
                    "Alerts on"
                })
                .size(11)
                .color(MattePalette::MUTED),
            ]
            .spacing(4)
            .align_x(Alignment::Center);

            container(content)
                .width(Length::Fixed(110.0))
                .height(Length::Fixed(110.0))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(|t| hub_circle_style(t, false))
                .into()
        }
        Some(Wedge::Power) => {
            let content = column![
                text(state.power_profile.short_label())
                    .size(12)
                    .color(MattePalette::ACCENT),
                text(state.power_profile.tdp_hint())
                    .size(11)
                    .color(MattePalette::MUTED),
            ]
            .spacing(4)
            .align_x(Alignment::Center);

            container(content)
                .width(Length::Fixed(110.0))
                .height(Length::Fixed(110.0))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(|t| hub_circle_style(t, false))
                .into()
        }
        Some(Wedge::Volume) => {
            let dec = button(text("-").size(14))
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(28.0))
                .style(pill_button_style(false, false))
                .on_press(ShellMessage::SetVolume(state.volume_pct.saturating_sub(10)));
            let inc = button(text("+").size(14))
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(28.0))
                .style(pill_button_style(false, false))
                .on_press(ShellMessage::SetVolume((state.volume_pct + 10).min(100)));
            let label = if state.muted {
                "0%".to_string()
            } else {
                format!("{}%", state.volume_pct)
            };
            let mute_btn = button(text(if state.muted { "Muted" } else { "Mute" }).size(12))
                .padding([4, 12])
                .style(pill_button_style(state.muted, false))
                .on_press(ShellMessage::ToggleMute);

            let content = column![
                text("Volume").size(12).color(MattePalette::MUTED),
                row![dec, text(label).size(20).color(MattePalette::ACCENT), inc]
                    .spacing(10)
                    .align_y(Alignment::Center),
                mute_btn,
            ]
            .spacing(8)
            .align_x(Alignment::Center);

            container(content)
                .width(Length::Fixed(164.0))
                .height(Length::Fixed(164.0))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(|t| hub_circle_style(t, true))
                .into()
        }
        Some(Wedge::Brightness) => {
            let dec = button(text("-").size(14))
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(28.0))
                .style(pill_button_style(false, false))
                .on_press(ShellMessage::SetBrightness(
                    state.brightness_pct.saturating_sub(10).max(5),
                ));
            let inc = button(text("+").size(14))
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(28.0))
                .style(pill_button_style(false, false))
                .on_press(ShellMessage::SetBrightness(
                    (state.brightness_pct + 10).min(100),
                ));

            let content = column![
                text("Brightness").size(12).color(MattePalette::MUTED),
                row![
                    dec,
                    text(format!("{}%", state.brightness_pct))
                        .size(20)
                        .color(MattePalette::ACCENT),
                    inc
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                text("Backlight · ←/→").size(11).color(MattePalette::MUTED),
            ]
            .spacing(8)
            .align_x(Alignment::Center);

            container(content)
                .width(Length::Fixed(164.0))
                .height(Length::Fixed(164.0))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(|t| hub_circle_style(t, true))
                .into()
        }
        Some(Wedge::Wifi) => render_wifi_hub(state),
        Some(Wedge::Bluetooth) => render_bluetooth_hub(state),
    }
}

fn render_wifi_hub<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let body: Element<'a, ShellMessage> = match state.wifi_view {
        WifiSubView::List => {
            let mut list = column![].spacing(6);
            if state.wifi_networks.is_empty() {
                list = list.push(text("Scanning Wi-Fi...").size(12).color(MattePalette::MUTED));
            } else {
                for (idx, net) in state.wifi_networks.iter().enumerate() {
                    let focused = idx == state.wifi_focus_idx;
                    let ssid = net.ssid.clone();
                    let btn = button(text(net.ssid.clone()).size(12))
                        .width(Length::Fill)
                        .padding([5, 10])
                        .style(pill_button_style(net.active, focused))
                        .on_press(ShellMessage::WifiSelect(ssid));
                    list = list.push(btn);
                }
            }
            scrollable(list)
                .width(Length::Fixed(138.0))
                .height(Length::Fixed(116.0))
                .style(matte_scrollable_style)
                .into()
        }
        WifiSubView::Detail => {
            let active = state.wifi_networks.iter().find(|n| n.active);
            let ssid = active.map(|n| n.ssid.clone()).unwrap_or_else(|| "Wi-Fi".into());
            let band = active
                .map(|n| n.band_signal.clone())
                .unwrap_or_else(|| "Connected".into());
            let ip = active
                .map(|n| n.ip_address.clone())
                .unwrap_or_else(|| "DHCP".into());

            column![
                button(text(format!("← {ssid}")).size(12).color(MattePalette::ACCENT))
                    .style(pill_button_style(false, false))
                    .padding([2, 8])
                    .on_press(ShellMessage::WifiBack),
                text(band).size(11).color(MattePalette::TEXT),
                text(ip).size(11).color(MattePalette::MUTED),
                button(text("Disconnect").size(12))
                    .width(Length::Fixed(120.0))
                    .padding([4, 10])
                    .style(pill_button_style(false, false))
                    .on_press(ShellMessage::WifiDisconnect(ssid.clone())),
                button(text("Forget").size(11))
                    .width(Length::Fixed(96.0))
                    .padding([3, 10])
                    .style(pill_button_style(false, false))
                    .on_press(ShellMessage::WifiForget(ssid)),
            ]
            .spacing(6)
            .align_x(Alignment::Center)
            .into()
        }
        WifiSubView::Password => {
            let pending = state
                .wifi_pending_ssid
                .clone()
                .unwrap_or_else(|| "Network".into());
            let input = text_input("Passphrase", &state.wifi_password_input)
                .secure(!state.wifi_show_password)
                .size(12)
                .padding([5, 10])
                .width(Length::Fixed(138.0))
                .style(matte_input_style)
                .on_input(ShellMessage::WifiPasswordChanged)
                .on_submit(ShellMessage::WifiSubmitPassword);

            column![
                button(text(format!("← {pending}")).size(12))
                    .style(pill_button_style(false, false))
                    .padding([2, 8])
                    .on_press(ShellMessage::WifiBack),
                input,
                row![
                    button(text(if state.wifi_show_password { "Hide" } else { "Show" }).size(11))
                        .padding([4, 8])
                        .style(pill_button_style(false, false))
                        .on_press(ShellMessage::WifiToggleShowPassword),
                    button(text("Connect").size(11))
                        .padding([4, 12])
                        .style(pill_button_style(true, false))
                        .on_press(ShellMessage::WifiSubmitPassword),
                ]
                .spacing(6),
            ]
            .spacing(8)
            .align_x(Alignment::Center)
            .into()
        }
    };

    container(body)
        .width(Length::Fixed(184.0))
        .height(Length::Fixed(184.0))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|t| hub_circle_style(t, true))
        .into()
}

fn render_bluetooth_hub<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let body: Element<'a, ShellMessage> = match state.bt_view {
        BluetoothSubView::List => {
            let mut list = column![].spacing(6);
            if state.bt_devices.is_empty() {
                list = list.push(text("No BlueZ devices").size(12).color(MattePalette::MUTED));
            } else {
                for (idx, dev) in state.bt_devices.iter().enumerate() {
                    let focused = idx == state.bt_focus_idx;
                    let addr = dev.address.clone();
                    let btn = button(text(dev.name.clone()).size(12))
                        .width(Length::Fill)
                        .padding([5, 10])
                        .style(pill_button_style(dev.connected, focused))
                        .on_press(ShellMessage::BluetoothSelect(addr));
                    list = list.push(btn);
                }
            }
            scrollable(list)
                .width(Length::Fixed(138.0))
                .height(Length::Fixed(116.0))
                .style(matte_scrollable_style)
                .into()
        }
        BluetoothSubView::Detail => {
            let dev = state
                .bt_detail_addr
                .as_ref()
                .and_then(|a| state.bt_devices.iter().find(|d| &d.address == a))
                .or_else(|| state.bt_devices.first());

            let name = dev.map(|d| d.name.clone()).unwrap_or_else(|| "Device".into());
            let addr = dev.map(|d| d.address.clone()).unwrap_or_default();
            let batt = dev
                .and_then(|d| d.battery_pct)
                .map(|p| format!("{p}%"))
                .unwrap_or_else(|| "Connected".into());
            let profile = dev.map(|d| d.profile.clone()).unwrap_or_else(|| "BLE".into());

            column![
                button(text(format!("← {name}")).size(12).color(MattePalette::ACCENT))
                    .style(pill_button_style(false, false))
                    .padding([2, 8])
                    .on_press(ShellMessage::BluetoothBack),
                text(format!("{batt} · {profile}"))
                    .size(11)
                    .color(MattePalette::TEXT),
                button(text("Disconnect").size(12))
                    .width(Length::Fixed(120.0))
                    .padding([4, 10])
                    .style(pill_button_style(false, false))
                    .on_press(ShellMessage::BluetoothDisconnect(addr.clone())),
                button(text("Forget").size(11))
                    .width(Length::Fixed(96.0))
                    .padding([3, 10])
                    .style(pill_button_style(false, false))
                    .on_press(ShellMessage::BluetoothForget(addr)),
            ]
            .spacing(6)
            .align_x(Alignment::Center)
            .into()
        }
    };

    container(body)
        .width(Length::Fixed(184.0))
        .height(Length::Fixed(184.0))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|t| hub_circle_style(t, true))
        .into()
}

struct RingCanvas<'a> {
    state: &'a ShellState,
}

impl<'a> canvas::Program<ShellMessage> for RingCanvas<'a> {
    type State = Option<Wedge>;

    fn update(
        &self,
        hovered: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<ShellMessage>> {
        let pos = cursor.position_in(bounds)?;
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let dx = pos.x - center.x;
        let dy = pos.y - center.y;
        let dist = (dx * dx + dy * dy).sqrt();
        let angle_deg = dy.atan2(dx).to_degrees();
        let norm = ((angle_deg % 360.0) + 360.0) % 360.0;

        match event {
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if (INNER_RADIUS..=OUTER_RADIUS).contains(&dist) {
                    *hovered = Some(Wedge::from_angle_deg(norm));
                } else {
                    *hovered = None;
                }
                None
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if (INNER_RADIUS..=OUTER_RADIUS).contains(&dist) {
                    return Some(canvas::Action::publish(ShellMessage::SelectWedge(
                        Wedge::from_angle_deg(norm),
                    )));
                }
                if self.state.active_wedge == Some(Wedge::Power)
                    && (SUBARC_INNER..=SUBARC_OUTER).contains(&dist)
                    && (120.0..=180.0).contains(&norm)
                {
                    let profile = if norm < 140.0 {
                        PowerProfile::Performance
                    } else if norm < 160.0 {
                        PowerProfile::Balanced
                    } else {
                        PowerProfile::PowerSaver
                    };
                    return Some(canvas::Action::publish(ShellMessage::SetPowerProfile(
                        profile,
                    )));
                }
                None
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        hovered: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);

        let wedge_angles: [(Wedge, f32, f32); 6] = [
            (Wedge::Wifi, 241.0, 299.0),
            (Wedge::Bluetooth, 301.0, 359.0),
            (Wedge::Volume, 1.0, 59.0),
            (Wedge::Brightness, 61.0, 119.0),
            (Wedge::Power, 121.0, 179.0),
            (Wedge::Dnd, 181.0, 239.0),
        ];

        for (wedge, start_deg, end_deg) in wedge_angles {
            let active = self.state.active_wedge == Some(wedge)
                || (wedge == Wedge::Dnd && self.state.dnd_enabled);
            let focused = self.state.active_wedge.is_none() && self.state.focused_wedge == wedge;
            let is_hovered = *hovered == Some(wedge);

            let path = annular_sector(center, INNER_RADIUS, OUTER_RADIUS, start_deg, end_deg);
            let fill = if active || focused || is_hovered {
                MattePalette::RAISED
            } else {
                MattePalette::SURFACE
            };
            let stroke_color = if active || focused {
                MattePalette::ACCENT
            } else {
                MattePalette::BORDER
            };

            frame.fill(&path, fill);
            frame.stroke(
                &path,
                Stroke::default()
                    .with_color(stroke_color)
                    .with_width(if active || focused { 1.8 } else { 1.2 }),
            );

            // Wedge label centered along bisector
            let mid_rad = ((start_deg + end_deg) / 2.0).to_radians();
            let label_r = (INNER_RADIUS + OUTER_RADIUS) / 2.0;
            let label_pos = Point::new(
                center.x + label_r * mid_rad.cos(),
                center.y + label_r * mid_rad.sin(),
            );
            frame.fill_text(CanvasText {
                content: wedge.label().to_string(),
                position: label_pos,
                color: if active || focused {
                    MattePalette::TEXT
                } else {
                    MattePalette::MUTED
                },
                size: 12.0.into(),
                align_x: iced::alignment::Horizontal::Center.into(),
                align_y: iced::alignment::Vertical::Center,
                ..CanvasText::default()
            });
        }

        // Dynamic outer progress arc for Volume / Brightness
        if let Some(wedge @ (Wedge::Volume | Wedge::Brightness)) = self.state.active_wedge {
            let (start_deg, pct) = match wedge {
                Wedge::Volume => (2.0, if self.state.muted { 0 } else { self.state.volume_pct }),
                Wedge::Brightness => (62.0, self.state.brightness_pct),
                _ => unreachable!(),
            };
            let track = arc_stroke(center, VALUE_ARC_RADIUS, start_deg, start_deg + 56.0);
            frame.stroke(
                &track,
                Stroke::default()
                    .with_color(MattePalette::BORDER)
                    .with_width(6.0)
                    .with_line_cap(canvas::LineCap::Round),
            );
            if pct > 0 {
                let sweep = 56.0 * (pct as f32 / 100.0);
                let fill_arc = arc_stroke(center, VALUE_ARC_RADIUS, start_deg, start_deg + sweep);
                frame.stroke(
                    &fill_arc,
                    Stroke::default()
                        .with_color(MattePalette::ACCENT)
                        .with_width(6.0)
                        .with_line_cap(canvas::LineCap::Round),
                );
            }
        }

        // Concentric 3-segment Power Profile sub-arc
        if self.state.active_wedge == Some(Wedge::Power) {
            let segments: [(PowerProfile, f32, f32); 3] = [
                (PowerProfile::Performance, 121.0, 139.0),
                (PowerProfile::Balanced, 141.0, 159.0),
                (PowerProfile::PowerSaver, 161.0, 179.0),
            ];
            for (prof, s_deg, e_deg) in segments {
                let is_active = self.state.power_profile == prof;
                let p = annular_sector(center, SUBARC_INNER, SUBARC_OUTER, s_deg, e_deg);
                frame.fill(
                    &p,
                    if is_active {
                        MattePalette::ACCENT
                    } else {
                        MattePalette::SURFACE
                    },
                );
                frame.stroke(
                    &p,
                    Stroke::default()
                        .with_color(if is_active {
                            MattePalette::ACCENT
                        } else {
                            MattePalette::BORDER
                        })
                        .with_width(if is_active { 1.4 } else { 1.2 }),
                );
                let mid = ((s_deg + e_deg) / 2.0).to_radians();
                let r = (SUBARC_INNER + SUBARC_OUTER) / 2.0;
                frame.fill_text(CanvasText {
                    content: prof.short_label().to_string(),
                    position: Point::new(center.x + r * mid.cos(), center.y + r * mid.sin()),
                    color: if is_active {
                        MattePalette::ON_ACCENT
                    } else {
                        MattePalette::MUTED
                    },
                    size: 11.5.into(),
                    align_x: iced::alignment::Horizontal::Center.into(),
                    align_y: iced::alignment::Vertical::Center,
                    ..CanvasText::default()
                });
            }
        }

        vec![frame.into_geometry()]
    }
}

fn annular_sector(center: Point, r_in: f32, r_out: f32, start_deg: f32, end_deg: f32) -> Path {
    Path::new(|b| {
        let steps = 28;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let a = (start_deg + (end_deg - start_deg) * t) * PI / 180.0;
            let pt = Point::new(center.x + r_out * a.cos(), center.y + r_out * a.sin());
            if i == 0 {
                b.move_to(pt);
            } else {
                b.line_to(pt);
            }
        }
        for i in (0..=steps).rev() {
            let t = i as f32 / steps as f32;
            let a = (start_deg + (end_deg - start_deg) * t) * PI / 180.0;
            let pt = Point::new(center.x + r_in * a.cos(), center.y + r_in * a.sin());
            b.line_to(pt);
        }
        b.close();
    })
}

fn arc_stroke(center: Point, r: f32, start_deg: f32, end_deg: f32) -> Path {
    Path::new(|b| {
        let steps = 24;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let a = (start_deg + (end_deg - start_deg) * t) * PI / 180.0;
            let pt = Point::new(center.x + r * a.cos(), center.y + r * a.sin());
            if i == 0 {
                b.move_to(pt);
            } else {
                b.line_to(pt);
            }
        }
    })
}
