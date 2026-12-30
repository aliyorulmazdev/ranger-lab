import { useState, useRef } from "react";
import {
  ArrowRight,
  ChevronDown,
  X,
  Settings2,
  Shield,
  Swords,
  Clock3,
  Crosshair,
  Compass,
  CircleHelp,
  Layers,
  Users,
} from "lucide-react";
import { fmt, waitTime, type Input, type Catalog, type Queue } from "./api";
type Props = {
  catalog: Catalog;
  queue?: Queue;
  data: Input;
  update: (p: Input) => void;
  send: () => void;
  sending: boolean;
};
function Field({
  label,
  id,
  min,
  max,
  unit,
  data,
  update,
}: {
  label: string;
  id: keyof Input;
  min: number;
  max: number;
  unit?: string;
} & Pick<Props, "data" | "update">) {
  const [temp, set] = useState<string>();
  return (
    <label className="field">
      <span>{label}</span>
      <div>
        <input
          aria-label={label}
          type="number"
          min={min}
          max={max}
          required
          value={temp ?? Number(data[id])}
          onChange={(e) => {
            set(e.target.value);
            if (e.target.value)
              update({
                ...data,
                [id]: Math.min(max, Math.max(min, Math.round(+e.target.value))),
              });
          }}
          onBlur={() => set(undefined)}
        />
        <small>{unit ?? ""}</small>
      </div>
    </label>
  );
}
export function Config({ catalog, queue, data, update, send, sending }: Props) {
  const z = catalog.zones[data.zone],
    [filter, setFilter] = useState(""),
    modal = useRef<HTMLDialogElement>(null);
  const f = (
    id: keyof Input,
    label: string,
    l: number,
    h: number,
    u?: string,
  ) => (
    <Field
      id={id}
      label={label}
      min={l}
      max={h}
      unit={u}
      data={data}
      update={update}
    />
  );
  const diff = data.ap - z.cap,
    available = queue && queue.waiting + queue.running < queue.capacity;
  return (
    <>
      <div className="hero">
        <div className="heroInner">
          <div className="eyebrow">
            <i />
            Monster zone &nbsp; / &nbsp; Lv. {z.level}
          </div>
          <button
            className="spot"
            onClick={() => {
              setFilter("");
              modal.current?.showModal();
            }}
            aria-label={"Change zone: " + z.name}
          >
            <h1>{z.name}</h1>
            <ChevronDown size={22} />
          </button>
          <div className="heroStats">
            <span>
              <Swords /> {z.sheet} AP
            </span>
            <span>
              <Shield /> {z.dp} DP
            </span>
            <span>
              <Users /> {z.mobs.length} targets
            </span>
            <span>
              <Crosshair /> {fmt(z.cap)} AP limit
            </span>
          </div>
        </div>
        <dialog ref={modal} className="picker">
          <div className="spread">
            <h2>Choose a monster zone</h2>
            <button
              className="iconBtn"
              aria-label="Close"
              onClick={() => modal.current?.close()}
            >
              <X />
            </button>
          </div>
          <input
            placeholder="Filter zones…"
            aria-label="Filter zones"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
          />
          <div className="scroll">
            {catalog.zones
              .map((a, i) => ({ a, i }))
              .reverse()
              .filter(({ a }) =>
                a.name.toLowerCase().includes(filter.toLowerCase()),
              )
              .map(({ a, i }) => (
                <button
                  key={i}
                  className={data.zone === i ? "active" : ""}
                  onClick={() => {
                    update({
                      ...data,
                      zone: i,
                      ap: a.cap,
                      hp_pct: 100,
                      spread_pct: 100,
                      turn: 45,
                    });
                    modal.current?.close();
                  }}
                >
                  <span>{a.name}</span>
                  <small>
                    {a.sheet} AP · {fmt(a.cap)} cap
                  </small>
                </button>
              ))}
          </div>
        </dialog>
      </div>
      <form
        className="workbench"
        onSubmit={(e) => {
          e.preventDefault();
          send();
        }}
      >
        <div>
          <section className="sheet">
            <div className="spread">
              <h2>
                <Swords /> Character stats
              </h2>
              <button
                type="button"
                className="subtle"
                onClick={() =>
                  update({ ...catalog.defaults, zone: data.zone, ap: z.cap })
                }
              >
                Reset to preset
              </button>
            </div>
            <div className="fields">
              <label className="field">
                <span>
                  Total PvE AP{" "}
                  <button
                    className="inline"
                    type="button"
                    onClick={() => update({ ...data, ap: z.cap })}
                  >
                    Use cap
                  </button>
                </span>
                <div>
                  <input
                    aria-label="Total PvE AP"
                    type="number"
                    required
                    min={500}
                    max={4500}
                    value={data.ap || ""}
                    onChange={(e) => update({ ...data, ap: +e.target.value })}
                  />
                  <small className={diff < 0 ? "coral" : "mint"}>
                    {diff === 0 ? "At cap" : diff > 0 ? "+" + diff : diff}
                  </small>
                </div>
              </label>
              {f("speed", "Attack speed", 0, 100, "%")}
              {f("hit", "Hit rate", 1, 100, "%")}
              {f("crit", "Critical rate", 0, 100, "%")}
              {f("crit_damage", "Critical damage", 100, 400, "%")}
              {f("back_damage", "Back damage", 100, 350, "%")}
            </div>
            <div className="tip">
              <CircleHelp size={15} />
              Use total AP against monsters, not sheet AP. Enter stats before
              skill buffs and add-ons.
            </div>
            <div className="buffRow">
              <button
                type="button"
                aria-pressed={data.guardian}
                className={"switchRow " + (data.guardian ? "enabled" : "")}
                onClick={() => update({ ...data, guardian: !data.guardian })}
              >
                <Shield />
                <span>
                  Guardian<small>+30% speed · +20% crit</small>
                </span>
                <i className="switch" />
              </button>
              <label className="rage">
                Rage absorption
                <select
                  value={data.rage}
                  onChange={(e) => update({ ...data, rage: +e.target.value })}
                >
                  <option value="0">Off</option>
                  <option value="100">Z · 100%</option>
                  <option value="200">Z · 200%</option>
                </select>
              </label>
            </div>
          </section>
          <details className="sheet options">
            <summary>
              <span>
                <Settings2 />
                Advanced settings
              </span>
              <ChevronDown />
            </summary>
            <div className="fields">
              {f("bow_delta", "Bow AP offset", -500, 500)}
              {f("delay", "Extra input delay", 0, 250, "ms")}
              {f("fps", "Frame rate", 20, 360, "fps")}
              {f("hp_pct", "Pack HP scale", 25, 300, "%")}
              {f("spread_pct", "Pack spread", 30, 220, "%")}
              {f("turn", "Enemy turn rate", 0, 360, "°/s")}
              {f("risk", "Slow-run weight", 0, 100, "%")}
            </div>
            <p>
              Higher slow-run weight favors consistent rotations over a faster
              average. HP and movement are modeling assumptions.
            </p>
          </details>
          <details className="sheet options">
            <summary>
              <span>
                <Layers />
                Target profile · {z.mobs.length} bodies
              </span>
              <ChevronDown />
            </summary>
            <p>
              Base HP ≈ {fmt((z.hp * data.hp_pct) / 100)} · DR ≈ {z.dr} · Chase
              ≈ {z.speed} m/s
            </p>
            {[...new Set(z.mobs.map((m) => m.name))].map((name) => {
              const a = z.mobs.filter((m) => m.name === name);
              return (
                <div className="targetRow" key={name}>
                  <a target="_blank" rel="noreferrer" href={a[0].url}>
                    {a.length} × {name} ↗
                  </a>
                  <small>
                    R {a[0].radius} · H {a[0].height}
                  </small>
                </div>
              );
            })}
            <a
              className="textLink"
              href={z.url}
              target="_blank"
              rel="noreferrer"
            >
              View zone record ↗
            </a>
          </details>
        </div>
        <aside className="sheet ticket">
          <div className="spread">
            <h2>
              <Compass /> Simulation
            </h2>
            <small className="mono">PvE</small>
          </div>
          <div className="mode">
            {[false, true].map((v) => (
              <button
                type="button"
                key={String(v)}
                aria-pressed={data.precision === v}
                onClick={() => update({ ...data, precision: v })}
              >
                {v ? "Deep" : "Standard"}
                <small>{v ? "64" : "24"} test packs</small>
              </button>
            ))}
          </div>
          <div className="rulelist">
            <div>
              Rotation paths <b>{fmt(catalog.routes)}</b>
            </div>
            <div>
              Skill add-ons <b>Auto · up to 6</b>
            </div>
            <div>
              Targeting <b>3 strategies</b>
            </div>
            <div>
              Pack window <b>15 seconds</b>
            </div>
          </div>
          <div className="queueBox">
            <div className="spread">
              <span className="withIcon">
                <Clock3 />
                Estimated start
              </span>
              <strong>{queue ? waitTime(queue.starts_in_ms) : "—"}</strong>
            </div>
            <small>
              {queue
                ? queue.waiting +
                  " waiting · " +
                  queue.running +
                  "/" +
                  queue.workers +
                  " workers busy · ~" +
                  waitTime(queue.estimates[Number(data.precision)]) +
                  " run"
                : "Checking capacity…"}
            </small>
          </div>
          <button disabled={!available || sending} className="cta">
            {sending
              ? "Submitting…"
              : queue && !available
                ? "Queue is full"
                : "Run simulation"}
            <ArrowRight />
          </button>
          <p className="fine">
            Results stay private to this browser for up to 24 hours. No account
            needed.
          </p>
        </aside>
      </form>
    </>
  );
}
