//! Düşük seviye fare hook'u: tekerlek olaylarını yakalar, ayarlara göre
//! dönüştürüp `SendInput` ile yeniden gönderir. Orta tık öykünmesi için
//! sol tuş olaylarını da `click` durum makinesine verir.
//!
//! - Hook callback'i asla bloklamaz; olayı bir kanala atıp hemen döner.
//! - Kendi gönderdiğimiz olaylar `dwExtraInfo = SIGNATURE` ile tanınır, döngü olmaz.
//! - Hangi farenin kullanıldığı Raw Input ile izlenir. LL hook, olayın hangi
//!   cihazdan geldiğini söylemediği için "en son hareket eden fare" kullanılır.
//!   Bu yüzden başka fareden Magic Mouse'a geçerken ilk tekerlek olayı
//!   dönüştürülmeden geçebilir.

use crate::settings::Settings;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, OnceLock, RwLock};

pub const SIGNATURE: usize = 0x504A_4D4D; // "PJMM"
const TICK_MS: u64 = 8;

static CONFIG: LazyLock<RwLock<Settings>> = LazyLock::new(|| RwLock::new(Settings::default()));
static LAST_IS_MAGIC: AtomicBool = AtomicBool::new(false);
static STARTED: OnceLock<()> = OnceLock::new();

pub fn apply(settings: &Settings) {
    if let Ok(mut c) = CONFIG.write() {
        *c = settings.clone();
    }
}

pub fn last_device_is_magic_mouse() -> bool {
    LAST_IS_MAGIC.load(Ordering::Relaxed)
}

fn should_intercept(cfg: &Settings) -> bool {
    !cfg.is_identity() && (!cfg.only_magic_mouse || LAST_IS_MAGIC.load(Ordering::Relaxed))
}

#[cfg(windows)]
pub fn start() {
    if STARTED.set(()).is_err() {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel::<(bool, i32)>();
    imp::TX.set(tx).ok();
    std::thread::Builder::new().name("projectm-inject".into()).spawn(move || imp::injector(rx)).ok();
    std::thread::Builder::new().name("projectm-hook".into()).spawn(imp::hook_thread).ok();
}

#[cfg(not(windows))]
pub fn start() {
    let _ = STARTED.set(());
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::click::{Action, Emulator, Event, Mode};
    use crate::scroll_math::{Scaler, Smoother, is_magic_mouse_id};
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::sync::atomic::AtomicIsize;
    use std::sync::Mutex;
    use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::*;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::Input::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    pub static TX: OnceLock<Sender<(bool, i32)>> = OnceLock::new();
    static DEVICE_CACHE: LazyLock<Mutex<HashMap<isize, bool>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

    // Orta tık öykünmesi. Hook ve mesaj penceresi aynı thread'de çalışır.
    static EMU: LazyLock<Mutex<Emulator>> = LazyLock::new(|| Mutex::new(Emulator::default()));
    static MSG_HWND: AtomicIsize = AtomicIsize::new(0);
    const TIMER_HOLD: usize = 1;
    const WM_PM_ACTION: u32 = WM_APP + 1;
    const ACTIONS: [Action; 7] = [
        Action::StartTimer,
        Action::CancelTimer,
        Action::LeftDown,
        Action::LeftClick,
        Action::MiddleDown,
        Action::MiddleUp,
        Action::MaskAlt,
    ];

    fn msg_hwnd() -> HWND {
        HWND(MSG_HWND.load(Ordering::Relaxed) as *mut c_void)
    }

    fn click_config() -> (Mode, u32) {
        CONFIG.read().map(|c| (Mode::parse(&c.middle_click), c.middle_hold_ms)).unwrap_or((Mode::Off, 400))
    }

    /// Sol tuş ve hareket olaylarını orta tık durum makinesine verir. `true`: olayı yut.
    fn click_hook(msg: u32, info: &MSLLHOOKSTRUCT) -> bool {
        let Ok(mut emu) = EMU.lock() else { return false };
        let (mode, hold_ms) = click_config();
        let ev = match msg {
            WM_LBUTTONDOWN => {
                // Yeni bir basış yalnızca Magic Mouse'tan geliyorsa ele alınır.
                if !emu.is_busy() && (mode == Mode::Off || !LAST_IS_MAGIC.load(Ordering::Relaxed)) {
                    return false;
                }
                let alt = unsafe { GetAsyncKeyState(VK_MENU.0 as i32) } as u16 & 0x8000 != 0;
                Event::LeftDown { x: info.pt.x, y: info.pt.y, alt }
            }
            _ if !emu.is_busy() => return false,
            WM_LBUTTONUP => Event::LeftUp,
            _ => Event::Move { x: info.pt.x, y: info.pt.y },
        };
        let out = emu.handle(mode, ev);
        drop(emu);
        run_actions(&out.actions, hold_ms, true);
        out.swallow
    }

    /// Zamanlayıcı hemen kurulur; giriş üretimi hook'un içinde değil, mesaj penceresinde yapılır.
    fn run_actions(actions: &[Action], hold_ms: u32, from_hook: bool) {
        let hwnd = msg_hwnd();
        for &a in actions {
            unsafe {
                match a {
                    Action::StartTimer => {
                        SetTimer(Some(hwnd), TIMER_HOLD, hold_ms, None);
                    }
                    Action::CancelTimer => {
                        let _ = KillTimer(Some(hwnd), TIMER_HOLD);
                    }
                    _ if from_hook => {
                        let code = ACTIONS.iter().position(|x| *x == a).unwrap_or(0);
                        let _ = PostMessageW(Some(hwnd), WM_PM_ACTION, WPARAM(code), LPARAM(0));
                    }
                    _ => send_action(a),
                }
            }
        }
    }

    fn mouse_input(flags: MOUSE_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: 0, dwFlags: flags, time: 0, dwExtraInfo: SIGNATURE },
            },
        }
    }

    fn key_input(vk: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: SIGNATURE },
            },
        }
    }

    fn send_action(a: Action) {
        // 0xE8: atanmamış sanal tuş; Alt'ın tek başına basılmış sayılıp menüyü açmasını engeller.
        const VK_MASK: u16 = 0xE8;
        let inputs: Vec<INPUT> = match a {
            Action::LeftDown => vec![mouse_input(MOUSEEVENTF_LEFTDOWN)],
            Action::LeftClick => vec![mouse_input(MOUSEEVENTF_LEFTDOWN), mouse_input(MOUSEEVENTF_LEFTUP)],
            Action::MiddleDown => vec![mouse_input(MOUSEEVENTF_MIDDLEDOWN)],
            Action::MiddleUp => vec![mouse_input(MOUSEEVENTF_MIDDLEUP)],
            Action::MaskAlt => vec![key_input(VK_MASK, KEYBD_EVENT_FLAGS(0)), key_input(VK_MASK, KEYEVENTF_KEYUP)],
            Action::StartTimer | Action::CancelTimer => return,
        };
        unsafe {
            SendInput(&inputs, size_of::<INPUT>() as i32);
        }
    }

    unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 {
            let msg = wparam.0 as u32;
            if matches!(msg, WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE) {
                let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
                // Bizim ve başka programların ürettiği olaylar dokunulmadan geçer.
                let injected = info.dwExtraInfo == SIGNATURE || info.flags & LLMHF_INJECTED != 0;
                if !injected && click_hook(msg, info) {
                    return LRESULT(1);
                }
            } else if msg == WM_MOUSEWHEEL || msg == WM_MOUSEHWHEEL {
                let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
                if info.dwExtraInfo != SIGNATURE {
                    let intercept = CONFIG.read().map(|c| should_intercept(&c)).unwrap_or(false);
                    if intercept {
                        let delta = ((info.mouseData >> 16) as u16) as i16 as i32;
                        if let Some(tx) = TX.get() {
                            if tx.send((msg == WM_MOUSEHWHEEL, delta)).is_ok() {
                                return LRESULT(1); // Orijinal olayı yut.
                            }
                        }
                    }
                }
            }
        }
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }

    fn device_is_magic(handle: HANDLE) -> bool {
        let key = handle.0 as isize;
        if let Some(v) = DEVICE_CACHE.lock().ok().and_then(|m| m.get(&key).copied()) {
            return v;
        }
        let mut size = 0u32;
        let mut is_magic = false;
        unsafe {
            GetRawInputDeviceInfoW(Some(handle), RIDI_DEVICENAME, None, &mut size);
            if size > 0 {
                let mut buf = vec![0u16; size as usize];
                let n = GetRawInputDeviceInfoW(Some(handle), RIDI_DEVICENAME, Some(buf.as_mut_ptr() as *mut c_void), &mut size);
                if n != u32::MAX && n > 0 {
                    is_magic = is_magic_mouse_id(&String::from_utf16_lossy(&buf[..n as usize]));
                }
            }
        }
        if let Ok(mut m) = DEVICE_CACHE.lock() {
            m.insert(key, is_magic);
        }
        is_magic
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if msg == WM_INPUT {
            let mut header = RAWINPUTHEADER::default();
            let mut size = size_of::<RAWINPUTHEADER>() as u32;
            let n = unsafe {
                GetRawInputData(
                    HRAWINPUT(lparam.0 as *mut c_void),
                    RID_HEADER,
                    Some(&mut header as *mut _ as *mut c_void),
                    &mut size,
                    size_of::<RAWINPUTHEADER>() as u32,
                )
            };
            // hDevice == 0: SendInput ile üretilmiş olay (bizimki dahil); yok say.
            if n != u32::MAX && !header.hDevice.is_invalid() && !header.hDevice.0.is_null() {
                LAST_IS_MAGIC.store(device_is_magic(header.hDevice), Ordering::Relaxed);
            }
        } else if msg == WM_INPUT_DEVICE_CHANGE {
            // Cihaz takılıp çıkarıldıysa handle'lar yeniden kullanılabilir.
            if let Ok(mut m) = DEVICE_CACHE.lock() {
                m.clear();
            }
        } else if msg == WM_TIMER && wparam.0 == TIMER_HOLD {
            let _ = unsafe { KillTimer(Some(hwnd), TIMER_HOLD) };
            let (mode, hold_ms) = click_config();
            let out = EMU.lock().map(|mut e| e.handle(mode, Event::Timer));
            if let Ok(out) = out {
                run_actions(&out.actions, hold_ms, false);
            }
            return LRESULT(0);
        } else if msg == WM_PM_ACTION {
            if let Some(&a) = ACTIONS.get(wparam.0) {
                send_action(a);
            }
            return LRESULT(0);
        }
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    pub fn hook_thread() {
        unsafe {
            let Ok(hmod) = GetModuleHandleW(None) else { return };
            let hinst: HINSTANCE = hmod.into();
            let class = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: hinst,
                lpszClassName: w!("ProjectMRawInput"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("ProjectMRawInput"),
                w!(""),
                WINDOW_STYLE(0),
                0, 0, 0, 0,
                Some(HWND_MESSAGE),
                None,
                Some(hinst),
                None,
            );
            if let Ok(hwnd) = hwnd {
                MSG_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
                let rid = RAWINPUTDEVICE {
                    usUsagePage: 0x01, // Generic Desktop
                    usUsage: 0x02,     // Mouse
                    dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
                    hwndTarget: hwnd,
                };
                let _ = RegisterRawInputDevices(&[rid], size_of::<RAWINPUTDEVICE>() as u32);
            }
            let Ok(hook) = SetWindowsHookExW(WH_MOUSE_LL, Some(hook_proc), Some(hinst), 0) else {
                eprintln!("project-m: fare hook'u kurulamadı");
                return;
            };
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let _ = UnhookWindowsHookEx(hook);
        }
    }

    fn inject(horizontal: bool, delta: i32) {
        if delta == 0 {
            return;
        }
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: delta as _,
                    dwFlags: if horizontal { MOUSEEVENTF_HWHEEL } else { MOUSEEVENTF_WHEEL },
                    time: 0,
                    dwExtraInfo: SIGNATURE,
                },
            },
        };
        unsafe {
            SendInput(&[input], size_of::<INPUT>() as i32);
        }
    }

    pub fn injector(rx: Receiver<(bool, i32)>) {
        let mut scalers = [Scaler::default(), Scaler::default()];
        let mut smoothers = [Smoother::default(), Smoother::default()];
        let tick = Duration::from_millis(TICK_MS);
        let mut next_tick = Instant::now();
        loop {
            let idle = smoothers.iter().all(Smoother::is_idle);
            let wait = if idle { Duration::from_secs(3600) } else { next_tick.saturating_duration_since(Instant::now()) };
            match rx.recv_timeout(wait) {
                Ok((horizontal, delta)) => {
                    let cfg = CONFIG.read().map(|c| c.clone()).unwrap_or_default();
                    let axis = horizontal as usize;
                    let invert = if horizontal { cfg.invert_horizontal } else { cfg.invert_vertical };
                    let out = scalers[axis].scale(delta, cfg.speed, invert);
                    if cfg.smooth {
                        if idle {
                            next_tick = Instant::now();
                        }
                        smoothers[axis].push(out, (cfg.smooth_ms as u64 / TICK_MS).max(1) as u32);
                    } else {
                        inject(horizontal, out);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            let now = Instant::now();
            if now >= next_tick && !smoothers.iter().all(Smoother::is_idle) {
                for (axis, sm) in smoothers.iter_mut().enumerate() {
                    inject(axis == 1, sm.tick());
                }
                next_tick = now + tick;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // LAST_IS_MAGIC global olduğu için tek testte sırayla denenir.
    #[test]
    fn intercept_rules() {
        LAST_IS_MAGIC.store(true, Ordering::Relaxed);
        assert!(!should_intercept(&Settings::default()));

        let cfg = Settings { speed: 2.0, ..Default::default() };
        assert!(should_intercept(&cfg));
        LAST_IS_MAGIC.store(false, Ordering::Relaxed);
        assert!(!should_intercept(&cfg));
        let all = Settings { only_magic_mouse: false, ..cfg.clone() };
        assert!(should_intercept(&all));
    }
}
