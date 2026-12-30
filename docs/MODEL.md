# Model, sources and limitations

Ranger Lab is an independent combat model, not a server emulator. Never interpret its DPS or predicted clear times as authenticated server values. The aim is a reproducible comparison with all candidates facing matched input conditions.

## Data provenance

The starting snapshot was assembled in December 2026 during the Ranger Lab field study. The private archive is not needed to build, run, benchmark or change the public project.

- [BDO Database](https://bdodb.wiki/zones) for recommended equipment, total stats, AP limits and rosters. Each [zone](../data/zones.json) has a direct source link.
- [BDO Atlas bestiary](https://bdoatlas.com/monsters/) for named NPCs matched by zone and collision dimensions. Example: [Event Horizon Archer #28721](https://bdoatlas.com/monster/28721/despair-consumed-archer/). The model divides client radius by 100; that conversion is an inference, not a documented authoritative scale. The planar solver does not use collision height to resolve damage.
- [BDO Nerd Ranger timing tables](https://bdonerd.github.io/dps/ranger.html), [community DPS timing workbook](https://docs.google.com/spreadsheets/d/1rJPVBi5ukSGs3ZX4iZo4BwTP-bhYvlglH3xDZTzyxWs/edit) and [BDO Codex](https://bdocodex.com/us/skill/1885/) for timings, skill coefficients, cooldowns and add-on durations. Skill IDs link directly to the corresponding cards in Field guide. Raw animation triggers and actual hit counts can differ.
- [CooGe · Awakening Ranger, Event Horizon](https://www.youtube.com/watch?v=WutCcNEJ7bQ&t=543s) for the reference chain and pack calibration. The timing sample contains 58 observed six-action openings expressed as relative frame offsets. It carries no video or audio.
- [Pearl Abyss · July 2025](https://www.kr.playblackdesert.com/ko-kr/News/Detail?groupContentNo=14289) for general overcap and accuracy changes; [September 2026](https://www.kr.playblackdesert.com/ko-KR/News/Detail?groupContentNo=16201) for Event Horizon engagement and Archer spawn rules.

## Interpretation

The engine uses a 60 Hz simulation clock. It scores a bounded graph, retains diverse starts, adds movement/aim variants, then refines eligible add-ons. Conditions apply before scoring. Replay is a second deterministic evaluation of exactly the selected held-out scenario. Tiered trial counts spend more effort on promising routes. There are 24 training and 24 test packs in Standard, 64 of each in Deep. The test seeds are never used for ranking. Both presets cover the same 15-second combat window.

The illustrative damage rule is skill power × max(1, effective AP − modeled DR + breaks) × crit × direction × cooldown modifier. Percentages are converted to factors. Damage is clamped to remaining HP. Critical and hit checks are separate for each target. Overcap contributes 5%. The model treats the 4-point accuracy conversion as 0.25 percentage points; it is not a reconstruction of the game's evasion formula. Unfinished packs cost 15 seconds plus up to another 15 seconds based on HP remaining. The ranking score interpolates between mean penalized time and P90.

Unknowns include real HP/DR, damage variance, animation-specific areas, AI lock times, aggro range, collision response, clipping, stance legality and network timing. The Event Horizon baseline is an effective 1.6M HP replay fit. Other base pools use that reference scaled by the square root of the AP limit ratio with role weights. Baseline DR is limit minus 400. Attack areas are estimated disks, fans and lanes. This is single-pack damage only. Party contribution, invincibility phases, incoming damage, resource depletion, terrain, PvP and full event scripts are outside the model. The 21-action optimizer is not the full Ranger skill tree.

## Rights and dependencies

Black Desert, its names and third-party assets belong to their respective owners. The public client uses original artwork and Lucide symbols instead of redistributing game textures. Imported local icon overrides are ignored by Git and Docker. A local-only snapshot migration helper is included for existing Field users. Do not publish private material. Original code is MIT; third-party data and assets are not relicensed. See Lucide's ISC license and the individual font packages for their respective licenses.
