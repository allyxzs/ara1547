<p align="center"><img src="assets/demo.gif" alt="ARA 1547 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1547 logo" width="120"></p>

# ARA 1547 — Caderno de Direitos Sindicais

**Seu acordo coletivo pendurado numa parede de faixas: cada cláusula com sua vigência, dias restantes até o vencimento ou renovação e alertas de prazos — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1547/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1547 é um caderno local de direitos sindicais e cláusulas do acordo coletivo. Você registra cada cláusula com tema, vigência (`starts`/`ends`) e fonte; ele calcula os dias restantes até o vencimento ou renovação a partir de uma data de referência, classifica cada cláusula como vencida / renovar já (≤ 30 dias) / observar (≤ 90 dias) / vigente, levanta alertas de prazos, ordena a parede da mais urgente para a menos urgente e permite buscar por tema ou palavra-chave.

- Interface parede de faixas: cláusulas penduradas como faixas de topo vermelho com números grandes de dias restantes
- Alertas de prazos: cláusulas vencidas e a renovar contadas logo de cara
- Busca por tema (salários, benefícios, jornada, saúde, estabilidade, sindicato…) ou palavra-chave
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1547](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1547 demo
./bin/ara1547 notebook exemplo/clausulas.json
./bin/ara1547 search health
./bin/ara1547 grafico assets/grafico.svg
./bin/ara1547 serve   # http://127.0.0.1:15470
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/clausulas.json`](exemplo/clausulas.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Cada cláusula: `title`, `theme`, `starts`, `ends`, `source`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1547","porta":15470}` |
| GET | `/api/demo` | caderno demo determinístico |
| POST | `/api/notebook` | monta a parede a partir de `{"reference_date":"AAAA-MM-DD","clauses":[...]}` |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:15470`, offline, sem telemetria, sem CDN e sem nuvem. Suas cláusulas nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites jurídicos honestos

Este caderno é um organizador pessoal de datas e cláusulas que **você** registra. **Não substitui advogado, o seu sindicato nem qualquer órgão oficial**, e não é orientação jurídica. Os prazos mostrados são aritmética simples de datas sobre o que você digitou — cláusulas podem ser prorrogadas, renegociadas ou substituídas. Confira sempre o acordo coletivo vigente e a legislação atual antes de agir sobre qualquer direito ou prazo.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
