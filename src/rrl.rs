use crate::model::*;
use std::collections::{BTreeMap, BTreeSet};
pub struct Rule {
    pub name: String,
    pub zone: Option<u32>,
    pub route: Route,
    conditions: Vec<Condition>,
}
struct Condition {
    metric: String,
    op: String,
    value: i32,
}
impl Rule {
    pub fn applies(&self, o: &Input, z: &Zone) -> bool {
        self.zone.is_none_or(|id| id == z.id)
            && self.conditions.iter().all(|c| {
                let v = match c.metric.as_str() {
                    "ap" => o.ap,
                    "targets" => z.mobs.len() as i32,
                    "speed" => o.speed,
                    "guardian" => i32::from(o.guardian),
                    "rage" => o.rage,
                    "hit" => o.hit,
                    _ => return false,
                };
                match c.op.as_str() {
                    "ge" => v >= c.value,
                    "le" => v <= c.value,
                    "eq" => v == c.value,
                    _ => false,
                }
            })
    }
}
type Rules = (Vec<Vec<usize>>, Vec<Rule>);
fn legal(s: &[usize]) -> bool {
    s.iter().enumerate().all(|(i, c)| match *c {
        DI => i > 0 && s[i - 1] == ER,
        TP => i > 0 && s[i - 1] == WW,
        BA => i > 0 && s[i - 1] == SQ,
        RW => i > 0 && matches!(s[i - 1], BB | VK | WZ),
        _ => true,
    })
}
pub fn parse(
    src: &str,
    skills: &[Skill],
    zones: &[Zone],
    effects: &[String],
) -> Result<Rules, String> {
    let mut blocks = BTreeMap::new();
    let mut edges = BTreeMap::new();
    let mut starts = vec![];
    let mut rules: BTreeMap<&str, Rule> = BTreeMap::new();
    let mut addons = vec![];
    let mut predicates = vec![];
    let id = |s: &str| {
        skills
            .iter()
            .position(|v| v.code == s)
            .ok_or_else(|| format!("unknown skill {s}"))
    };
    let seq = |s: &[&str]| s.iter().map(|k| id(k)).collect::<Result<Vec<_>, _>>();
    let effect = |s: &str| {
        effects
            .iter()
            .position(|v| v == s)
            .ok_or_else(|| format!("unknown effect {s}"))
    };
    for (line, row) in src.lines().enumerate() {
        let w = row
            .split('#')
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>();
        if w.is_empty() {
            continue;
        }
        if w.iter().any(|t| {
            t.len() > 32
                || !t
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_*".contains(&b))
        }) {
            return Err(format!("invalid token at line {}", line + 1));
        }
        match w.as_slice() {
            ["block", k, tail @ ..] if (1..=4).contains(&tail.len()) => {
                if blocks.insert(*k, seq(tail)?).is_some() {
                    return Err(format!("duplicate block {k}"));
                }
            }
            ["start", tail @ ..] if !tail.is_empty() => starts.extend_from_slice(tail),
            ["after", k, tail @ ..] if !tail.is_empty() => {
                if edges.insert(*k, tail.to_vec()).is_some() {
                    return Err(format!("duplicate edge list {k}"));
                }
            }
            ["route", name, zone, focus, tail @ ..] if (2..=32).contains(&tail.len()) => {
                let aim = match *focus {
                    "center" => 0,
                    "ranged" => 1,
                    "nearest" => 2,
                    _ => return Err("invalid focus".into()),
                };
                let zone = if *zone == "*" {
                    None
                } else {
                    Some(
                        zones
                            .iter()
                            .find(|z| z.id.to_string() == *zone)
                            .ok_or("invalid zone")?
                            .id,
                    )
                };
                let skills = seq(tail)?;
                if !legal(&skills) || rules.len() >= 128 || rules.contains_key(name) {
                    return Err(format!("illegal or duplicate route {name}"));
                }
                rules.insert(
                    *name,
                    Rule {
                        name: name.to_string(),
                        zone,
                        conditions: vec![],
                        route: Route {
                            aim,
                            skills,
                            mods: vec![],
                        },
                    },
                );
            }
            ["when", name, metric, op, value]
                if matches!(
                    *metric,
                    "ap" | "targets" | "speed" | "guardian" | "rage" | "hit"
                ) && matches!(*op, "ge" | "le" | "eq") =>
            {
                predicates.push((
                    *name,
                    Condition {
                        metric: metric.to_string(),
                        op: op.to_string(),
                        value: value.parse().map_err(|_| "invalid threshold")?,
                    },
                ));
            }
            ["addon", name, skill, a, b] => {
                addons.push((*name, id(skill)?, effect(a)?, effect(b)?))
            }
            _ => return Err(format!("invalid statement at line {}", line + 1)),
        }
    }
    for (n, c) in predicates {
        let r = rules.get_mut(n).ok_or("unknown condition target")?;
        if r.conditions.len() >= 8 {
            return Err("too many conditions".into());
        }
        r.conditions.push(c);
    }
    for (name, k, a, b) in addons {
        let r = &mut rules.get_mut(name).ok_or("unknown route")?.route;
        if a == b
            || !r.skills.contains(&k)
            || skills[k].durations.len() != 20
            || r.mods.len() >= 6
            || r.mods.iter().any(|p| p[0] == k)
        {
            return Err(format!("invalid add-ons in {name}"));
        }
        r.mods.push([k, a, b])
    }
    if blocks.is_empty()
        || blocks.len() > 48
        || starts.is_empty()
        || edges.keys().any(|k| !blocks.contains_key(k))
    {
        return Err("invalid graph".into());
    }
    for set in edges
        .values()
        .map(Vec::as_slice)
        .chain(std::iter::once(starts.as_slice()))
    {
        let mut unique = BTreeSet::new();
        for k in set {
            if !blocks.contains_key(k) || !unique.insert(*k) {
                return Err(format!("invalid edge {k}"));
            }
        }
    }
    // Breadth first; caps apply even to cycles or a very dense contributed graph.
    let mut pool = Vec::new();
    let mut paths: Vec<_> = starts.iter().map(|k| (*k, blocks[k].clone())).collect();
    let mut cursor = 0;
    while cursor < paths.len() && cursor < 50000 {
        let (last, path) = paths[cursor].clone();
        cursor += 1;
        if !legal(&path) {
            continue;
        }
        if path.len() >= 6 {
            pool.push(path.clone())
        }
        for k in edges.get(last).map(Vec::as_slice).unwrap_or_default() {
            if paths.len() >= 50000 {
                break;
            }
            let mut q = path.clone();
            let ext = &blocks[k];
            if q.len() + ext.len() > 26
                || ext.iter().any(|v| {
                    q.iter()
                        .rev()
                        .take(if matches!(*v, BB | RW) { 4 } else { 9 })
                        .any(|x| x == v)
                })
            {
                continue;
            }
            q.extend(ext);
            paths.push((*k, q))
        }
    }
    if pool.is_empty() {
        return Err("graph generates no usable paths".into());
    }
    Ok((pool, rules.into_values().collect()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_rules() {
        let d = db();
        assert!(d.pool.len() > 1000 && d.pool.len() <= 50000);
        assert!(d.library.len() >= 2);
        for bad in [
            "shell rm",
            "when Cooge ap bad 9",
            "when noSuchRoute hit le 100",
            "when Cooge hit ge nan",
            "after Regen BAD",
            "addon Breakwater TP Move Speed",
            "route Loop * center DI TP",
            "block Regen WS",
        ] {
            let text = format!(
                "{}\n{bad}",
                include_str!(concat!(env!("OUT_DIR"), "/routes.txt"))
            );
            assert!(parse(&text, &d.skills, &d.zones, &d.effects).is_err())
        }
    }
}
