use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Kaydırma hız çarpanı (0.25 – 4.0).
    pub speed: f32,
    pub invert_vertical: bool,
    pub invert_horizontal: bool,
    pub smooth: bool,
    /// Yumuşak kaydırmada bir tekerlek olayının yayıldığı süre (ms).
    pub smooth_ms: u32,
    /// Sadece Magic Mouse'tan gelen kaydırmayı değiştir.
    pub only_magic_mouse: bool,
    pub notifications: bool,
    /// Bu yüzdenin altında düşük pil bildirimi (5 – 50).
    pub low_battery_threshold: u8,
    /// "auto" (Windows dili), "tr" ya da "en".
    pub language: String,
    /// Orta tık öykünmesi: "off", "hold" (basılı tut) ya da "alt" (Alt + tık).
    pub middle_click: String,
    /// "hold" kipinde orta tık için basılı tutma süresi (200 – 1500 ms).
    pub middle_hold_ms: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: 1.0,
            invert_vertical: false,
            invert_horizontal: false,
            smooth: false,
            smooth_ms: 120,
            only_magic_mouse: true,
            notifications: true,
            low_battery_threshold: 15,
            language: "auto".into(),
            middle_click: "off".into(),
            middle_hold_ms: 400,
        }
    }
}

impl Settings {
    pub fn clamped(mut self) -> Self {
        if !self.speed.is_finite() {
            self.speed = 1.0;
        }
        self.speed = self.speed.clamp(0.25, 4.0);
        self.smooth_ms = self.smooth_ms.clamp(40, 400);
        self.low_battery_threshold = self.low_battery_threshold.clamp(5, 50);
        if !matches!(self.language.as_str(), "auto" | "tr" | "en") {
            self.language = "auto".into();
        }
        if !matches!(self.middle_click.as_str(), "off" | "hold" | "alt") {
            self.middle_click = "off".into();
        }
        self.middle_hold_ms = self.middle_hold_ms.clamp(200, 1500);
        self
    }

    /// Hiçbir dönüşüm gerekmiyorsa kaydırma olduğu gibi geçer.
    pub fn is_identity(&self) -> bool {
        (self.speed - 1.0).abs() < f32::EPSILON
            && !self.invert_vertical
            && !self.invert_horizontal
            && !self.smooth
    }
}

pub fn settings_path(config_dir: &Path) -> PathBuf {
    config_dir.join("settings.json")
}

pub fn load(path: &Path) -> Settings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
        .unwrap_or_default()
        .clamped()
}

pub fn save(path: &Path, s: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(s).map_err(std::io::Error::other)?;
    // Yarım yazılmış dosya kalmasın diye önce geçici dosyaya yaz.
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let s: Settings = serde_json::from_str(r#"{"speed":2.0}"#).unwrap();
        assert_eq!(s.speed, 2.0);
        assert_eq!(s.smooth_ms, 120);
        assert!(s.only_magic_mouse);
    }

    #[test]
    fn clamps_out_of_range_values() {
        let s = Settings { speed: 99.0, smooth_ms: 1, low_battery_threshold: 0, ..Default::default() }.clamped();
        assert_eq!(s.speed, 4.0);
        assert_eq!(s.smooth_ms, 40);
        assert_eq!(s.low_battery_threshold, 5);
        let s = Settings { speed: f32::NAN, ..Default::default() }.clamped();
        assert_eq!(s.speed, 1.0);
        let s = Settings { language: "de".into(), middle_click: "x".into(), middle_hold_ms: 5, ..Default::default() }.clamped();
        assert_eq!(s.language, "auto");
        assert_eq!(s.middle_click, "off");
        assert_eq!(s.middle_hold_ms, 200);
    }

    #[test]
    fn round_trips_through_disk() {
        let dir = std::env::temp_dir().join(format!("projectm-test-{}", std::process::id()));
        let path = settings_path(&dir);
        let s = Settings { speed: 1.5, invert_vertical: true, ..Default::default() };
        save(&path, &s).unwrap();
        assert_eq!(load(&path), s);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn corrupt_file_gives_defaults() {
        let dir = std::env::temp_dir().join(format!("projectm-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = settings_path(&dir);
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(load(&path), Settings::default());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn identity_detection() {
        assert!(Settings::default().is_identity());
        assert!(!Settings { invert_vertical: true, ..Default::default() }.is_identity());
    }
}
