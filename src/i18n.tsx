import { createContext, useContext, type ReactNode } from "react";

export type Lang = "tr" | "en";
export type LangSetting = "auto" | Lang;

const tr = {
  tabs: { general: "Genel", scroll: "Fare", app: "Uygulama" },
  tabsLabel: "Ayarlar",
  close: "Kapat",
  pct: (n: number) => `%${n}`,

  rail: {
    searching: "Aranıyor",
    connected: "Bağlı",
    disconnected: "Bağlı değil",
    battery: (n: number) => `Pil %${n}`,
    batteryUnknown: "Pil okunamıyor",
    driver: {
      active: "Kaydırma sürücüsü etkin",
      installed: "Sürücü fareye bağlı değil",
      notInstalled: "Kaydırma sürücüsü kurulu değil",
    },
  },

  general: {
    connection: "Bağlantı",
    checking: "Kontrol ediliyor",
    mouseConnected: "Magic Mouse 2 bağlı",
    mouseMissing: "Magic Mouse bulunamadı",
    mouseMissingHint: "Farenin açık olduğundan ve Bluetooth ayarlarında eşleştiğinden emin olun.",
    refresh: "Yenile",
    battery: "Pil",
    batteryHidden: "Apple sürücüsü kuruluyken Windows pil seviyesini paylaşmıyor.",
    batteryUnreadable: "Pil seviyesi okunamadı.",
    scrollDriver: "Kaydırma sürücüsü",
    driver: {
      active: { label: "Etkin", text: "Parmakla kaydırma Apple sürücüsüyle çalışıyor." },
      installed: {
        label: "Bağlı değil",
        text: "Sürücü kurulu ama fareye bağlanmamış. Fareyi kapatıp açın; düzelmezse bilgisayarı yeniden başlatın.",
      },
      notInstalled: { label: "Kurulu değil", text: "Windows'ta parmakla kaydırma için Apple'ın Magic Mouse 2 sürücüsü gerekiyor." },
    },
    step1: "Rehberdeki sürücü paketini indirip bir klasöre çıkarın.",
    step2: (file: ReactNode) => <>Paketteki {file} dosyasını seçin. Windows yönetici izni isteyecek.</>,
    install: "Sürücüyü kur",
    openGuide: "Kurulum rehberini aç",
    infFilter: "Sürücü bilgi dosyası",
    installedReboot: "Sürücü kuruldu. Etkinleşmesi için bilgisayarı yeniden başlatın.",
    installedOk: "Sürücü kuruldu.",
  },

  scroll: {
    title: "Kaydırma",
    speed: "Hız",
    slow: "Yavaş",
    fast: "Hızlı",
    invertV: "Dikey yönü ters çevir",
    invertVHint: "macOS'taki doğal kaydırma gibi",
    invertH: "Yatay yönü ters çevir",
    smooth: "Yumuşak kaydırma",
    smoothMs: "Yumuşatma süresi",
    short: "Kısa",
    long: "Uzun",
    onlyMagic: "Yalnızca Magic Mouse",
    onlyMagicHint: "Kapatırsanız bu ayarlar diğer farelere ve touchpad'e de uygulanır.",
    tryTitle: "Deneme alanı",
    tryLabel: "Kaydırma deneme alanı",
    lines: [
      "Magic Mouse'un üzerinde parmağınızı kaydırarak bu alanı deneyin.",
      "Hız ayarı her kaydırma hareketinin ne kadar ilerleyeceğini belirler.",
      "Yön ters çevrildiğinde içerik parmağınızla aynı yöne gider.",
      "Yumuşak kaydırma, hareketi birkaç kısa adıma yayar.",
      "Yatay kaydırmayı denemek için bu satırlar pencereden geniştir; parmağınızı sağa sola kaydırın.",
    ],
  },

  middle: {
    title: "Orta tık",
    method: "Orta tık yöntemi",
    off: "Kapalı",
    hold: "Basılı tut",
    alt: "Alt + tık",
    hintOff: "Apple sürücüsü yalnızca sol ve sağ tık gönderir; orta tık için bir yöntem seçin.",
    hintHold: "Sol tıkı imleci oynatmadan basılı tutun. Hızlı tık ve sürükleme normal çalışır.",
    hintAlt: "Alt tuşu basılıyken sol tık, orta tık olur.",
    holdMs: "Basılı tutma süresi",
    short: "Kısa",
    long: "Uzun",
    pad: "Orta tıkı burada deneyin",
    padCount: (n: number) => `${n} orta tık algılandı`,
  },

  app: {
    autostart: "Windows açılışında başlat",
    autostartHint: "Sistem tepsisinde, pencere açılmadan başlar.",
    lowBattery: "Düşük pil bildirimi",
    threshold: "Bildirim eşiği",
    language: "Dil",
    languageAuto: "Sistem dili",
    footnote:
      "Pencereyi kapatınca Project M sistem tepsisinde çalışmaya devam eder. Tamamen kapatmak için tepsi simgesine sağ tıklayıp Çıkış'ı seçin.",
  },
};

export type Messages = typeof tr;

const en: Messages = {
  tabs: { general: "General", scroll: "Mouse", app: "App" },
  tabsLabel: "Settings",
  close: "Close",
  pct: (n) => `${n}%`,

  rail: {
    searching: "Searching",
    connected: "Connected",
    disconnected: "Not connected",
    battery: (n) => `Battery ${n}%`,
    batteryUnknown: "Battery unavailable",
    driver: {
      active: "Scroll driver active",
      installed: "Driver not attached to mouse",
      notInstalled: "Scroll driver not installed",
    },
  },

  general: {
    connection: "Connection",
    checking: "Checking",
    mouseConnected: "Magic Mouse 2 connected",
    mouseMissing: "Magic Mouse not found",
    mouseMissingHint: "Make sure the mouse is turned on and paired in Bluetooth settings.",
    refresh: "Refresh",
    battery: "Battery",
    batteryHidden: "Windows doesn't report the battery level while the Apple driver is installed.",
    batteryUnreadable: "Couldn't read the battery level.",
    scrollDriver: "Scroll driver",
    driver: {
      active: { label: "Active", text: "Finger scrolling works through the Apple driver." },
      installed: {
        label: "Not attached",
        text: "The driver is installed but not attached to the mouse. Turn the mouse off and on; if that doesn't help, restart the computer.",
      },
      notInstalled: { label: "Not installed", text: "Finger scrolling on Windows needs Apple's Magic Mouse 2 driver." },
    },
    step1: "Download the driver package from the guide and extract it to a folder.",
    step2: (file) => <>Choose the {file} file from the package. Windows will ask for administrator permission.</>,
    install: "Install driver",
    openGuide: "Open setup guide",
    infFilter: "Driver information file",
    installedReboot: "Driver installed. Restart the computer to activate it.",
    installedOk: "Driver installed.",
  },

  scroll: {
    title: "Scrolling",
    speed: "Speed",
    slow: "Slow",
    fast: "Fast",
    invertV: "Reverse vertical scrolling",
    invertVHint: "Like natural scrolling on macOS",
    invertH: "Reverse horizontal scrolling",
    smooth: "Smooth scrolling",
    smoothMs: "Smoothing time",
    short: "Short",
    long: "Long",
    onlyMagic: "Magic Mouse only",
    onlyMagicHint: "When off, these settings also apply to other mice and touchpads.",
    tryTitle: "Try it here",
    tryLabel: "Scrolling test area",
    lines: [
      "Swipe a finger on the Magic Mouse to scroll this area.",
      "Speed sets how far each scroll movement travels.",
      "With direction reversed, content moves the same way as your finger.",
      "Smooth scrolling spreads each movement over a few short steps.",
      "These lines are wider than the window so you can try horizontal scrolling; swipe left and right.",
    ],
  },

  middle: {
    title: "Middle click",
    method: "Middle click method",
    off: "Off",
    hold: "Press and hold",
    alt: "Alt + click",
    hintOff: "Apple's driver only sends left and right clicks. Choose a method for middle click.",
    hintHold: "Hold a left click without moving the pointer. Quick clicks and drags work as usual.",
    hintAlt: "A left click while holding Alt becomes a middle click.",
    holdMs: "Hold time",
    short: "Short",
    long: "Long",
    pad: "Try middle click here",
    padCount: (n) => `${n} middle clicks detected`,
  },

  app: {
    autostart: "Start with Windows",
    autostartHint: "Starts in the system tray without opening the window.",
    lowBattery: "Low battery notification",
    threshold: "Notify below",
    language: "Language",
    languageAuto: "System language",
    footnote:
      "Closing the window keeps Project M running in the system tray. To quit completely, right-click the tray icon and choose Quit.",
  },
};

export const MESSAGES: Record<Lang, Messages> = { tr, en };

/** Dil adları her zaman kendi dillerinde gösterilir. */
export const LANG_NAMES: Record<Lang, string> = { tr: "Türkçe", en: "English" };

const Ctx = createContext<Messages>(tr);
export const I18nProvider = ({ lang, children }: { lang: Lang; children: ReactNode }) => (
  <Ctx.Provider value={MESSAGES[lang]}>{children}</Ctx.Provider>
);
export const useT = () => useContext(Ctx);

/** WebView dili; Windows dili gelene kadar ilk tahmin. */
export const guessLang = (): Lang => (navigator.language.toLowerCase().startsWith("tr") ? "tr" : "en");
