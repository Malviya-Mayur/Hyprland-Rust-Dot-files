use crate::config::ShellConfig;
use crate::ipc::{ArrowDir, MediaCommand};
use chrono::{Datelike, Local};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Wedge {
    Wifi,
    Bluetooth,
    Volume,
    Brightness,
    Power,
    Dnd,
}

impl Wedge {
    pub const ALL: [Wedge; 6] = [
        Wedge::Wifi,
        Wedge::Bluetooth,
        Wedge::Volume,
        Wedge::Brightness,
        Wedge::Power,
        Wedge::Dnd,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Wedge::Wifi => "Wi-Fi",
            Wedge::Bluetooth => "Bluetooth",
            Wedge::Volume => "Volume",
            Wedge::Brightness => "Brightness",
            Wedge::Power => "Power Profile",
            Wedge::Dnd => "Do Not Disturb",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Wedge::Wifi => "Wi-Fi",
            Wedge::Bluetooth => "Bluetooth",
            Wedge::Volume => "Volume",
            Wedge::Brightness => "Brightness",
            Wedge::Power => "Power",
            Wedge::Dnd => "DND",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|w| *w == self).unwrap_or(0)
    }

    pub fn from_angle_deg(deg: f32) -> Self {
        // 0 deg = 3 o'clock, increasing clockwise; top wedge (-120..-60) is Wi-Fi
        let norm = ((deg % 360.0) + 360.0) % 360.0;
        if norm >= 240.0 && norm < 300.0 {
            Wedge::Wifi
        } else if norm >= 300.0 && norm < 360.0 {
            Wedge::Bluetooth
        } else if norm < 60.0 {
            Wedge::Volume
        } else if norm < 120.0 {
            Wedge::Brightness
        } else if norm < 180.0 {
            Wedge::Power
        } else {
            Wedge::Dnd
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerProfile {
    PowerSaver,
    Balanced,
    Performance,
}

impl PowerProfile {
    pub const ALL: [PowerProfile; 3] = [
        PowerProfile::PowerSaver,
        PowerProfile::Balanced,
        PowerProfile::Performance,
    ];

    pub fn as_ppd_str(self) -> &'static str {
        match self {
            PowerProfile::PowerSaver => "power-saver",
            PowerProfile::Balanced => "balanced",
            PowerProfile::Performance => "performance",
        }
    }

    pub fn from_ppd_str(raw: &str) -> Self {
        match raw.trim() {
            "power-saver" => PowerProfile::PowerSaver,
            "performance" => PowerProfile::Performance,
            _ => PowerProfile::Balanced,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            PowerProfile::PowerSaver => "Saver",
            PowerProfile::Balanced => "Balanced",
            PowerProfile::Performance => "Perf",
        }
    }

    pub fn tdp_hint(self) -> &'static str {
        match self {
            PowerProfile::PowerSaver => "15W TDP",
            PowerProfile::Balanced => "28W TDP",
            PowerProfile::Performance => "45W TDP",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub saved: bool,
    pub active: bool,
    pub band_signal: String,
    pub ip_address: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WifiSubView {
    List,
    Detail,
    Password,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothDevice {
    pub address: String,
    pub name: String,
    pub connected: bool,
    pub battery_pct: Option<u8>,
    pub profile: String,
    pub codec_hint: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BluetoothSubView {
    List,
    Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Playing,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MprisPlayer {
    pub bus_name: String,
    /// Normalized browser or app name (e.g. "Firefox", "Chromium", "Brave", "Spotify").
    pub source_label: String,
    pub title: String,
    pub artist: String,
    pub status: PlaybackState,
    pub position_secs: u64,
    pub duration_secs: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandMode {
    Idle,
    Hub,
    Search,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubTab {
    Calendar,
    Media,
    Monitor,
    Power,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchTab {
    All,
    Apps,
    Commands,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    Lock,
    Sleep,
    Logout,
    Restart,
    Shutdown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LauncherKind {
    App,
    Command,
    Calculator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LauncherEntry {
    pub id: String,
    pub kind: LauncherKind,
    pub name: String,
    pub description: String,
    pub exec: String,
    pub shortcut_hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceInfo {
    pub id: i32,
    pub occupied: bool,
    pub window_count: usize,
}

#[derive(Debug, Clone)]
pub struct SystemMetrics {
    pub cpu_percent: u8,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub net_iface: String,
    pub net_down_label: String,
    pub net_up_label: String,
    pub disk_used_gb: u64,
    pub disk_total_gb: u64,
    pub temp_celsius: u8,
}

impl Default for SystemMetrics {
    fn default() -> Self {
        Self {
            cpu_percent: 12,
            ram_used_gb: 4.8,
            ram_total_gb: 16.0,
            net_iface: "wlan0".into(),
            net_down_label: "0.0 MB/s".into(),
            net_up_label: "0.0 MB/s".into(),
            disk_used_gb: 120,
            disk_total_gb: 512,
            temp_celsius: 40,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShellState {
    pub config: ShellConfig,

    // Workspaces (1..=9)
    pub active_workspace: i32,
    pub workspaces: Vec<WorkspaceInfo>,
    pub workspace_hovered: bool,

    // Radial Ring
    pub ring_open: bool,
    pub gesture_armed: bool,
    pub gesture_origin: Option<(f32, f32)>,
    pub active_wedge: Option<Wedge>,
    pub focused_wedge: Wedge,
    pub wifi_view: WifiSubView,
    pub wifi_networks: Vec<WifiNetwork>,
    pub wifi_focus_idx: usize,
    pub wifi_pending_ssid: Option<String>,
    pub wifi_password_input: String,
    pub wifi_show_password: bool,
    pub bt_view: BluetoothSubView,
    pub bt_devices: Vec<BluetoothDevice>,
    pub bt_focus_idx: usize,
    pub bt_detail_addr: Option<String>,
    pub volume_pct: u8,
    pub muted: bool,
    pub brightness_pct: u8,
    pub power_profile: PowerProfile,
    pub dnd_enabled: bool,

    // Dynamic Island
    pub island_mode: IslandMode,
    pub hub_tab: HubTab,
    pub search_tab: SearchTab,
    pub search_query: String,
    pub search_selected_idx: usize,
    pub launcher_entries: Vec<LauncherEntry>,

    // Multi-browser MPRIS media state
    pub media_players: Vec<MprisPlayer>,
    pub active_player_idx: usize,

    // Calendar & telemetry
    pub cal_year: i32,
    pub cal_month: u32,
    pub metrics: SystemMetrics,
    pub status_toast: Option<String>,
}

impl ShellState {
    pub fn new(config: ShellConfig) -> Self {
        let now = Local::now();
        let ws_count = config.workspaces.count.clamp(1, 9);
        let workspaces = (1..=ws_count)
            .map(|id| WorkspaceInfo {
                id,
                occupied: id == 1,
                window_count: usize::from(id == 1),
            })
            .collect();

        Self {
            config,
            active_workspace: 1,
            workspaces,
            workspace_hovered: false,
            ring_open: false,
            gesture_armed: false,
            gesture_origin: None,
            active_wedge: None,
            focused_wedge: Wedge::Wifi,
            wifi_view: WifiSubView::List,
            wifi_networks: Vec::new(),
            wifi_focus_idx: 0,
            wifi_pending_ssid: None,
            wifi_password_input: String::new(),
            wifi_show_password: false,
            bt_view: BluetoothSubView::List,
            bt_devices: Vec::new(),
            bt_focus_idx: 0,
            bt_detail_addr: None,
            volume_pct: 64,
            muted: false,
            brightness_pct: 78,
            power_profile: PowerProfile::Balanced,
            dnd_enabled: false,
            island_mode: IslandMode::Idle,
            hub_tab: HubTab::Calendar,
            search_tab: SearchTab::All,
            search_query: String::new(),
            search_selected_idx: 0,
            launcher_entries: Vec::new(),
            media_players: Vec::new(),
            active_player_idx: 0,
            cal_year: now.year(),
            cal_month: now.month(),
            metrics: SystemMetrics::default(),
            status_toast: None,
        }
    }

    pub fn active_media_player(&self) -> Option<&MprisPlayer> {
        self.media_players
            .get(self.active_player_idx)
            .or_else(|| self.media_players.first())
    }

    pub fn any_media_playing(&self) -> bool {
        self.media_players
            .iter()
            .any(|p| p.status == PlaybackState::Playing)
    }

    pub fn filtered_launcher_entries(&self) -> Vec<LauncherEntry> {
        let raw = self.search_query.trim();
        let force_commands = raw.starts_with('>');
        let needle = raw.strip_prefix('>').unwrap_or(raw).trim().to_lowercase();

        let mut results: Vec<LauncherEntry> = self
            .launcher_entries
            .iter()
            .filter(|entry| {
                if force_commands {
                    entry.kind == LauncherKind::Command
                } else {
                    match self.search_tab {
                        SearchTab::All => true,
                        SearchTab::Apps => entry.kind == LauncherKind::App,
                        SearchTab::Commands => entry.kind == LauncherKind::Command,
                    }
                }
            })
            .filter(|entry| {
                needle.is_empty()
                    || entry.name.to_lowercase().contains(&needle)
                    || entry.description.to_lowercase().contains(&needle)
            })
            .cloned()
            .collect();

        if !force_commands {
            if let Some(calc) = crate::math::evaluate_expression(raw) {
                results.insert(
                    0,
                    LauncherEntry {
                        id: "calc-result".into(),
                        kind: LauncherKind::Calculator,
                        name: format!("= {calc}"),
                        description: format!("Copy result for \"{}\"", raw.trim_start_matches('=').trim()),
                        exec: calc,
                        shortcut_hint: "Enter Copy".into(),
                    },
                );
            }
        }

        results
    }
}

#[derive(Debug, Clone)]
pub enum ShellMessage {
    // IPC & Global Triggers
    ToggleRing,
    RingArrowTriggered(ArrowDir),
    GestureArm,
    GestureDisarm,
    GesturePointerMoved(f32, f32),
    ToggleSearch,
    ToggleHub,
    DismissOverlays,

    // Workspace Switcher
    SwitchWorkspace(i32),
    StepWorkspace(i8),
    WorkspaceHovered(bool),
    WorkspacesSynced { active: i32, occupied: Vec<(i32, usize)> },

    // Radial Ring Controls
    SelectWedge(Wedge),
    FocusWedge(Wedge),
    SetVolume(u8),
    ToggleMute,
    AudioSynced { volume: u8, muted: bool },
    SetBrightness(u8),
    BrightnessSynced(u8),
    SetPowerProfile(PowerProfile),
    PowerProfileSynced(PowerProfile),
    ToggleDnd,

    // Wi-Fi Hub
    WifiNetworksSynced(Vec<WifiNetwork>),
    WifiSelect(String),
    WifiBack,
    WifiPasswordChanged(String),
    WifiToggleShowPassword,
    WifiSubmitPassword,
    WifiDisconnect(String),
    WifiForget(String),

    // Bluetooth Hub
    BluetoothSynced(Vec<BluetoothDevice>),
    BluetoothSelect(String),
    BluetoothBack,
    BluetoothDisconnect(String),
    BluetoothForget(String),

    // Dynamic Island
    SetIslandMode(IslandMode),
    SetHubTab(HubTab),
    CalendarPrevMonth,
    CalendarNextMonth,
    MediaPlayersSynced(Vec<MprisPlayer>),
    MediaControl(MediaCommand),
    SelectMediaPlayer(usize),
    MetricsSampled(SystemMetrics),
    TriggerPowerAction(PowerAction),

    // Search / Launcher
    SetSearchTab(SearchTab),
    SearchQueryChanged(String),
    SearchPrefixCommand,
    SearchMoveSelection(i8),
    SearchExecute(usize),
    LauncherIndexed(Vec<LauncherEntry>),

    // Periodic & Toast
    ClockTick,
    ClearToast,
}
