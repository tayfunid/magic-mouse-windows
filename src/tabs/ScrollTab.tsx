import type { Settings } from "../api";
import { Group, Slider, Switch } from "../components/controls";
import { useT } from "../i18n";

export function ScrollTab({ s, update }: { s: Settings; update: (p: Partial<Settings>) => void }) {
  const t = useT().scroll;
  return (
    <>
      <Group>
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
    </>
  );
}
