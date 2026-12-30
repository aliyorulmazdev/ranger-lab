# Ranger Route Language · RRL v1

RRL is an APL-inspired **route and eligibility** format. It describes complete repeatable chains, directed connections and profile conditions. It is not an interpreter for arbitrary code, a macro language, or a frame-by-frame priority script.

The build reads regular UTF-8 files directly inside `routes/`, sorted by filename. No includes, imports, network access, filesystem operations, eval, loops or shell commands exist in RRL. The service never fetches PRs at runtime.

## Syntax

```text
# Comments end at the next newline.
block MyLink WW TP
start MyLink
after MyLink Regen Blade
route Mist 118 ranged NT BB RW WW TP RG WS GW ER DI
when Mist ap ge 2570
when Mist targets ge 6
addon Mist NT Shred Speed
addon Mist BB Crit CritDamage
```

- `block NAME SKILL...` defines 1–4 skills that stay together during path expansion. Block names are unique.
- `start BLOCK...` adds starting blocks. `after BLOCK NEXT...` declares directed edges. Do not duplicate starts, edge lists or destinations. The graph is shared, so edit an existing edge list rather than redefining it. Cycles are bounded by path length and the expansion budget.
- `route NAME ZONE AIM SKILL...` contributes an explicit challenger of 2–32 skills. Zone is the public numeric **zone ID**, not an array index, or `*` for all presets. Aim: `center`, `ranged`, `nearest`. Ranged priority biases the center toward ranged enemies. With two or fewer targets the nearest is selected.
- `when NAME METRIC OP INTEGER` gates the named challenger. Supported metrics: `ap`, `targets`, `speed` (bonus), `hit`, `guardian` (0/1), `rage` (0/100/200). Operators: `ge`, `le`, `eq`. Up to eight conditions, all must match. Conditions are evaluated against the submitted profile, not temporary combat stats.
- `addon NAME SKILL EFFECT EFFECT` fixes a pair for the named route. The skill must appear in the sequence, have an add-on card and not already have a pair. Effects must differ. Maximum six skills. With no pairs, the engine seeds a set. Explicit partial sets are not silently filled on that challenger; derived candidates can have different add-ons.

Names and codes are case-sensitive. Tokens use ASCII letters, numbers, underscores, hyphens or the zone wildcard, up to 32 bytes. The build caps files at 64 KiB each and 256 KiB combined. Maximum 48 blocks and 128 named routes. The graph explores at most 50,000 paths, breadth first, with a 26-skill maximum and a repetition filter. The parser checks core flow predecessors (TP, DI, RW and BA). This is not a guarantee that every transition is legal in every patch or stance.

## Tables

- [Skill codes, hit events and add-on durations](../data/skills.json)
- [Effect tokens in duration-array order](../data/effects.json)
- [Zone IDs and model presets](../data/zones.json)
- [Working examples](../routes/field.rrl)

```sh
cargo test --release --locked
cargo run --release --locked -- bench --zone 118 --deep > report.json
python tools/summary.py report.json
```

A duplicate of an existing sequence + aim + add-on assignment can collapse to one candidate. The displayed name may be that of the original. Use a distinct rule name and compare the actual skill and effect codes.
