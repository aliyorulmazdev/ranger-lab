import { useState, useEffect, useRef, memo } from "react";
import {
  ArrowLeft,
  Play,
  Pause,
  SkipForward,
  RotateCcw,
  Download,
  ChevronLeft,
  ChevronRight,
} from "lucide-react";
import {
  api,
  human,
  secs,
  fmt,
  effects,
  aim,
  type Job,
  type Trace,
  type Catalog,
  type Input,
  type Report,
  type Pick,
} from "./api";
import { Icon } from "./Icon";
import { Arena } from "./Map";
type Props = { catalog: Catalog; job: Job; clone: (p: Input) => void };
const number = (i: number) => String(i + 1).padStart(2, "0");
const movement = [6, 12, 16];
const trialId = (a: Pick, mode: string) =>
  mode === "median"
    ? a.test.typical
    : mode === "slow"
      ? a.test.slow
      : Number(mode);
const Ranked = memo(function Ranked({
  report,
  catalog,
  rank,
  select,
}: {
  report: Report;
  catalog: Catalog;
  rank: number;
  select: (n: number) => void;
}) {
  return (
    <div className="rankList">
      {report.picks.map((p, i) => (
        <button
          key={i}
          className={rank === i ? "selected" : ""}
          onClick={() => select(i)}
          aria-label={"Watch rotation " + (i + 1)}
        >
          <div className="spread">
            <span className="mono">
              {number(i)} · {p.name}
            </span>
            <b>{secs(p.test.median)}</b>
          </div>
          <div className="tinyIcons">
            {p.route.skills.slice(0, 6).map((c, j) => (
              <Icon key={j} skill={catalog.skills[c]} id={c} />
            ))}
            <small>+{Math.max(0, p.route.skills.length - 6)}</small>
          </div>
        </button>
      ))}
    </div>
  );
});
function wilson(n: number, total: number) {
  const z = 1.96,
    p = n / total,
    d = 1 + (z * z) / total,
    mid = (p + (z * z) / (2 * total)) / d,
    w =
      (z * Math.sqrt((p * (1 - p)) / total + (z * z) / (4 * total * total))) /
      d;
  return (
    Math.max(0, (mid - w) * 100).toFixed(1) +
    "–" +
    Math.min(100, (mid + w) * 100).toFixed(1) +
    "%"
  );
}
function exportHits(trace: Trace, c: Catalog) {
  const rows = [
    "Frame,Time,Skill,Target,Damage,Back attack,Critical,DR reduction,Effective AP",
  ];
  for (let e of trace[1].events)
    for (let h of e.hits)
      rows.push(
        [
          e.at,
          (e.at / 60).toFixed(3),
          c.skills[e.skill]?.code ?? "Seed",
          h[0] + 1,
          ...h.slice(1),
          trace[1].frames[e.at - 1].ap,
        ].join(","),
      );
  let a = document.createElement("a");
  a.href = URL.createObjectURL(
    new Blob([rows.join("\r\n")], { type: "text/csv" }),
  );
  a.download = "ranger-hits.csv";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
export function Results({ job, catalog, clone }: Props) {
  const [report, setReport] = useState<Report>(),
    [rank, setRank] = useState(0),
    [mode, setMode] = useState("median"),
    [trace, setTrace] = useState<Trace>(),
    [error, setError] = useState(""),
    [auto, setAuto] = useState(false);
  const cache = useRef(new Map<string, Trace>());
  const p = report?.picks[rank],
    z = catalog.zones[job.profile.zone],
    trial = p ? trialId(p, mode) : 0;
  useEffect(() => {
    let abort = new AbortController();
    api<Report>("jobs/" + job.id + "/result", "GET", undefined, abort.signal)
      .then(setReport)
      .catch((e) => {
        if (!abort.signal.aborted) setError(human(e));
      });
    return () => abort.abort();
  }, [job.id]);
  useEffect(() => {
    if (!p) return;
    const key = rank + "/" + trial,
      abort = new AbortController();
    setTrace(cache.current.get(key));
    setError("");
    if (!cache.current.has(key))
      api<Trace>(
        "jobs/" + job.id + "/replay/" + key,
        "GET",
        undefined,
        abort.signal,
      )
        .then((t) => {
          if (abort.signal.aborted) return;
          if (cache.current.size >= 6)
            cache.current.delete(cache.current.keys().next().value!);
          cache.current.set(key, t);
          setTrace(t);
        })
        .catch((e) => {
          if (!abort.signal.aborted) setError(human(e));
        });
    return () => abort.abort();
  }, [job.id, rank, trial, p]);
  if (!p || !report) return <p>{error || "Reading report…"}</p>;
  function choose(i: number) {
    if (i !== rank) {
      setTrace(undefined);
      setRank(i);
    }
  }
  return (
    <div className="report">
      <div className="spread">
        <a className="textLink" href="#runs">
          <ArrowLeft size={15} /> My runs
        </a>
        <button className="outline" onClick={() => clone(job.profile)}>
          Edit &amp; rerun
        </button>
      </div>
      <div className="spread resultTitle">
        <h1>{z.name}</h1>
        <div className="meta">
          {job.profile.ap} AP · {fmt(report.candidates)} candidates ·{" "}
          {fmt(report.simulations)} simulations ·{" "}
          {(report.elapsed_ms / 1000).toFixed(2)}s compute
        </div>
      </div>
      <div className="results">
        <aside className="sheet rankings">
          <div className="spread">
            <h2>Rankings</h2>
            <small className="mono">P50</small>
          </div>
          <button
            className="outline playlist"
            aria-pressed={auto}
            onClick={() => {
              if (!auto) {
                choose(0);
                setMode("median");
              }
              setAuto(!auto);
            }}
          >
            {auto
              ? "Stop playlist"
              : "Play all " + report.picks.length + " rotations"}
          </button>
          <Ranked
            report={report}
            catalog={catalog}
            select={choose}
            rank={rank}
          />
        </aside>
        <div className="resultBody">
          <section className="sheet viewer">
            <div className="spread viewerHead">
              <div>
                <div className="eyebrow">
                  {rank === 0 ? "Recommended" : "Candidate"} ·{" "}
                  {aim[p.route.aim]}
                </div>
                <h2>Rotation {number(rank)}</h2>
              </div>
              <div className="group">
                <button
                  className="iconBtn"
                  aria-label="Previous"
                  onClick={() =>
                    choose(
                      (rank + report.picks.length - 1) % report.picks.length,
                    )
                  }
                >
                  <ChevronLeft />
                </button>
                <select
                  aria-label="Validation trial"
                  value={mode}
                  onChange={(e) => setMode(e.target.value)}
                >
                  <option value="median">Median run</option>
                  <option value="slow">Slow run · P90</option>
                  {p.test.times.map((t, i) => (
                    <option key={i} value={i}>
                      Pack {i + 1} · {secs(t)}
                    </option>
                  ))}
                </select>
                <button
                  className="iconBtn"
                  aria-label="Next"
                  onClick={() => choose((rank + 1) % report.picks.length)}
                >
                  <ChevronRight />
                </button>
              </div>
            </div>
            <div className="kpis">
              {[
                ["Median", secs(p.test.median)],
                ["Slow · P90", secs(p.test.p90)],
                ["Test clears", p.test.complete + " / " + p.test.times.length],
                ["Training P50", secs(p.train.median)],
              ].map(([title, v]) => (
                <div key={title}>
                  <small>{title}</small>
                  <b>{v}</b>
                </div>
              ))}
            </div>
            {trace ? (
              <Player
                key={rank + "/" + trial}
                trace={trace}
                catalog={catalog}
                pick={p}
                job={job}
                auto={auto}
                advance={() => {
                  if (rank === report.picks.length - 1) setAuto(false);
                  else choose(rank + 1);
                }}
              />
            ) : (
              <p className="loading">{error || "Preparing replay…"}</p>
            )}
          </section>
          <section className="sheet addonSheet">
            <div className="spread">
              <h2>Skill add-ons</h2>
              <span className="mono">{p.route.mods.length} / 6</span>
            </div>
            <div className="addonGrid">
              {p.route.mods.map(([c, a, b]) => (
                <div key={c}>
                  <div className="group">
                    <Icon id={c} skill={catalog.skills[c]} />
                    <b>{catalog.skills[c].name}</b>
                  </div>
                  {[a, b].map((k) => (
                    <div key={k} className="spread">
                      {effects[k]}
                      <small>
                        {catalog.skills[c].durations[k]
                          ? catalog.skills[c].durations[k] + "s"
                          : "Instant"}
                      </small>
                    </div>
                  ))}
                </div>
              ))}
            </div>
          </section>
        </div>
      </div>
      <section className="sheet compare">
        <h2>Rotations &amp; validation</h2>
        <p>
          Ranked on training packs. Test times use different, matched packs. The
          selected route’s 95% Wilson interval for simulated clears is{" "}
          {wilson(p.test.complete, p.test.times.length)}. These are model
          outcomes, not server timings.
        </p>
        <div className="scroll">
          <table>
            <thead>
              <tr>
                <th>Rank</th>
                <th>Median</th>
                <th>P90</th>
                <th>Wins vs. selected</th>
                <th>Sequence &amp; add-ons</th>
              </tr>
            </thead>
            <tbody>
              {report.picks.map((v, i) => (
                <tr key={i} className={rank === i ? "active" : ""}>
                  <td>
                    <button
                      className="outline"
                      onClick={() => {
                        choose(i);
                        window.scrollTo(0, 0);
                      }}
                    >
                      ▶ {number(i)}
                    </button>
                  </td>
                  <td>{secs(v.test.median)}</td>
                  <td>{secs(v.test.p90)}</td>
                  <td>
                    {rank === i
                      ? "Reference"
                      : v.test.times.filter(
                          (f, n) =>
                            f && (!p.test.times[n] || f < p.test.times[n]),
                        ).length +
                        " / " +
                        v.test.times.length}
                  </td>
                  <td>
                    <div className="tinyIcons">
                      {v.route.skills.map((c, k) => (
                        <Icon key={k} id={c} skill={catalog.skills[c]} />
                      ))}
                    </div>
                    <details>
                      <summary>
                        {v.route.mods.length} add-ons · {aim[v.route.aim]}
                      </summary>
                      {v.route.mods.map(([c, x, y]) => (
                        <div className="group" key={c}>
                          <Icon id={c} skill={catalog.skills[c]} />
                          {catalog.skills[c].code} · {effects[x]} / {effects[y]}
                        </div>
                      ))}
                    </details>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}
function Player({
  trace,
  catalog,
  pick,
  job,
  advance,
  auto,
}: {
  trace: Trace;
  catalog: Catalog;
  pick: Pick;
  job: Job;
  advance: () => void;
  auto: boolean;
}) {
  const [summary, { frames, casts, events }] = trace;
  const [at, setAt] = useState(0),
    [playing, play] = useState(true),
    [rate, setRate] = useState(1);
  const frame = frames[at],
    zone = catalog.zones[job.profile.zone];
  const end = frames.length - 1;
  const rail = useRef<HTMLDivElement>(null);
  const cast = casts.find((a) => a.end > at) ?? casts[casts.length - 1];
  const last = events.filter((e) => e.at <= at + 1).at(-1);
  const skill = catalog.skills[cast.skill];
  const next = useRef(advance);
  next.current = advance;
  useEffect(() => {
    if (auto) {
      setAt(0);
      play(true);
    }
  }, [auto]);
  useEffect(() => {
    if (!playing) return;
    let start = performance.now(),
      init = at,
      handle = 0;
    function tick(t: number) {
      if (document.hidden) {
        start = t;
        init = live.current;
      }
      const n = init + Math.floor(Math.max(0,t - start) * 0.06 * rate);
      if (n >= end) {
        setAt(end);
        play(false);
        if (auto) next.current();
        return;
      }
      setAt(n);
      handle = requestAnimationFrame(tick);
    }
    handle = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(handle);
  }, [playing, rate, auto, trace]);
  const live = useRef(at);
  live.current = at;
  useEffect(() => {
    let b = rail.current?.children[cast.slot] as HTMLElement | undefined;
    if (b && rail.current)
      rail.current.scrollLeft =
        b.offsetLeft - rail.current.offsetLeft - rail.current.clientWidth / 2;
  }, [cast.slot]);
  function seek(n: number) {
    setAt(Math.min(end, Math.max(0, n)));
    play(false);
  }
  return (
    <>
      <div className="arena">
        <Arena zone={zone} trace={trace} frame={at} />
        <div className="hud">
          <span>
            AP {frame.ap.toFixed(1)} · AS {frame.speed}%
          </span>
          <span>{fmt(frame.damage)} DMG</span>
        </div>
        <div className="legend">
          <span className="mint">◆ Ranger</span>
          <span className="gold">▲ Facing</span>
          <span className="coral">◢ Rear</span>
          <span>○ Body</span>
        </div>
      </div>
      <div className="player">
        <div className="spread">
          <div className="group">
            {skill && <Icon skill={skill} id={cast.skill} />}
            <span>
              <b>
                {skill?.name ?? (cast.skill === 21 ? "Cooldown" : "Reposition")}
              </b>
              <small>
                {skill?.key} · {cast.end - cast.at}f{" "}
                {cast.reduced ? "· Reduced" : ""}
              </small>
            </span>
          </div>
          <span className="mono">
            {((at + 1) / 60).toFixed(2)} / {(frames.length / 60).toFixed(2)}s
          </span>
        </div>
        <input
          aria-label="Replay frame"
          type="range"
          min={0}
          max={end}
          value={at}
          onChange={(e) => seek(+e.target.value)}
        />
        <div className="spread">
          <div className="group controls">
            <button
              aria-label={playing ? "Pause" : "Play"}
              onClick={() => {
                if (at === end) setAt(0);
                play(!playing);
              }}
            >
              {playing ? <Pause /> : <Play />}
            </button>
            <button
              aria-label="Restart"
              onClick={() => {
                setAt(0);
                play(false);
                requestAnimationFrame(() => play(true));
              }}
            >
              <RotateCcw />
            </button>
            <button onClick={() => seek(at - 1)}>−1f</button>
            <button onClick={() => seek(at + 1)}>+1f</button>
            <select
              aria-label="Replay speed"
              value={rate}
              onChange={(e) => setRate(+e.target.value)}
            >
              {[0.1, 0.25, 0.5, 1, 2, 4].map((x) => (
                <option value={x} key={x}>
                  {x}×
                </option>
              ))}
            </select>
            <button aria-label="Next cast" onClick={() => seek(cast.end)}>
              <SkipForward />
            </button>
          </div>
          <small>
            {at === end
              ? summary.clear
                ? "Cleared"
                : "Time limit"
              : last
                ? (catalog.skills[last.skill]?.code ?? "Seed") +
                  " · " +
                  last.hits.length +
                  " hits · " +
                  last.hits.filter((h) => h[2]).length +
                  " rear"
                : "Waiting for contact"}
          </small>
        </div>
        <div ref={rail} className="rail">
          {pick.route.skills.map((c, i) => {
            let s = catalog.skills[c],
              part = casts.find((x) => x.slot === i && x.skill === c);
            return (
              <button
                className={
                  (cast.slot === i ? "active " : "") +
                  (movement.includes(c) ? "coral" : "")
                }
                key={i}
                title={s.name + " · " + s.key}
                disabled={!part}
                onClick={() => seek(part!.at)}
              >
                <Icon id={c} skill={s} />
                {s.code}
              </button>
            );
          })}
        </div>
        <div className="buffs">
          {effects.map((v, i) =>
            frame.buffs & (1 << i) ? <span key={i}>{v}</span> : null,
          )}
          {job.profile.guardian && <span>Guardian</span>}
          {job.profile.rage > 0 && <span>Rage {job.profile.rage}%</span>}
        </div>
        <details>
          <summary>
            Targets · {summary.kills} defeated · {fmt(summary.damage)} total
            damage
          </summary>
          <div className="mobGrid">
            {frame.mobs.map((m, i) => (
              <div key={i}>
                <div className="spread">
                  <small>
                    {i + 1}. {zone.mobs[i].name}
                  </small>
                  <b>{m[3] ? "−" + m[3] + " DR" : ""}</b>
                </div>
                <progress max={frames[0].mobs[i][2]} value={m[2]} />
              </div>
            ))}
          </div>
        </details>
        <details>
          <summary>
            Hit log · {summary.contacts} contacts · {summary.rear} back attacks
          </summary>
          <button
            className="outline"
            onClick={() => exportHits(trace, catalog)}
          >
            <Download /> Export CSV
          </button>
          <div className="scroll">
            <table>
              <thead>
                <tr>
                  <th>Frame</th>
                  <th>Skill</th>
                  <th>Hits</th>
                  <th>Damage</th>
                  <th>Misses</th>
                </tr>
              </thead>
              <tbody>
                {events.map((e, i) => (
                  <tr key={i}>
                    <td>
                      <button className="subtle" onClick={() => seek(e.at - 1)}>
                        {e.at} ↗
                      </button>
                    </td>
                    <td>{catalog.skills[e.skill]?.code ?? "Seed"}</td>
                    <td>{e.hits.length}</td>
                    <td>{fmt(e.hits.reduce((n, h) => n + h[1], 0))}</td>
                    <td>
                      {e.misses
                        .map(
                          ([id, k]) =>
                            id + 1 + ": " + ["", "area", "limit", "evade"][k],
                        )
                        .join(", ") || "—"}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </details>
      </div>
    </>
  );
}
