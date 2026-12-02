//! Magic Mouse 2 tespiti, sürücü durumu ve pil okuma (SetupAPI / CfgMgr32 / HID).

use crate::scroll_math::is_magic_mouse_id;
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum DriverState {
    /// AppleWirelessMouse.sys sistemde yok.
    NotInstalled,
    /// Sürücü dosyası var ama fareye bağlı değil (ya da fare bağlı değil).
    Installed,
    /// Sürücü fareye bağlı ve çalışıyor.
    Active,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceStatus {
    pub connected: bool,
    pub driver: DriverState,
    pub battery: Option<u8>,
    /// "bluetooth" | "hid" — pilin hangi yöntemle okunduğu.
    pub battery_source: Option<String>,
}

#[derive(Debug, Default, Clone)]
#[allow(dead_code)]
pub struct DevNode {
    pub instance_id: String,
    pub ids: Vec<String>,
    pub service: String,
    pub filters: Vec<String>,
}

impl DevNode {
    fn mentions_apple_driver(&self) -> bool {
        std::iter::once(&self.service)
            .chain(self.filters.iter())
            .any(|s| s.eq_ignore_ascii_case("AppleWirelessMouse") || s.to_ascii_lowercase().starts_with("applewirelessmouse"))
    }
}

pub fn driver_file_installed() -> bool {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    std::path::Path::new(&root)
        .join(r"System32\drivers\AppleWirelessMouse.sys")
        .exists()
}

fn hid_battery_enabled() -> bool {
    std::env::var("PROJECTM_HID_BATTERY").is_ok_and(|v| v == "1")
}

/// `with_battery = false` ise pil okunmaz (sık yoklama için ucuz yol).
pub fn status(with_battery: bool) -> DeviceStatus {
    let nodes = imp::magic_mouse_nodes();
    // Bluetooth HID fare bağlı değilken HID alt aygıtı "present" olmaz.
    let connected = nodes.iter().any(|n| n.instance_id.to_ascii_uppercase().starts_with("HID\\"));
    let driver = if nodes.iter().any(DevNode::mentions_apple_driver) {
        DriverState::Active
    } else if driver_file_installed() {
        DriverState::Installed
    } else {
        DriverState::NotInstalled
    };
    let (battery, battery_source) = if connected && with_battery {
        match imp::battery_from_bluetooth(&nodes) {
            Some(b) => (Some(b), Some("bluetooth".to_string())),
            // HID rapor isteği, gerçek cihazda farenin Bluetooth bağlantısının
            // donmasıyla aynı anda görüldü (2026-12-02). Kanıtlanana kadar kapalı;
            // denemek için PROJECTM_HID_BATTERY=1 ile başlatın.
            None if hid_battery_enabled() => match imp::battery_from_hid() {
                Some(b) => (Some(b), Some("hid".to_string())),
                None => (None, None),
            },
            None => (None, None),
        }
    } else {
        (None, None)
    };
    DeviceStatus { connected, driver, battery, battery_source }
}

/// HID 0x90 raporundan yüzdeyi çıkarır: [0x90, durum, yüzde, ...].
/// Bazı yığınlar rapor kimliğini atlayabildiği için iki düzen de denenir.
pub fn parse_battery_report(buf: &[u8]) -> Option<u8> {
    match buf {
        [0x90, _, pct, ..] if *pct <= 100 => Some(*pct),
        [_, pct, ..] if buf[0] != 0x90 && *pct <= 100 && *pct > 0 => Some(*pct),
        _ => None,
    }
}

#[cfg(windows)]
mod imp {
    use super::{DevNode, is_magic_mouse_id, parse_battery_report};
    use windows::Win32::Devices::DeviceAndDriverInstallation::*;
    use windows::Win32::Devices::HumanInterfaceDevice::*;
    use windows::Win32::Devices::Properties::*;
    use windows::Win32::Foundation::*;
    use windows::Win32::Storage::FileSystem::*;
    use windows::core::{GUID, PCWSTR};

    fn multi_sz(buf: &[u8]) -> Vec<String> {
        let wide: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        wide.split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
    }

    unsafe fn reg_prop(set: HDEVINFO, data: &SP_DEVINFO_DATA, prop: SETUP_DI_REGISTRY_PROPERTY) -> Vec<String> {
        let mut buf = vec![0u8; 4096];
        let mut needed = 0u32;
        let ok = unsafe { SetupDiGetDeviceRegistryPropertyW(set, data, prop, None, Some(&mut buf), Some(&mut needed)) };
        if ok.is_err() {
            return Vec::new();
        }
        buf.truncate(needed as usize);
        multi_sz(&buf)
    }

    pub fn magic_mouse_nodes() -> Vec<DevNode> {
        let mut out = Vec::new();
        unsafe {
            let Ok(set) = SetupDiGetClassDevsW(None, PCWSTR::null(), None, DIGCF_PRESENT | DIGCF_ALLCLASSES) else {
                return out;
            };
            let mut i = 0;
            loop {
                let mut data = SP_DEVINFO_DATA { cbSize: size_of::<SP_DEVINFO_DATA>() as u32, ..Default::default() };
                if SetupDiEnumDeviceInfo(set, i, &mut data).is_err() {
                    break;
                }
                i += 1;
                let mut idbuf = [0u16; 512];
                let mut needed = 0u32;
                let instance_id = if SetupDiGetDeviceInstanceIdW(set, &data, Some(&mut idbuf), Some(&mut needed)).is_ok() {
                    String::from_utf16_lossy(&idbuf[..(needed as usize).saturating_sub(1)])
                } else {
                    continue;
                };
                let mut ids = reg_prop(set, &data, SPDRP_HARDWAREID);
                ids.push(instance_id.clone());
                if !ids.iter().any(|s| is_magic_mouse_id(s)) {
                    continue;
                }
                let service = reg_prop(set, &data, SPDRP_SERVICE).into_iter().next().unwrap_or_default();
                let mut filters = reg_prop(set, &data, SPDRP_UPPERFILTERS);
                filters.extend(reg_prop(set, &data, SPDRP_LOWERFILTERS));
                out.push(DevNode { instance_id, ids, service, filters });
            }
            let _ = SetupDiDestroyDeviceInfoList(set);
        }
        out
    }

    // DEVPKEY_Bluetooth_Battery {104EA319-6EE2-4701-BD47-8DDBF425BBE5}, 2 (DEVPROP_TYPE_BYTE)
    const DEVPKEY_BLUETOOTH_BATTERY: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5),
        pid: 2,
    };

    pub fn battery_from_bluetooth(nodes: &[DevNode]) -> Option<u8> {
        for node in nodes {
            let wide: Vec<u16> = node.instance_id.encode_utf16().chain(std::iter::once(0)).collect();
            let mut inst = 0u32;
            unsafe {
                if CM_Locate_DevNodeW(&mut inst, PCWSTR(wide.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS {
                    continue;
                }
                // Aygıtın kendisi ve en fazla 3 üst düğüm (BTHENUM\Dev_<MAC> gibi).
                for _ in 0..4 {
                    let mut ty = DEVPROPTYPE::default();
                    let mut val = [0u8; 4];
                    let mut size = val.len() as u32;
                    let cr = CM_Get_DevNode_PropertyW(inst, &DEVPKEY_BLUETOOTH_BATTERY, &mut ty, Some(val.as_mut_ptr()), &mut size, 0);
                    if cr == CR_SUCCESS && size >= 1 && val[0] <= 100 {
                        return Some(val[0]);
                    }
                    let mut parent = 0u32;
                    if CM_Get_Parent(&mut parent, inst, 0) != CR_SUCCESS {
                        break;
                    }
                    inst = parent;
                }
            }
        }
        None
    }

    fn hid_paths() -> Vec<String> {
        let mut out = Vec::new();
        unsafe {
            let guid = HidD_GetHidGuid();
            let Ok(set) = SetupDiGetClassDevsW(Some(&guid), PCWSTR::null(), None, DIGCF_PRESENT | DIGCF_DEVICEINTERFACE) else {
                return out;
            };
            let mut i = 0;
            loop {
                let mut ifd = SP_DEVICE_INTERFACE_DATA { cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32, ..Default::default() };
                if SetupDiEnumDeviceInterfaces(set, None, &guid, i, &mut ifd).is_err() {
                    break;
                }
                i += 1;
                // SP_DEVICE_INTERFACE_DETAIL_DATA_W: cbSize + değişken uzunluklu yol.
                let mut buf = vec![0u64; 512];
                let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
                if SetupDiGetDeviceInterfaceDetailW(set, &ifd, Some(detail), (buf.len() * 8) as u32, None, None).is_err() {
                    continue;
                }
                let p = PCWSTR((*detail).DevicePath.as_ptr());
                if let Ok(path) = p.to_string() {
                    if is_magic_mouse_id(&path) {
                        out.push(path);
                    }
                }
            }
            let _ = SetupDiDestroyDeviceInfoList(set);
        }
        out
    }

    pub fn battery_from_hid() -> Option<u8> {
        for path in hid_paths() {
            let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe {
                let Ok(h) = CreateFileW(
                    PCWSTR(wide.as_ptr()),
                    (GENERIC_READ | GENERIC_WRITE).0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    None,
                    OPEN_EXISTING,
                    FILE_FLAGS_AND_ATTRIBUTES(0),
                    None,
                ) else {
                    continue; // Fare koleksiyonu sistem tarafından kilitli olabilir.
                };
                let mut buf = [0u8; 64];
                buf[0] = 0x90;
                let len = buf.len() as u32;
                let got = HidD_GetFeature(h, buf.as_mut_ptr() as _, len)
                    || {
                        buf = [0u8; 64];
                        buf[0] = 0x90;
                        HidD_GetInputReport(h, buf.as_mut_ptr() as _, len)
                    };
                let _ = CloseHandle(h);
                if got {
                    if let Some(p) = parse_battery_report(&buf) {
                        return Some(p);
                    }
                }
            }
        }
        None
    }
}

#[cfg(not(windows))]
mod imp {
    use super::DevNode;
    pub fn magic_mouse_nodes() -> Vec<DevNode> { Vec::new() }
    pub fn battery_from_bluetooth(_: &[DevNode]) -> Option<u8> { None }
    pub fn battery_from_hid() -> Option<u8> { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_battery_reports() {
        assert_eq!(parse_battery_report(&[0x90, 0x04, 73, 0]), Some(73));
        assert_eq!(parse_battery_report(&[0x90, 0x04, 200, 0]), None);
        assert_eq!(parse_battery_report(&[0x04, 55]), Some(55));
        assert_eq!(parse_battery_report(&[0x00, 0x00]), None);
    }

    #[test]
    fn detects_apple_driver_on_node() {
        let n = DevNode { service: "HidBth".into(), filters: vec!["applewirelessmouse".into()], ..Default::default() };
        assert!(n.mentions_apple_driver());
        let n = DevNode { service: "mouhid".into(), ..Default::default() };
        assert!(!n.mentions_apple_driver());
    }
}
