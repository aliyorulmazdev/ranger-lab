use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

pub const VERSION: &str = concat!("field-rs.1-", env!("RANGER_REVISION"));
pub const LIMIT: usize = 10;
pub const N: usize = 21;
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub zone: usize,
    pub ap: i32,
    pub speed: i32,
    pub crit: i32,
    pub hit: i32,
    pub crit_damage: i32,
    pub back_damage: i32,
    pub guardian: bool,
    pub rage: i32,
    pub delay: i32,
    pub fps: i32,
    pub risk: i32,
    pub precision: bool,
    pub hp_pct: i32,
    pub spread_pct: i32,
    pub turn: i32,
    pub bow_delta: i32,
}
impl Default for Input {
    fn default() -> Self {
        Self {
            zone: 27,
            ap: 2600,
            speed: 27,
            crit: 33,
            hit: 100,
            crit_damage: 220,
            back_damage: 150,
            guardian: false,
            rage: 0,
            delay: 0,
            fps: 120,
            risk: 25,
            precision: false,
            hp_pct: 100,
            spread_pct: 100,
            turn: 45,
            bow_delta: 0,
        }
    }
}
impl Input {
    pub fn valid(&self) -> bool {
        self.zone < db().zones.len()
            && matches!(self.rage, 0 | 100 | 200)
            && [
                (self.ap, 500, 4500),
                (self.speed, 0, 100),
                (self.crit, 0, 100),
                (self.hit, 1, 100),
                (self.crit_damage, 100, 400),
                (self.back_damage, 100, 350),
                (self.delay, 0, 250),
                (self.fps, 20, 360),
                (self.risk, 0, 100),
                (self.hp_pct, 25, 300),
                (self.spread_pct, 30, 220),
                (self.turn, 0, 360),
                (self.bow_delta, -500, 500),
            ]
            .iter()
            .all(|&(v, l, h)| v >= l && v <= h)
    }
}
#[derive(Deserialize, Serialize)]
pub struct Enemy {
    pub name: String,
    pub npc: u32,
    pub url: String,
    pub role: String,
    pub height: f64,
    pub radius: f64,
    pub weight: f64,
    pub position: [f64; 2],
}
#[derive(Deserialize, Serialize)]
pub struct Zone {
    pub name: String,
    pub id: u32,
    pub level: u32,
    pub sheet: u32,
    pub recommended: u32,
    pub dp: u32,
    pub cap: i32,
    pub url: String,
    pub hp: f64,
    pub dr: i32,
    pub spread: f64,
    pub speed: f64,
    pub mobs: Vec<Enemy>,
}
#[derive(Deserialize, Serialize)]
pub struct Skill {
    pub code: String,
    pub name: String,
    pub id: u32,
    pub cd: i32,
    pub key: String,
    pub hits: Vec<u32>,
    pub crit: i32,
    pub targets: usize,
    pub f: f64,
    pub durations: Vec<i32>,
    pub events: Vec<Vec<f64>>,
}
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Route {
    pub skills: Vec<usize>,
    pub aim: u8,
    pub mods: Vec<[usize; 3]>,
}
#[derive(Serialize)]
pub struct Data {
    pub zones: Vec<Zone>,
    pub skills: Vec<Skill>,
    pub effects: Vec<String>,
    #[serde(skip)]
    pub library: Vec<crate::rrl::Rule>,
    #[serde(skip)]
    pub frames: [[f64; 2]; 90],
    #[serde(skip)]
    pub tempo: Vec<[i32; 6]>,
    #[serde(skip)]
    pub pool: Vec<Vec<usize>>,
}
pub fn db() -> &'static Data {
    static DATA: OnceLock<Data> = OnceLock::new();
    DATA.get_or_init(|| {
        let zones: Vec<Zone> = serde_json::from_str(include_str!("../data/zones.json")).unwrap();
        let skills: Vec<Skill> = serde_json::from_str(include_str!("../data/skills.json")).unwrap();
        let effects: Vec<String> =
            serde_json::from_str(include_str!("../data/effects.json")).unwrap();
        let tempo = serde_json::from_str(include_str!("../data/timing.json")).unwrap();
        let mut frames = [[0.; 2]; 90];
        for (k, v) in
            serde_json::from_str::<HashMap<usize, [f64; 2]>>(include_str!("../data/frames.json"))
                .unwrap()
        {
            frames[k] = v
        }
        let (pool, library) = crate::rrl::parse(
            include_str!(concat!(env!("OUT_DIR"), "/routes.txt")),
            &skills,
            &zones,
            &effects,
        )
        .expect("invalid RRL");
        assert_eq!(skills.len(), N);
        assert!(
            zones
                .iter()
                .all(|z| !z.mobs.is_empty() && z.mobs.len() <= LIMIT)
        );
        Data {
            zones,
            skills,
            effects,
            library,
            frames,
            tempo,
            pool,
        }
    })
}
pub const NT: usize = 0;
pub const BB: usize = 1;
pub const RW: usize = 2;
pub const WW: usize = 3;
pub const TP: usize = 4;
pub const RG: usize = 5;
pub const WS: usize = 6;
pub const GW: usize = 7;
pub const ER: usize = 8;
pub const DI: usize = 9;
pub const CB: usize = 10;
pub const VK: usize = 11;
pub const WZ: usize = 12;
pub const WB: usize = 13;
pub const SQ: usize = 14;
pub const BA: usize = 15;
pub const SH: usize = 16;
pub const WOW: usize = 17;
pub const SWAP: usize = 18;
pub const BY: usize = 19;
pub const PW: usize = 20;
pub fn timing(prev: usize, c: usize, next: usize, speed: i32) -> f64 {
    let row = match c {
        RG => {
            if matches!(next, BB | ER | GW) {
                15
            } else {
                17
            }
        }
        RW => {
            if matches!(next, WW | WB | VK) {
                29
            } else {
                41
            }
        }
        TP => {
            if matches!(next, WW | RG) {
                27
            } else {
                24
            }
        }
        BB => {
            if next < N {
                72
            } else {
                79
            }
        }
        ER if next == DI => 26,
        DI => {
            if matches!(next, BB | SWAP) {
                18
            } else {
                19
            }
        }
        WB if prev >= N => 61,
        WB => match next {
            GW => 36,
            BB | WZ | ER | NT => 32,
            _ => 38,
        },
        NT => match (
            matches!(prev, GW | WB | SH),
            matches!(next, BB | ER | WB | GW),
        ) {
            (true, true) => 35,
            (true, false) => 43,
            (false, true) => 48,
            _ => 58,
        },
        VK => match (prev >= N, next == WZ) {
            (true, true) => 70,
            (true, false) => 78,
            (false, true) => 44,
            _ => 65,
        },
        WZ if !matches!(next, BB | WB | NT | GW) => 80,
        WZ => match prev {
            VK => 53,
            WB => 42,
            GW => 46,
            _ => 67,
        },
        WW if !matches!(prev, BB | RW | TP) => match next {
            BB => 71,
            GW => 73,
            _ => 68,
        },
        WW => match next {
            TP => 47,
            BB => 55,
            GW => 59,
            VK => 62,
            _ => 68,
        },
        BA => match next {
            PW => 23,
            SWAP => 30,
            N => 60,
            _ => 37,
        },
        CB => {
            if next < N {
                45
            } else {
                54
            }
        }
        GW => {
            if next < N {
                52
            } else {
                64
            }
        }
        SH => 75,
        SQ => 25,
        WOW => {
            if next == SWAP {
                22
            } else {
                39
            }
        }
        PW => {
            if next < N {
                16
            } else {
                57
            }
        }
        _ => 0,
    };
    let [slow, fast] = db().frames[row];
    let rate = speed as f64;
    if row == 0 {
        db().skills[c].f * 147. / rate
    } else if speed <= 147 {
        slow * 147. / rate
    } else if speed >= 162 {
        fast * 162. / rate
    } else {
        slow + (fast - slow) * (rate - 147.) / 15.
    }
}
