export type Input = {
  zone: number;
  ap: number;
  speed: number;
  crit: number;
  hit: number;
  crit_damage: number;
  back_damage: number;
  guardian: boolean;
  rage: number;
  delay: number;
  fps: number;
  risk: number;
  precision: boolean;
  hp_pct: number;
  spread_pct: number;
  turn: number;
  bow_delta: number;
};
export type Enemy = {
  name: string;
  npc: number;
  role: string;
  url: string;
  radius: number;
  height: number;
  weight: number;
};
export type Zone = {
  id: number;
  name: string;
  level: number;
  sheet: number;
  recommended: number;
  cap: number;
  dp: number;
  hp: number;
  speed: number;
  dr: number;
  url: string;
  mobs: Enemy[];
};
export type Skill = {
  id: number;
  name: string;
  code: string;
  key: string;
  cd: number;
  targets: number;
  hits: number[];
  crit: number;
  durations: number[];
  events: number[][];
};
export type Catalog = {
  zones: Zone[];
  skills: Skill[];
  defaults: Input;
  version: string;
  routes: number;
  effects: string[];
};
export type Job = {
  id: string;
  created: number;
  phase: "queued" | "running" | "done" | "cancelled" | "failed" | "expired";
  progress: number;
  ahead: number;
  eta_ms: number;
  finish_ms: number;
  profile: Input;
};
export type Queue = {
  waiting: number;
  running: number;
  workers: number;
  capacity: number;
  estimates: [number, number];
  starts_in_ms: number;
  measured: number;
  jobs: Job[];
};
export type Dist = {
  median: number;
  p90: number;
  complete: number;
  mean: number;
  score: number;
  times: number[];
  typical: number;
  slow: number;
};
export type Pick = {
  name: string;
  route: { skills: number[]; mods: number[][]; aim: number };
  train: Dist;
  test: Dist;
};
export type Report = {
  input: Input;
  screened: number;
  candidates: number;
  simulations: number;
  elapsed_ms: number;
  version: string;
  picks: Pick[];
};
export type Point = [number, number];
export type Frame = {
  p: Point;
  yaw: number;
  ap: number;
  speed: number;
  damage: number;
  buffs: number;
  mobs: [Point, number, number, number][];
};
export type Cast = {
  at: number;
  end: number;
  slot: number;
  skill: number;
  reduced: boolean;
};
export type EventHit = {
  at: number;
  skill: number;
  area: { kind: number; at: Point; yaw: number; length: number; width: number };
  hits: [number, number, boolean, boolean, number][];
  misses: [number, number][];
};
export type Trace = [
  {
    clear: number;
    damage: number;
    kills: number;
    contacts: number;
    rear: number;
    wait: number;
    dot: number;
  },
  { frames: Frame[]; casts: Cast[]; events: EventHit[] },
];
export const fmt = (n: number) => Math.round(n).toLocaleString("en-US");
export const secs = (n: number) => (n ? (n / 60).toFixed(2) + "s" : "Limit");
export const waitTime = (ms: number) =>
  ms <= 0
    ? "Now"
    : ms < 1000
      ? "<1s"
      : ms < 60000
        ? Math.ceil(ms / 1000) + "s"
        : Math.floor(ms / 60000) + "m " + Math.floor((ms % 60000) / 1000) + "s";
export const aim = ["Pack center", "Ranged first", "Nearest"];
export const effects = [
  "DR +20",
  "Evasion +20",
  "Accuracy +20",
  "Critical rate +30%",
  "Attack speed +10%",
  "Move speed +10%",
  "Target DR −20",
  "Target evasion −20",
  "Target accuracy −20",
  "Target attack speed −5%",
  "Target move speed −5%",
  "Bleed 100 / 3s",
  "Recover 35 HP",
  "Recover 20 MP",
  "Down smash",
  "Air smash",
  "Back damage +5%",
  "Down damage +5%",
  "Air damage +5%",
  "Critical damage +5%",
  "Attack speed +10%",
  "AP +12",
  "Critical rate +20%",
  "Accuracy +24",
  "Accuracy +20",
  "Critical rate +10%",
];
const storageKey = "ranger.browser.v1";
function identity() {
  let key = localStorage.getItem(storageKey);
  if (!key) {
    key = Array.from(crypto.getRandomValues(new Uint8Array(32)), (x) =>
      x.toString(16).padStart(2, "0"),
    ).join("");
    localStorage.setItem(storageKey, key);
  }
  return key;
}
export async function api<T>(
  path: string,
  method = "GET",
  body?: Input,
  signal?: AbortSignal,
): Promise<T> {
  const r = await fetch("/api/" + path, {
    method,
    signal: signal ?? AbortSignal.timeout(12000),
    headers: {
      Authorization: "Bearer " + identity(),
      ...(body ? { "Content-Type": "application/json" } : {}),
    },
    body: body ? JSON.stringify(body) : undefined,
  });
  if (!r.ok)
    throw new Error(
      (await r.json().catch(() => ({}))).error || "Service error " + r.status,
    );
  return r.status === 204 ? (undefined as T) : r.json();
}
export function human(error: unknown) {
  return error instanceof Error ? error.message : "Connection failed";
}
