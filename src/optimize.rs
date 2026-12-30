use crate::{
    model::*,
    sim::{Outcome, random, simulate},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Distribution {
    pub median: i32,
    pub p90: i32,
    pub complete: usize,
    pub mean: f64,
    pub score: f64,
    pub times: Vec<i32>,
    pub typical: usize,
    pub slow: usize,
}
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Pick {
    pub name: String,
    pub route: Route,
    pub train: Distribution,
    pub test: Distribution,
}
#[derive(Serialize, Deserialize)]
pub struct Report {
    pub version: String,
    pub input: Input,
    pub screened: usize,
    pub candidates: usize,
    pub simulations: usize,
    pub elapsed_ms: u64,
    pub picks: Vec<Pick>,
}
pub const TEST_SEED: u32 = 950000;
fn summary(o: &Input, runs: Vec<Outcome>) -> Distribution {
    let n = runs.len();
    let mut order = (0..n).collect::<Vec<_>>();
    order.sort_by(|&a, &b| runs[a].loss.total_cmp(&runs[b].loss));
    let typical = order[(n - 1) / 2];
    let slow = order[(9 * n).div_ceil(10) - 1];
    let mean = runs.iter().map(|r| r.loss).sum::<f64>() / n as f64;
    Distribution {
        median: runs[typical].clear,
        p90: runs[slow].clear,
        complete: runs.iter().filter(|r| r.clear > 0).count(),
        mean,
        score: mean + (runs[slow].loss - mean) * o.risk as f64 / 100.,
        times: runs.iter().map(|r| r.clear).collect(),
        typical,
        slow,
    }
}
// Rank a wide pool cheaply, then simulate diverse prefixes. Never use an
// analytical score as the reported DPS or as the final ranking.
fn estimate(o: &Input, q: &[usize]) -> f64 {
    let d = db();
    let (mut frames, mut dmg) = (0., 0.);
    let mut next_cd = [0.; N];
    let mut prev = WAIT_ID;
    for (i, &c) in q.iter().enumerate() {
        let s = &d.skills[c];
        let f = timing(
            prev,
            c,
            q.get(i + 1).copied().unwrap_or(WAIT_ID),
            o.speed + 120,
        ) + 0.06 * o.delay as f64;
        frames = f64::max(frames, next_cd[c]);
        next_cd[c] = frames + 60. * s.cd as f64;
        let raw = s.hits.iter().sum::<u32>() + if c == BA { 5168 } else { 0 };
        let coverage = match c {
            NT | ER | TP | RG => 1.,
            WB | GW | SQ => 0.82,
            _ => 0.78,
        };
        dmg += raw as f64
            * coverage
            * (1. + (s.crit + o.crit).min(100) as f64 / 100. * (o.crit_damage - 100) as f64 / 100.)
            * ((480. - frames) / f).clamp(0., 1.);
        frames += f;
        prev = c;
        if frames >= 480. {
            break;
        }
    }
    dmg / frames.clamp(240., 480.)
}
const WAIT_ID: usize = N;
fn seed_mods(o: &Input, q: &[usize], mode: usize) -> Vec<[usize; 3]> {
    let mut ids = Vec::new();
    let mut template = match mode % 4 {
        1 => [[6, 4], [3, 19], [16, 5], [11, 3], [6, 4], [19, 16]],
        2 => [[4, 19], [3, 6], [11, 16], [19, 5], [3, 4], [6, 19]],
        3 => [[3, 6], [4, 19], [16, 11], [3, 19], [6, 4], [5, 16]],
        _ => [[4, 3], [6, 19], [16, 11], [4, 19], [3, 6], [16, 19]],
    };
    if o.hit < 98 {
        template[2] = [2, 7]
    }
    for &c in q {
        if db().skills[c].durations.is_empty() || ids.iter().any(|v: &[usize; 3]| v[0] == c) {
            continue;
        }
        let [a, b] = template[ids.len()];
        ids.push([c, a, b]);
        if ids.len() == 6 {
            break;
        }
    }
    ids
}
#[derive(Default)]
struct Search {
    evaluated: HashSet<Route>,
    runs: usize,
}
impl Search {
    fn insert(&mut self, out: &mut Vec<Pick>, name: &str, mut route: Route) {
        for a in &mut route.mods {
            if a[1] > a[2] {
                a.swap(1, 2)
            }
        }
        route.mods.sort();
        if self.evaluated.insert(route.clone()) {
            out.push(Pick {
                name: name.into(),
                route,
                train: Distribution::default(),
                test: Distribution::default(),
            })
        }
    }
    fn add(
        &mut self,
        out: &mut Vec<Pick>,
        o: &Input,
        name: &str,
        q: Vec<usize>,
        aim: u8,
        mode: usize,
    ) {
        let mods = seed_mods(o, &q, mode);
        self.insert(
            out,
            name,
            Route {
                skills: q,
                aim,
                mods,
            },
        );
    }
    fn evaluate(
        &mut self,
        o: &Input,
        list: &mut [Pick],
        iterations: usize,
        blind: bool,
        check: &mut impl FnMut(u8) -> bool,
        stage: u8,
    ) -> Result<(), String> {
        let base = if blind { TEST_SEED } else { 600000 };
        for (i, a) in list.iter_mut().enumerate() {
            if i % 4 == 0 && !check(stage) {
                return Err("stopped".into());
            }
            let mut values = Vec::with_capacity(iterations);
            for k in 0..iterations {
                if k % 16 == 15 && !check(stage) {
                    return Err("stopped".into());
                }
                values.push(simulate(o, &a.route, base + k as u32, false).0);
            }
            self.runs += iterations;
            if blind {
                a.test = summary(o, values)
            } else {
                a.train = summary(o, values)
            }
        }
        if !blind {
            list.sort_by(|a, b| {
                a.train
                    .score
                    .total_cmp(&b.train.score)
                    .then(b.train.complete.cmp(&a.train.complete))
            })
        }
        Ok(())
    }
}
fn diversify(list: Vec<Pick>, n: usize, max: usize) -> Vec<Pick> {
    let mut counts = BTreeMap::new();
    list.into_iter()
        .filter(|p| {
            let prefix = p.route.skills.iter().take(6).copied().collect::<Vec<_>>();
            let count = counts.entry(prefix).or_insert(0);
            *count += 1;
            *count <= max
        })
        .take(n)
        .collect()
}
pub fn compute(o: Input, mut check: impl FnMut(u8) -> bool) -> Result<Report, String> {
    if !o.valid() {
        return Err("invalid profile".into());
    }
    let start = Instant::now();
    let d = db();
    let deep = o.precision;
    let mut bag = Search::default();
    let mut rows = vec![];
    for a in &d.library {
        if a.applies(&o, &d.zones[o.zone]) {
            let mut r = a.route.clone();
            if r.mods.is_empty() {
                r.mods = seed_mods(&o, &r.skills, 0)
            }
            bag.insert(&mut rows, &a.name, r)
        }
    }
    let mut ranked = Vec::with_capacity(d.pool.len());
    for (i, q) in d.pool.iter().enumerate() {
        if i % 3000 == 0 && !check(2) {
            return Err("stopped".into());
        }
        ranked.push((i, estimate(&o, q)))
    }
    ranked.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut counts = BTreeMap::new();
    for (i, _) in ranked {
        let q = &d.pool[i];
        let p = counts.entry((q[0], q[1])).or_insert(0);
        if *p >= if deep { 12 } else { 5 } {
            continue;
        }
        *p += 1;
        bag.add(&mut rows, &o, "Graph", q.clone(), 1, i % 4);
    }
    for j in 0..if deep { 140 } else { 48 } {
        let k = (random(88, j) * d.pool.len() as f64) as usize;
        bag.add(
            &mut rows,
            &o,
            "Explore",
            d.pool[k].clone(),
            (j % 3) as u8,
            j as usize,
        )
    }
    bag.evaluate(&o, &mut rows, 3, false, &mut check, 14)?;
    let mut first = diversify(rows, if deep { 44 } else { 22 }, 2);
    let mut change = vec![];
    for p in &first {
        let q = &p.route.skills;
        for a in 0..3 {
            bag.add(&mut change, &o, "Aim", q.clone(), a, 1)
        }
        for m in 0..4 {
            bag.add(&mut change, &o, "Add-on", q.clone(), p.route.aim, m)
        }
        let bare = q.iter().filter(|&&x| x != WS).copied().collect::<Vec<_>>();
        bag.add(&mut change, &o, "Direct", bare.clone(), 1, 0);
        for c in [TP, RG, WB, DI] {
            if let Some(i) = bare.iter().position(|&x| x == c)
                && i + 1 < bare.len()
            {
                let mut v = bare.clone();
                v.insert(i + 1, WS);
                bag.add(&mut change, &o, "Cross", v, 1, 0)
            }
        }
    }
    bag.evaluate(&o, &mut change, 3, false, &mut check, 29)?;
    first.extend(change);
    first.sort_by(|a, b| a.train.score.total_cmp(&b.train.score));
    let mut mid = diversify(first, if deep { 60 } else { 28 }, 4);
    bag.evaluate(&o, &mut mid, 10, false, &mut check, 40)?;
    let mut variants = vec![];
    let mut effects = vec![3, 4, 5, 6, 9, 10, 11, 16, 19];
    if o.hit < 100 {
        effects.extend([2, 7])
    }
    for a in mid.iter().take(if deep { 6 } else { 3 }) {
        for j in 0..a.route.mods.len() {
            for (i, &x) in effects.iter().enumerate() {
                for &y in &effects[i + 1..] {
                    if !deep
                        && !matches!(
                            (x, y),
                            (3, 4)
                                | (3, 19)
                                | (4, 6)
                                | (4, 19)
                                | (6, 19)
                                | (16, 19)
                                | (11, 16)
                                | (5, 16)
                                | (2, 7)
                        )
                    {
                        continue;
                    }
                    let mut r = a.route.clone();
                    r.mods[j][1] = x;
                    r.mods[j][2] = y;
                    bag.insert(&mut variants, "Synergy", r)
                }
            }
        }
    }
    bag.evaluate(&o, &mut variants, 3, false, &mut check, 54)?;
    let mut changes = diversify(variants, if deep { 32 } else { 14 }, 5);
    bag.evaluate(&o, &mut changes, 10, false, &mut check, 65)?;
    mid.extend(changes);
    mid.sort_by(|a, b| a.train.score.total_cmp(&b.train.score));
    let mut finalists = diversify(mid, if deep { 16 } else { 10 }, 3);
    for a in &d.library {
        if !a.applies(&o, &d.zones[o.zone]) {
            continue;
        }
        let mut r = a.route.clone();
        if r.mods.is_empty() {
            r.mods = seed_mods(&o, &r.skills, 0)
        }
        for x in &mut r.mods {
            x[1..].sort()
        }
        r.mods.sort();
        if !finalists.iter().any(|p| p.route == r) {
            finalists.push(Pick {
                name: a.name.clone(),
                route: r,
                ..Default::default()
            })
        }
    }
    let n = if deep { 64 } else { 24 };
    bag.evaluate(&o, &mut finalists, n, false, &mut check, 73)?;
    bag.evaluate(&o, &mut finalists, n, true, &mut check, 88)?;
    Ok(Report {
        input: o,
        version: VERSION.into(),
        screened: d.pool.len(),
        candidates: bag.evaluated.len(),
        simulations: bag.runs,
        elapsed_ms: start.elapsed().as_millis() as u64,
        picks: finalists,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_job() {
        let d = compute(Input::default(), |_| true).unwrap();
        assert!(d.picks.len() >= 10);
        assert!(d.candidates > 100);
        for v in d.picks {
            assert_eq!(v.test.times.len(), 24);
            assert_eq!(
                v.test.median,
                simulate(&d.input, &v.route, TEST_SEED + v.test.typical as u32, true)
                    .0
                    .clear
            );
            assert!(v.route.mods.len() <= 6)
        }
        assert!(compute(Input::default(), |_| false).is_err())
    }
}
