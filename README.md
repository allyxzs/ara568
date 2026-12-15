# ARA 568 — Crédito & Empréstimos

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 568: calculadora de juros ao lado de um carnê de parcelas">

**A calculadora de juros e o carnê de parcelas: simulações, taxas e saúde das dívidas.**

Agente de domínio da família ARA 5xx: simulações hipotéticas **Price × SAC**
parcela a parcela, conversão de taxa mensal para efetiva anual,
comprometimento de renda das suas dívidas e ordem de quitação por taxa —
tudo na sua máquina, em Rust só com a biblioteca padrão. Nenhuma instituição
é consultada e nenhuma taxa "de mercado" é fingida: os números são os que
você digita.

> ⚠ **Simulação educacional e hipotética: não é oferta de crédito, não é
> recomendação** e não substitui a leitura do contrato nem orientação
> profissional. Taxas, seguros, impostos e encargos reais variam por
> instituição e não entram nesta conta.

![print da interface](assets/print.png)

## O que ele faz

- **Price × SAC lado a lado**: para o mesmo valor, taxa e prazo hipotéticos,
  monta o carnê completo dos dois sistemas — pagamento, juros, amortização
  e saldo após cada parcela — com total pago, total de juros e a diferença
  entre os sistemas.
- **Taxa sem ilusão**: converte a taxa mensal para a efetiva anual
  ((1+i)¹² − 1): 1,49%/mês não são "quase 18% ao ano", são **19,4% ao ano**.
- **Saúde das dívidas**: soma saldos e parcelas, calcula o
  **comprometimento de renda** (parcelas ÷ renda) com uma faixa educacional
  de bolso (confortável até 20% · atenção 20–35% · apertado 35–50% ·
  crítico acima de 50% — regra de leitura, não diagnóstico), os juros que
  os saldos geram em um mês e em quantos meses cada dívida quita pagando a
  parcela atual (ou o aviso de que a parcela nem cobre os juros).
- **Ordem de quitação por taxa**: as dívidas ordenadas da maior taxa para a
  menor (o método "avalanche") — uma ordem de leitura para enxergar onde o
  juros morde mais, não uma recomendação.

## Exemplo real (demo determinística, 2026-12-15)

Simulação hipotética de **R$ 30.000,00 a 1,49%/mês (19,4% ao ano) em
24 meses** (`exemplo/credito.json`, dados fictícios):

| sistema | parcela | total pago | juros |
|---|---|---|---|
| Price | fixa de **R$ 1.495,98** | R$ 35.903,62 | R$ 5.903,62 |
| SAC | **R$ 1.697,00 → R$ 1.268,63** | R$ 35.587,50 | R$ 5.587,50 |

Neste cenário, o SAC paga **R$ 316,12 a menos de juros** — mas começa com a
parcela R$ 201,02 maior. É esse o trade-off que o carnê mostra canhoto a
canhoto.

As 4 dívidas fictícias da demo somam parcelas de **R$ 2.160,00/mês** sobre
renda de R$ 6.500,00 = **33,2% comprometidos** (faixa "atenção"), saldo
total de R$ 27.800,00 e R$ 944,40 de juros em um único mês. Ordem de
quitação por taxa:

| # | dívida (fictícia) | saldo | taxa/mês | parcela | quita em |
|---|---|---|---|---|---|
| 1 | Cartão rotativo | R$ 4.200,00 | 8,50% | R$ 650,00 | ~10 meses |
| 2 | Carnê de loja | R$ 1.800,00 | 3,50% | R$ 210,00 | ~11 meses |
| 3 | Empréstimo pessoal | R$ 12.000,00 | 2,90% | R$ 780,00 | ~21 meses |
| 4 | Financiamento da moto | R$ 9.800,00 | 1,80% | R$ 520,00 | ~24 meses |

![saldo devedor Price × SAC](assets/grafico.svg)

O gráfico acima é gerado pelo próprio código do agente
(`./bin/ara568 grafico`) e conferido byte a byte no CI.

## Como rodar

Só Rust (cargo) — nenhuma crate externa é baixada.

```bash
./bin/ara568 demo                          # demonstração offline (JSON)
./bin/ara568 serve                         # interface web local
./bin/ara568 simular exemplo/credito.json  # Price × SAC + saúde das dívidas
./bin/ara568 grafico assets/grafico.svg
make test                                  # 16 testes, 100% offline
```

## Interface web

`./bin/ara568 serve` abre uma **calculadora de juros de mesa** (visor LCD,
teclas PRICE/SAC/C/=) ao lado de um **carnê de parcelas** com canhotos
picotados e furos de espiral, em <http://127.0.0.1:5680> (só localhost),
com o carimbo **"NÃO É OFERTA"** e a ressalva educacional no topo:

- digite valor, taxa, meses e renda na calculadora e aperte **= CALCULAR** —
  o carnê é remontado pela API local, canhoto a canhoto;
- as teclas **PRICE/SAC** trocam o sistema do carnê; **todas** mostra o
  carnê inteiro; **C** volta à demo;
- abaixo, o **livro de dívidas**: régua do comprometimento de renda e a
  tabela na ordem de quitação por taxa.

## API JSON (local)

| rota | o que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara568","porta":5680}` |
| `GET /api/demo` | demo completa: comparação Price×SAC + saúde das dívidas |
| `POST /api/simular` | `{renda_mensal, simulacao:{principal,taxa_mensal_pct,meses}, dividas:[{nome,saldo,taxa_mensal_pct,parcela_mensal}]}` → comparação + saúde, com a ressalva |

## Formato dos seus dados

Veja `exemplo/credito.json`: `renda_mensal`, o objeto `simulacao`
(`principal`, `taxa_mensal_pct`, `meses`) e a lista `dividas` (nome, saldo,
taxa mensal e parcela de cada uma). Copie, edite com os seus números reais
e aponte a CLI para o seu arquivo — ele nunca sai da sua máquina.

## Privacidade

Tudo local e privado: o servidor escuta só em `127.0.0.1`, não há rede
externa, telemetria nem dependências além da biblioteca padrão do Rust.
Suas dívidas e simulações não saem da sua máquina.

## Testes

```bash
make test    # cargo test: núcleo, JSON, demo, gráfico e servidor
make check   # testes + gráfico conferido byte a byte
```

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
