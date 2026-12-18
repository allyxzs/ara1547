<p align="center"><img src="assets/demo.gif" alt="ARA 1547 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1547 logo" width="120"></p>

# ARA 1547 — Cuaderno de Derechos Sindicales

**Tu convenio colectivo colgado en un muro de pancartas: cada cláusula con su vigencia, días restantes hasta el vencimiento o la renovación y alertas de plazos — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1547/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1547 es un cuaderno local de derechos sindicales y cláusulas del convenio colectivo. Registras cada cláusula con tema, vigencia (`starts`/`ends`) y fuente; calcula los días restantes hasta el vencimiento o la renovación desde una fecha de referencia, clasifica cada cláusula como vencida / renovar ya (≤ 30 días) / vigilar (≤ 90 días) / vigente, levanta alertas de plazos, ordena el muro de la más urgente a la menos urgente y permite buscar por tema o palabra clave.

- Interfaz muro de pancartas: cláusulas colgadas como pancartas de borde rojo con números grandes de días restantes
- Alertas de plazos: cláusulas vencidas y por renovar contadas de entrada
- Búsqueda por tema (salarios, beneficios, jornada, salud, estabilidad, sindicato…) o palabra clave
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1547](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1547 demo
./bin/ara1547 notebook exemplo/clausulas.json
./bin/ara1547 search health
./bin/ara1547 grafico assets/grafico.svg
./bin/ara1547 serve   # http://127.0.0.1:15470
make check
```

## Demo determinista

```text
ARA 1547 — Union Rights Notebook (demo, 2026-12-18)
- Working hours and overtime   hours       -109d left  expired    2025-09-01 to 2026-08-31  (Collective agreement, clause 7)
- Meal allowance               benefits      13d left  renew_now  2026-01-01 to 2026-12-31  (Collective agreement, clause 12)
- Union contribution window    union         28d left  renew_now  2026-11-01 to 2027-01-15  (Union assembly notice)
- Health plan coverage         health        72d left  watch      2026-03-01 to 2027-02-28  (Collective agreement, clause 18)
- Wage adjustment              wages        133d left  active     2026-05-01 to 2027-04-30  (Collective agreement, clause 3)
- Job stability guarantee      stability    530d left  active     2026-06-01 to 2028-05-31  (Collective agreement, clause 21)
6 clauses · 3 alerts (1 expired, 2 renew now) · 1 watch · 2 active · most urgent Working hours and overtime
Does not replace a lawyer, the union or any official body; check the agreement in force and current legislation.
```

## Ejemplo de entrada

Mira [`exemplo/clausulas.json`](exemplo/clausulas.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Cada cláusula: `title`, `theme`, `starts`, `ends`, `source`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1547","porta":15470}` |
| GET | `/api/demo` | cuaderno demo determinista |
| POST | `/api/notebook` | arma el muro desde `{"reference_date":"AAAA-MM-DD","clauses":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:15470`, sin conexión, sin telemetría, sin CDN y sin nube. Tus cláusulas nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites jurídicos honestos

Este cuaderno es un organizador personal de fechas y cláusulas que **tú** registras. **No sustituye a un abogado, a tu sindicato ni a ningún organismo oficial**, y no es asesoramiento jurídico. Los plazos mostrados son aritmética simple de fechas sobre lo que escribiste: las cláusulas pueden prorrogarse, renegociarse o sustituirse. Consulta siempre el convenio colectivo vigente y la legislación actual antes de actuar sobre cualquier derecho o plazo.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
