use ara568::exemplo::{demo_json, entrada_demo, CREDITO_JSON};
use ara568::grafico::grafico_svg;
use ara568::json;
use ara568::nucleo::{
    analisar, comparar, entrada_do_json, faixa_comprometimento, fmt_pct, fmt_reais,
    saude_dividas, simular_price, simular_sac, taxa_anual_pct, taxa_mensal_pct, Divida,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn perto(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn price_parcela_fixa_e_saldo_zera() {
    let s = simular_price(30_000.0, 1.49, 24).unwrap();
    assert_eq!(s.parcelas.len(), 24);
    // parcela fixa (a última pode diferir por centavos de fechamento)
    for p in &s.parcelas[..23] {
        assert!(perto(p.pagamento, s.primeira()), "parcela {} fugiu", p.numero);
    }
    assert_eq!(s.parcelas.last().unwrap().saldo_apos, 0.0);
    assert!(perto(s.total_pago, s.principal + s.total_juros));
    // juros do 1º mês = saldo × taxa
    assert!(perto(s.parcelas[0].juros, 30_000.0 * 0.0149));
}

#[test]
fn price_caso_conhecido() {
    // R$ 1.000 a 1%/mês em 10 meses: PMT = 105,58 (tabela clássica)
    let s = simular_price(1_000.0, 1.0, 10).unwrap();
    assert!(perto(s.primeira(), 105.58), "primeira={}", s.primeira());
    assert!(perto(s.total_juros, 55.82), "juros={}", s.total_juros);
}

#[test]
fn sac_amortizacao_fixa_e_parcela_cai() {
    let s = simular_sac(30_000.0, 1.49, 24).unwrap();
    for p in &s.parcelas {
        assert!(perto(p.amortizacao, 1_250.0));
    }
    assert!(s.primeira() > s.ultima());
    for janela in s.parcelas.windows(2) {
        assert!(janela[0].pagamento > janela[1].pagamento);
    }
    assert_eq!(s.parcelas.last().unwrap().saldo_apos, 0.0);
    // 1ª parcela = amortização + juros sobre o principal
    assert!(perto(s.primeira(), 1_250.0 + 447.0));
}

#[test]
fn sac_paga_menos_juros_que_price_no_mesmo_cenario() {
    let c = comparar(30_000.0, 1.49, 24).unwrap();
    assert!(c.sac.total_juros < c.price.total_juros);
    assert!(perto(c.diferenca_juros, c.price.total_juros - c.sac.total_juros));
    assert!(c.diferenca_juros > 0.0);
}

#[test]
fn taxa_zero_sem_juros() {
    let p = simular_price(1_200.0, 0.0, 12).unwrap();
    let s = simular_sac(1_200.0, 0.0, 12).unwrap();
    assert!(perto(p.primeira(), 100.0) && perto(p.total_juros, 0.0));
    assert!(perto(s.primeira(), 100.0) && perto(s.total_juros, 0.0));
}

#[test]
fn conversao_de_taxas_ida_e_volta() {
    // 1%/mês = 12,6825% ao ano (efetiva, não 12%)
    assert!((taxa_anual_pct(1.0) - 12.6825).abs() < 0.001);
    assert!((taxa_mensal_pct(taxa_anual_pct(1.49)) - 1.49).abs() < 1e-9);
    assert_eq!(taxa_anual_pct(0.0), 0.0);
}

#[test]
fn validacoes_da_simulacao() {
    assert!(simular_price(0.0, 1.0, 12).is_err());
    assert!(simular_price(-5.0, 1.0, 12).is_err());
    assert!(simular_sac(1_000.0, 31.0, 12).is_err());
    assert!(simular_price(1_000.0, 1.0, 0).is_err());
    assert!(simular_price(1_000.0, 1.0, 421).is_err());
}

#[test]
fn saude_comprometimento_e_ordem_por_taxa() {
    let entrada = entrada_demo();
    let (_, saude) = analisar(&entrada).unwrap();
    // parcelas 650+780+210+520 = 2160 sobre 6500 = 33,2%
    assert!(perto(saude.total_parcelas, 2_160.0));
    assert!(perto(saude.comprometimento_pct, 33.23));
    assert!(saude.faixa.starts_with("atenção"));
    assert!(perto(saude.total_saldo, 27_800.0));
    let nomes: Vec<&str> = saude.ordem_quitacao.iter().map(|d| d.nome.as_str()).collect();
    assert_eq!(
        nomes,
        vec![
            "Cartão rotativo (fictício)",
            "Carnê de loja (fictício)",
            "Empréstimo pessoal (fictício)",
            "Financiamento da moto (fictício)"
        ]
    );
    // juros do mês do cartão: 4200 × 8,5% = 357
    assert!(perto(saude.ordem_quitacao[0].juros_do_mes(), 357.0));
}

#[test]
fn faixas_de_comprometimento() {
    assert!(faixa_comprometimento(20.0).starts_with("confortável"));
    assert!(faixa_comprometimento(35.0).starts_with("atenção"));
    assert!(faixa_comprometimento(50.0).starts_with("apertado"));
    assert!(faixa_comprometimento(50.1).starts_with("crítico"));
}

#[test]
fn parcela_que_nao_cobre_juros_nao_quita() {
    let d = Divida {
        nome: "Rotativo".into(),
        saldo: 10_000.0,
        taxa_mensal_pct: 10.0, // juros de R$ 1.000/mês
        parcela_mensal: 900.0,
    };
    assert_eq!(d.meses_para_quitar(), None);
    let ok = Divida { parcela_mensal: 1_500.0, ..d.clone() };
    let meses = ok.meses_para_quitar().unwrap();
    assert!((10..=14).contains(&meses), "meses={meses}");
    let zerada = Divida { saldo: 0.0, ..d };
    assert_eq!(zerada.meses_para_quitar(), Some(0));
}

#[test]
fn saude_valida_entrada() {
    assert!(saude_dividas(0.0, &[]).is_err());
    let ruim = vec![Divida {
        nome: "X".into(),
        saldo: -1.0,
        taxa_mensal_pct: 1.0,
        parcela_mensal: 10.0,
    }];
    assert!(saude_dividas(5_000.0, &ruim).is_err());
    let vazia = saude_dividas(5_000.0, &[]).unwrap();
    assert_eq!(vazia.comprometimento_pct, 0.0);
}

#[test]
fn entrada_json_e_erros() {
    let v = json::analisar(CREDITO_JSON).unwrap();
    let e = entrada_do_json(&v).unwrap();
    assert_eq!(e.meses, 24);
    assert_eq!(e.dividas.len(), 4);
    assert!(entrada_do_json(&json::analisar("{}").unwrap()).is_err());
    let fracionado = json::analisar(
        r#"{"renda_mensal":1000,"simulacao":{"principal":100,"taxa_mensal_pct":1,"meses":2.5}}"#,
    )
    .unwrap();
    assert!(entrada_do_json(&fracionado).is_err());
}

#[test]
fn formatacao_pt_br() {
    assert_eq!(fmt_reais(1_234.56), "R$ 1.234,56");
    assert_eq!(fmt_reais(30_000.0), "R$ 30.000,00");
    assert_eq!(fmt_reais(0.5), "R$ 0,50");
    assert_eq!(fmt_reais(1_000_000.99), "R$ 1.000.000,99");
    assert_eq!(fmt_pct(33.23), "33,2%");
}

#[test]
fn json_parser_e_escape() {
    let v = json::analisar(r#"{"a":[1,2.5,"xç\n",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(v.get("a").unwrap().lista().unwrap().len(), 5);
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
    assert!(json::analisar("{invalido").is_err());
}

#[test]
fn demo_e_grafico_deterministicos_com_ressalva() {
    assert_eq!(demo_json(), demo_json());
    let demo = demo_json();
    assert!(demo.contains("não é oferta"), "demo sem ressalva");
    assert!(demo.contains("\"comprometimento_pct\":33.23"));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("não é oferta nem recomendação"));
    let asset = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg"))
        .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 15680;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara568"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara568\",\"porta\":5680}"));

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("Carnê de parcelas"));
    assert!(pagina.contains("não é oferta de crédito"));

    let demo = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(demo.contains("\"agente\":\"ara568\""));

    let corpo = r#"{"renda_mensal":5000,"simulacao":{"principal":1000,"taxa_mensal_pct":1,"meses":10},"dividas":[{"nome":"Loja","saldo":600,"taxa_mensal_pct":3,"parcela_mensal":100}]}"#;
    let pedido = format!(
        "POST /api/simular HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(resposta.contains("\"primeira_parcela\":105.58"), "resposta: {resposta}");
    assert!(resposta.contains("não é oferta"));

    let corpo_ruim = r#"{"renda_mensal":0}"#;
    let pedido = format!(
        "POST /api/simular HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo_ruim.len(),
        corpo_ruim
    );
    assert!(requisicao(porta, &pedido).contains("400 Bad Request"));

    let nada = requisicao(porta, "GET /nada HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(nada.contains("404 Not Found"));
}
