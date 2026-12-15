use anyhow::Result;
use hyprshell_core::PowerProfile;
use zbus::{Connection, proxy};

#[proxy(
    interface = "org.freedesktop.UPower.PowerProfiles",
    default_service = "org.freedesktop.UPower.PowerProfiles",
    default_path = "/org/freedesktop/UPower/PowerProfiles"
)]
trait PowerProfilesProxy {
    #[zbus(property)]
    fn active_profile(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn set_active_profile(&self, profile: &str) -> zbus::Result<()>;
}

pub async fn get_profile(system_conn: &Connection) -> Result<PowerProfile> {
    let proxy = PowerProfilesProxy::new(system_conn).await?;
    let raw = proxy.active_profile().await?;
    Ok(PowerProfile::from_ppd_str(&raw))
}

pub async fn set_profile(system_conn: &Connection, profile: PowerProfile) -> Result<()> {
    let proxy = PowerProfilesProxy::new(system_conn).await?;
    proxy.set_active_profile(profile.as_ppd_str()).await?;
    Ok(())
}
