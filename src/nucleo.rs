//! Núcleo do ARA 568 · Crédito & Empréstimos.
//!
//! Simulações hipotéticas Price e SAC, conversão de taxas, dívidas e
//! comprometimento de renda, e ordem de quitação por taxa (maior primeiro).
//! Tudo educacional: não é oferta, não é recomendação, não consulta
//! nenhuma instituição e não usa taxas "de mercado" fingidas — os números
//! são os que o usuário digita.

use crate::json::{escapar, Valor};

pub const VERSAO: &str = "1.0.0";
pub const HOJE_DEMO: &str = "2026-12-15";
pub const RESSALVA: &str = "Simulação educacional e hipotética: não é oferta de crédito, \
não é recomendação e não substitui a leitura do contrato nem orientação profissional. \
Taxas, seguros, impostos e encargos reais variam por instituição e não entram nesta conta.";

/// Arredonda para centavos (2 casas), meio para cima nos positivos.
pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// "R$ 1.234,56" a partir de um valor em reais.
pub fn fmt_reais(v: f64) -> String {
    let sinal = if v < 0.0 { "-" } else { "" };
    let centavos = (v.abs() * 100.0).round() as i64;
    let inteiro = centavos / 100;
    let resto = centavos % 100;
    let digitos = inteiro.to_string();
    let mut agrupado = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    format!("{sinal}R$ {agrupado},{resto:02}")
}

/// Percentual com 1 casa e vírgula: "33,3%".
pub fn fmt_pct(v: f64) -> String {
    format!("{:.1}%", v).replace('.', ",")
}

/// Número JSON enxuto: 2 casas no máximo, sem zeros à toa.
pub fn num(v: f64) -> String {
    let r = round2(v);
    if r == r.trunc() && r.abs() < 1e15 {
        format!("{}", r as i64)
    } else {
        let s = format!("{r:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Taxa mensal (%) → taxa efetiva anual (%): (1+i)^12 − 1.
pub fn taxa_anual_pct(taxa_mensal_pct: f64) -> f64 {
    ((1.0 + taxa_mensal_pct / 100.0).powi(12) - 1.0) * 100.0
}

/// Taxa anual (%) → taxa mensal equivalente (%): (1+i)^(1/12) − 1.
pub fn taxa_mensal_pct(taxa_anual_pct: f64) -> f64 {
    ((1.0 + taxa_anual_pct / 100.0).powf(1.0 / 12.0) - 1.0) * 100.0
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parcela {
    pub numero: u32,
    pub pagamento: f64,
    pub juros: f64,
    pub amortizacao: f64,
    pub saldo_apos: f64,
}

impl Parcela {
    pub fn json(&self) -> String {
        format!(
            "{{\"numero\":{},\"pagamento\":{},\"juros\":{},\"amortizacao\":{},\"saldo_apos\":{}}}",
            self.numero,
            num(self.pagamento),
            num(self.juros),
            num(self.amortizacao),
            num(self.saldo_apos)
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Simulacao {
    pub sistema: String, // "Price" ou "SAC"
    pub principal: f64,
    pub taxa_mensal_pct: f64,
    pub meses: u32,
    pub parcelas: Vec<Parcela>,
    pub total_pago: f64,
    pub total_juros: f64,
}

impl Simulacao {
    pub fn primeira(&self) -> f64 {
        self.parcelas.first().map(|p| p.pagamento).unwrap_or(0.0)
    }
    pub fn ultima(&self) -> f64 {
        self.parcelas.last().map(|p| p.pagamento).unwrap_or(0.0)
    }
    pub fn json(&self) -> String {
        let parcelas: Vec<String> = self.parcelas.iter().map(|p| p.json()).collect();
        format!(
            "{{\"sistema\":{},\"principal\":{},\"taxa_mensal_pct\":{},\"taxa_anual_pct\":{},\"meses\":{},\"primeira_parcela\":{},\"ultima_parcela\":{},\"total_pago\":{},\"total_juros\":{},\"parcelas\":[{}]}}",
            escapar(&self.sistema),
            num(self.principal),
            num(self.taxa_mensal_pct),
            num(taxa_anual_pct(self.taxa_mensal_pct)),
            self.meses,
            num(self.primeira()),
            num(self.ultima()),
            num(self.total_pago),
            num(self.total_juros),
            parcelas.join(",")
        )
    }
}

fn validar_simulacao(principal: f64, taxa_mensal_pct: f64, meses: u32) -> Result<(), String> {
    if !principal.is_finite() || principal <= 0.0 || principal > 10_000_000.0 {
        return Err("principal precisa estar entre R$ 0,01 e R$ 10.000.000".into());
    }
    if !taxa_mensal_pct.is_finite() || !(0.0..=30.0).contains(&taxa_mensal_pct) {
        return Err("taxa_mensal_pct precisa estar entre 0 e 30 (% ao mês)".into());
    }
    if !(1..=420).contains(&meses) {
        return Err("meses precisa estar entre 1 e 420".into());
    }
    Ok(())
}

fn montar(
    sistema: &str,
    principal: f64,
    taxa_mensal_pct: f64,
    meses: u32,
    pagamento_fixo: Option<f64>,
    amortizacao_fixa: Option<f64>,
) -> Simulacao {
    let i = taxa_mensal_pct / 100.0;
    let mut saldo = principal;
    let mut parcelas = Vec::with_capacity(meses as usize);
    let mut total_pago = 0.0;
    let mut total_juros = 0.0;
    for n in 1..=meses {
        let juros = saldo * i;
        let (mut amortizacao, mut pagamento) = match (pagamento_fixo, amortizacao_fixa) {
            (Some(pmt), _) => (pmt - juros, pmt),
            (_, Some(amort)) => (amort, amort + juros),
            _ => unreachable!(),
        };
        if n == meses || amortizacao >= saldo {
            // última parcela fecha o saldo exatamente
            amortizacao = saldo;
            pagamento = amortizacao + juros;
            saldo = 0.0;
        } else {
            saldo -= amortizacao;
        }
        total_pago += pagamento;
        total_juros += juros;
        parcelas.push(Parcela {
            numero: n,
            pagamento: round2(pagamento),
            juros: round2(juros),
            amortizacao: round2(amortizacao),
            saldo_apos: round2(saldo),
        });
        if saldo <= 0.0 {
            break;
        }
    }
    Simulacao {
        sistema: sistema.to_string(),
        principal: round2(principal),
        taxa_mensal_pct,
        meses,
        parcelas,
        total_pago: round2(total_pago),
        total_juros: round2(total_juros),
    }
}

/// Tabela Price: parcela fixa. PMT = P·i / (1 − (1+i)^−n); i=0 → P/n.
pub fn simular_price(principal: f64, taxa_mensal_pct: f64, meses: u32) -> Result<Simulacao, String> {
    validar_simulacao(principal, taxa_mensal_pct, meses)?;
    let i = taxa_mensal_pct / 100.0;
    let pmt = if i == 0.0 {
        principal / meses as f64
    } else {
        principal * i / (1.0 - (1.0 + i).powi(-(meses as i32)))
    };
    Ok(montar("Price", principal, taxa_mensal_pct, meses, Some(pmt), None))
}

/// SAC: amortização fixa P/n; parcela começa maior e cai mês a mês.
pub fn simular_sac(principal: f64, taxa_mensal_pct: f64, meses: u32) -> Result<Simulacao, String> {
    validar_simulacao(principal, taxa_mensal_pct, meses)?;
    let amort = principal / meses as f64;
    Ok(montar("SAC", principal, taxa_mensal_pct, meses, None, Some(amort)))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Comparacao {
    pub price: Simulacao,
    pub sac: Simulacao,
    /// total_juros Price − total_juros SAC (positivo = SAC pagou menos juros)
    pub diferenca_juros: f64,
}

pub fn comparar(principal: f64, taxa_mensal_pct: f64, meses: u32) -> Result<Comparacao, String> {
    let price = simular_price(principal, taxa_mensal_pct, meses)?;
    let sac = simular_sac(principal, taxa_mensal_pct, meses)?;
    let diferenca_juros = round2(price.total_juros - sac.total_juros);
    Ok(Comparacao { price, sac, diferenca_juros })
}

impl Comparacao {
    pub fn json(&self) -> String {
        format!(
            "{{\"rotulo\":\"simulação hipotética e educacional\",\"price\":{},\"sac\":{},\"diferenca_juros_price_menos_sac\":{}}}",
            self.price.json(),
            self.sac.json(),
            num(self.diferenca_juros)
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Divida {
    pub nome: String,
    pub saldo: f64,
    pub taxa_mensal_pct: f64,
    pub parcela_mensal: f64,
}

impl Divida {
    /// Juros que o saldo atual gera em um mês, à taxa informada.
    pub fn juros_do_mes(&self) -> f64 {
        round2(self.saldo * self.taxa_mensal_pct / 100.0)
    }
    /// Meses até zerar pagando a parcela informada (None = a parcela não
    /// cobre nem os juros do mês; o saldo não cai). Teto de 600 meses.
    pub fn meses_para_quitar(&self) -> Option<u32> {
        if self.saldo <= 0.0 {
            return Some(0);
        }
        if self.parcela_mensal <= self.saldo * self.taxa_mensal_pct / 100.0 {
            return None;
        }
        let i = self.taxa_mensal_pct / 100.0;
        let mut saldo = self.saldo;
        for mes in 1..=600u32 {
            saldo = saldo * (1.0 + i) - self.parcela_mensal;
            if saldo <= 0.0 {
                return Some(mes);
            }
        }
        None
    }
    pub fn json(&self) -> String {
        let meses = match self.meses_para_quitar() {
            Some(m) => m.to_string(),
            None => "null".to_string(),
        };
        format!(
            "{{\"nome\":{},\"saldo\":{},\"taxa_mensal_pct\":{},\"taxa_anual_pct\":{},\"parcela_mensal\":{},\"juros_do_mes\":{},\"meses_para_quitar\":{}}}",
            escapar(&self.nome),
            num(self.saldo),
            num(self.taxa_mensal_pct),
            num(taxa_anual_pct(self.taxa_mensal_pct)),
            num(self.parcela_mensal),
            num(self.juros_do_mes()),
            meses
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Saude {
    pub renda_mensal: f64,
    pub total_saldo: f64,
    pub total_parcelas: f64,
    pub comprometimento_pct: f64,
    pub faixa: String,
    pub juros_do_mes_total: f64,
    /// Dívidas ordenadas da maior taxa para a menor (avalanche).
    pub ordem_quitacao: Vec<Divida>,
}

/// Faixa educacional do comprometimento (regra de bolso, não diagnóstico).
pub fn faixa_comprometimento(pct: f64) -> &'static str {
    if pct <= 20.0 {
        "confortável (até 20% da renda)"
    } else if pct <= 35.0 {
        "atenção (20% a 35% da renda)"
    } else if pct <= 50.0 {
        "apertado (35% a 50% da renda)"
    } else {
        "crítico (acima de 50% da renda)"
    }
}

pub fn saude_dividas(renda_mensal: f64, dividas: &[Divida]) -> Result<Saude, String> {
    if !renda_mensal.is_finite() || renda_mensal <= 0.0 {
        return Err("renda_mensal precisa ser maior que zero".into());
    }
    for d in dividas {
        if d.nome.trim().is_empty() {
            return Err("toda dívida precisa de um nome".into());
        }
        if !d.saldo.is_finite() || d.saldo < 0.0 {
            return Err(format!("saldo inválido na dívida {}", d.nome));
        }
        if !d.taxa_mensal_pct.is_finite() || !(0.0..=30.0).contains(&d.taxa_mensal_pct) {
            return Err(format!("taxa_mensal_pct fora de 0–30 na dívida {}", d.nome));
        }
        if !d.parcela_mensal.is_finite() || d.parcela_mensal < 0.0 {
            return Err(format!("parcela_mensal inválida na dívida {}", d.nome));
        }
    }
    let total_saldo: f64 = dividas.iter().map(|d| d.saldo).sum();
    let total_parcelas: f64 = dividas.iter().map(|d| d.parcela_mensal).sum();
    let juros_do_mes_total: f64 = dividas.iter().map(|d| d.juros_do_mes()).sum();
    let comprometimento_pct = round2(total_parcelas / renda_mensal * 100.0);
    let mut ordem = dividas.to_vec();
    // avalanche: maior taxa primeiro; empate → menor saldo primeiro
    ordem.sort_by(|a, b| {
        b.taxa_mensal_pct
            .partial_cmp(&a.taxa_mensal_pct)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.saldo.partial_cmp(&b.saldo).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.nome.cmp(&b.nome))
    });
    Ok(Saude {
        renda_mensal: round2(renda_mensal),
        total_saldo: round2(total_saldo),
        total_parcelas: round2(total_parcelas),
        comprometimento_pct,
        faixa: faixa_comprometimento(comprometimento_pct).to_string(),
        juros_do_mes_total: round2(juros_do_mes_total),
        ordem_quitacao: ordem,
    })
}

impl Saude {
    pub fn json(&self) -> String {
        let ordem: Vec<String> = self.ordem_quitacao.iter().map(|d| d.json()).collect();
        format!(
            "{{\"renda_mensal\":{},\"total_saldo\":{},\"total_parcelas\":{},\"comprometimento_pct\":{},\"faixa\":{},\"juros_do_mes_total\":{},\"ordem_quitacao_por_taxa\":[{}]}}",
            num(self.renda_mensal),
            num(self.total_saldo),
            num(self.total_parcelas),
            num(self.comprometimento_pct),
            escapar(&self.faixa),
            num(self.juros_do_mes_total),
            ordem.join(",")
        )
    }
}

/// Entrada completa (exemplo/credito.json e POST /api/simular):
/// {renda_mensal, simulacao:{principal,taxa_mensal_pct,meses}, dividas:[...]}
#[derive(Debug, Clone, PartialEq)]
pub struct Entrada {
    pub renda_mensal: f64,
    pub principal: f64,
    pub taxa_mensal_pct: f64,
    pub meses: u32,
    pub dividas: Vec<Divida>,
}

fn campo_numero(v: &Valor, chave: &str) -> Result<f64, String> {
    v.get(chave)
        .and_then(|x| x.numero())
        .ok_or_else(|| format!("campo numérico ausente ou inválido: {chave}"))
}

pub fn entrada_do_json(v: &Valor) -> Result<Entrada, String> {
    let renda_mensal = campo_numero(v, "renda_mensal")?;
    let sim = v.get("simulacao").ok_or("falta o objeto \"simulacao\"")?;
    let principal = campo_numero(sim, "principal")?;
    let taxa_mensal_pct = campo_numero(sim, "taxa_mensal_pct")?;
    let meses_f = campo_numero(sim, "meses")?;
    if meses_f.fract() != 0.0 || meses_f < 0.0 || meses_f > 100_000.0 {
        return Err("meses precisa ser um inteiro".into());
    }
    let mut dividas = Vec::new();
    if let Some(lista) = v.get("dividas") {
        let itens = lista.lista().ok_or("\"dividas\" precisa ser uma lista")?;
        for item in itens {
            let nome = item
                .get("nome")
                .and_then(|n| n.texto())
                .ok_or("dívida sem \"nome\"")?
                .to_string();
            dividas.push(Divida {
                nome,
                saldo: campo_numero(item, "saldo")?,
                taxa_mensal_pct: campo_numero(item, "taxa_mensal_pct")?,
                parcela_mensal: campo_numero(item, "parcela_mensal")?,
            });
        }
    }
    Ok(Entrada {
        renda_mensal,
        principal,
        taxa_mensal_pct,
        meses: meses_f as u32,
        dividas,
    })
}

/// Análise completa da entrada: comparação Price×SAC + saúde das dívidas.
pub fn analisar(entrada: &Entrada) -> Result<(Comparacao, Saude), String> {
    let comparacao = comparar(entrada.principal, entrada.taxa_mensal_pct, entrada.meses)?;
    let saude = saude_dividas(entrada.renda_mensal, &entrada.dividas)?;
    Ok((comparacao, saude))
}

pub fn analise_json(entrada: &Entrada) -> Result<String, String> {
    let (comparacao, saude) = analisar(entrada)?;
    Ok(format!(
        "{{\"ressalva\":{},\"comparacao\":{},\"saude\":{}}}",
        escapar(RESSALVA),
        comparacao.json(),
        saude.json()
    ))
}
