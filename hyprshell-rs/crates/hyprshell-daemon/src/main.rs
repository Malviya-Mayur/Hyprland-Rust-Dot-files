use hyprshell_core::{
    ArrowDir, BluetoothSubView, HubTab, IpcCommand, IslandMode, LauncherKind, MediaCommand,
    PowerProfile, SearchTab, ShellConfig, ShellMessage, ShellState, Wedge, WifiSubView, socket_path,
};
use hyprshell_services::{
    audio, bluetooth, brightness, hyprland, launcher, monitor, mpris, network, power, session,
};
use hyprshell_theme::transparent_window_style;
use iced::keyboard::{self, Key, key::Named};
use iced::mouse;
use iced::window::Id;
use iced::{Element, Event, Subscription, Task, Theme, event, time};
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings};
use iced_layershell::settings::{LayerShellSettings, Settings};
use iced_layershell::to_layer_message;
use std::collections::HashMap;
use std::time::Duration;
use tokio::io::AsyncBufReadExt;
use tokio::net::UnixListener;
use tracing::{info, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SurfaceRole {
    Workspaces,
    Island(IslandMode),
    RadialRing,
}

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
enum DaemonMsg {
    Shell(ShellMessage),
    Ipc(IpcCommand),
    IcedEvent(Event),
    SurfaceOpened(Id),
    PreparedIsland {
        mode: IslandMode,
        generation: u64,
        previous_window: Option<String>,
    },
    PowerProfileApplied(PowerProfile, bool, Result<(), String>),
    CursorPolled(f32, f32),
    Noop,
}

struct HyprShellDaemon {
    state: ShellState,
    surfaces: HashMap<Id, SurfaceRole>,
    ring_surface_id: Option<Id>,
    island_surface_id: Option<Id>,
    island_previous_window: Option<String>,
    island_transition_generation: u64,
    launcher_scroll: f32,
    launcher_scroll_target: f32,
    launcher_scroll_dragging: bool,
    super_held: bool,
    ring_scroll_remainder: f32,
}

fn main() -> Result<(), iced_layershell::Error> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "hyprshell_daemon=info".into()),
        )
        .init();

    info!("Starting hyprshell-daemon (Pure Rust · iced + iced_layershell · Transparent Alpha)");

    iced_layershell::daemon(
        HyprShellDaemon::boot,
        HyprShellDaemon::namespace,
        HyprShellDaemon::update,
        HyprShellDaemon::view,
    )
    .theme(Theme::Dark)
    .style(|_state, theme| transparent_window_style(theme))
    .subscription(HyprShellDaemon::subscription)
    .settings(Settings {
        antialiasing: true,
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
    .run()
}

fn island_surface_size(mode: IslandMode) -> (u32, u32) {
    match mode {
        // Compact tight bounding box when idle so clicks outside the pill pass through to desktop apps
        IslandMode::Idle => (156, 68),
        IslandMode::Hub => (504, 384),
        IslandMode::Search => (596, 360),
    }
}

impl HyprShellDaemon {
    fn namespace() -> String {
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
        surfaces.insert(island_id, SurfaceRole::Island(IslandMode::Idle));

        let daemon = Self {
            state,
            surfaces,
            ring_surface_id: None,
            island_surface_id: Some(island_id),
            island_previous_window: None,
            island_transition_generation: 0,
            launcher_scroll: 0.0,
            launcher_scroll_target: 0.0,
            launcher_scroll_dragging: false,
            super_held: false,
            ring_scroll_remainder: 0.0,
        };

        let spawn_island = Task::done(DaemonMsg::NewLayerShell {
            id: island_id,
            settings: NewLayerShellSettings {
                namespace: Some(hyprland::ISLAND_NAMESPACE.into()),
                size: Some(island_surface_size(IslandMode::Idle)),
                anchor: Anchor::Bottom,
                layer: Layer::Top,
                exclusive_zone: Some(0),
                keyboard_interactivity: KeyboardInteractivity::None,
                ..Default::default()
            },
        });

        let initial_sync = Task::batch([
            Task::perform(
                async {
                    let conn = zbus::Connection::system().await.ok()?;
                    power::get_profile(&conn).await.ok()
                },
                |profile| {
                    profile.map_or(DaemonMsg::Noop, |profile| {
                        DaemonMsg::Shell(ShellMessage::PowerProfileSynced(profile))
                    })
                },
            ),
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

    fn apply_power_profile(&self, profile: PowerProfile, close: bool) -> Task<DaemonMsg> {
        Task::perform(
            async move {
                let result: Result<(), Box<dyn std::error::Error + Send + Sync>> = async {
                    let conn = zbus::Connection::system().await?;
                    power::set_profile(&conn, profile).await?;
                    Ok(())
                }
                .await;
                result.map_err(|error| error.to_string())
            },
            move |result| DaemonMsg::PowerProfileApplied(profile, close, result),
        )
    }

    fn reset_launcher_scroll(&mut self) -> Task<DaemonMsg> {
        self.launcher_scroll = 0.0;
        self.launcher_scroll_target = 0.0;
        self.launcher_scroll_dragging = false;
        hyprshell_ui_island::scroll_to_offset(0.0)
    }

    fn sync_island_surface(&mut self) -> Task<DaemonMsg> {
        self.island_transition_generation = self.island_transition_generation.wrapping_add(1);
        let generation = self.island_transition_generation;
        let mode = self.state.island_mode;
        let current = self.island_surface_id.and_then(|id| self.surfaces.get(&id));
        if current == Some(&SurfaceRole::Island(mode)) {
            return Task::none();
        }
        if mode != IslandMode::Idle && current == Some(&SurfaceRole::Island(IslandMode::Idle)) {
            // Capture the application's focus before creating a keyboard-interactive surface.
            return Task::perform(
                async {
                    hyprland::active_window_address()
                        .await
                        .unwrap_or_else(|error| {
                            warn!("Could not capture island focus: {error}");
                            None
                        })
                },
                move |previous_window| DaemonMsg::PreparedIsland {
                    mode,
                    generation,
                    previous_window,
                },
            );
        }
        self.replace_island_surface(mode)
    }

    fn replace_island_surface(&mut self, mode: IslandMode) -> Task<DaemonMsg> {
        let mut tasks = Vec::new();
        if let Some(old_id) = self.island_surface_id.take() {
            self.surfaces.remove(&old_id);
            tasks.push(Task::done(DaemonMsg::RemoveWindow(old_id)));
        }
        let id = Id::unique();
        self.island_surface_id = Some(id);
        self.surfaces.insert(id, SurfaceRole::Island(mode));
        tasks.push(Task::done(DaemonMsg::NewLayerShell {
            id,
            settings: NewLayerShellSettings {
                namespace: Some(hyprland::ISLAND_NAMESPACE.into()),
                size: Some(island_surface_size(mode)),
                anchor: Anchor::Bottom,
                layer: if mode == IslandMode::Search {
                    Layer::Overlay
                } else {
                    Layer::Top
                },
                exclusive_zone: Some(0),
                keyboard_interactivity: match mode {
                    IslandMode::Idle => KeyboardInteractivity::None,
                    IslandMode::Hub => KeyboardInteractivity::OnDemand,
                    IslandMode::Search => KeyboardInteractivity::Exclusive,
                },
                ..Default::default()
            },
        }));
        Task::batch(tasks)
    }

    fn spawn_or_close_ring(&mut self, open: bool) -> Task<DaemonMsg> {
        self.state.ring_open = open;
        if open {
            if self.ring_surface_id.is_some() {
                return Task::none();
            }
            self.state.anim.ring_open_t = 0.0;
            self.ring_scroll_remainder = 0.0;
            let id = Id::unique();
            self.ring_surface_id = Some(id);
            self.surfaces.insert(id, SurfaceRole::RadialRing);
            Task::done(DaemonMsg::NewLayerShell {
                id,
                settings: NewLayerShellSettings {
                    namespace: Some(hyprland::RING_NAMESPACE.into()),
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
            self.state.power_profile_preview = None;
            self.state.anim.ring_open_t = 0.0;
            self.state.anim.power_arc_t = 0.0;
            Task::done(DaemonMsg::RemoveWindow(id))
        } else {
            Task::none()
        }
    }

    fn update(&mut self, msg: DaemonMsg) -> Task<DaemonMsg> {
        match msg {
            DaemonMsg::PowerProfileApplied(profile, close, result) => {
                match result {
                    Ok(()) => {
                        self.state.power_profile = profile;
                        self.state.status_toast = None;
                        if close && self.state.active_wedge == Some(Wedge::Power) {
                            return self.spawn_or_close_ring(false);
                        }
                    }
                    Err(error) => {
                        warn!("Power profile change failed: {error}");
                        self.state.status_toast =
                            Some("Could not apply power profile. Try again.".into());
                    }
                }
                Task::none()
            }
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
            DaemonMsg::PreparedIsland {
                mode,
                generation,
                previous_window,
            } => {
                if generation != self.island_transition_generation || mode != self.state.island_mode
                {
                    return Task::none();
                }
                if self.island_previous_window.is_none() {
                    self.island_previous_window = previous_window;
                }
                self.replace_island_surface(mode)
            }
            DaemonMsg::SurfaceOpened(id) => {
                if self.ring_surface_id == Some(id) && self.state.ring_open {
                    return Task::perform(hyprland::center_ring_cursor(), |result| {
                        if let Err(error) = result {
                            warn!("Could not center ring pointer: {error}");
                        }
                        DaemonMsg::Noop
                    });
                }
                if self.island_surface_id == Some(id) {
                    if self.state.island_mode == IslandMode::Search {
                        return iced::widget::operation::focus(
                            hyprshell_ui_island::SEARCH_INPUT_ID,
                        );
                    }
                    if self.state.island_mode == IslandMode::Idle {
                        if let Some(address) = self.island_previous_window.take() {
                            return Task::perform(
                                async move { hyprland::restore_window_focus(&address).await },
                                |result| {
                                    if let Err(error) = result {
                                        warn!("Could not restore island focus: {error}");
                                    }
                                    DaemonMsg::Noop
                                },
                            );
                        }
                    }
                }
                Task::none()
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
                let scroll = if next == IslandMode::Search {
                    self.state.search_query.clear();
                    self.state.search_selected_idx = 0;
                    self.state.search_tab = SearchTab::All;
                    self.reset_launcher_scroll()
                } else {
                    Task::none()
                };
                let close_ring = if next == IslandMode::Search && self.state.ring_open {
                    self.spawn_or_close_ring(false)
                } else {
                    Task::none()
                };
                Task::batch([close_ring, scroll, self.sync_island_surface()])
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
                let wedge = self.state.active_wedge.unwrap_or(self.state.focused_wedge);
                if self.state.ring_open && matches!(wedge, Wedge::Volume | Wedge::Brightness) {
                    self.ring_scroll_remainder += match delta {
                        mouse::ScrollDelta::Lines { y, .. } => y,
                        mouse::ScrollDelta::Pixels { y, .. } => y / 40.0,
                    };
                    let steps = self.ring_scroll_remainder.trunc() as i16;
                    self.ring_scroll_remainder -= f32::from(steps);
                    let change = steps.clamp(-20, 20) * 5;
                    if change == 0 {
                        return Task::none();
                    }
                    let message = if wedge == Wedge::Volume {
                        ShellMessage::SetVolume(
                            (i16::from(self.state.volume_pct) + change).clamp(0, 100) as u8,
                        )
                    } else {
                        ShellMessage::SetBrightness(
                            (i16::from(self.state.brightness_pct) + change).clamp(1, 100) as u8,
                        )
                    };
                    return self.handle_shell(message);
                }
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
                                .position(|p| *p == self.state.selected_power_profile())
                                .unwrap_or(1);
                            let next = PowerProfile::ALL[(idx + 1) % PowerProfile::ALL.len()];
                            self.handle_shell(ShellMessage::PreviewPowerProfile(next))
                        }
                        Some(Wedge::Wifi) if self.state.wifi_view == WifiSubView::List => {
                            let len = self.state.wifi_networks.len();
                            if len > 0 {
                                self.state.wifi_focus_idx = (self.state.wifi_focus_idx + len - 1) % len;
                            }
                            Task::none()
                        }
                        Some(Wedge::Bluetooth) if self.state.bt_view == BluetoothSubView::List => {
                            let len = self.state.bt_devices.len();
                            if len > 0 {
                                self.state.bt_focus_idx = (self.state.bt_focus_idx + len - 1) % len;
                            }
                            Task::none()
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
                                .position(|p| *p == self.state.selected_power_profile())
                                .unwrap_or(1);
                            let next = PowerProfile::ALL
                                [(idx + PowerProfile::ALL.len() - 1) % PowerProfile::ALL.len()];
                            self.handle_shell(ShellMessage::PreviewPowerProfile(next))
                        }
                        Some(Wedge::Wifi) if self.state.wifi_view == WifiSubView::List => {
                            let len = self.state.wifi_networks.len();
                            if len > 0 {
                                self.state.wifi_focus_idx = (self.state.wifi_focus_idx + 1) % len;
                            }
                            Task::none()
                        }
                        Some(Wedge::Bluetooth) if self.state.bt_view == BluetoothSubView::List => {
                            let len = self.state.bt_devices.len();
                            if len > 0 {
                                self.state.bt_focus_idx = (self.state.bt_focus_idx + 1) % len;
                            }
                            Task::none()
                        }
                        None => {
                            let next = Wedge::ALL[(self.state.focused_wedge.index() + 5) % 6];
                            self.state.focused_wedge = next;
                            Task::none()
                        }
                        _ => Task::none(),
                    }
                }
                Key::Named(Named::Enter) if self.state.ring_open => match self.state.active_wedge {
                    None => {
                        let w = self.state.focused_wedge;
                        self.handle_shell(ShellMessage::SelectWedge(w))
                    }
                    Some(Wedge::Power) => self.handle_shell(ShellMessage::ConfirmPowerProfile(
                        self.state.selected_power_profile(),
                    )),
                    Some(Wedge::Wifi) if self.state.wifi_view == WifiSubView::List => {
                        if let Some(net) = self.state.wifi_networks.get(self.state.wifi_focus_idx) {
                            let ssid = net.ssid.clone();
                            return self.handle_shell(ShellMessage::WifiSelect(ssid));
                        }
                        Task::none()
                    }
                    Some(Wedge::Bluetooth) if self.state.bt_view == BluetoothSubView::List => {
                        if let Some(dev) = self.state.bt_devices.get(self.state.bt_focus_idx) {
                            let addr = dev.address.clone();
                            return self.handle_shell(ShellMessage::BluetoothSelect(addr));
                        }
                        Task::none()
                    }
                    _ => Task::none(),
                },
                Key::Named(Named::Backspace) if self.state.ring_open => {
                    if self.state.active_wedge == Some(Wedge::Wifi)
                        && self.state.wifi_view != WifiSubView::List
                    {
                        self.state.wifi_view = WifiSubView::List;
                    } else if self.state.active_wedge == Some(Wedge::Bluetooth)
                        && self.state.bt_view != BluetoothSubView::List
                    {
                        self.state.bt_view = BluetoothSubView::List;
                    } else {
                        self.state.active_wedge = None;
                        self.state.power_profile_preview = None;
                    }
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
                let distance = self.launcher_scroll_target - self.launcher_scroll;
                if self.state.island_mode == IslandMode::Search
                    && !self.launcher_scroll_dragging
                    && distance != 0.0
                {
                    self.launcher_scroll += distance * 0.24;
                    if distance.abs() < 0.25 {
                        self.launcher_scroll = self.launcher_scroll_target;
                    }
                    tracing::trace!(
                        offset = self.launcher_scroll,
                        target = self.launcher_scroll_target,
                        "Launcher scroll position"
                    );
                    return hyprshell_ui_island::scroll_to_offset(self.launcher_scroll);
                }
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
                self.state.focused_wedge = Wedge::ALL[((idx + step + len) % len) as usize];
                self.state.active_wedge = None;
                self.state.power_profile_preview = None;
                Task::none()
            }
            ShellMessage::DismissOverlays => {
                if self.state.island_mode != IslandMode::Idle {
                    self.state.island_mode = IslandMode::Idle;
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
                        self.state.power_profile_preview = None;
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
                let next =
                    ((self.state.active_workspace - 1 + i32::from(delta)).rem_euclid(count)) + 1;
                self.handle_shell(ShellMessage::SwitchWorkspace(next))
            }
            ShellMessage::WorkspaceHovered(hovered) => {
                self.state.workspace_hovered = hovered;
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
            ShellMessage::FocusWedge(wedge) => {
                self.ring_scroll_remainder = 0.0;
                self.state.focused_wedge = wedge;
                Task::none()
            }
            ShellMessage::SelectWedge(wedge) => {
                self.ring_scroll_remainder = 0.0;
                self.state.focused_wedge = wedge;
                self.state.status_toast = None;
                if wedge == Wedge::Dnd {
                    return self.handle_shell(ShellMessage::ToggleDnd);
                }
                self.state.power_profile_preview = None;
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
                Task::perform(audio::set_volume(self.state.volume_pct), |_| {
                    DaemonMsg::Noop
                })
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
            ShellMessage::PreviewPowerProfile(prof) => {
                self.state.power_profile_preview = Some(prof);
                Task::none()
            }
            ShellMessage::ConfirmPowerProfile(prof) => self.apply_power_profile(prof, true),
            ShellMessage::SetPowerProfile(prof) => self.apply_power_profile(prof, false),
            ShellMessage::PowerProfileSynced(prof) => {
                self.state.power_profile = prof;
                Task::none()
            }
            ShellMessage::ToggleDnd => {
                self.state.dnd_enabled = !self.state.dnd_enabled;
                self.state.active_wedge = Some(Wedge::Dnd);
                let backend = self.state.config.notifications.dnd_backend.clone();
                let enabled = self.state.dnd_enabled;
                Task::perform(
                    async move { session::set_dnd(&backend, enabled).await },
                    |_| DaemonMsg::Noop,
                )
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
                        return iced::widget::operation::focus(
                            hyprshell_ui_ring::WIFI_PASS_INPUT_ID,
                        );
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
                if mode == IslandMode::Search {
                    self.state.search_query.clear();
                    self.state.search_selected_idx = 0;
                    self.state.search_tab = SearchTab::All;
                    let scroll = self.reset_launcher_scroll();
                    return Task::batch([scroll, self.sync_island_surface()]);
                }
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
                if tab != SearchTab::Commands {
                    if let Some(query) = self.state.search_query.trim_start().strip_prefix('>') {
                        self.state.search_query = query.trim_start().to_owned();
                    }
                }
                self.state.search_tab = tab;
                self.state.search_selected_idx = 0;
                Task::batch([
                    self.reset_launcher_scroll(),
                    iced::widget::operation::focus(hyprshell_ui_island::SEARCH_INPUT_ID),
                ])
            }
            ShellMessage::SearchQueryChanged(q) => {
                self.state.search_query = q;
                self.state.search_selected_idx = 0;
                self.reset_launcher_scroll()
            }
            ShellMessage::SearchPrefixCommand => {
                if !self.state.search_query.trim_start().starts_with('>') {
                    self.state.search_query.insert(0, '>');
                }
                self.state.search_selected_idx = 0;
                Task::batch([
                    self.reset_launcher_scroll(),
                    iced::widget::operation::focus(hyprshell_ui_island::SEARCH_INPUT_ID),
                ])
            }
            ShellMessage::SearchScroll(distance) => {
                let limit =
                    hyprshell_ui_island::scroll_limit(self.state.filtered_launcher_entries().len());
                self.launcher_scroll_target =
                    (self.launcher_scroll_target + distance).clamp(0.0, limit);
                Task::none()
            }
            ShellMessage::SearchScrollDrag(dragging) => {
                self.launcher_scroll_dragging = dragging;
                Task::none()
            }
            ShellMessage::SearchScrollPosition(offset) => {
                if self.launcher_scroll_dragging
                    || self.launcher_scroll == self.launcher_scroll_target
                {
                    self.launcher_scroll = offset;
                    self.launcher_scroll_target = offset;
                }
                Task::none()
            }
            ShellMessage::SearchMoveSelection(delta) => {
                let len = self.state.filtered_launcher_entries().len();
                if len > 0 {
                    let cur = self.state.search_selected_idx as isize;
                    self.state.search_selected_idx =
                        ((cur + delta as isize).rem_euclid(len as isize)) as usize;
                }
                self.launcher_scroll_target = hyprshell_ui_island::selection_scroll_target(
                    self.state.search_selected_idx,
                    self.launcher_scroll_target,
                );
                Task::none()
            }
            ShellMessage::SearchExecute(idx) => {
                let entries = self.state.filtered_launcher_entries();
                let Some(entry) = entries.get(idx).cloned() else {
                    return Task::none();
                };
                self.state.island_mode = IslandMode::Idle;
                if entry.kind != LauncherKind::Calculator {
                    self.island_previous_window = None;
                }
                let resize = self.sync_island_surface();

                if entry.kind == LauncherKind::Calculator {
                    let value = entry.exec.clone();
                    return Task::batch([
                        resize,
                        Task::perform(
                            async move { session::copy_to_clipboard(&value).await },
                            |_| DaemonMsg::Noop,
                        ),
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

                let exec = entry.exec.clone();
                Task::batch([
                    resize,
                    Task::perform(
                        async move { hyprland::dispatch_exec(&exec).await },
                        |_| DaemonMsg::Noop,
                    ),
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
        let Some(role) = self.surfaces.get(&window_id).copied() else {
            return iced::widget::Space::new().into();
        };

        match role {
            SurfaceRole::Workspaces => {
                hyprshell_ui_workspaces::view(&self.state).map(DaemonMsg::Shell)
            }
            SurfaceRole::Island(mode) => {
                hyprshell_ui_island::view_mode(&self.state, mode).map(DaemonMsg::Shell)
            }
            SurfaceRole::RadialRing => hyprshell_ui_ring::view(&self.state).map(DaemonMsg::Shell),
        }
    }

    fn subscription(&self) -> Subscription<DaemonMsg> {
        let mut subs = vec![
            event::listen_with(|event, status, id| {
                if matches!(&event, Event::Window(iced::window::Event::Opened { .. })) {
                    return Some(DaemonMsg::SurfaceOpened(id));
                }
                let escape = matches!(
                    &event,
                    Event::Keyboard(keyboard::Event::KeyPressed {
                        key: Key::Named(Named::Escape),
                        ..
                    })
                );
                (escape || status == event::Status::Ignored).then_some(DaemonMsg::IcedEvent(event))
            }),
            time::every(Duration::from_secs(2)).map(|_| DaemonMsg::Shell(ShellMessage::ClockTick)),
            Subscription::run(ipc_socket_stream),
            Subscription::run(hyprland_workspace_stream),
        ];

        // 60fps animation frame subscription ONLY while transitions or waveform are active (0% idle CPU).
        if self.state.needs_animation_frame()
            || (self.state.island_mode == IslandMode::Search
                && !self.launcher_scroll_dragging
                && self.launcher_scroll != self.launcher_scroll_target)
        {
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
    iced::stream::channel(32, |mut output: iced::futures::channel::mpsc::Sender<DaemonMsg>| async move {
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
    iced::stream::channel(32, |mut output: iced::futures::channel::mpsc::Sender<DaemonMsg>| async move {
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
    iced::stream::channel(16, |mut output: iced::futures::channel::mpsc::Sender<DaemonMsg>| async move {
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
