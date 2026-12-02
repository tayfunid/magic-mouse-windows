//! Arayüz dışındaki metinler (tepsi, bildirim, hata) için Türkçe / İngilizce seçimi.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    /// Ayardaki değer: "tr", "en" ya da "auto" (Windows arayüz dili).
    pub fn resolve(setting: &str) -> Lang {
        match setting {
            "tr" => Lang::Tr,
            "en" => Lang::En,
            _ => system(),
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Tr => "tr",
            Lang::En => "en",
        }
    }

    pub fn pick<'a>(self, tr: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::Tr => tr,
            Lang::En => en,
        }
    }

    /// Yüzde: Türkçede "%15", İngilizcede "15%".
    pub fn pct(self, n: u8) -> String {
        match self {
            Lang::Tr => format!("%{n}"),
            Lang::En => format!("{n}%"),
        }
    }
}

/// Windows arayüz dili Türkçe ise Tr, değilse En.
pub fn system() -> Lang {
    #[cfg(windows)]
    {
        const LANG_TURKISH: u16 = 0x1f;
        let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
        if id & 0x3ff == LANG_TURKISH {
            return Lang::Tr;
        }
    }
    Lang::En
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_choice_wins() {
        assert_eq!(Lang::resolve("tr"), Lang::Tr);
        assert_eq!(Lang::resolve("en"), Lang::En);
        assert_eq!(Lang::resolve("auto"), system());
    }

    #[test]
    fn percent_format() {
        assert_eq!(Lang::Tr.pct(15), "%15");
        assert_eq!(Lang::En.pct(15), "15%");
    }
}
