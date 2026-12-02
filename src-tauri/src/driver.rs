//! Kullanıcının indirdiği Apple sürücüsünü (.inf) yönetici yetkisiyle kurar.
//! Sürücü dosyaları uygulamayla dağıtılmaz.

use crate::i18n::Lang;
use std::path::Path;

pub const DRIVER_GUIDE_URL: &str = "https://github.com/tealtadpole/MagicMouse2DriversWin11x64";

pub fn validate_inf(path: &str, l: Lang) -> Result<(), String> {
    let p = Path::new(path);
    let is_inf = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("inf"));
    if !is_inf {
        return Err(l.pick("Lütfen bir .inf dosyası seçin.", "Please choose an .inf file.").into());
    }
    if path.contains('"') {
        return Err(l.pick("Dosya yolu geçersiz karakter içeriyor.", "The file path contains an invalid character.").into());
    }
    if !p.is_file() {
        return Err(l.pick("Dosya bulunamadı.", "File not found.").into());
    }
    Ok(())
}

/// Başarıda `Ok(yeniden_başlatma_gerekli)` döner.
#[cfg(windows)]
pub fn install(inf_path: &str, l: Lang) -> Result<bool, String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::{PCWSTR, w};

    validate_inf(inf_path, l)?;
    let params: Vec<u16> = format!("/add-driver \"{inf_path}\" /install")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: w!("pnputil.exe"),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut info).map_err(|_| {
            l.pick(
                "Yönetici izni verilmedi ya da pnputil başlatılamadı.",
                "Administrator permission was denied or pnputil could not start.",
            )
            .to_string()
        })?;
        if info.hProcess.is_invalid() {
            return Err(l.pick("pnputil süreci alınamadı.", "Could not get the pnputil process.").into());
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 0u32;
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        match code {
            0 => Ok(false),
            // 3010: ERROR_SUCCESS_REBOOT_REQUIRED
            3010 => Ok(true),
            other => Err(format!("{}: {other}", l.pick("pnputil hata koduyla bitti", "pnputil exited with error code"))),
        }
    }
}

#[cfg(not(windows))]
pub fn install(_inf_path: &str, l: Lang) -> Result<bool, String> {
    Err(l.pick("Yalnızca Windows'ta desteklenir.", "Only supported on Windows.").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_inf_and_missing_files() {
        assert!(validate_inf(r"C:\x\driver.exe", Lang::En).is_err());
        assert!(validate_inf(r"C:\definitely\not\here.inf", Lang::En).is_err());
        assert!(validate_inf("C:\\a\"b.inf", Lang::Tr).is_err());
    }

    #[test]
    fn accepts_existing_inf() {
        let p = std::env::temp_dir().join(format!("projectm-{}.INF", std::process::id()));
        std::fs::write(&p, "").unwrap();
        assert!(validate_inf(p.to_str().unwrap(), Lang::En).is_ok());
        std::fs::remove_file(p).ok();
    }
}
