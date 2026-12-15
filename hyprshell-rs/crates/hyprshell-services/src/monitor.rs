use hyprshell_core::SystemMetrics;
use sysinfo::{Components, Disks, Networks, System};

pub struct HardwareMonitor {
    sys: System,
    networks: Networks,
    disks: Disks,
    components: Components,
}

impl Default for HardwareMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl HardwareMonitor {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self {
            sys,
            networks: Networks::new_with_refreshed_list(),
            disks: Disks::new_with_refreshed_list(),
            components: Components::new_with_refreshed_list(),
        }
    }

    pub fn sample(&mut self, interval_secs: f32) -> SystemMetrics {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.networks.refresh(true);
        self.disks.refresh(true);
        self.components.refresh(true);

        let cpu_percent = self.sys.global_cpu_usage().round().clamp(0.0, 100.0) as u8;
        let ram_used_gb = self.sys.used_memory() as f32 / 1_073_741_824.0;
        let ram_total_gb = (self.sys.total_memory() as f32 / 1_073_741_824.0).max(1.0);

        let (net_iface, rx_bytes, tx_bytes) = self
            .networks
            .iter()
            .filter(|(name, _)| !name.starts_with("lo"))
            .max_by_key(|(_, data)| data.received() + data.transmitted())
            .map(|(name, data)| (name.clone(), data.received(), data.transmitted()))
            .unwrap_or_else(|| ("wlan0".into(), 0, 0));

        let secs = interval_secs.max(0.5);
        let down_mb = (rx_bytes as f32 / secs) / 1_048_576.0;
        let up_mb = (tx_bytes as f32 / secs) / 1_048_576.0;

        let (disk_used_gb, disk_total_gb) = self
            .disks
            .iter()
            .find(|d| d.mount_point() == std::path::Path::new("/"))
            .map(|d| {
                let total = d.total_space() / 1_073_741_824;
                let avail = d.available_space() / 1_073_741_824;
                (total.saturating_sub(avail), total.max(1))
            })
            .unwrap_or((0, 512));

        let temp_celsius = self
            .components
            .iter()
            .filter_map(|c| c.temperature())
            .max_by(|a, b| a.total_cmp(b))
            .map(|t| t.round().clamp(0.0, 120.0) as u8)
            .unwrap_or(42);

        SystemMetrics {
            cpu_percent,
            ram_used_gb,
            ram_total_gb,
            net_iface,
            net_down_label: format!("{down_mb:.1} MB/s"),
            net_up_label: format!("{up_mb:.1} MB/s"),
            disk_used_gb,
            disk_total_gb,
            temp_celsius,
        }
    }
}
