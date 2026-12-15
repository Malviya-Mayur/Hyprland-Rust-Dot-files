use hyprshell_core::{
    ArrowDir, BluetoothSubView, HubTab, IpcCommand, IslandMode, LauncherKind, MediaCommand,
    PowerProfile, ShellConfig, ShellMessage, ShellState, Wedge, WifiSubView, socket_path,
};
use hyprshell_services::{
    audio, bluetooth, brightness, hyprland, launcher, monitor, mpris, network, power, session,
};
use hyprshell_theme::transparent_window_style;
use iced::keyboard::{self, Key, key::Named};
use iced::mouse;
use iced::window::Id;
use iced::{Element, Event, Subscription, Task, Theme, event, time};
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer};
use iced_layershell::settings::{LayerShellSettings, NewLayerShellSettings, Settings};
use iced_layershell::to_layer_message;
use std::collections::HashMap;
use std::time::Duration;
use tokio::io::AsyncBufReadExt;
use tokio::net::UnixListener;
use tracing::{info, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SurfaceRole {
    Workspaces,
    Island,
    RadialRing,
}

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
enum DaemonMsg {
    Shell(ShellMessage),
    Ipc(IpcCommand),
    IcedEvent(Event),
    CursorPolled(f32, f32),
    Noop,
}

struct HyprShellDaemon {
    state: ShellState,
    surfaces: HashMap<Id, SurfaceRole>,
    ring_surface_id: Option<Id>,
    island_surface_id: Option<Id>,
    super_held: bool,
}

fn main() -> Result<(), iced_layershell::Error> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "hyprshell_daemon=info".into()),
        )
        .init();

    info!("Starting hyprshell-daemon (Pure Rust · iced + iced_layershell · Transparent Alpha)");

    iced_layershell::build_pattern::daemon(
        HyprShellDaemon::namespace,
        HyprShellDaemon::update,
        HyprShellDaemon::view,
    )
    .theme(|_| Theme::Dark)
    .style(|_state, theme| transparent_window_style(theme))
    .subscription(HyprShellDaemon::subscription)
    .settings(Settings {
        layer_settings: LayerShellSettings {
            size: Some((30, 144)),
            anchor: Anchor::Right,
            layer: Layer::Top,
            exclusive_zone: 0,
            keyboard_interactivity: KeyboardInteractivity::None,
            ..Default::default()
        },
        ..Default::default()
    })
    .run_with(HyprShellDaemon::boot)
}

fn island_surface_size(mode: IslandMode) -> (u32, u32) {
    match mode {
        // Compact tight bounding box when idle so clicks outside the pill pass through to desktop apps
        IslandMode::Idle => (156, 68),
        IslandMode::Hub => (504, 384),
        IslandMode::Search => (596, 412),
    }
}

impl HyprShellDaemon {
    fn namespace(&self) -> String {
        String::from("hyprshell")
    }

    fn boot() -> (Self, Task<DaemonMsg>) {
        let config = ShellConfig::load_or_default();
        let mut state = ShellState::new(config.clone());
        state.launcher_entries = launcher::scan_entries(&config);
        if let Ok(b) = brightness::get_brightness_pct() {
            state.brightness_pct = b;
            state.anim.displayed_brightness = b as f32;
        }

        let island_id = Id::unique();
        let mut surfaces = HashMap::new();
        surfaces.insert(island_id, SurfaceRole::Island);

        let daemon = Self {
            state,
            surfaces,
            ring_surface_id: None,
            island_surface_id: Some(island_id),
            super_held: false,
        };

        let spawn_island = Task::done(DaemonMsg::NewLayerShell {
            id: island_id,
            settings: NewLayerShellSettings {
                size: Some(island_surface_size(IslandMode::Idle)),
                anchor: Anchor::Bottom,
                layer: Layer::Top,
                exclusive_zone: Some(0),
                keyboard_interactivity: KeyboardInteractivity::OnDemand,
                ..Default::default()
            },
        });

        let initial_sync = Task::batch([
            spawn_island,
            Task::perform(audio::get_volume(), |res| match res {
                Ok((volume, muted)) => DaemonMsg::Shell(ShellMessage::AudioSynced { volume, muted }),
                Err(_) => DaemonMsg::Noop,
            }),
            Task::perform(network::list_wifi_networks(), |res| match res {
                Ok(nets) => DaemonMsg::Shell(ShellMessage::WifiNetworksSynced(nets)),
                Err(_) => DaemonMsg::Noop,
            }),
            Task::perform(hyprland::query_workspaces(), |res| match res {
                Ok((active, occupied)) => {
                    DaemonMsg::Shell(ShellMessage::WorkspacesSynced { active, occupied })
                }
                Err(_) => DaemonMsg::Noop,
            }),
        ]);

        (daemon, initial_sync)
    }

    fn sync_island_surface(&self) -> Task<DaemonMsg> {
        let Some(id) = self.island_surface_id else {
            return Task::none();
        };
        Task::done(DaemonMsg::SizeChange {
            id,
            size: island_surface_size(self.state.island_mode),
        })
    }

    fn spawn_or_close_ring(&mut self, open: bool) -> Task<DaemonMsg> {
        self.state.ring_open = open;
        if open {
            if self.ring_surface_id.is_some() {
                return Task::none();
            }
            self.state.anim.ring_open_t = 0.0;
            let id = Id::unique();
            self.ring_surface_id = Some(id);
            self.surfaces.insert(id, SurfaceRole::RadialRing);
            Task::done(DaemonMsg::NewLayerShell {
                id,
                settings: NewLayerShellSettings {
                    size: None, // Full transparent overlay scrim with centered 640x640 ring
                    anchor: Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
                    layer: Layer::Overlay,
                    exclusive_zone: Some(-1),
                    keyboard_interactivity: KeyboardInteractivity::Exclusive,
                    ..Default::default()
                },
            })
        } else if let Some(id) = self.ring_surface_id.take() {
            self.surfaces.remove(&id);
            self.state.active_wedge = None;
            self.state.anim.ring_open_t = 0.0;
            self.state.anim.power_arc_t = 0.0;
            Task::done(DaemonMsg::RemoveWindow(id))
        } else {
            Task::none()
        }
    }

    fn update(&mut self, msg: DaemonMsg) -> Task<DaemonMsg> {
        match msg {
            DaemonMsg::Noop => Task::none(),
            DaemonMsg::Ipc(cmd) => self.handle_ipc(cmd),
            DaemonMsg::CursorPolled(x, y) => {
                if !self.state.gesture_armed || self.state.ring_open {
                    return Task::none();
                }
                match self.state.gesture_origin {
                    None => {
                        self.state.gesture_origin = Some((x, y));
                        Task::none()
                    }
                    Some((ox, oy)) => {
                        let dx = x - ox;
                        let dy = y - oy;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist >= self.state.config.gesture.mouse_deadzone_px {
                            let angle_deg = dy.atan2(dx).to_degrees();
                            self.state.focused_wedge = Wedge::from_angle_deg(angle_deg);
                            self.state.gesture_armed = false;
                            self.state.gesture_origin = None;
                            return self.spawn_or_close_ring(true);
                        }
                        Task::none()
                    }
                }
            }
            DaemonMsg::IcedEvent(ev) => self.handle_iced_event(ev),
            DaemonMsg::Shell(shell_msg) => self.handle_shell(shell_msg),
            _ => Task::none(),
        }
    }

    fn handle_ipc(&mut self, cmd: IpcCommand) -> Task<DaemonMsg> {
        match cmd {
            IpcCommand::ToggleRing => {
                let next = !self.state.ring_open;
                self.spawn_or_close_ring(next)
            }
            IpcCommand::RingArrow { dir } => {
                self.handle_shell(ShellMessage::RingArrowTriggered(dir))
            }
            IpcCommand::RingArmGesture => {
                self.state.gesture_armed = true;
                self.state.gesture_origin = None;
                Task::none()
            }
            IpcCommand::RingDisarmGesture => {
                self.state.gesture_armed = false;
                self.state.gesture_origin = None;
                Task::none()
            }
            IpcCommand::ToggleSearch => {
                let next = if self.state.island_mode == IslandMode::Search {
                    IslandMode::Idle
                } else {
                    IslandMode::Search
                };
                self.state.island_mode = next;
                self.state.search_query.clear();
                self.state.search_selected_idx = 0;
                self.sync_island_surface()
            }
            IpcCommand::ToggleHub => self.handle_shell(ShellMessage::ToggleHub),
            IpcCommand::SwitchWorkspace { id } => {
                self.handle_shell(ShellMessage::SwitchWorkspace(id))
            }
            IpcCommand::WorkspaceStep { delta } => {
                self.handle_shell(ShellMessage::StepWorkspace(delta))
            }
            IpcCommand::Media { action } => self.handle_shell(ShellMessage::MediaControl(action)),
            IpcCommand::Ping => Task::none(),
        }
    }

    fn handle_iced_event(&mut self, ev: Event) -> Task<DaemonMsg> {
        match ev {
            Event::Keyboard(keyboard::Event::ModifiersChanged(mods)) => {
                self.super_held = mods.logo();
                Task::none()
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if self.state.workspace_hovered && self.super_held {
                    let y = match delta {
                        mouse::ScrollDelta::Lines { y, .. } => y,
                        mouse::ScrollDelta::Pixels { y, .. } => y,
                    };
                    let step = if y < 0.0 { 1 } else { -1 };
                    return self.handle_shell(ShellMessage::StepWorkspace(step));
                }
                Task::none()
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => match key {
                Key::Named(Named::Escape) => self.handle_shell(ShellMessage::DismissOverlays),
                Key::Named(Named::ArrowDown) if self.state.island_mode == IslandMode::Search => {
                    self.handle_shell(ShellMessage::SearchMoveSelection(1))
                }
                Key::Named(Named::ArrowUp) if self.state.island_mode == IslandMode::Search => {
                    self.handle_shell(ShellMessage::SearchMoveSelection(-1))
                }
                Key::Named(Named::ArrowRight) | Key::Named(Named::ArrowUp)
                    if self.state.ring_open =>
                {
                    match self.state.active_wedge {
                        Some(Wedge::Volume) => self.handle_shell(ShellMessage::SetVolume(
                            (self.state.volume_pct + 5).min(100),
                        )),
                        Some(Wedge::Brightness) => self.handle_shell(ShellMessage::SetBrightness(
                            (self.state.brightness_pct + 5).min(100),
                        )),
                        Some(Wedge::Power) => {
                            let idx = PowerProfile::ALL
                                .iter()
                                .position(|p| *p == self.state.power_profile)
                                .unwrap_or(1);
                            let next = PowerProfile::ALL[(idx + 1) % PowerProfile::ALL.len()];
                            self.handle_shell(ShellMessage::SetPowerProfile(next))
                        }
                        None => {
                            let next = Wedge::ALL[(self.state.focused_wedge.index() + 1) % 6];
                            self.state.focused_wedge = next;
                            Task::none()
                        }
                        _ => Task::none(),
                    }
                }
                Key::Named(Named::ArrowLeft) | Key::Named(Named::ArrowDown)
                    if self.state.ring_open =>
                {
                    match self.state.active_wedge {
                        Some(Wedge::Volume) => self.handle_shell(ShellMessage::SetVolume(
                            self.state.volume_pct.saturating_sub(5),
                        )),
                        Some(Wedge::Brightness) => self.handle_shell(ShellMessage::SetBrightness(
                            self.state.brightness_pct.saturating_sub(5).max(5),
                        )),
                        Some(Wedge::Power) => {
                            let idx = PowerProfile::ALL
                                .iter()
                                .position(|p| *p == self.state.power_profile)
                                .unwrap_or(1);
                            let next = PowerProfile::ALL
                                [(idx + PowerProfile::ALL.len() - 1) % PowerProfile::ALL.len()];
                            self.handle_shell(ShellMessage::SetPowerProfile(next))
                        }
                        None => {
                            let next = Wedge::ALL[(self.state.focused_wedge.index() + 5) % 6];
                            self.state.focused_wedge = next;
                            Task::none()
                        }
                        _ => Task::none(),
                    }
                }
                Key::Named(Named::Enter) if self.state.ring_open && self.state.active_wedge.is_none() => {
                    let w = self.state.focused_wedge;
                    self.handle_shell(ShellMessage::SelectWedge(w))
                }
                Key::Named(Named::Backspace) if self.state.ring_open => {
                    self.state.active_wedge = None;
                    Task::none()
                }
                Key::Character(ref ch) if self.state.ring_open => match ch.as_str() {
                    "m" | "M" if self.state.active_wedge == Some(Wedge::Volume) => {
                        self.handle_shell(ShellMessage::ToggleMute)
                    }
                    "1" => self.handle_shell(ShellMessage::SelectWedge(Wedge::Wifi)),
                    "2" => self.handle_shell(ShellMessage::SelectWedge(Wedge::Bluetooth)),
                    "3" => self.handle_shell(ShellMessage::SelectWedge(Wedge::Volume)),
                    "4" => self.handle_shell(ShellMessage::SelectWedge(Wedge::Brightness)),
                    "5" => self.handle_shell(ShellMessage::SelectWedge(Wedge::Power)),
                    "6" => self.handle_shell(ShellMessage::SelectWedge(Wedge::Dnd)),
                    _ => Task::none(),
                },
                _ => Task::none(),
            },
            _ => Task::none(),
        }
    }

    fn handle_shell(&mut self, msg: ShellMessage) -> Task<DaemonMsg> {
        match msg {
            ShellMessage::AnimationTick => {
                self.state.step_animations(0.016);
                Task::none()
            }
            ShellMessage::ToggleRing => {
                let next = !self.state.ring_open;
                self.spawn_or_close_ring(next)
            }
            ShellMessage::RingArrowTriggered(dir) => {
                let step: isize = match dir {
                    ArrowDir::Right | ArrowDir::Down => 1,
                    ArrowDir::Left | ArrowDir::Up => -1,
                };
                if !self.state.ring_open {
                    self.state.focused_wedge = match dir {
                        ArrowDir::Up => Wedge::Wifi,
                        ArrowDir::Right => Wedge::Volume,
                        ArrowDir::Down => Wedge::Brightness,
                        ArrowDir::Left => Wedge::Power,
                    };
                    return self.spawn_or_close_ring(true);
                }
                let idx = self.state.focused_wedge.index() as isize;
                let len = Wedge::ALL.len() as isize;
                let next = Wedge::ALL[((idx + step + len) % len) as usize];
                self.state.focused_wedge = next;
                self.state.active_wedge = Some(next);
                Task::none()
            }
            ShellMessage::DismissOverlays => {
                if self.state.island_mode != IslandMode::Idle {
                    self.state.island_mode = IslandMode::Idle;
                    self.state.search_query.clear();
                    return self.sync_island_surface();
                }
                if self.state.ring_open {
                    if self.state.active_wedge == Some(Wedge::Wifi)
                        && self.state.wifi_view != WifiSubView::List
                    {
                        self.state.wifi_view = WifiSubView::List;
                        return Task::none();
                    }
                    if self.state.active_wedge == Some(Wedge::Bluetooth)
                        && self.state.bt_view != BluetoothSubView::List
                    {
                        self.state.bt_view = BluetoothSubView::List;
                        return Task::none();
                    }
                    if self.state.active_wedge.is_some() {
                        self.state.active_wedge = None;
                        return Task::none();
                    }
                    return self.spawn_or_close_ring(false);
                }
                Task::none()
            }
            ShellMessage::SwitchWorkspace(id) => {
                let target = id.clamp(1, self.state.config.workspaces.count);
                self.state.active_workspace = target;
                Task::perform(hyprland::dispatch_workspace(target), |_| DaemonMsg::Noop)
            }
            ShellMessage::StepWorkspace(delta) => {
                let count = self.state.config.workspaces.count.max(1);
                let next = ((self.state.active_workspace - 1 + i32::from(delta)).rem_euclid(count))
                    + 1;
                self.handle_shell(ShellMessage::SwitchWorkspace(next))
            }
            ShellMessage::WorkspaceHovered(h) => {
                self.state.workspace_hovered = h;
                Task::none()
            }
            ShellMessage::WorkspacesSynced { active, occupied } => {
                self.state.active_workspace = active;
                for ws in &mut self.state.workspaces {
                    if let Some((_, count)) = occupied.iter().find(|(id, _)| *id == ws.id) {
                        ws.occupied = *count > 0 || ws.id == active;
                        ws.window_count = *count;
                    } else {
                        ws.occupied = ws.id == active;
                        ws.window_count = 0;
                    }
                }
                Task::none()
            }
            ShellMessage::SelectWedge(wedge) => {
                self.state.focused_wedge = wedge;
                if wedge == Wedge::Dnd {
                    return self.handle_shell(ShellMessage::ToggleDnd);
                }
                self.state.active_wedge = Some(wedge);
                match wedge {
                    Wedge::Wifi => {
                        self.state.wifi_view = WifiSubView::List;
                        Task::perform(network::list_wifi_networks(), |res| match res {
                            Ok(nets) => DaemonMsg::Shell(ShellMessage::WifiNetworksSynced(nets)),
                            Err(_) => DaemonMsg::Noop,
                        })
                    }
                    Wedge::Bluetooth => {
                        self.state.bt_view = BluetoothSubView::List;
                        Task::perform(
                            async {
                                let conn = zbus::Connection::system().await?;
                                bluetooth::list_devices(&conn).await
                            },
                            |res| match res {
                                Ok(devs) => DaemonMsg::Shell(ShellMessage::BluetoothSynced(devs)),
                                Err(_) => DaemonMsg::Noop,
                            },
                        )
                    }
                    _ => Task::none(),
                }
            }
            ShellMessage::SetVolume(pct) => {
                self.state.muted = false;
                self.state.volume_pct = pct.min(100);
                Task::perform(audio::set_volume(self.state.volume_pct), |_| DaemonMsg::Noop)
            }
            ShellMessage::ToggleMute => {
                self.state.muted = !self.state.muted;
                Task::perform(audio::toggle_mute(), |_| DaemonMsg::Noop)
            }
            ShellMessage::AudioSynced { volume, muted } => {
                self.state.volume_pct = volume;
                self.state.muted = muted;
                Task::none()
            }
            ShellMessage::SetBrightness(pct) => {
                self.state.brightness_pct = pct.clamp(1, 100);
                Task::perform(
                    brightness::set_brightness_pct(self.state.brightness_pct),
                    |_| DaemonMsg::Noop,
                )
            }
            ShellMessage::BrightnessSynced(pct) => {
                self.state.brightness_pct = pct;
                Task::none()
            }
            ShellMessage::SetPowerProfile(prof) => {
                self.state.power_profile = prof;
                Task::perform(
                    async move {
                        let conn = zbus::Connection::system().await?;
                        power::set_profile(&conn, prof).await
                    },
                    |_| DaemonMsg::Noop,
                )
            }
            ShellMessage::PowerProfileSynced(prof) => {
                self.state.power_profile = prof;
                Task::none()
            }
            ShellMessage::ToggleDnd => {
                self.state.dnd_enabled = !self.state.dnd_enabled;
                self.state.active_wedge = Some(Wedge::Dnd);
                let backend = self.state.config.notifications.dnd_backend.clone();
                let enabled = self.state.dnd_enabled;
                Task::perform(session::set_dnd(&backend, enabled), |_| DaemonMsg::Noop)
            }
            ShellMessage::WifiNetworksSynced(nets) => {
                self.state.wifi_networks = nets;
                Task::none()
            }
            ShellMessage::WifiSelect(ssid) => {
                if let Some(net) = self.state.wifi_networks.iter().find(|n| n.ssid == ssid) {
                    if net.active {
                        self.state.wifi_view = WifiSubView::Detail;
                        return Task::none();
                    } else if net.saved {
                        return Task::perform(
                            async move {
                                let _ = network::connect_saved(&ssid).await;
                                network::list_wifi_networks().await
                            },
                            |res| match res {
                                Ok(nets) => DaemonMsg::Shell(ShellMessage::WifiNetworksSynced(nets)),
                                Err(_) => DaemonMsg::Noop,
                            },
                        );
                    } else {
                        self.state.wifi_pending_ssid = Some(ssid);
                        self.state.wifi_password_input.clear();
                        self.state.wifi_view = WifiSubView::Password;
                        return Task::none();
                    }
                }
                Task::none()
            }
            ShellMessage::WifiBack => {
                self.state.wifi_view = WifiSubView::List;
                Task::none()
            }
            ShellMessage::WifiPasswordChanged(v) => {
                self.state.wifi_password_input = v;
                Task::none()
            }
            ShellMessage::WifiToggleShowPassword => {
                self.state.wifi_show_password = !self.state.wifi_show_password;
                Task::none()
            }
            ShellMessage::WifiSubmitPassword => {
                let Some(ssid) = self.state.wifi_pending_ssid.clone() else {
                    return Task::none();
                };
                let pass = self.state.wifi_password_input.clone();
                self.state.wifi_view = WifiSubView::List;
                Task::perform(
                    async move {
                        let _ = network::connect_with_password(&ssid, &pass).await;
                        network::list_wifi_networks().await
                    },
                    |res| match res {
                        Ok(nets) => DaemonMsg::Shell(ShellMessage::WifiNetworksSynced(nets)),
                        Err(_) => DaemonMsg::Noop,
                    },
                )
            }
            ShellMessage::WifiDisconnect(ssid) => {
                self.state.wifi_view = WifiSubView::List;
                Task::perform(
                    async move {
                        let _ = network::disconnect(&ssid).await;
                        network::list_wifi_networks().await
                    },
                    |res| match res {
                        Ok(nets) => DaemonMsg::Shell(ShellMessage::WifiNetworksSynced(nets)),
                        Err(_) => DaemonMsg::Noop,
                    },
                )
            }
            ShellMessage::WifiForget(ssid) => {
                self.state.wifi_view = WifiSubView::List;
                Task::perform(
                    async move {
                        let _ = network::forget(&ssid).await;
                        network::list_wifi_networks().await
                    },
                    |res| match res {
                        Ok(nets) => DaemonMsg::Shell(ShellMessage::WifiNetworksSynced(nets)),
                        Err(_) => DaemonMsg::Noop,
                    },
                )
            }
            ShellMessage::BluetoothSynced(devs) => {
                self.state.bt_devices = devs;
                Task::none()
            }
            ShellMessage::BluetoothSelect(addr) => {
                let is_connected = self
                    .state
                    .bt_devices
                    .iter()
                    .find(|d| d.address == addr)
                    .map(|d| d.connected)
                    .unwrap_or(false);
                if is_connected {
                    self.state.bt_detail_addr = Some(addr);
                    self.state.bt_view = BluetoothSubView::Detail;
                    Task::none()
                } else {
                    Task::perform(
                        async move {
                            let conn = zbus::Connection::system().await?;
                            let _ = bluetooth::connect_device(&conn, &addr).await;
                            bluetooth::list_devices(&conn).await
                        },
                        |res| match res {
                            Ok(devs) => DaemonMsg::Shell(ShellMessage::BluetoothSynced(devs)),
                            Err(_) => DaemonMsg::Noop,
                        },
                    )
                }
            }
            ShellMessage::BluetoothBack => {
                self.state.bt_view = BluetoothSubView::List;
                Task::none()
            }
            ShellMessage::BluetoothDisconnect(addr) => {
                self.state.bt_view = BluetoothSubView::List;
                Task::perform(
                    async move {
                        let conn = zbus::Connection::system().await?;
                        let _ = bluetooth::disconnect_device(&conn, &addr).await;
                        bluetooth::list_devices(&conn).await
                    },
                    |res| match res {
                        Ok(devs) => DaemonMsg::Shell(ShellMessage::BluetoothSynced(devs)),
                        Err(_) => DaemonMsg::Noop,
                    },
                )
            }
            ShellMessage::BluetoothForget(addr) => {
                self.state.bt_view = BluetoothSubView::List;
                Task::perform(
                    async move {
                        let conn = zbus::Connection::system().await?;
                        let _ = bluetooth::remove_device(&conn, &addr).await;
                        bluetooth::list_devices(&conn).await
                    },
                    |res| match res {
                        Ok(devs) => DaemonMsg::Shell(ShellMessage::BluetoothSynced(devs)),
                        Err(_) => DaemonMsg::Noop,
                    },
                )
            }
            ShellMessage::ToggleHub => {
                if self.state.island_mode == IslandMode::Hub {
                    self.state.island_mode = IslandMode::Idle;
                } else {
                    self.state.island_mode = IslandMode::Hub;
                    self.state.hub_tab = if self.state.any_media_playing() {
                        HubTab::Media
                    } else {
                        HubTab::Calendar
                    };
                }
                self.sync_island_surface()
            }
            ShellMessage::SetIslandMode(mode) => {
                self.state.island_mode = mode;
                self.sync_island_surface()
            }
            ShellMessage::SetHubTab(tab) => {
                self.state.hub_tab = tab;
                Task::none()
            }
            ShellMessage::CalendarPrevMonth => {
                if self.state.cal_month == 1 {
                    self.state.cal_month = 12;
                    self.state.cal_year -= 1;
                } else {
                    self.state.cal_month -= 1;
                }
                Task::none()
            }
            ShellMessage::CalendarNextMonth => {
                if self.state.cal_month == 12 {
                    self.state.cal_month = 1;
                    self.state.cal_year += 1;
                } else {
                    self.state.cal_month += 1;
                }
                Task::none()
            }
            ShellMessage::MediaPlayersSynced(players) => {
                self.state.media_players = players;
                if self.state.active_player_idx >= self.state.media_players.len() {
                    self.state.active_player_idx = 0;
                }
                Task::none()
            }
            ShellMessage::SelectMediaPlayer(idx) => {
                if idx < self.state.media_players.len() {
                    self.state.active_player_idx = idx;
                }
                Task::none()
            }
            ShellMessage::MediaControl(action) => {
                if action == MediaCommand::CyclePlayer {
                    if !self.state.media_players.is_empty() {
                        self.state.active_player_idx =
                            (self.state.active_player_idx + 1) % self.state.media_players.len();
                    }
                    return Task::none();
                }
                let Some(bus_name) = self.state.active_media_player().map(|p| p.bus_name.clone())
                else {
                    return Task::none();
                };
                Task::perform(
                    async move {
                        let conn = zbus::Connection::session().await?;
                        let _ = mpris::control_player(&conn, &bus_name, action).await;
                        mpris::list_players(&conn).await
                    },
                    |res| match res {
                        Ok(players) => DaemonMsg::Shell(ShellMessage::MediaPlayersSynced(players)),
                        Err(_) => DaemonMsg::Noop,
                    },
                )
            }
            ShellMessage::MetricsSampled(m) => {
                self.state.metrics = m;
                Task::none()
            }
            ShellMessage::TriggerPowerAction(act) => {
                self.state.island_mode = IslandMode::Idle;
                let resize = self.sync_island_surface();
                let exec = Task::perform(
                    async move {
                        let conn = zbus::Connection::system().await?;
                        session::execute_power_action(&conn, act).await
                    },
                    |_| DaemonMsg::Noop,
                );
                Task::batch([resize, exec])
            }
            ShellMessage::SetSearchTab(tab) => {
                self.state.search_tab = tab;
                self.state.search_selected_idx = 0;
                Task::none()
            }
            ShellMessage::SearchQueryChanged(q) => {
                self.state.search_query = q;
                self.state.search_selected_idx = 0;
                Task::none()
            }
            ShellMessage::SearchPrefixCommand => {
                if !self.state.search_query.starts_with('>') {
                    self.state.search_query.insert(0, '>');
                }
                self.state.search_selected_idx = 0;
                Task::none()
            }
            ShellMessage::SearchMoveSelection(delta) => {
                let len = self.state.filtered_launcher_entries().len();
                if len > 0 {
                    let cur = self.state.search_selected_idx as isize;
                    self.state.search_selected_idx =
                        ((cur + delta as isize).rem_euclid(len as isize)) as usize;
                }
                Task::none()
            }
            ShellMessage::SearchExecute(idx) => {
                let entries = self.state.filtered_launcher_entries();
                let Some(entry) = entries.get(idx).cloned() else {
                    return Task::none();
                };
                self.state.island_mode = IslandMode::Idle;
                self.state.search_query.clear();
                let resize = self.sync_island_surface();

                if entry.kind == LauncherKind::Calculator {
                    return Task::batch([
                        resize,
                        Task::perform(session::copy_to_clipboard(&entry.exec), |_| {
                            DaemonMsg::Noop
                        }),
                    ]);
                }
                if entry.exec == "internal:toggle-ring" {
                    let next = !self.state.ring_open;
                    return Task::batch([resize, self.spawn_or_close_ring(next)]);
                }
                if entry.exec == "internal:media-toggle" {
                    return Task::batch([
                        resize,
                        self.handle_shell(ShellMessage::MediaControl(MediaCommand::PlayPause)),
                    ]);
                }

                Task::batch([
                    resize,
                    Task::perform(hyprland::dispatch_exec(&entry.exec), |_| DaemonMsg::Noop),
                ])
            }
            ShellMessage::ClockTick => Task::batch([
                Task::perform(
                    async {
                        let conn = zbus::Connection::session().await?;
                        mpris::list_players(&conn).await
                    },
                    |res| match res {
                        Ok(players) => DaemonMsg::Shell(ShellMessage::MediaPlayersSynced(players)),
                        Err(_) => DaemonMsg::Noop,
                    },
                ),
                Task::perform(
                    async {
                        let mut mon = monitor::HardwareMonitor::new();
                        mon.sample(2.0)
                    },
                    |m| DaemonMsg::Shell(ShellMessage::MetricsSampled(m)),
                ),
            ]),
            _ => Task::none(),
        }
    }

    fn view(&self, window_id: Id) -> Element<'_, DaemonMsg> {
        let role = self
            .surfaces
            .get(&window_id)
            .copied()
            .unwrap_or(SurfaceRole::Workspaces);

        match role {
            SurfaceRole::Workspaces => {
                hyprshell_ui_workspaces::view(&self.state).map(DaemonMsg::Shell)
            }
            SurfaceRole::Island => hyprshell_ui_island::view(&self.state).map(DaemonMsg::Shell),
            SurfaceRole::RadialRing => hyprshell_ui_ring::view(&self.state).map(DaemonMsg::Shell),
        }
    }

    fn subscription(&self) -> Subscription<DaemonMsg> {
        let mut subs = vec![
            event::listen().map(DaemonMsg::IcedEvent),
            time::every(Duration::from_secs(2)).map(|_| DaemonMsg::Shell(ShellMessage::ClockTick)),
            Subscription::run(ipc_socket_stream),
            Subscription::run(hyprland_workspace_stream),
        ];

        // 60fps animation frame subscription ONLY while transitions or waveform are active (0% idle CPU).
        if self.state.needs_animation_frame() {
            subs.push(
                time::every(Duration::from_millis(16))
                    .map(|_| DaemonMsg::Shell(ShellMessage::AnimationTick)),
            );
        }

        // Poll cursor position ONLY while Super + Alt is actively held (0% idle CPU).
        if self.state.gesture_armed && !self.state.ring_open {
            subs.push(Subscription::run(cursor_gesture_stream));
        }

        Subscription::batch(subs)
    }
}

fn ipc_socket_stream() -> impl futures_util::Stream<Item = DaemonMsg> {
    iced::stream::channel(32, |mut output| async move {
        use futures_util::SinkExt;
        let path = socket_path();
        let _ = std::fs::remove_file(&path);
        let Ok(listener) = UnixListener::bind(&path) else {
            warn!("Failed to bind hyprshell IPC socket at {:?}", path);
            return;
        };
        info!("Listening on {:?}", path);

        loop {
            let Ok((stream, _)) = listener.accept().await else {
                continue;
            };
            let mut reader = tokio::io::BufReader::new(stream);
            let mut line = String::new();
            if reader.read_line(&mut line).await.is_ok() {
                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(line.trim()) {
                    let _ = output.send(DaemonMsg::Ipc(cmd)).await;
                }
            }
        }
    })
}

fn hyprland_workspace_stream() -> impl futures_util::Stream<Item = DaemonMsg> {
    iced::stream::channel(32, |mut output| async move {
        use futures_util::SinkExt;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        tokio::spawn(async move {
            let _ = hyprland::listen_workspace_events(tx).await;
        });
        while let Some((active, occupied)) = rx.recv().await {
            let _ = output
                .send(DaemonMsg::Shell(ShellMessage::WorkspacesSynced {
                    active,
                    occupied,
                }))
                .await;
        }
    })
}

fn cursor_gesture_stream() -> impl futures_util::Stream<Item = DaemonMsg> {
    iced::stream::channel(16, |mut output| async move {
        use futures_util::SinkExt;
        let mut ticker = tokio::time::interval(Duration::from_millis(16));
        loop {
            ticker.tick().await;
            if let Ok((x, y)) = hyprland::query_cursor_pos().await {
                let _ = output.send(DaemonMsg::CursorPolled(x, y)).await;
            }
        }
    })
}
