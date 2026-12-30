//! The optimizer and replay use this same 60 Hz state machine. Recording is
//! optional; no replay samples are allocated in the optimizer's inner loop.
use crate::model::*;
use serde::Serialize;
use std::f64::consts::PI;

const WAIT: usize = N;
const RUN: usize = N + 1;
const SEED: usize = N + 2;
const END: i32 = 900;
pub fn random(seed: u32, index: u32) -> f64 {
    let mut x = seed ^ (index.wrapping_add(1)).wrapping_mul(0x9e3779b1);
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    f64::from(x ^ (x >> 16)) / 4294967296.
}
#[derive(Clone, Copy, Default, Serialize)]
pub struct Point(pub f64, pub f64);
impl Point {
    fn dist(self, q: Self) -> f64 {
        (self.0 - q.0).hypot(self.1 - q.1)
    }
    fn angle(self, q: Self) -> f64 {
        (q.1 - self.1).atan2(q.0 - self.0)
    }
    fn along(self, a: f64, d: f64) -> Self {
        Self(self.0 + a.cos() * d, self.1 + a.sin() * d)
    }
    fn compact(self) -> Self {
        Self(round(self.0), round(self.1))
    }
}
fn round(x: f64) -> f64 {
    (x * 1000.).round() / 1000.
}
fn angle_diff(x: f64) -> f64 {
    (x + PI).rem_euclid(2. * PI) - PI
}

#[derive(Serialize, Clone, Copy)]
pub struct Area {
    kind: u8,
    at: Point,
    yaw: f64,
    length: f64,
    width: f64,
}
impl Area {
    fn new(c: usize, p: Point, aim: f64, j: usize, scale: f64) -> Self {
        // Estimated skill geometry, separate from measured NPC collision radii.
        let (kind, len, width, sweep): (u8, f64, f64, f64) = match c {
            NT => (1, 3.25, 0.45, 0.),
            BB => (0, 2.35, 112., 20.),
            RW => (0, 2.7, 136., 12.),
            WW => (0, 3.45, 128., 0.),
            TP => (1, 2.85, 0.35, 0.),
            RG => (1, 2.4, 1.25, 0.),
            GW => (2, 4.2, 1., 0.),
            ER => (1, 2.7, 0.5, 0.),
            DI => (0, 3.25, 152., 12.),
            CB => (0, 2.15, 120., 20.),
            VK => (0, 2.25, 102., 14.),
            WZ => (0, 2.55, 140., 15.),
            WB => (2, 4.9, 0.89, 5.),
            SQ => (2, 7., 1.05, 4.),
            BA => (2, 7., 0.76, 0.),
            SH => (1, 1.7, 0., 0.),
            WOW => (0, 4.55, 92., 0.),
            PW => (2, 8., 0.65, 0.),
            BY => (2, 5., 0.81, 0.),
            _ => (1, 2.5, 0., 0.),
        };
        let yaw = aim + sweep.to_radians() * if j.is_multiple_of(2) { -1. } else { 1. };
        Self {
            kind,
            yaw,
            at: if kind == 1 { p.along(yaw, width) } else { p },
            length: len * scale,
            width: if kind == 0 {
                width.to_radians() / 2.
            } else {
                width
            },
        }
    }
    fn includes(self, q: Point, r: f64) -> bool {
        let dx = q.0 - self.at.0;
        let dy = q.1 - self.at.1;
        let d2 = dx * dx + dy * dy;
        if self.kind != 2 && d2 > (self.length + r).powi(2) {
            return false;
        }
        if self.kind == 1 || d2 <= r * r {
            return true;
        }
        let (s, c) = self.yaw.sin_cos();
        let x = dx * c + dy * s;
        let y = (dy * c - dx * s).abs();
        if self.kind == 2 {
            return (x - x.clamp(0., self.length)).powi(2) + (y - self.width).max(0.).powi(2)
                <= r * r;
        }
        let (s, c) = self.width.sin_cos();
        if y * c <= x * s {
            return true;
        }
        let t = (x * c + y * s).clamp(0., self.length);
        (x - t * c).powi(2) + (y - t * s).powi(2) <= r * r + 1e-9
    }
}
#[derive(Clone, Copy, Default)]
struct Mob {
    p: Point,
    yaw: f64,
    hp: f64,
    max: f64,
    r: f64,
    speed: f64,
    turn: f64,
    stop: f64,
    lock: i32,
    strike: i32,
    period: i32,
    ranged: bool,
    dr: i32,
    shred: i32,
    dodge: i32,
    slow: i32,
    snare: i32,
    bleed: i32,
    until: i32,
    native: i32,
    ticks: i32,
}
impl Mob {
    fn damage(&mut self, amt: f64) -> f64 {
        let applied = amt.min(self.hp);
        self.hp -= applied;
        applied
    }
    fn broken(&self, t: i32) -> i32 {
        25 * i32::from(self.dr > t) + 20 * i32::from(self.shred > t)
    }
}
#[derive(Serialize)]
pub struct Cast {
    pub skill: usize,
    pub at: i32,
    pub end: i32,
    pub slot: usize,
    pub reduced: bool,
}
#[derive(Serialize)]
pub struct Contact {
    pub at: i32,
    pub skill: usize,
    pub area: Area,
    pub hits: Vec<(usize, u32, bool, bool, i32)>,
    pub misses: Vec<(usize, u8)>,
}
#[derive(Serialize)]
pub struct Frame {
    p: Point,
    yaw: f64,
    ap: f64,
    speed: i32,
    damage: u32,
    buffs: u32,
    mobs: Vec<(Point, f64, u32, i32)>,
}
#[derive(Serialize, Default)]
pub struct Replay {
    pub frames: Vec<Frame>,
    pub casts: Vec<Cast>,
    pub events: Vec<Contact>,
}
#[derive(Serialize, Default, Clone)]
pub struct Outcome {
    pub clear: i32,
    pub kills: usize,
    pub damage: u32,
    pub wait: i32,
    pub contacts: i32,
    pub rear: i32,
    pub loss: f64,
    pub dot: u32,
}
struct Fight<'a> {
    input: &'a Input,
    zone: &'a Zone,
    mobs: [Mob; LIMIT],
    p: Point,
    yaw: f64,
    t: i32,
    buffs: [i32; 26],
    cd: [i32; N],
    seed_until: i32,
    seed_at: Point,
    cast: u32,
    key: u32,
    scale: f64,
    tempo: f64,
    delay: i32,
    aim_err: f64,
    damage: f64,
    max: f64,
    done: bool,
    stats: Outcome,
    replay: Option<Replay>,
}
impl<'a> Fight<'a> {
    fn new(o: &'a Input, trial: u32, record: bool) -> Self {
        let zone = &db().zones[o.zone];
        let key = (random(431, trial) * 2147483646.) as u32 + 1;
        let r = |i| 2. * random(key, i) - 1.;
        let pace = &db().tempo;
        let tempo = pace[(random(key, 2) * pace.len() as f64) as usize][5] as f64 / 111.;
        let mut f = Self {
            input: o,
            zone,
            mobs: [Mob::default(); LIMIT],
            p: Point(0., 2.35),
            yaw: -PI / 2.,
            t: 0,
            buffs: [0; 26],
            cd: [0; N],
            seed_until: 0,
            seed_at: Point::default(),
            cast: 0,
            key,
            scale: 1. + 0.04 * r(10),
            tempo,
            delay: ((1.45 + r(9) * 0.12) * 60.).round() as i32,
            aim_err: (4. * r(8)).to_radians(),
            damage: 0.,
            max: 0.,
            done: false,
            stats: Outcome::default(),
            replay: record.then(Replay::default),
        };
        let spread = zone.spread * o.spread_pct as f64 / 100. * (1. + 0.08 * r(5));
        for (i, s) in zone.mobs.iter().enumerate() {
            let (walk, stop, turn, period, alert) = match s.role.as_str() {
                "Knight" => (1., 0.94, 1., 1., 0.16),
                "Valkyrie" => (1., 1., 1.05, 1.02, 0.35),
                "Archer" => (0.81, 2.7, 1.1, 1.16, 0.12),
                "Blader" => (1.18, 0.93, 1.22, 0.9, 0.1),
                "Sorceress" => (0.92, 1.55, 1.04, 1.1, 0.18),
                "Mermaid" => (0.85, 2.25, 1.1, 1.12, 0.17),
                "Pirate" => (0.9, 1.7, 1., 1.1, 0.13),
                "Successor" => (1.05, 1.04, 1.08, 0.99, 0.13),
                _ => (1.07, 1., 1., 0.95, 0.12),
            };
            let i32u = i as u32;
            let p = Point(
                s.position[0] * spread + 0.18 * r(41 + i32u),
                s.position[1] * spread + 0.18 * r(61 + i32u),
            );
            let hp = (zone.hp * s.weight * o.hp_pct as f64 / 100.
                * (1. + r(20 + i32u) * if zone.id == 118 { 0.05 } else { 0.12 }))
            .round();
            f.max += hp;
            f.mobs[i] = Mob {
                p,
                hp,
                max: hp,
                r: s.radius / 100.,
                speed: walk * zone.speed * (1. + 0.1 * r(6)) / 60.,
                turn: turn * (o.turn as f64).to_radians() * (1. + 0.1 * r(7)) / 60.,
                period: (period * 180.) as i32,
                lock: (alert * 60.) as i32,
                stop: (stop * 1.25_f64).max(s.radius / 100. + 0.32),
                ranged: stop >= 2.,
                ..Mob::default()
            };
        }
        for _ in 0..8 {
            f.separate(true)
        }
        for m in &mut f.mobs {
            m.yaw = m.p.angle(f.p)
        }
        f
    }
    fn separate(&mut self, solid: bool) {
        for i in 0..self.zone.mobs.len() {
            let (prev, next) = self.mobs.split_at_mut(i);
            let a = &mut next[0];
            if a.hp <= 0. {
                continue;
            }
            for b in prev {
                if b.hp <= 0. {
                    continue;
                }
                let mut dx = a.p.0 - b.p.0;
                let dy = a.p.1 - b.p.1;
                let q = a.r + b.r;
                let d2 = dx * dx + dy * dy;
                if d2 >= q * q {
                    continue;
                }
                if d2 == 0. {
                    dx = 0.0001
                }
                let k = (q / d2.sqrt().max(0.0001) - 1.) / 2.;
                a.p.0 += k * dx;
                a.p.1 += k * dy;
                b.p.0 -= k * dx;
                b.p.1 -= k * dy
            }
            if solid && a.p.dist(self.p) < a.r + 0.28 {
                a.p = self.p.along(self.p.angle(a.p), a.r + 0.28)
            }
        }
    }
    fn active(&self, k: usize) -> i32 {
        i32::from(self.buffs[k] > self.t)
    }
    fn speed(&self) -> i32 {
        100 + self.input.speed
            + 10 * (self.active(4) + self.active(20))
            + 30 * i32::from(self.input.guardian)
            + 25 * i32::from(self.input.rage > 0)
    }
    fn ap(&self, c: usize) -> f64 {
        let raw = self.input.ap
            + if matches!(c, SQ | BA | WOW | BY | PW) {
                self.input.bow_delta
            } else {
                0
            }
            + 12 * self.active(21)
            + match self.input.rage {
                100 => 30,
                200 => 55,
                _ => 0,
            };
        raw.min(self.zone.cap) as f64 + (raw - self.zone.cap).max(0) as f64 * 0.05
    }
    fn aim(&self, policy: u8) -> f64 {
        let (mut x, mut y, mut w, mut n, mut best, mut near) = (0., 0., 0., 0, f64::MAX, self.p);
        for m in &self.mobs {
            if m.hp <= 0. {
                continue;
            }
            let d = m.p.dist(self.p);
            if d < best {
                best = d;
                near = m.p
            }
            let weight = if policy == 1 && m.ranged { 3.8 } else { 1. };
            x += m.p.0 * weight;
            y += m.p.1 * weight;
            w += weight;
            n += 1
        }
        self.p.angle(if policy == 2 || n <= 2 {
            near
        } else {
            Point(x / w, y / w)
        })
    }
    fn tick(&mut self, c: usize) {
        self.t += 1;
        let t = self.t;
        for m in &mut self.mobs[..self.zone.mobs.len()] {
            if m.hp <= 0. {
                continue;
            }
            let mut dot = 0.;
            if m.bleed == t {
                dot += 100.;
                m.bleed = if t + 180 <= m.until { t + 180 } else { 0 }
            }
            if m.native == t && m.ticks > 0 {
                dot += 50.;
                m.native += 180;
                m.ticks -= 1
            }
            if dot > 0. {
                let a = m.damage(dot);
                self.damage += a;
                self.stats.dot += a as u32;
                if m.hp <= 0. {
                    continue;
                }
            }
            let d = m.p.dist(self.p);
            if m.strike == 0 && d - m.r < 7. {
                m.strike = t + m.period
            }
            if d - m.r > 12. {
                m.strike = 0
            }
            if m.strike == 0 || m.lock > t {
                continue;
            }
            let delta = angle_diff(m.p.angle(self.p) - m.yaw);
            m.yaw += delta.clamp(-m.turn, m.turn);
            if d > m.stop && delta.abs() < 1.2 {
                let v = m.speed * if t < m.snare { 0.95 } else { 1. };
                m.p = m.p.along(m.yaw, v.min(d - m.stop))
            } else if m.ranged && d < m.stop * 0.6 && t + 18 < m.strike {
                m.p = m.p.along(m.p.angle(self.p), -m.speed * 0.35)
            }
            if t >= m.strike && delta.abs() < 1. && d < m.stop + if m.ranged { 1.45 } else { 0.5 } {
                m.strike = t + m.period + if t < m.slow { m.period / 19 } else { 0 };
                m.lock = t + self.delay
            }
        }
        if t % 4 == 0 {
            self.separate(!matches!(c, WS | SH))
        }
    }
    fn snapshot(&mut self, c: usize) {
        self.done = self.t >= END || self.damage >= self.max;
        if self.replay.is_none() {
            return;
        }
        let f = Frame {
            p: self.p.compact(),
            yaw: round(self.yaw),
            ap: round(self.ap(c)),
            speed: self.speed(),
            damage: self.damage as u32,
            buffs: self
                .buffs
                .iter()
                .enumerate()
                .fold(0, |v, (k, t)| v | (((*t > self.t) as u32) << k)),
            mobs: self.mobs[..self.zone.mobs.len()]
                .iter()
                .map(|m| (m.p.compact(), round(m.yaw), m.hp as u32, m.broken(self.t)))
                .collect(),
        };
        self.replay.as_mut().unwrap().frames.push(f)
    }
    fn hit(
        &mut self,
        c: usize,
        j: usize,
        amount: u32,
        on_cd: bool,
        mods: &[[usize; 3]],
        seed: bool,
    ) {
        let area = if seed {
            Area::new(SEED, self.seed_at, 0., 0, self.scale)
        } else {
            Area::new(c, self.p, self.yaw, j, self.scale)
        };
        let o = self.input;
        let skill = &db().skills[c];
        let t = self.t;
        let mut hits = vec![];
        let mut misses = vec![];
        let mut count = 0;
        let add = mods.iter().find(|a| a[0] == c && !on_cd && !seed);
        let ap = self.ap(c);
        let bonus = (24 * self.active(23)).max(20 * self.active(24)) + 20 * self.active(2);
        let crit = o.crit
            + if seed || c == BA && j >= 2 || c == BB && on_cd {
                0
            } else {
                skill.crit
            }
            + (20 * self.active(22))
                .max(20 * i32::from(o.guardian))
                .max(10 * self.active(25))
            + 30 * self.active(3)
            + match o.rage {
                200 => 50,
                100 => 30,
                _ => 0,
            };
        let cm = (o.crit_damage + 5 * self.active(19)) as f64 / 100.;
        let bm = (o.back_damage + 5 * self.active(16)) as f64 / 100.;
        for (i, m) in self.mobs[..self.zone.mobs.len()].iter_mut().enumerate() {
            if m.hp <= 0. {
                continue;
            }
            let salt = 20000 + self.cast * 1024 + (j as u32) * 32 + i as u32 * 2;
            let accuracy = o.hit as f64 + f64::from(bonus + 20 * i32::from(m.dodge > t)) / 4.;
            let miss = if !area.includes(m.p, m.r) {
                1
            } else if count >= skill.targets {
                2
            } else if random(self.key, salt) * 100. >= accuracy {
                3
            } else {
                0
            };
            if miss != 0 {
                if self.replay.is_some() {
                    misses.push((i, miss))
                }
                continue;
            }
            let rear = angle_diff(m.p.angle(self.p) - m.yaw).abs() > 2. * PI / 3.;
            let critical = random(self.key, salt + 1) * 100. < crit as f64;
            let broken = m.broken(t);
            let damage = (amount as f64 / 100.
                * (ap - self.zone.dr as f64 + broken as f64).max(1.)
                * if critical { cm } else { 1. }
                * if rear { bm } else { 1. }
                * if on_cd { 0.8 } else { 1. })
            .floor();
            let applied = m.damage(damage);
            self.damage += applied;
            self.stats.contacts += 1;
            self.stats.rear += i32::from(rear);
            count += 1;
            if self.replay.is_some() {
                hits.push((i, applied as u32, rear, critical, broken))
            }
            if m.strike == 0 {
                m.strike = t + m.period
            }
            if !on_cd && !seed {
                if matches!(c, NT | RW | WOW) {
                    m.dr = t + 600
                }
                if c == WW {
                    m.ticks = 3;
                    if m.native <= t {
                        m.native = t + 180
                    }
                }
                if let Some(pair) = add {
                    for &k in &pair[1..] {
                        let until = t + 60 * skill.durations[k];
                        match k {
                            6 => m.shred = until,
                            7 => m.dodge = until,
                            9 => m.slow = until,
                            10 => m.snare = until,
                            11 => {
                                m.until = until;
                                if m.bleed <= t {
                                    m.bleed = t + 180
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        if count > 0 {
            if c == RG {
                self.seed_until = t + 600;
                self.seed_at = area.at
            }
            if let Some(pair) = add {
                for &k in &pair[1..] {
                    if matches!(k,0..=5|16..=19) {
                        self.buffs[k] = t + skill.durations[k] * 60
                    }
                }
            }
        }
        if let Some(r) = &mut self.replay {
            r.events.push(Contact {
                at: t,
                skill: if seed { SEED } else { c },
                area,
                hits,
                misses,
            })
        }
    }

    fn cast(
        &mut self,
        c: usize,
        slot: usize,
        n: i32,
        distance: f64,
        reduced: bool,
        mods: &[[usize; 3]],
    ) {
        let t0 = self.t;
        let origin = self.p;
        let skill = db().skills.get(c);
        let base = skill.map_or(0, |s| s.hits.len());
        let proc_skill = t0 < self.seed_until && matches!(c, WW | ER | NT | WB | VK | SH);
        if proc_skill {
            self.seed_until = 0
        }
        let nh = base
            + if c == BA {
                2
            } else if proc_skill {
                4
            } else {
                0
            };
        let speed = self.speed() as f64;
        let mut times = [0; 16];
        for j in 0..nh {
            let mut at = n as f64
                * if nh == 1 {
                    0.72
                } else {
                    0.22 + 0.70 * j as f64 / (nh - 1) as f64
                };
            if j < base
                && let Some(s) = skill
            {
                let events = match c {
                    BB | WZ | SH | RG => s.events.first().map(|x| &x[x.len().saturating_sub(2)..]),
                    WW => s.events.get(1).map(|x| &x[..2]),
                    CB => s.events.first().map(|x| &x[x.len() - 6..]),
                    VK | WB => s.events.get(1).map(Vec::as_slice),
                    _ => s.events.iter().find(|v| v.len() == base).map(Vec::as_slice),
                };
                if let Some(e) = events.filter(|x| !x.is_empty()) {
                    at = e[j * e.len() / base]
                        * (120. / speed)
                            .min(n as f64 * 0.96 / e.last().copied().unwrap_or(1.).max(1.))
                }
            }
            times[j] = (at.round() as i32)
                .clamp(1, n)
                .max(if j > 0 { times[j - 1] } else { 1 })
        }
        let mut j = 0;
        for k in 1..=n {
            self.p = origin.along(self.yaw, distance * k as f64 / n as f64);
            self.tick(c);
            while j < nh && times[j] == k {
                let seed = proc_skill && j >= base;
                let amount = if seed {
                    3092
                } else if j >= base {
                    2584
                } else {
                    skill.unwrap().hits[j]
                };
                self.hit(c, j, amount, reduced, mods, seed);
                j += 1
            }
            self.snapshot(c);
            if self.done {
                break;
            }
        }
        if let Some(r) = &mut self.replay {
            r.casts.push(Cast {
                at: t0,
                end: self.t,
                skill: c,
                slot,
                reduced,
            })
        }
    }
    fn run(&mut self, route: &Route) {
        let o = self.input;
        let q = &route.skills;
        let mut prev = WAIT;
        let mut slot = 0;
        while !self.done {
            let c = q[slot];
            let next = q[(slot + 1) % q.len()];
            if slot == 0
                && matches!(prev, SQ | BA | BY | WOW | PW)
                && !matches!(c, RG | WW | WZ | SH | WS | SWAP)
            {
                self.cast(SWAP, slot, 20, 0., false, &[]);
                prev = SWAP;
                if self.done {
                    break;
                }
            }
            if self.cd[c] > self.t && !matches!(c, BB | WW | WZ | WS) {
                let n = (self.cd[c] - self.t).min(END - self.t);
                self.stats.wait += n;
                self.cast(WAIT, slot, n, 0., false, &[]);
                prev = WAIT;
                if self.done {
                    break;
                }
            }
            let alive = self.mobs.iter().filter(|m| m.hp > 0.).count();
            if alive <= 3
                && alive < self.zone.mobs.len()
                && !matches!(c, DI | TP | BA | RW | SH | WS)
            {
                let (mut dist, mut a) = (f64::MAX, 0.);
                for m in self.mobs.iter().filter(|m| m.hp > 0.) {
                    let d = m.p.dist(self.p) - m.r;
                    if d < dist {
                        dist = d;
                        a = self.p.angle(m.p)
                    }
                }
                if dist > 2.45 && dist.is_finite() {
                    self.yaw = a;
                    self.cast(
                        RUN,
                        slot,
                        ((dist - 1.8) * 15.).ceil() as i32,
                        dist - 1.8,
                        false,
                        &[],
                    );
                    prev = WAIT;
                    if self.done {
                        break;
                    }
                }
            }
            self.cast += 1;
            let reduced = self.cd[c] > self.t;
            if !reduced {
                self.cd[c] = self.t + 60 * db().skills[c].cd;
                let k = match c {
                    BB | VK => 20,
                    WZ => 21,
                    WW => 22,
                    CB => 23,
                    BY => 25,
                    _ => 0,
                };
                if k > 0 {
                    self.buffs[k] = self.t + 600
                }
            }
            let speed = self.speed();
            let mut dur = timing(prev, c, next, speed);
            if c == WS {
                dur = 2500.
                    / (100
                        + 10 * self.active(5)
                        + 10 * i32::from(self.cd[SQ] > self.t)
                        + 30 * i32::from(o.guardian)) as f64
            }
            if self.cast <= 5 && q.starts_with(&[VK, WZ, BB, RW, WW, TP]) {
                let x = &db().tempo[(random(self.key, 2) * db().tempo.len() as f64) as usize];
                let ix = self.cast as usize;
                dur = (x[ix] - x[ix - 1]) as f64 * 137. / speed as f64 / self.tempo;
            }
            let delay =
                ((o.delay as f64 + 24. * (random(self.key, 200 + self.cast) - 0.5)).max(0.)) * 0.06;
            let quantum = 60. / o.fps as f64;
            let quantize = |d: f64| {
                (((d * self.tempo + delay) / quantum - 1e-7).ceil() * quantum)
                    .round()
                    .max(1.) as i32
            };
            let mut n = quantize(dur);
            if self.cd[next] > self.t + n && !matches!(next, BB | WW | WZ | WS) && c != WS {
                n = n.max(quantize(timing(prev, c, WAIT, speed)))
            }
            self.yaw = self.aim(route.aim)
                + ((random(self.key, 450 + self.cast) - 0.5) * 4.).to_radians()
                + if c == WS { self.aim_err } else { 0. };
            let d = match c {
                WS => 3.4,
                SH => 4.3,
                WZ if prev == WB => 0.35,
                WZ => -0.35,
                _ => 0.,
            };
            self.cast(c, slot, n, d, reduced, &route.mods);
            prev = c;
            slot = (slot + 1) % q.len()
        }
        self.stats.damage = self.damage as u32;
        self.stats.kills = self
            .mobs
            .iter()
            .filter(|m| m.max > 0. && m.hp <= 0.)
            .count();
        if self.stats.kills == self.zone.mobs.len() {
            self.stats.clear = self.t;
            self.stats.loss = self.t as f64
        } else {
            self.stats.loss = END as f64 * (2. - self.damage / self.max)
        }
    }
}
pub fn simulate(o: &Input, r: &Route, seed: u32, record: bool) -> (Outcome, Option<Replay>) {
    let mut f = Fight::new(o, seed, record);
    f.run(r);
    (f.stats, f.replay)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn radius_and_edges() {
        let p = Point(0., 0.);
        let a = Area::new(GW, p, 0., 0, 1.);
        assert!(a.includes(Point(3., 1.6), 0.7));
        assert!(!a.includes(Point(4.8, 1.6), 0.7));
        let a = Area::new(WW, p, 0., 0, 1.);
        assert!(!a.includes(Point(-2., 0.), 0.7));
        assert!(a.includes(Point(3.9, 0.), 0.7))
    }
    #[test]
    fn replay_matches_search() {
        for zone in 0..db().zones.len() {
            let o = Input {
                zone,
                ap: db().zones[zone].cap,
                ..Input::default()
            };
            let (a, r) = simulate(&o, &db().library[0].route, 100, true);
            let b = simulate(&o, &db().library[0].route, 100, false).0;
            assert_eq!(a.damage, b.damage);
            assert_eq!(a.clear, b.clear);
            let r = r.unwrap();
            assert_eq!(
                r.frames.len() as i32,
                if a.clear == 0 { END } else { a.clear }
            );
            assert_eq!(
                r.events
                    .iter()
                    .flat_map(|e| e.hits.iter())
                    .map(|x| x.1)
                    .sum::<u32>()
                    + a.dot,
                a.damage
            );
        }
    }

    #[test]
    fn caps_and_nonstacking() {
        let o = Input {
            ap: 2700,
            guardian: true,
            rage: 100,
            ..Input::default()
        };
        let mut f = Fight::new(&o, 33, false);
        assert_eq!(f.ap(BB), 2606.5);
        f.buffs[20] = 600;
        f.buffs[4] = 600;
        assert_eq!(f.speed(), 202);
        f.t = 600;
        assert_eq!(f.speed(), 182);
    }
    #[test]
    fn deterministic_and_matched() {
        let o = Input::default();
        let q = &db().library[0].route;
        let run = |n| serde_json::to_vec(&simulate(&o, q, n, true)).unwrap();
        assert_eq!(run(950000), run(950000));
        assert_ne!(run(600000), run(950000));
    }
}
