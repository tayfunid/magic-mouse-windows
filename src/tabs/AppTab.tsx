import { useEffect, useState } from "react";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import type { Settings } from "../api";
import { Group, Row, Slider, Switch } from "../components/controls";
import { LANG_NAMES, useT, type LangSetting } from "../i18n";

export function AppTab({ s, update, onError }: { s: Settings; update: (p: Partial<Settings>) => void; onError: (e: string) => void }) {
  const m = useT();
  const t = m.app;
  const [autostart, setAutostart] = useState(false);

  useEffect(() => {
    isEnabled().then(setAutostart).catch(() => setAutostart(false));
  }, []);

  async function toggleAutostart(v: boolean) {
    try {
      if (v) await enable();
      else await disable();
      setAutostart(await isEnabled());
    } catch (e) {
      onError(String(e));
    }
  }

  return (
    <>
      <Group>
        <Row title={<label htmlFor="lang">{t.language}</label>}>
          <select
            id="lang"
            className="select"
            value={s.language}
            onChange={(e) => update({ language: e.currentTarget.value as LangSetting })}
          >
            <option value="auto">{t.languageAuto}</option>
            <option value="tr" lang="tr">{LANG_NAMES.tr}</option>
            <option value="en" lang="en">{LANG_NAMES.en}</option>
          </select>
        </Row>
        <Switch label={t.autostart} hint={t.autostartHint} checked={autostart} onChange={toggleAutostart} />
        <Switch label={t.lowBattery} checked={s.notifications} onChange={(v) => update({ notifications: v })} />
        {s.notifications && (
          <div className="row row-stack row-nested">
            <Slider
              label={t.threshold}
              value={s.lowBatteryThreshold}
              display={m.pct(s.lowBatteryThreshold)}
              min={5}
              max={50}
              step={5}
              onChange={(v) => update({ lowBatteryThreshold: v })}
            />
          </div>
        )}
      </Group>
      <p className="footnote">{t.footnote}</p>
    </>
  );
}
