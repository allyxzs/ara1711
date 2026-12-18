# ARA 1711 — Triathlon Race Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**One ring, three sports.** A local, private planner for triathlon splits, transitions and nutrition: give it distances and paces, get leg times, cumulative checkpoints, goal delta and a fueling plan (carbs, fluid, sodium, gels, bottles).

## What it does

- Splits for swim / T1 / bike / T2 / run from your paces (swim & run min/km, bike km/h), with each leg's share of total time.
- Race category detection (sprint, olympic, half, full, custom) and cumulative checkpoints: swim exit, bike start/end, run start, finish.
- Nutrition plan for bike + run: carbohydrate band by duration (45–90 g/h), fluid by temperature, sodium, gel and 750 ml bottle counts, estimated energy.
- Goal check (delta in minutes) and race-day advice (heat, transitions, long-race fueling).
- Trilingual interface EN/PT/ES with selector and saved preference (English by default); CLI accepts `--lang en|pt|es`.
- 100% local: server only on `127.0.0.1:17110`, no external network, no telemetry, Rust standard library only, zero external crates.

## Demo (deterministic, offline, fixed date 2026-12-18)

```
$ ./bin/ara1711 demo
ARA 1711 — Triathlon Race Planner (demo, 2026-12-18)
- Harbor Sprint      sprint   total 1:17:00 | swim 0:13:30 bike 0:37:30 run 0:23:00 (T1 1.8 T2 1.2) | 45 g carbs/h, 550 ml/h, 2 gels, 1 bottles | goal +2.0 min
- Lakeside Olympic   olympic  total 2:33:09 | swim 0:28:30 bike 1:11:38 run 0:49:00 (T1 2.4 T2 1.6) | 60 g carbs/h, 625 ml/h, 5 gels, 2 bottles | goal +3.1 min
- Iron Coast Half    half     total 5:14:39 | swim 0:38:00 bike 2:38:49 run 1:51:50 (T1 3.5 T2 2.5) | 75 g carbs/h, 675 ml/h, 14 gels, 5 bottles | goal -15.3 min
3 races · fastest Harbor Sprint · mean total 181.6 min
```

![print](assets/print.png)

![chart](assets/grafico.svg)

## How to run

```sh
make demo        # deterministic demo
make serve       # web UI at http://127.0.0.1:17110
./bin/ara1711 plan exemplo/race.json
./bin/ara1711 grafico assets/grafico.svg
./bin/ara1711 --version
```

Input JSON: `{"races":[{"race":"...","swim_km":0.75,"bike_km":20,"run_km":5,"swim_min_km":18,"bike_kmh":32,"run_min_km":4.6,"t1_min":1.8,"t2_min":1.2,"weight_kg":72,"temp_c":24,"goal_min":75}]}` (transitions, weight, temperature and goal are optional).

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1711","porta":17110}`
- `GET /api/demo` → demo plans as JSON
- `POST /api/plan` with the race JSON above → plans as JSON

## Tests

```sh
make check   # cargo test + chart diff + demo + example plan
```

Tests cover split math, checkpoints, nutrition bands, categories, errors, deterministic chart, the three UI languages (equivalent key sets) and the three linked READMEs.

## Privacy

Everything runs on your machine. No data leaves `127.0.0.1:17110`; there are no accounts, no CDN and no telemetry.

## Honest limits

A planning estimate from the paces you provide — not medical or coaching advice. Nutrition targets are general endurance bands; practice fueling in training and consult a professional (doctor, dietitian, coach) for personal guidance, especially in heat or for long-distance racing.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
