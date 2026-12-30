# Ranger Lab

**An open-source PvE rotation workbench for Awakening Ranger in Black Desert Online.**

Choose a monster zone, enter pre-buff stats, and queue a simulation. The Rust server generates candidates, optimizes add-ons and approach angles, and replays individual validation trials. No login, game connection, macros, or uploaded profiles required.

![Character configuration and queue estimates](docs/home.jpg)

## Run locally

Requirements: Rust 1.94+, Node 22.14+ and a C toolchain for bundled SQLite. From the repository root:

```sh
npm --prefix web ci
npm --prefix web run build
cargo run --release --locked
```

Open [localhost:4180](http://127.0.0.1:4180/). In development, keep the Rust server running and use `npm --prefix web run dev` for Vite with an API proxy.

**Containers:** `docker compose up --build -d` serves HTTP on port 80 by default. For a public site set `SITE_ADDRESS` to your DNS name first. See [deployment](docs/DEPLOY.md) before exposing it.

## What gets computed

- 28 one-pack presets with zone-linked collision records, modeled HP, enemy movement and rear angles.
- The server builds a directed combo graph from [Ranger Route Language](docs/RRL.md), not from stored winners. Each submission scores paths for that player, runs staged trials, mutates movement and add-ons, and compares finalists. The API accepts numbers and switches only.
- Ranking combines mean penalized time and P90 on training packs. Displayed P50, P90 and clear counts come from separate, matched validation packs. The bounded search is not an exhaustive proof.
- The 60 Hz replay runs the same Rust combat function with recording enabled. Scrub, step frames, inspect target-level damage, compare add-ons, download a CSV or play the entire shortlist.
- Jobs persist in SQLite. A private browser key protects access. Queue position, estimated start and finish reflect the actual worker pool. Estimates are not guarantees.

![Ranked rotations, attack footprint and combat replay](docs/replay.jpg)

## Improve a rotation

Fork, add a named route to a new file in [routes/](routes/), and open a pull request. For example:

```text
route Northwind 118 ranged NT BB RW WW TP RG WS GW ER DI CB WB
when Northwind targets ge 6
addon Northwind NT Shred Speed
addon Northwind BB Crit CritDamage
```

The CI benchmark prints the results into the run summary. See [contributing](CONTRIBUTING.md) for testing and [the model notes](docs/MODEL.md) for the difference between game records and estimates.

## Project map

| Component | Responsibility |
|---|---|
| [src/sim.rs](src/sim.rs) | Geometry, target AI, per-hit resolution, animation stages, cooldowns and replay |
| [src/optimize.rs](src/optimize.rs) | Screening, movement and add-on search, matched validation |
| [src/rrl.rs](src/rrl.rs) | Bounded declarative route parser and graph |
| [src/queue.rs](src/queue.rs) | FIFO jobs, recovery, cancellation, timing and retention |
| [src/main.rs](src/main.rs) | HTTP API, admission checks and static application |
| [web/src](web/src) | React, TypeScript and canvas playback |
| [data](data/) | Auditable combat inputs, not precomputed results |

This is an unofficial community project. It is not affiliated with Pearl Abyss. The [MIT license](LICENSE) covers original code and art, not third-party trademarks or assets. [Sources and attribution](docs/MODEL.md) · [Security policy](SECURITY.md).
