//! Dados da demo = `exemplo/credito.json` (embutido na compilação),
//! para a demonstração ser determinística e 100% offline. Valores
//! fictícios, rotulados como hipotéticos; data de referência fixa.

use crate::json;
use crate::nucleo::{analisar, entrada_do_json, Entrada, HOJE_DEMO, RESSALVA};

pub const CREDITO_JSON: &str = include_str!("../exemplo/credito.json");

pub fn entrada_demo() -> Entrada {
    entrada_do_json(&json::analisar(CREDITO_JSON).expect("exemplo/credito.json válido"))
        .expect("entrada da demo válida")
}

/// JSON completo da demo: comparação Price×SAC + saúde das dívidas.
pub fn demo_json() -> String {
    let entrada = entrada_demo();
    let (comparacao, saude) = analisar(&entrada).expect("análise da demo");
    format!(
        "{{\"agente\":\"ara568\",\"hoje\":{},\"rotulo\":\"dados fictícios de demonstração\",\"ressalva\":{},\"entrada\":{{\"renda_mensal\":{},\"principal\":{},\"taxa_mensal_pct\":{},\"meses\":{}}},\"comparacao\":{},\"saude\":{}}}",
        json::escapar(HOJE_DEMO),
        json::escapar(RESSALVA),
        crate::nucleo::num(entrada.renda_mensal),
        crate::nucleo::num(entrada.principal),
        crate::nucleo::num(entrada.taxa_mensal_pct),
        entrada.meses,
        comparacao.json(),
        saude.json()
    )
}
