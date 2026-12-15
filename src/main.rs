//! CLI do ARA 568 Crédito & Empréstimos: demo, simular, grafico, serve.

use std::process::ExitCode;

use ara568::exemplo::demo_json;
use ara568::grafico::grafico_svg;
use ara568::json;
use ara568::nucleo::{
    analisar, entrada_do_json, fmt_pct, fmt_reais, taxa_anual_pct, RESSALVA, VERSAO,
};
use ara568::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 568 · Crédito & Empréstimos — simulações, taxas e saúde das dívidas
Calculadora de juros com carnê de parcelas: Price × SAC, comprometimento
de renda e ordem de quitação por taxa, 100% local.

Uso:
  ara568 demo                    demonstração determinística offline (JSON)
  ara568 simular <arquivo.json>  Price × SAC + saúde das dívidas do arquivo
  ara568 grafico [caminho]       gera o SVG do saldo devedor (padrão: assets/grafico.svg)
  ara568 serve [porta]           calculadora e carnê em http://127.0.0.1:5680/
  ara568 --version | --help

Exemplo:
  ara568 simular exemplo/credito.json

Simulação educacional e hipotética: não é oferta de crédito, não é
recomendação e não substitui a leitura do contrato nem orientação
profissional. Nada sai da sua máquina: o servidor escuta só em 127.0.0.1.
Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara568 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "simular" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara568 simular <arquivo.json>");
            };
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|t| json::analisar(&t))
                .and_then(|v| entrada_do_json(&v))
                .and_then(|e| analisar(&e).map(|r| (e, r)));
            match resultado {
                Ok((entrada, (c, saude))) => {
                    println!("⚠ {RESSALVA}");
                    println!(
                        "\nSimulação hipotética: {} a {}%/mês ({} ao ano) em {} meses",
                        fmt_reais(entrada.principal),
                        format!("{:.2}", entrada.taxa_mensal_pct).replace('.', ","),
                        fmt_pct(taxa_anual_pct(entrada.taxa_mensal_pct)),
                        entrada.meses
                    );
                    println!(
                        "  Price: parcela fixa {} · total {} · juros {}",
                        fmt_reais(c.price.primeira()),
                        fmt_reais(c.price.total_pago),
                        fmt_reais(c.price.total_juros)
                    );
                    println!(
                        "  SAC:   {} → {} · total {} · juros {}",
                        fmt_reais(c.sac.primeira()),
                        fmt_reais(c.sac.ultima()),
                        fmt_reais(c.sac.total_pago),
                        fmt_reais(c.sac.total_juros)
                    );
                    println!(
                        "  diferença de juros (Price − SAC): {}",
                        fmt_reais(c.diferenca_juros)
                    );
                    println!(
                        "\nSaúde das dívidas: parcelas {}/mês sobre renda {} = {} comprometidos — {}",
                        fmt_reais(saude.total_parcelas),
                        fmt_reais(saude.renda_mensal),
                        fmt_pct(saude.comprometimento_pct),
                        saude.faixa
                    );
                    println!(
                        "  saldo total {} · juros de um mês {}",
                        fmt_reais(saude.total_saldo),
                        fmt_reais(saude.juros_do_mes_total)
                    );
                    println!("  ordem de quitação por taxa (maior primeiro):");
                    for (i, d) in saude.ordem_quitacao.iter().enumerate() {
                        let quita = match d.meses_para_quitar() {
                            Some(m) => format!("quita em ~{m} meses"),
                            None => "a parcela não cobre os juros — o saldo não cai".to_string(),
                        };
                        println!(
                            "   {}. {} — saldo {} a {}%/mês, parcela {} ({})",
                            i + 1,
                            d.nome,
                            fmt_reais(d.saldo),
                            format!("{:.2}", d.taxa_mensal_pct).replace('.', ","),
                            fmt_reais(d.parcela_mensal),
                            quita
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
