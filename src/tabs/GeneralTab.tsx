import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api, type DeviceStatus } from "../api";
import { Group, Row } from "../components/controls";
import { useT } from "../i18n";

const TONE = { active: "ok", installed: "warn", notInstalled: "bad" } as const;

export function GeneralTab({
  status,
  onStatus,
  onError,
}: {
  status: DeviceStatus | null;
  onStatus: (s: DeviceStatus) => void;
  onError: (e: string) => void;
}) {
  const m = useT();
  const g = m.general;
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  async function refresh() {
    setBusy(true);
    try {
      onStatus(await api.refreshStatus());
    } catch (e) {
      onError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function install() {
    const path = await open({ multiple: false, directory: false, filters: [{ name: g.infFilter, extensions: ["inf"] }] });
    if (typeof path !== "string") return;
    setBusy(true);
    setNotice(null);
    try {
      const reboot = await api.installDriver(path);
      setNotice(reboot ? g.installedReboot : g.installedOk);
      onStatus(await api.refreshStatus());
    } catch (e) {
      onError(String(e));
    } finally {
      setBusy(false);
    }
  }

  const driver = status ? { ...g.driver[status.driver], tone: TONE[status.driver] } : null;

  return (
    <>
      <Group title={g.connection}>
        <Row
          title={status == null ? g.checking : status.connected ? g.mouseConnected : g.mouseMissing}
          hint={status && !status.connected ? g.mouseMissingHint : "Bluetooth"}
        >
          <button className="btn quiet" onClick={refresh} disabled={busy}>{g.refresh}</button>
        </Row>
        <Row
          title={g.battery}
          hint={status?.battery != null ? undefined : status?.driver === "active" ? g.batteryHidden : g.batteryUnreadable}
        >
          <span className="figure-num">{status?.battery != null ? m.pct(status.battery) : "—"}</span>
        </Row>
      </Group>

      <Group title={g.scrollDriver}>
        {driver && (
          <div className="driver">
            <span className={`state state-${driver.tone}`}>{driver.label}</span>
            <p>{driver.text}</p>
          </div>
        )}
        {status?.driver === "notInstalled" && (
          <ol className="steps">
            <li>{g.step1}</li>
            <li>{g.step2(<code>.inf</code>)}</li>
          </ol>
        )}
        <div className="actions">
          {status?.driver !== "active" && (
            <button className="btn primary" onClick={install} disabled={busy}>{g.install}</button>
          )}
          <button className="btn quiet" onClick={() => api.openDriverGuide().catch((e) => onError(String(e)))}>
            {g.openGuide}
          </button>
        </div>
        {notice && <p className="notice" role="status">{notice}</p>}
      </Group>
    </>
  );
}
