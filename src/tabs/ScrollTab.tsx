import { useState } from "react";
import type { MiddleClick, Settings } from "../api";
import { Group, Row, Slider, Switch } from "../components/controls";
import { useT } from "../i18n";

export function ScrollTab({ s, update }: { s: Settings; update: (p: Partial<Settings>) => void }) {
  const m = useT();
  const t = m.scroll;
  const mc = m.middle;
  const [middleHits, setMiddleHits] = useState(0);
  const hint = s.middleClick === "hold" ? mc.hintHold : s.middleClick === "alt" ? mc.hintAlt : mc.hintOff;

  return (
    <>
      <Group title={t.title}>
        <div className="row row-stack">
          <Slider
            label={t.speed}
            value={s.speed}
            display={`${s.speed.toFixed(2)}×`}
            min={0.25}
            max={4}
            step={0.05}
            ends={[t.slow, t.fast]}
            onChange={(v) => update({ speed: v })}
          />
        </div>
        <Switch label={t.invertV} hint={t.invertVHint} checked={s.invertVertical} onChange={(v) => update({ invertVertical: v })} />
        <Switch label={t.invertH} checked={s.invertHorizontal} onChange={(v) => update({ invertHorizontal: v })} />
        <Switch label={t.smooth} checked={s.smooth} onChange={(v) => update({ smooth: v })} />
        {s.smooth && (
          <div className="row row-stack row-nested">
            <Slider
              label={t.smoothMs}
              value={s.smoothMs}
              display={`${s.smoothMs} ms`}
              min={40}
              max={400}
              step={10}
              ends={[t.short, t.long]}
              onChange={(v) => update({ smoothMs: v })}
            />
          </div>
        )}
        <Switch label={t.onlyMagic} hint={t.onlyMagicHint} checked={s.onlyMagicMouse} onChange={(v) => update({ onlyMagicMouse: v })} />
      </Group>

      <Group title={t.tryTitle}>
        <div className="try" tabIndex={0} aria-label={t.tryLabel}>
          {Array.from({ length: 30 }, (_, i) => (
            <p key={i} className={i % 5 === 4 ? "wide" : undefined}>{t.lines[i % t.lines.length]}</p>
          ))}
        </div>
      </Group>

      <Group title={mc.title}>
        <Row title={<label htmlFor="middle">{mc.method}</label>} hint={hint}>
          <select
            id="middle"
            className="select"
            value={s.middleClick}
            onChange={(e) => update({ middleClick: e.currentTarget.value as MiddleClick })}
          >
            <option value="off">{mc.off}</option>
            <option value="hold">{mc.hold}</option>
            <option value="alt">{mc.alt}</option>
          </select>
        </Row>
        {s.middleClick === "hold" && (
          <div className="row row-stack row-nested">
            <Slider
              label={mc.holdMs}
              value={s.middleHoldMs}
              display={`${s.middleHoldMs} ms`}
              min={200}
              max={1500}
              step={50}
              ends={[mc.short, mc.long]}
              onChange={(v) => update({ middleHoldMs: v })}
            />
          </div>
        )}
        {s.middleClick !== "off" && (
          <div
            className={middleHits ? "pad hit" : "pad"}
            key={middleHits}
            onMouseDown={(e) => {
              if (e.button === 1) {
                e.preventDefault(); // otomatik kaydırma imlecini açma
                setMiddleHits((n) => n + 1);
              }
            }}
          >
            {middleHits ? mc.padCount(middleHits) : mc.pad}
          </div>
        )}
      </Group>
    </>
  );
}
