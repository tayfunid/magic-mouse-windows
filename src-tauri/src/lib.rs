mod click;
mod device;
mod driver;
mod i18n;
mod scroll;
mod scroll_math;
mod settings;

use device::DeviceStatus;
use i18n::Lang;
use settings::Settings;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime, State, WindowEvent};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const TRAY_ID: &str = "main";
const POLL: Duration = Duration::from_secs(5);
/// Pil her 60 yoklamada bir (≈5 dk) ya da fare yeni bağlandığında okunur.
const BATTERY_EVERY: u32 = 60;

struct AppState {
    settings: Mutex<Settings>,
    path: PathBuf,
    status: Mutex<Option<DeviceStatus>>,
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

impl AppState {
    fn lang(&self) -> Lang {
        Lang::resolve(&self.settings.lock().unwrap().language)
    }
}

#[tauri::command]
fn set_settings(app: AppHandle, state: State<'_, AppState>, settings: Settings) -> Result<Settings, String> {
    let settings = settings.clamped();
    let l = Lang::resolve(&settings.language);
    settings::save(&state.path, &settings)
        .map_err(|e| format!("{}: {e}", l.pick("Ayarlar kaydedilemedi", "Couldn't save settings")))?;
    scroll::apply(&settings);
    let lang_changed = state.lang() != l;
    *state.settings.lock().unwrap() = settings.clone();
    if lang_changed {
        relabel_tray(&app, l);
    }
    Ok(settings)
}

/// "auto" dil seçiminde arayüzün kullanacağı Windows dili.
#[tauri::command]
fn system_language() -> &'static str {
    i18n::system().code()
}

#[tauri::command]
async fn get_status(state: State<'_, AppState>) -> Result<DeviceStatus, String> {
    if let Some(s) = state.status.lock().unwrap().clone() {
        return Ok(s);
    }
    tauri::async_runtime::spawn_blocking(|| device::status(true)).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn refresh_status(app: AppHandle) -> Result<DeviceStatus, String> {
    let s = tauri::async_runtime::spawn_blocking(|| device::status(true)).await.map_err(|e| e.to_string())?;
    publish_status(&app, &s);
    Ok(s)
}

#[tauri::command]
async fn install_driver(state: State<'_, AppState>, inf_path: String) -> Result<bool, String> {
    let l = state.lang();
    tauri::async_runtime::spawn_blocking(move || driver::install(&inf_path, l))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_driver_guide(app: AppHandle) -> Result<(), String> {
    app.opener().open_url(driver::DRIVER_GUIDE_URL, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn last_scroll_device_is_magic() -> bool {
    scroll::last_device_is_magic_mouse()
}

fn tooltip(s: &DeviceStatus, l: Lang) -> String {
    match (s.connected, s.battery) {
        (false, _) => format!("Project M — Magic Mouse {}", l.pick("bağlı değil", "not connected")),
        (true, Some(b)) => format!("Project M — Magic Mouse {}", l.pct(b)),
        (true, None) => format!("Project M — Magic Mouse {}", l.pick("bağlı", "connected")),
    }
}

fn tray_menu<R: Runtime, M: Manager<R>>(app: &M, l: Lang) -> tauri::Result<Menu<R>> {
    let open = MenuItem::with_id(app, "open", l.pick("Ayarlar", "Settings"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", l.pick("Çıkış", "Quit"), true, None::<&str>)?;
    Menu::with_items(app, &[&open, &quit])
}

/// Dil değişince tepsi menüsünü ve ipucunu yeniden yaz.
fn relabel_tray(app: &AppHandle, l: Lang) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    if let Ok(menu) = tray_menu(app, l) {
        let _ = tray.set_menu(Some(menu));
    }
    if let Some(s) = app.state::<AppState>().status.lock().unwrap().as_ref() {
        let _ = tray.set_tooltip(Some(tooltip(s, l)));
    }
}

fn publish_status(app: &AppHandle, s: &DeviceStatus) {
    let state = app.state::<AppState>();
    *state.status.lock().unwrap() = Some(s.clone());
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(tooltip(s, state.lang())));
    }
    let _ = app.emit("device-changed", s);
}

fn monitor(app: AppHandle) {
    let mut last: Option<DeviceStatus> = None;
    let mut tick: u32 = 0;
    let mut warned = false;
    loop {
        let was_connected = last.as_ref().is_some_and(|s| s.connected);
        let mut s = device::status(false);
        let read_battery = s.connected && (!was_connected || tick % BATTERY_EVERY == 0);
        if read_battery {
            s = device::status(true);
        } else if let Some(prev) = &last {
            if s.connected {
                s.battery = prev.battery;
                s.battery_source = prev.battery_source.clone();
            }
        }

        if last.as_ref() != Some(&s) {
            publish_status(&app, &s);
        }

        let cfg = app.state::<AppState>().settings.lock().unwrap().clone();
        match s.battery {
            Some(b) if b < cfg.low_battery_threshold && !warned => {
                warned = true;
                if cfg.notifications {
                    let l = Lang::resolve(&cfg.language);
                    let body = match l {
                        Lang::Tr => format!("Pil seviyesi {}. Şarj etmeyi unutmayın.", l.pct(b)),
                        Lang::En => format!("Battery is at {}. Remember to charge it.", l.pct(b)),
                    };
                    let _ = app
                        .notification()
                        .builder()
                        .title(l.pick("Magic Mouse pili azaldı", "Magic Mouse battery low"))
                        .body(body)
                        .show();
                }
            }
            Some(b) if b >= cfg.low_battery_threshold + 5 => warned = false,
            _ => {}
        }

        last = Some(s);
        tick = tick.wrapping_add(1);
        std::thread::sleep(POLL);
    }
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            let path = settings::settings_path(&dir);
            let s = settings::load(&path);
            let lang = Lang::resolve(&s.language);
            scroll::apply(&s);
            scroll::start();
            app.manage(AppState { settings: Mutex::new(s), path, status: Mutex::new(None) });

            let menu = tray_menu(app, lang)?;
            let mut tray = TrayIconBuilder::with_id(TRAY_ID)
                .tooltip("Project M")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show_main(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            if std::env::args().any(|a| a == "--hidden") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }

            let handle = app.handle().clone();
            std::thread::Builder::new().name("projectm-monitor".into()).spawn(move || monitor(handle))?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Pencereyi kapatmak uygulamayı kapatmaz; tepside çalışmaya devam eder.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_settings,
            get_status,
            refresh_status,
            install_driver,
            open_driver_guide,
            last_scroll_device_is_magic,
            system_language
        ])
        .run(tauri::generate_context!())
        .expect("Project M başlatılamadı");
}
