//! Gráfico SVG do saldo devedor mês a mês (Price × SAC) da demo,
//! gerado pelo próprio código do agente (determinístico byte a byte).

use crate::exemplo::entrada_demo;
use crate::nucleo::{comparar, fmt_reais};

pub fn grafico_svg() -> String {
    let e = entrada_demo();
    let c = comparar(e.principal, e.taxa_mensal_pct, e.meses).expect("comparação da demo");
    // área do gráfico
    let (x0, y0, largura, altura) = (90.0_f64, 92.0_f64, 640.0_f64, 210.0_f64);
    let meses = e.meses as f64;
    let ponto = |mes: f64, saldo: f64| -> (f64, f64) {
        (
            x0 + largura * mes / meses,
            y0 + altura * (1.0 - saldo / e.principal),
        )
    };
    let linha = |parcelas: &[crate::nucleo::Parcela]| -> String {
        let mut pts = vec![format!("{:.1},{:.1}", ponto(0.0, e.principal).0, ponto(0.0, e.principal).1)];
        for p in parcelas {
            let (x, y) = ponto(p.numero as f64, p.saldo_apos);
            pts.push(format!("{x:.1},{y:.1}"));
        }
        pts.join(" ")
    };
    let mut svg = String::new();
    svg.push_str(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"400\" \
         viewBox=\"0 0 820 400\">\n",
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#f7f0dc\"/>\n");
    svg.push_str(
        "<text x=\"410\" y=\"36\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"22\" fill=\"#24352b\">ARA 568 Crédito &amp; Empréstimos — saldo devedor</text>\n",
    );
    svg.push_str(&format!(
        "<text x=\"410\" y=\"60\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"13\" fill=\"#6b5a33\">simulação hipotética de {} a {}% ao mês em {} meses · \
         gerado pelo próprio código</text>\n",
        fmt_reais(e.principal),
        format!("{:.2}", e.taxa_mensal_pct).replace('.', ","),
        e.meses
    ));
    // grade horizontal: 0%, 25%, 50%, 75%, 100% do principal
    for frac in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let y = y0 + altura * (1.0 - frac);
        svg.push_str(&format!(
            "<line x1=\"{x0:.0}\" y1=\"{y:.1}\" x2=\"{:.0}\" y2=\"{y:.1}\" stroke=\"#ddd0ae\" stroke-width=\"1\"/>\n",
            x0 + largura
        ));
        svg.push_str(&format!(
            "<text x=\"{:.0}\" y=\"{:.1}\" text-anchor=\"end\" font-family=\"Georgia,serif\" \
             font-size=\"12\" fill=\"#6b5a33\">{}</text>\n",
            x0 - 8.0,
            y + 4.0,
            fmt_reais(e.principal * frac)
        ));
    }
    svg.push_str(&format!(
        "<polyline fill=\"none\" stroke=\"#b3402e\" stroke-width=\"3\" points=\"{}\"/>\n",
        linha(&c.price.parcelas)
    ));
    svg.push_str(&format!(
        "<polyline fill=\"none\" stroke=\"#1f6f54\" stroke-width=\"3\" points=\"{}\"/>\n",
        linha(&c.sac.parcelas)
    ));
    // legenda com os totais reais da demo
    svg.push_str(&format!(
        "<text x=\"{x0:.0}\" y=\"336\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#b3402e\">\
         — Price: parcela {} · juros {}</text>\n",
        fmt_reais(c.price.primeira()),
        fmt_reais(c.price.total_juros)
    ));
    svg.push_str(&format!(
        "<text x=\"{x0:.0}\" y=\"360\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#1f6f54\">\
         — SAC: {} → {} · juros {}</text>\n",
        fmt_reais(c.sac.primeira()),
        fmt_reais(c.sac.ultima()),
        fmt_reais(c.sac.total_juros)
    ));
    svg.push_str(
        "<text x=\"410\" y=\"388\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"12\" fill=\"#6b5a33\">simulação educacional — não é oferta nem recomendação</text>\n",
    );
    svg.push_str("</svg>\n");
    svg
}
