# ARA 1711 — Planejador de Prova de Triatlo

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Um anel, três esportes.** Planejador local e privado de parciais, transições e nutrição de triatlo: informe distâncias e ritmos e receba tempos por perna, pontos de controle acumulados, diferença para a meta e plano de alimentação (carboidratos, líquido, sódio, géis, garrafas).

## O que faz

- Parciais de natação / T1 / ciclismo / T2 / corrida a partir dos seus ritmos (natação e corrida em min/km, ciclismo em km/h), com a participação de cada perna no tempo total.
- Detecção da categoria (sprint, olímpico, meia distância, distância longa, personalizado) e pontos acumulados: saída da água, início/fim do ciclismo, início da corrida, chegada.
- Plano de nutrição para ciclismo + corrida: faixa de carboidratos por duração (45–90 g/h), líquido pela temperatura, sódio, contagem de géis e garrafas de 750 ml, energia estimada.
- Conferência da meta (diferença em minutos) e dicas para o dia da prova (calor, transições, alimentação em prova longa).
- Interface trilíngue EN/PT/ES com seletor e preferência salva (inglês por padrão); CLI aceita `--lang en|pt|es`.
- 100% local: servidor só em `127.0.0.1:17110`, sem rede externa, sem telemetria, só biblioteca padrão do Rust, zero crates externas.

## Demo (determinística, offline, data fixa 2026-12-18)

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

## Como rodar

```sh
make demo        # demo determinística
make serve       # UI web em http://127.0.0.1:17110
./bin/ara1711 plan exemplo/race.json
./bin/ara1711 grafico assets/grafico.svg
./bin/ara1711 --version
```

JSON de entrada: `{"races":[{"race":"...","swim_km":0.75,"bike_km":20,"run_km":5,"swim_min_km":18,"bike_kmh":32,"run_min_km":4.6,"t1_min":1.8,"t2_min":1.2,"weight_kg":72,"temp_c":24,"goal_min":75}]}` (transições, peso, temperatura e meta são opcionais).

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1711","porta":17110}`
- `GET /api/demo` → planos da demo em JSON
- `POST /api/plan` com o JSON de provas acima → planos em JSON

## Testes

```sh
make check   # cargo test + diff do gráfico + demo + plano do exemplo
```

Os testes cobrem matemática das parciais, pontos de controle, faixas de nutrição, categorias, erros, gráfico determinístico, os três idiomas da UI (conjuntos de chaves equivalentes) e os três READMEs linkados.

## Privacidade

Tudo roda na sua máquina. Nenhum dado sai de `127.0.0.1:17110`; sem contas, sem CDN, sem telemetria.

## Limites honestos

Estimativa de planejamento a partir dos ritmos que você fornece — não é orientação médica nem de treinador. As metas de nutrição são faixas gerais de endurance; treine a alimentação nos treinos e consulte um profissional (médico, nutricionista, treinador) para orientação pessoal, especialmente no calor ou em provas longas.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
