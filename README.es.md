# ARA 1711 — Planificador de Carrera de Triatlón

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Un anillo, tres deportes.** Planificador local y privado de parciales, transiciones y nutrición de triatlón: aporta distancias y ritmos y obtén tiempos por pierna, puntos de control acumulados, diferencia con la meta y plan de alimentación (carbohidratos, líquido, sodio, geles, botellas).

## Qué hace

- Parciales de natación / T1 / ciclismo / T2 / carrera a partir de tus ritmos (natación y carrera en min/km, ciclismo en km/h), con la participación de cada pierna en el tiempo total.
- Detección de categoría (sprint, olímpico, media distancia, larga distancia, personalizado) y puntos acumulados: salida del agua, inicio/fin del ciclismo, inicio de la carrera, meta.
- Plan de nutrición para ciclismo + carrera: banda de carbohidratos por duración (45–90 g/h), líquido según temperatura, sodio, conteo de geles y botellas de 750 ml, energía estimada.
- Control de la meta (diferencia en minutos) y consejos para el día de la carrera (calor, transiciones, alimentación en carrera larga).
- Interfaz trilingüe EN/PT/ES con selector y preferencia guardada (inglés por defecto); la CLI acepta `--lang en|pt|es`.
- 100% local: servidor solo en `127.0.0.1:17110`, sin red externa, sin telemetría, solo biblioteca estándar de Rust, cero crates externas.

## Demo (determinista, sin conexión, fecha fija 2026-12-18)

```
$ ./bin/ara1711 demo
ARA 1711 — Triathlon Race Planner (demo, 2026-12-18)
- Harbor Sprint      sprint   total 1:17:00 | swim 0:13:30 bike 0:37:30 run 0:23:00 (T1 1.8 T2 1.2) | 45 g carbs/h, 550 ml/h, 2 gels, 1 bottles | goal +2.0 min
- Lakeside Olympic   olympic  total 2:33:09 | swim 0:28:30 bike 1:11:38 run 0:49:00 (T1 2.4 T2 1.6) | 60 g carbs/h, 625 ml/h, 5 gels, 2 bottles | goal +3.1 min
- Iron Coast Half    half     total 5:14:39 | swim 0:38:00 bike 2:38:49 run 1:51:50 (T1 3.5 T2 2.5) | 75 g carbs/h, 675 ml/h, 14 gels, 5 bottles | goal -15.3 min
3 races · fastest Harbor Sprint · mean total 181.6 min
```

![print](assets/print.png)

![gráfico](assets/grafico.svg)

## Cómo ejecutar

```sh
make demo        # demo determinista
make serve       # UI web en http://127.0.0.1:17110
./bin/ara1711 plan exemplo/race.json
./bin/ara1711 grafico assets/grafico.svg
./bin/ara1711 --version
```

JSON de entrada: `{"races":[{"race":"...","swim_km":0.75,"bike_km":20,"run_km":5,"swim_min_km":18,"bike_kmh":32,"run_min_km":4.6,"t1_min":1.8,"t2_min":1.2,"weight_kg":72,"temp_c":24,"goal_min":75}]}` (transiciones, peso, temperatura y meta son opcionales).

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1711","porta":17110}`
- `GET /api/demo` → planes de la demo en JSON
- `POST /api/plan` con el JSON de carreras anterior → planes en JSON

## Pruebas

```sh
make check   # cargo test + diff del gráfico + demo + plan del ejemplo
```

Las pruebas cubren la matemática de parciales, puntos de control, bandas de nutrición, categorías, errores, gráfico determinista, los tres idiomas de la UI (conjuntos de claves equivalentes) y los tres README enlazados.

## Privacidad

Todo corre en tu máquina. Ningún dato sale de `127.0.0.1:17110`; sin cuentas, sin CDN, sin telemetría.

## Límites honestos

Una estimación de planificación a partir de los ritmos que aportas — no es consejo médico ni de entrenador. Las metas de nutrición son bandas generales de resistencia; practica la alimentación en los entrenamientos y consulta a un profesional (médico, nutricionista, entrenador) para orientación personal, especialmente con calor o en carreras largas.

## Licencia

MIT © 2026 allyxzs — ver [LICENSE](LICENSE).
