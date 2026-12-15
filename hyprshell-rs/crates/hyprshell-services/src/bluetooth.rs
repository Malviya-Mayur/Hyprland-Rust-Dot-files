use anyhow::Result;
use hyprshell_core::BluetoothDevice;
use std::collections::HashMap;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
use zbus::{Connection, proxy};

#[proxy(
    interface = "org.freedesktop.DBus.ObjectManager",
    default_service = "org.bluez",
    default_path = "/"
)]
trait BluezObjectManager {
    fn get_managed_objects(
        &self,
    ) -> zbus::Result<HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>>;
}

#[proxy(interface = "org.bluez.Device1", default_service = "org.bluez")]
trait BluezDeviceProxy {
    fn connect(&self) -> zbus::Result<()>;
    fn disconnect(&self) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.bluez.Adapter1",
    default_service = "org.bluez",
    default_path = "/org/bluez/hci0"
)]
trait BluezAdapterProxy {
    fn remove_device(&self, device: &zbus::zvariant::ObjectPath<'_>) -> zbus::Result<()>;
}

/// Lists paired and discovered BlueZ devices directly over the Linux system D-Bus.
pub async fn list_devices(system_conn: &Connection) -> Result<Vec<BluetoothDevice>> {
    let mgr = BluezObjectManagerProxy::new(system_conn).await?;
    let objects = mgr.get_managed_objects().await?;

    let mut devices = Vec::new();
    for (path, ifaces) in objects {
        let Some(dev) = ifaces.get("org.bluez.Device1") else {
            continue;
        };

        let name = dev
            .get("Alias")
            .or_else(|| dev.get("Name"))
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or("Bluetooth Device")
            .to_string();

        let address = dev
            .get("Address")
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or_else(|| path.as_str())
            .to_string();

        let connected = dev
            .get("Connected")
            .and_then(|v| bool::try_from(v).ok())
            .unwrap_or(false);

        let icon = dev
            .get("Icon")
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or("bluetooth");

        let profile = if icon.contains("audio") || icon.contains("headset") {
            "A2DP".into()
        } else if icon.contains("input") {
            "HID".into()
        } else {
            "BLE".into()
        };

        let battery_pct = ifaces
            .get("org.bluez.Battery1")
            .and_then(|b| b.get("Percentage"))
            .and_then(|v| u8::try_from(v).ok());

        devices.push(BluetoothDevice {
            address: path.to_string(),
            name,
            connected,
            battery_pct,
            profile,
            codec_hint: address,
        });
    }

    devices.sort_by_key(|d| (!d.connected, d.name.clone()));
    Ok(devices)
}

pub async fn connect_device(system_conn: &Connection, object_path: &str) -> Result<()> {
    let proxy = BluezDeviceProxy::builder(system_conn)
        .path(object_path.to_string())?
        .build()
        .await?;
    proxy.connect().await?;
    Ok(())
}

pub async fn disconnect_device(system_conn: &Connection, object_path: &str) -> Result<()> {
    let proxy = BluezDeviceProxy::builder(system_conn)
        .path(object_path.to_string())?
        .build()
        .await?;
    proxy.disconnect().await?;
    Ok(())
}

pub async fn remove_device(system_conn: &Connection, object_path: &str) -> Result<()> {
    let adapter = BluezAdapterProxy::new(system_conn).await?;
    let path = zbus::zvariant::ObjectPath::try_from(object_path)?;
    adapter.remove_device(&path).await?;
    Ok(())
}
