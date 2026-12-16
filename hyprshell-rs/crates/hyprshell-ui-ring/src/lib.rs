use hyprshell_core::{
    BluetoothSubView, PowerProfile, ShellMessage, ShellState, Wedge, WifiSubView,
};
use hyprshell_theme::{
    MattePalette, hub_circle_style, matte_input_style, matte_scrollable_style, pill_button_style,
};
use iced::alignment::{Horizontal, Vertical};
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry, Path, Stroke, Text as CanvasText};
use iced::widget::{button, column, container, row, scrollable, stack, text, text_input};
use iced::{Alignment, Color, Element, Length, Point, Rectangle, Renderer, Theme};
use iced::widget::canvas::path::Arc;
use iced::Radians;

const INNER_RADIUS: f32 = 75.0;
const OUTER_RADIUS: f32 = 210.0;
const VALUE_ARC_RADIUS: f32 = 217.0;
const SUBARC_INNER: f32 = 224.0;
const SUBARC_OUTER: f32 = 292.0;

/// Stable widget ID focused automatically when opening the Wi-Fi passphrase prompt.
pub const WIFI_PASS_INPUT_ID: &str = "hyprshell_wifi_pass_input";

/// Renders the fullscreen transparent 30% matte scrim + 640×640 GPU vector Radial Control Ring
/// + smoothly morphing circular Center Hub (strictly fixed to animated hub diameter so it NEVER covers the wedges).
pub fn view<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let alpha = state.anim.ring_open_t.clamp(0.0, 1.0);

    // Full-screen canvas handles crisp wedges, icons, arcs, AND clicking outside the ring to dismiss.
    let canvas_layer = Canvas::new(RingCanvas { state })
        .width(Length::Fill)
        .height(Length::Fill);

    // Center Hub positioned cleanly at exact viewport center without overwriting its fixed diameter!
    let center_hub_layer = container(render_hub(state))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    let scrim_alpha = 0.32 * alpha;

    let feedback = container(
        text(state.status_toast.as_deref().unwrap_or(""))
            .size(14)
            .color(MattePalette::TEXT),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Horizontal::Center)
    .align_y(Vertical::Bottom)
    .padding(32);

    container(stack![canvas_layer, center_hub_layer, feedback])
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(Color::from_rgba(
                0.0,
                0.0,
                0.0,
                scrim_alpha,
            ))),
            ..Default::default()
        })
        .into()
}

fn hub_circle<'a>(
    content: impl Into<Element<'a, ShellMessage>>,
    diameter: f32,
    morphed: bool,
) -> Element<'a, ShellMessage> {
    // CRITICAL in iced 0.14: use align_x/align_y instead of center_x(Length::Fill) so fixed diameter is preserved!
    container(content)
        .width(Length::Fixed(diameter))
        .height(Length::Fixed(diameter))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .padding(10)
        .style(move |t| hub_circle_style(t, morphed))
        .into()
}

fn render_hub<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    let d = state.anim.hub_diameter.clamp(108.0, 186.0);

    match state.active_wedge {
        None => {
            let value = match state.focused_wedge {
                Wedge::Volume if state.muted => "Muted".into(),
                Wedge::Volume => format!("{}%", state.volume_pct),
                Wedge::Brightness => format!("{}%", state.brightness_pct),
                Wedge::Power => state.selected_power_profile().short_label().into(),
                Wedge::Dnd => if state.dnd_enabled { "On" } else { "Off" }.into(),
                Wedge::Wifi => "Networks".into(),
                Wedge::Bluetooth => "Devices".into(),
            };
            let content = column![
                text(state.focused_wedge.short_label())
                    .size(12)
                    .color(MattePalette::MUTED),
                text(value).size(17).color(MattePalette::TEXT),
                text(if state.focused_wedge == Wedge::Dnd {
                    "↵ Toggle"
                } else {
                    "↵ Open"
                })
                .size(11)
                .color(MattePalette::ACCENT),
            ]
            .spacing(3)
            .align_x(Alignment::Center);

            hub_circle(content, d, false)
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

            hub_circle(content, d, false)
        }
        Some(Wedge::Power) => {
            let content = column![
                text(state.selected_power_profile().short_label())
                    .size(12)
                    .color(MattePalette::ACCENT),
                text("↵ Apply · Esc Back")
                    .size(11)
                    .color(MattePalette::MUTED),
            ]
            .spacing(4)
            .align_x(Alignment::Center);

            hub_circle(content, d, false)
        }
        Some(Wedge::Volume) => {
            let dec = button(
                container(text("-").size(14))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .padding(0)
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SetVolume(state.volume_pct.saturating_sub(10)));

            let inc = button(
                container(text("+").size(14))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .padding(0)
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
                row![dec, text(label).size(19).color(MattePalette::ACCENT), inc]
                    .spacing(10)
                    .align_y(Alignment::Center),
                mute_btn,
            ]
            .spacing(8)
            .align_x(Alignment::Center);

            hub_circle(content, d, true)
        }
        Some(Wedge::Brightness) => {
            let dec = button(
                container(text("-").size(14))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .padding(0)
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SetBrightness(
                state.brightness_pct.saturating_sub(10).max(5),
            ));

            let inc = button(
                container(text("+").size(14))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .padding(0)
            .style(pill_button_style(false, false))
            .on_press(ShellMessage::SetBrightness(
                (state.brightness_pct + 10).min(100),
            ));

            let content = column![
                text("Brightness").size(12).color(MattePalette::MUTED),
                row![
                    dec,
                    text(format!("{}%", state.brightness_pct))
                        .size(19)
                        .color(MattePalette::ACCENT),
                    inc
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                text("Backlight · ←/→").size(11).color(MattePalette::MUTED),
            ]
            .spacing(8)
            .align_x(Alignment::Center);

            hub_circle(content, d, true)
        }
        Some(Wedge::Wifi) => hub_circle(render_wifi_hub(state), d, true),
        Some(Wedge::Bluetooth) => hub_circle(render_bluetooth_hub(state), d, true),
    }
}

fn render_wifi_hub<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    match state.wifi_view {
        WifiSubView::List => {
            let mut list = column![].spacing(6);
            if state.wifi_networks.is_empty() {
                list = list.push(text("Scanning Wi-Fi...").size(11).color(MattePalette::MUTED));
            } else {
                for (idx, net) in state.wifi_networks.iter().enumerate() {
                    let focused = idx == state.wifi_focus_idx;
                    let ssid = net.ssid.clone();
                    let btn = button(text(net.ssid.clone()).size(11))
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
                button(text(format!("← {ssid}")).size(11).color(MattePalette::ACCENT))
                    .style(pill_button_style(false, false))
                    .padding([2, 8])
                    .on_press(ShellMessage::WifiBack),
                text(band).size(11).color(MattePalette::TEXT),
                text(ip).size(11).color(MattePalette::MUTED),
                button(text("Disconnect").size(11))
                    .width(Length::Fixed(118.0))
                    .padding([4, 10])
                    .style(pill_button_style(false, false))
                    .on_press(ShellMessage::WifiDisconnect(ssid.clone())),
                button(text("Forget").size(11))
                    .width(Length::Fixed(92.0))
                    .padding([3, 10])
                    .style(pill_button_style(false, false))
                    .on_press(ShellMessage::WifiForget(ssid)),
            ]
            .spacing(5)
            .align_x(Alignment::Center)
            .into()
        }
        WifiSubView::Password => {
            let pending = state
                .wifi_pending_ssid
                .clone()
                .unwrap_or_else(|| "Network".into());
            let input = text_input("Passphrase", &state.wifi_password_input)
                .id(WIFI_PASS_INPUT_ID)
                .secure(!state.wifi_show_password)
                .size(11)
                .padding([5, 10])
                .width(Length::Fixed(136.0))
                .style(matte_input_style)
                .on_input(ShellMessage::WifiPasswordChanged)
                .on_submit(ShellMessage::WifiSubmitPassword);

            column![
                button(text(format!("← {pending}")).size(11))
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
                        .padding([4, 10])
                        .style(pill_button_style(true, false))
                        .on_press(ShellMessage::WifiSubmitPassword),
                ]
                .spacing(6),
            ]
            .spacing(7)
            .align_x(Alignment::Center)
            .into()
        }
    }
}

fn render_bluetooth_hub<'a>(state: &'a ShellState) -> Element<'a, ShellMessage> {
    match state.bt_view {
        BluetoothSubView::List => {
            let mut list = column![].spacing(6);
            if state.bt_devices.is_empty() {
                list = list.push(text("No BlueZ devices").size(11).color(MattePalette::MUTED));
            } else {
                for (idx, dev) in state.bt_devices.iter().enumerate() {
                    let focused = idx == state.bt_focus_idx;
                    let addr = dev.address.clone();
                    let btn = button(text(dev.name.clone()).size(11))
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
                button(text(format!("← {name}")).size(11).color(MattePalette::ACCENT))
                    .style(pill_button_style(false, false))
                    .padding([2, 8])
                    .on_press(ShellMessage::BluetoothBack),
                text(format!("{batt} · {profile}"))
                    .size(11)
                    .color(MattePalette::TEXT),
                button(text("Disconnect").size(11))
                    .width(Length::Fixed(118.0))
                    .padding([4, 10])
                    .style(pill_button_style(false, false))
                    .on_press(ShellMessage::BluetoothDisconnect(addr.clone())),
                button(text("Forget").size(11))
                    .width(Length::Fixed(92.0))
                    .padding([3, 10])
                    .style(pill_button_style(false, false))
                    .on_press(ShellMessage::BluetoothForget(addr)),
            ]
            .spacing(5)
            .align_x(Alignment::Center)
            .into()
        }
    }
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
        let scale = 0.18 + 0.82 * self.state.anim.ring_open_t.clamp(0.0, 1.0);
        let in_wedge = dist > (INNER_RADIUS * scale).max(self.state.anim.hub_diameter * 0.5)
            && dist <= OUTER_RADIUS * scale;

        match event {
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let wedge = in_wedge.then(|| Wedge::from_angle_deg(norm));
                if *hovered == wedge {
                    return None;
                }
                *hovered = wedge;
                if let Some(w) = wedge.filter(|_| self.state.active_wedge.is_none()) {
                    return Some(canvas::Action::publish(ShellMessage::FocusWedge(w)));
                }
                Some(canvas::Action::request_redraw())
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if in_wedge {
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
                    return Some(canvas::Action::publish(ShellMessage::ConfirmPowerProfile(
                        profile,
                    )));
                }
                // Clicking outside the ring on the scrim dismisses it cleanly.
                if dist > OUTER_RADIUS * scale + 6.0 {
                    return Some(canvas::Action::publish(ShellMessage::ToggleRing));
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
        let t = self.state.anim.ring_open_t.clamp(0.0, 1.0);
        let scale = 0.18 + 0.82 * t;

        let r_in = INNER_RADIUS * scale;
        let r_out = OUTER_RADIUS * scale;
        let r_val = VALUE_ARC_RADIUS * scale;

        let wedge_angles: [(Wedge, f32, f32); 6] = [
            (Wedge::Wifi, 241.0, 299.0),
            (Wedge::Bluetooth, 301.0, 359.0),
            (Wedge::Volume, 1.0, 59.0),
            (Wedge::Brightness, 61.0, 119.0),
            (Wedge::Power, 121.0, 179.0),
            (Wedge::Dnd, 181.0, 239.0),
        ];

        // Subtle precision outer alignment ring
        frame.stroke(
            &Path::circle(center, r_out + 4.0),
            Stroke::default()
                .with_color(with_alpha(MattePalette::ACCENT, 0.14 * t))
                .with_width(1.0),
        );

        for (wedge, start_deg, end_deg) in wedge_angles {
            let active = self.state.active_wedge == Some(wedge)
                || (wedge == Wedge::Dnd && self.state.dnd_enabled);
            let focused = self.state.active_wedge.is_none() && self.state.focused_wedge == wedge;
            let is_hovered = *hovered == Some(wedge);

            let mid_rad = ((start_deg + end_deg) / 2.0).to_radians();
            let lift = if active {
                4.5
            } else if is_hovered || focused {
                2.5
            } else {
                0.0
            } * t;
            let wedge_center = Point::new(
                center.x + lift * mid_rad.cos(),
                center.y + lift * mid_rad.sin(),
            );

            let path = annular_sector(wedge_center, r_in, r_out, start_deg, end_deg);
            let fill = with_alpha(
                if active || focused || is_hovered {
                    MattePalette::RAISED
                } else {
                    MattePalette::SURFACE
                },
                t,
            );
            let stroke_color = with_alpha(
                if active || focused {
                    MattePalette::ACCENT
                } else if is_hovered {
                    Color {
                        a: 0.6,
                        ..MattePalette::ACCENT
                    }
                } else {
                    MattePalette::BORDER
                },
                t,
            );

            frame.fill(&path, fill);
            frame.stroke(
                &path,
                Stroke::default()
                    .with_color(stroke_color)
                    .with_width(if active || focused { 1.9 } else if is_hovered { 1.4 } else { 1.2 }),
            );

            if active || focused {
                frame.stroke(
                    &arc_stroke(wedge_center, r_out - 4.0, start_deg + 7.0, end_deg - 7.0),
                    Stroke::default()
                        .with_width(3.0)
                        .with_color(with_alpha(MattePalette::ACCENT, t)),
                );
            }

            // Crisp vector icon + label centered along wedge bisector
            let mid_r = (r_in + r_out) / 2.0;
            let anchor = Point::new(
                wedge_center.x + mid_r * mid_rad.cos(),
                wedge_center.y + mid_r * mid_rad.sin(),
            );
            let icon_color = with_alpha(
                if active || focused {
                    MattePalette::ACCENT
                } else if is_hovered {
                    MattePalette::TEXT
                } else {
                    MattePalette::MUTED
                },
                t,
            );
            draw_wedge_icon(
                &mut frame,
                wedge,
                Point::new(anchor.x, anchor.y - 10.0),
                icon_color,
            );

            let key_radius = r_out - 18.0;
            frame.fill_text(CanvasText {
                content: (wedge.index() + 1).to_string(),
                position: Point::new(
                    wedge_center.x + key_radius * mid_rad.cos(),
                    wedge_center.y + key_radius * mid_rad.sin(),
                ),
                font: iced::Font::MONOSPACE,
                size: 10.0.into(),
                color: with_alpha(MattePalette::MUTED, t),
                align_x: Horizontal::Center.into(),
                align_y: Vertical::Center,
                ..CanvasText::default()
            });
            frame.fill_text(CanvasText {
                content: wedge.label().to_string(),
                position: Point::new(anchor.x, anchor.y + 13.0),
                color: with_alpha(MattePalette::TEXT, t),
                size: 13.0.into(),
                align_x: Horizontal::Center.into(),
                align_y: Vertical::Center,
                ..CanvasText::default()
            });
        }

        // Animated Outer Value Arc for Volume / Brightness
        if let Some(wedge @ (Wedge::Volume | Wedge::Brightness)) = self.state.active_wedge {
            let (start_deg, pct) = match wedge {
                Wedge::Volume => (2.0, self.state.anim.displayed_volume),
                Wedge::Brightness => (62.0, self.state.anim.displayed_brightness),
                _ => unreachable!(),
            };
            let track = arc_stroke(center, r_val, start_deg, start_deg + 56.0);
            frame.stroke(
                &track,
                Stroke::default()
                    .with_color(with_alpha(MattePalette::BORDER, t))
                    .with_width(6.0)
                    .with_line_cap(canvas::LineCap::Round),
            );
            if pct > 0.5 {
                let sweep = 56.0 * (pct.clamp(0.0, 100.0) / 100.0);
                let fill_arc = arc_stroke(center, r_val, start_deg, start_deg + sweep);
                frame.stroke(
                    &fill_arc,
                    Stroke::default()
                        .with_color(with_alpha(MattePalette::ACCENT, t))
                        .with_width(6.0)
                        .with_line_cap(canvas::LineCap::Round),
                );
            }
        }

        // Animated Concentric 3-Segment Power Profile Sub-Arc
        let p_t = self.state.anim.power_arc_t.clamp(0.0, 1.0);
        if p_t > 0.02 {
            let s_in = SUBARC_INNER * scale;
            let s_out = (SUBARC_INNER + (SUBARC_OUTER - SUBARC_INNER) * p_t) * scale;
            let segments: [(PowerProfile, f32, f32); 3] = [
                (PowerProfile::Performance, 121.0, 139.0),
                (PowerProfile::Balanced, 141.0, 159.0),
                (PowerProfile::PowerSaver, 161.0, 179.0),
            ];
            for (prof, s_deg, e_deg) in segments {
                let is_active = self.state.selected_power_profile() == prof;
                let p = annular_sector(center, s_in, s_out, s_deg, e_deg);
                frame.fill(
                    &p,
                    with_alpha(
                        if is_active {
                            MattePalette::ACCENT
                        } else {
                            MattePalette::SURFACE
                        },
                        p_t * t,
                    ),
                );
                frame.stroke(
                    &p,
                    Stroke::default()
                        .with_color(with_alpha(
                            if is_active {
                                MattePalette::ACCENT
                            } else {
                                MattePalette::BORDER
                            },
                            p_t * t,
                        ))
                        .with_width(if is_active { 1.4 } else { 1.2 }),
                );
                let mid = ((s_deg + e_deg) / 2.0).to_radians();
                let r = (s_in + s_out) / 2.0;
                frame.fill_text(CanvasText {
                    content: prof.short_label().to_string(),
                    position: Point::new(center.x + r * mid.cos(), center.y + r * mid.sin()),
                    color: with_alpha(
                        if is_active {
                            MattePalette::ON_ACCENT
                        } else {
                            MattePalette::MUTED
                        },
                        p_t * t,
                    ),
                    size: 11.5.into(),
                    align_x: Horizontal::Center.into(),
                    align_y: Vertical::Center,
                    ..CanvasText::default()
                });
            }
        }

        vec![frame.into_geometry()]
    }
}

fn draw_wedge_icon(frame: &mut canvas::Frame, wedge: Wedge, c: Point, color: Color) {
    let stroke = Stroke::default()
        .with_color(color)
        .with_width(1.7)
        .with_line_cap(canvas::LineCap::Round)
        .with_line_join(canvas::LineJoin::Round);

    match wedge {
        Wedge::Wifi => {
            for r in [5.5, 9.5, 13.5] {
                let a = arc_stroke(Point::new(c.x, c.y + 6.0), r, 225.0, 315.0);
                frame.stroke(&a, stroke);
            }
            frame.fill(&Path::circle(Point::new(c.x, c.y + 6.0), 1.6), color);
        }
        Wedge::Bluetooth => {
            let p = Path::new(|b| {
                b.move_to(Point::new(c.x - 4.5, c.y - 4.5));
                b.line_to(Point::new(c.x + 4.5, c.y + 4.5));
                b.line_to(Point::new(c.x, c.y + 9.0));
                b.line_to(Point::new(c.x, c.y - 9.0));
                b.line_to(Point::new(c.x + 4.5, c.y - 4.5));
                b.line_to(Point::new(c.x - 4.5, c.y + 4.5));
            });
            frame.stroke(&p, stroke);
        }
        Wedge::Volume => {
            let spk = Path::new(|b| {
                b.move_to(Point::new(c.x - 9.0, c.y - 3.0));
                b.line_to(Point::new(c.x - 5.0, c.y - 3.0));
                b.line_to(Point::new(c.x, c.y - 7.5));
                b.line_to(Point::new(c.x, c.y + 7.5));
                b.line_to(Point::new(c.x - 5.0, c.y + 3.0));
                b.line_to(Point::new(c.x - 9.0, c.y + 3.0));
                b.close();
            });
            frame.stroke(&spk, stroke);
            frame.stroke(&arc_stroke(Point::new(c.x + 1.0, c.y), 5.0, -45.0, 45.0), stroke);
            frame.stroke(&arc_stroke(Point::new(c.x + 1.0, c.y), 9.0, -50.0, 50.0), stroke);
        }
        Wedge::Brightness => {
            frame.stroke(&Path::circle(c, 4.5), stroke);
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                let ray = Path::line(
                    Point::new(c.x + 7.2 * a.cos(), c.y + 7.2 * a.sin()),
                    Point::new(c.x + 10.2 * a.cos(), c.y + 10.2 * a.sin()),
                );
                frame.stroke(&ray, stroke);
            }
        }
        Wedge::Power => {
            let bolt = Path::new(|b| {
                b.move_to(Point::new(c.x + 1.5, c.y - 9.5));
                b.line_to(Point::new(c.x - 6.0, c.y + 1.0));
                b.line_to(Point::new(c.x, c.y + 1.0));
                b.line_to(Point::new(c.x - 1.5, c.y + 9.5));
                b.line_to(Point::new(c.x + 6.0, c.y - 1.0));
                b.line_to(Point::new(c.x, c.y - 1.0));
                b.close();
            });
            frame.stroke(&bolt, stroke);
        }
        Wedge::Dnd => {
            let bell = Path::new(|b| {
                b.move_to(Point::new(c.x - 6.0, c.y + 4.0));
                b.line_to(Point::new(c.x - 5.0, c.y - 3.0));
                b.line_to(Point::new(c.x, c.y - 7.5));
                b.line_to(Point::new(c.x + 5.0, c.y - 3.0));
                b.line_to(Point::new(c.x + 6.0, c.y + 4.0));
                b.close();
            });
            frame.stroke(&bell, stroke);
            frame.stroke(
                &Path::line(
                    Point::new(c.x - 8.0, c.y - 7.5),
                    Point::new(c.x + 8.0, c.y + 7.5),
                ),
                stroke,
            );
        }
    }
}

fn with_alpha(c: Color, alpha: f32) -> Color {
    Color {
        a: c.a * alpha.clamp(0.0, 1.0),
        ..c
    }
}

fn circular_arc_to(
    builder: &mut canvas::path::Builder,
    center: Point,
    radius: f32,
    start: f32,
    end: f32,
) {
    let start = start.to_radians();
    let end = end.to_radians();
    let k = 4.0 / 3.0 * ((end - start) / 4.0).tan();
    builder.bezier_curve_to(
        Point::new(
            center.x + radius * (start.cos() - k * start.sin()),
            center.y + radius * (start.sin() + k * start.cos()),
        ),
        Point::new(
            center.x + radius * (end.cos() + k * end.sin()),
            center.y + radius * (end.sin() - k * end.cos()),
        ),
        Point::new(center.x + radius * end.cos(), center.y + radius * end.sin()),
    );
}

fn annular_sector(center: Point, r_in: f32, r_out: f32, start_deg: f32, end_deg: f32) -> Path {
    Path::new(|builder| {
        builder.move_to(Point::new(
            center.x + r_out * start_deg.to_radians().cos(),
            center.y + r_out * start_deg.to_radians().sin(),
        ));
        circular_arc_to(builder, center, r_out, start_deg, end_deg);
        builder.line_to(Point::new(
            center.x + r_in * end_deg.to_radians().cos(),
            center.y + r_in * end_deg.to_radians().sin(),
        ));
        circular_arc_to(builder, center, r_in, end_deg, start_deg);
        builder.close();
    })
}

fn arc_stroke(center: Point, radius: f32, start_deg: f32, end_deg: f32) -> Path {
    Path::new(|builder| {
        builder.arc(Arc {
            center,
            radius,
            start_angle: Radians(start_deg.to_radians()),
            end_angle: Radians(end_deg.to_radians()),
        });
    })
}
