import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Lang, LangSetting } from "./i18n";

export type DriverState = "notInstalled" | "installed" | "active";

export interface DeviceStatus {
  connected: boolean;
  driver: DriverState;
  battery: number | null;
  batterySource: "bluetooth" | "hid" | null;
}

export interface Settings {
  speed: number;
  invertVertical: boolean;
  invertHorizontal: boolean;
  smooth: boolean;
  smoothMs: number;
  onlyMagicMouse: boolean;
  notifications: boolean;
  lowBatteryThreshold: number;
  language: LangSetting;
  middleClick: MiddleClick;
  middleHoldMs: number;
}

export type MiddleClick = "off" | "hold" | "alt";

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (settings: Settings) => invoke<Settings>("set_settings", { settings }),
  getStatus: () => invoke<DeviceStatus>("get_status"),
  refreshStatus: () => invoke<DeviceStatus>("refresh_status"),
  installDriver: (infPath: string) => invoke<boolean>("install_driver", { infPath }),
  openDriverGuide: () => invoke<void>("open_driver_guide"),
  lastScrollDeviceIsMagic: () => invoke<boolean>("last_scroll_device_is_magic"),
  systemLanguage: () => invoke<Lang>("system_language"),
  onDeviceChanged: (cb: (s: DeviceStatus) => void): Promise<UnlistenFn> =>
    listen<DeviceStatus>("device-changed", (e) => cb(e.payload)),
};
