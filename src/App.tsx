import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { api, type DeviceStatus, type Settings } from "./api";
import { guessLang, I18nProvider, MESSAGES, type Lang } from "./i18n";
import { GeneralTab } from "./tabs/GeneralTab";
import { ScrollTab } from "./tabs/ScrollTab";
import { AppTab } from "./tabs/AppTab";
import "./App.css";

type Tab = "general" | "scroll" | "app";
const TAB_IDS: Tab[] = ["general", "scroll", "app"];

function App() {
  const [tab, setTab] = useState<Tab>("general");
  const [status, setStatus] = useState<DeviceStatus | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [systemLang, setSystemLang] = useState<Lang>(guessLang);
  const [error, setError] = useState<string | null>(null);
  const saveTimer = useRef<number | undefined>(undefined);
  const tabRefs = useRef<(HTMLButtonElement | null)[]>([]);

  useEffect(() => {
    api.getSettings().then(setSettings).catch((e) => setError(String(e)));
    api.getStatus().then(setStatus).catch((e) => setError(String(e)));
    api.systemLanguage().then(setSystemLang).catch(() => {});
    const un = api.onDeviceChanged(setStatus);
    return () => {
      un.then((f) => f());
    };
  }, []);

  const lang: Lang = settings && settings.language !== "auto" ? settings.language : systemLang;
  const m = MESSAGES[lang];

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  // Ayar ekranda hemen değişir; kaydetme (ve uygulama) kısa bir gecikmeyle toplanır.
  function update(patch: Partial<Settings>) {
    if (!settings) return;
    const next = { ...settings, ...patch };
    setSettings(next);
    window.clearTimeout(saveTimer.current);
    saveTimer.current = window.setTimeout(() => {
      api.setSettings(next).then(() => setError(null)).catch((e) => setError(String(e)));
    }, 150);
  }

  function onTabKey(e: KeyboardEvent, i: number) {
    const d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const n = (i + d + TAB_IDS.length) % TAB_IDS.length;
    setTab(TAB_IDS[n]);
    tabRefs.current[n]?.focus();
  }

  const active = TAB_IDS.indexOf(tab);
  const connected = !!status?.connected;

  return (
    <I18nProvider lang={lang}>
      <div className="app">
        <aside className="rail">
          <div className="wordmark">Project M</div>
          <div className="rail-status" aria-live="polite">
            <p className={connected ? "conn on" : "conn"}>
              <span className="conn-dot" aria-hidden />
              {status == null ? m.rail.searching : connected ? m.rail.connected : m.rail.disconnected}
            </p>
            {status && (
              <p className="rail-meta">
                {connected && (status.battery != null ? m.rail.battery(status.battery) : m.rail.batteryUnknown)}
                {connected && <br />}
                {m.rail.driver[status.driver]}
              </p>
            )}
          </div>
        </aside>

        <main className="pane">
          <div className="tabs" role="tablist" aria-label={m.tabsLabel} style={{ ["--i" as string]: active }}>
            <span className="tabs-thumb" aria-hidden />
            {TAB_IDS.map((id, i) => (
              <button
                key={id}
                ref={(el) => {
                  tabRefs.current[i] = el;
                }}
                role="tab"
                id={`tab-${id}`}
                aria-selected={tab === id}
                aria-controls="panel"
                tabIndex={tab === id ? 0 : -1}
                className="tab"
                onClick={() => setTab(id)}
                onKeyDown={(e) => onTabKey(e, i)}
              >
                {m.tabs[id]}
              </button>
            ))}
          </div>

          {error && (
            <div className="alert" role="alert">
              <span>{error}</span>
              <button className="btn quiet small" onClick={() => setError(null)}>{m.close}</button>
            </div>
          )}

          <div id="panel" role="tabpanel" aria-labelledby={`tab-${tab}`} className="panel">
            {tab === "general" && <GeneralTab status={status} onStatus={setStatus} onError={setError} />}
            {tab === "scroll" && settings && <ScrollTab s={settings} update={update} />}
            {tab === "app" && settings && <AppTab s={settings} update={update} onError={setError} />}
          </div>
        </main>
      </div>
    </I18nProvider>
  );
}

export default App;
