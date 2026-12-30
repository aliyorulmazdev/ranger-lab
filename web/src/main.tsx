import { useState, useEffect, useRef } from "react";
import { createRoot } from "react-dom/client";
import {
  ArrowUpRight,
  X,
  ChevronRight,
  CircleAlert,
  BookOpen,
  GitBranch,
} from "lucide-react";
import "@fontsource-variable/inter";
import "@fontsource/source-serif-4/latin-400.css";
import "@fontsource/barlow-condensed/latin-600.css";
import "@fontsource/ibm-plex-mono/latin-500.css";
import "./style.css";
import {
  api,
  fmt,
  human,
  waitTime,
  type Input,
  type Catalog,
  type Queue,
} from "./api";
import { Results } from "./Results";
import { Config } from "./Config";
import { Icon } from "./Icon";
const repo = "https://github.com/aliyorulmazdev/ranger-lab";
function Runs({
  queue,
  catalog,
  selected,
  cancel,
  clone,
}: {
  queue: Queue;
  catalog: Catalog;
  selected: string;
  cancel: (id: string) => void;
  clone: (i: Input) => void;
}) {
  let v = queue.jobs.find((x) => x.id === selected);
  if (selected && v?.phase === "done")
    return <Results key={v.id} job={v} catalog={catalog} clone={clone} />;
  if (selected && v)
    return (
      <section className="sheet waiting">
        <a className="textLink" href="#runs">
          ← All runs
        </a>
        <div className="eyebrow">
          {v.profile.precision ? "Deep" : "Standard"} · {fmt(v.profile.ap)} AP
        </div>
        <h1>{catalog.zones[v.profile.zone].name}</h1>
        <h2>
          {v.phase === "queued"
            ? "Queue position " + (v.ahead + 1)
            : v.phase === "running"
              ? stage(v.progress)
              : "Run " + v.phase}
        </h2>
        {["queued", "running"].includes(v.phase) && (
          <>
            <progress max={100} value={v.progress} />
            <div className="spread">
              <span>
                {v.phase === "queued"
                  ? v.ahead + " ahead · estimated start " + waitTime(v.eta_ms)
                  : v.progress +
                    "% · estimated remaining " +
                    waitTime(v.finish_ms)}
              </span>
              <button className="outline" onClick={() => cancel(v.id)}>
                Cancel run
              </button>
            </div>
            <p>
              Feel free to leave this page. Your run continues on the server.
              Estimates use worker availability and{" "}
              {queue.measured
                ? "recent run times."
                : "initial timing assumptions."}
            </p>
          </>
        )}
        {!["queued", "running"].includes(v.phase) && (
          <button className="outline" onClick={() => clone(v.profile)}>
            Use settings
          </button>
        )}
      </section>
    );
  return (
    <section className="sheet">
      <div className="spread">
        <h1>My runs</h1>
        <a className="outline" href="#simulate">
          New run
        </a>
      </div>
      <p>
        Up to 25 recent runs, stored for at most 24 hours. Keep your browser
        data to retain access.
      </p>
      {!queue.jobs.length && <p>No runs yet.</p>}
      {queue.jobs.map((j) => (
        <a key={j.id} href={"#runs/" + j.id} className="runRow">
          <span>
            <b>{catalog.zones[j.profile.zone].name}</b>
            <small>
              {new Date(j.created).toLocaleString("en-US")} · {j.profile.ap} AP
              · {j.profile.precision ? "Deep" : "Standard"}
            </small>
          </span>
          <div>
            <span className={j.phase === "done" ? "mint" : "gold"}>
              {j.phase === "queued"
                ? "#" + (j.ahead + 1) + " · " + waitTime(j.eta_ms)
                : j.phase === "running"
                  ? j.progress + "%"
                  : j.phase}
            </span>
            <ChevronRight />
          </div>
        </a>
      ))}
    </section>
  );
}
function stage(p: number) {
  return p < 14
    ? "Screening rotations"
    : p < 40
      ? "Testing approach angles"
      : p < 54
        ? "Comparing movement"
        : "Refining add-ons and validating";
}
function Guide({ c }: { c: Catalog }) {
  return (
    <article className="sheet guide">
      <div className="eyebrow">Field manual · {c.version}</div>
      <h1>Reading a run</h1>
      <p>
        Ranger Lab searches for the time to defeat the last enemy in a modeled
        pack. It doesn’t play the game. Profile data and rotation rules are
        public; your job is not.
      </p>
      <h2>How ranking works</h2>
      <p>
        Directed chains generate {fmt(c.routes)} paths. A fast estimate selects
        diverse openings, then the Rust engine simulates damage, targeting,
        movement and skill add-ons with shared random scenarios. The rank
        balances mean penalized time and the slow-run cutoff (P90). Separate
        trials determine the displayed medians. A dash means the pack did not
        clear by that percentile.
      </p>
      <p>
        Each trial stops at 15 seconds. Unfinished packs incur a penalty
        proportional to remaining HP. This is a bounded search, not proof of a
        global optimum. Pairwise differences below a few frames may not be
        meaningful.
      </p>
      <h2>What’s estimated</h2>
      <p>
        Zone records and NPC collision radii inform the model. Attack areas,
        monster HP, DR, turning and movement are estimates. Collision size is
        not an attack hitbox. Offensive buffs are active from the start.
        Resources are assumed sustainable, and the model excludes incoming
        damage, party members, crowd control, bosses and event scripts.
      </p>
      <div className="spread">
        <h2>Skill index</h2>
        <a className="textLink" href={repo + "/tree/main/routes"}>
          Contribute a route ↗
        </a>
      </div>
      {c.skills.map((s, i) => (
        <a
          key={s.id}
          target="_blank"
          rel="noreferrer"
          href={"https://bdocodex.com/us/skill/" + s.id + "/"}
          className="runRow"
        >
          <div>
            <Icon id={i} skill={s} />
            <span>
              {s.name}
              <small>
                {s.code} · {s.key}
              </small>
            </span>
          </div>
          <small>
            {s.cd}s CD · {s.targets} targets <ArrowUpRight size={13} />
          </small>
        </a>
      ))}
    </article>
  );
}
function App() {
  const [catalog, setC] = useState<Catalog>(),
    [queue, setQ] = useState<Queue>(),
    [data, setD] = useState<Input>(),
    [hash, setH] = useState(location.hash),
    [err, setErr] = useState(""),
    [sending, setSending] = useState(false);
  const serial = useRef(0);
  async function refresh() {
    const i = ++serial.current;
    const q = await api<Queue>("jobs");
    if (serial.current === i) setQ(q);
    return q;
  }
  useEffect(() => {
    const change = () => {
      setH(location.hash);
      window.scrollTo(0, 0);
    };
    window.addEventListener("hashchange", change);
    api<Catalog>("catalog")
      .then((c) => {
        setC(c);
        setD(c.defaults);
      })
      .catch((e) => setErr(human(e)));
    return () => window.removeEventListener("hashchange", change);
  }, []);
  const active = queue?.jobs.some((j) =>
    ["running", "queued"].includes(j.phase),
  );
  useEffect(() => {
    let stop = false,
      t = 0;
    async function poll() {
      let delay = active ? 800 : 8000;
      try {
        await refresh();
      } catch (e) {
        setErr(human(e));
        delay = 12000;
      }
      if (!stop) t = window.setTimeout(poll, document.hidden ? 15000 : delay);
    }
    poll();
    return () => {
      stop = true;
      clearTimeout(t);
    };
  }, [active]);
  async function send() {
    if (sending) return;
    setSending(true);
    setErr("");
    try {
      const { id } = await api<{ id: string }>("jobs", "POST", data);
      await refresh();
      location.hash = "runs/" + id;
    } catch (e) {
      setErr(human(e));
    } finally {
      setSending(false);
    }
  }
  async function cancel(id: string) {
    try {
      await api("jobs/" + id, "DELETE");
      await refresh();
    } catch (e) {
      setErr(human(e));
    }
  }
  const page = hash.split("/")[0] || "#simulate";
  return (
    <>
      <header>
        <div className="shell">
          <a href="#simulate" className="brand">
            <img src="/crest.svg" alt="" />
            Ranger Lab
          </a>
          <nav>
            {[
              ["#simulate", "Simulation"],
              ["#runs", "My runs"],
              ["#guide", "Field guide"],
            ].map(([u, l]) => (
              <a key={u} href={u} className={page === u ? "selected" : ""}>
                {l}
                {u === "#runs" && active && <i />}
              </a>
            ))}
          </nav>
          <a className="github" href={repo} target="_blank" rel="noreferrer">
            <GitBranch size={18} />
            <span>GitHub</span>
            <ArrowUpRight size={13} />
          </a>
        </div>
      </header>
      <main className="shell">
        {err && (
          <div role="alert" className="error">
            <CircleAlert />
            {err}
            <button aria-label="Dismiss" onClick={() => setErr("")}>
              <X />
            </button>
          </div>
        )}
        {catalog && data ? (
          page === "#guide" ? (
            <Guide c={catalog} />
          ) : page === "#runs" ? (
            queue ? (
              <Runs
                queue={queue}
                selected={hash.split("/")[1]}
                catalog={catalog}
                cancel={cancel}
                clone={(o) => {
                  setD(o);
                  location.hash = "simulate";
                }}
              />
            ) : (
              <p>Loading your runs…</p>
            )
          ) : (
            <Config
              catalog={catalog}
              queue={queue}
              data={data}
              update={setD}
              send={send}
              sending={sending}
            />
          )
        ) : (
          <p>Connecting to the engine…</p>
        )}
        <footer>
          <span>
            Awakening Ranger · PvE &nbsp; / &nbsp; Unofficial fan tool
          </span>
          <a href="#guide">
            <BookOpen size={14} /> Model assumptions
          </a>
        </footer>
      </main>
    </>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
