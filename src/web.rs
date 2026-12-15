//! UI-objeto do ARA 568: uma calculadora de juros de mesa (visor LCD,
//! teclas grandes) ao lado de um carnê de parcelas com canhotos picotados
//! e furos de espiral, sobre o feltro verde da escrivaninha. Servidor
//! HTTP mínimo só com stdlib, apenas em 127.0.0.1:5680.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{analise_json, entrada_do_json};

pub const PORTA_PADRAO: u16 = 5680;

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 568 — Crédito &amp; Empréstimos · calculadora e carnê</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;
background:radial-gradient(ellipse at 50% 18%,#3d5a46,#24352b 80%);color:#24352b;
min-height:100vh;padding:24px 14px 40px}
h1{color:#f7f0dc;text-align:center;margin:0;font-size:30px;letter-spacing:1px}
.sub{color:#cfdcbb;text-align:center;margin:6px 0 18px;font-style:italic}
.ressalva{max-width:980px;margin:0 auto 18px;background:#f7f0dc;border:3px double #b3402e;
color:#7a2a1e;text-align:center;padding:9px 16px;font-size:14px;border-radius:4px}
.mesa{max-width:980px;margin:0 auto;display:flex;gap:22px;flex-wrap:wrap;align-items:flex-start}
/* ---- a calculadora de mesa ---- */
.calculadora{width:330px;background:linear-gradient(#31463a,#22332a);border:3px solid #16241c;
border-radius:18px 18px 26px 26px;padding:18px 18px 22px;box-shadow:0 16px 36px rgba(0,0,0,.55)}
.marca{color:#cfdcbb;letter-spacing:3px;font-size:12px;text-align:center;margin-bottom:10px}
.lcd{background:#cfe3b8;border:3px inset #8aa873;border-radius:6px;padding:10px 12px;
font-family:'Courier New',monospace;color:#24352b;box-shadow:inset 0 2px 8px rgba(0,0,0,.25)}
.lcd .rotulo{font-size:11px;letter-spacing:2px;color:#4c663c}
.lcd .valor{font-size:27px;font-weight:bold;text-align:right;line-height:1.15}
.lcd .detalhe{font-size:13px;text-align:right;color:#3d5730}
.campos{margin-top:14px;display:grid;grid-template-columns:1fr 1fr;gap:9px}
.campos label{color:#cfdcbb;font-size:12px;letter-spacing:1px;display:block}
.campos input{width:100%;font:16px 'Courier New',monospace;padding:8px;border-radius:6px;
border:2px solid #16241c;background:#f7f0dc;color:#24352b;margin-top:3px}
.teclas{display:grid;grid-template-columns:1fr 1fr 1fr;gap:9px;margin-top:14px}
.tecla{font:inherit;font-size:16px;font-weight:bold;padding:13px 4px;cursor:pointer;
border-radius:9px;border:2px solid #16241c;background:#e8dfc8;color:#24352b;
box-shadow:0 4px 0 #16241c}
.tecla:active{transform:translateY(3px);box-shadow:0 1px 0 #16241c}
.tecla.ativa{background:#1f6f54;color:#f7f0dc}
.tecla.calcular{grid-column:span 2;background:#d98a2b;color:#fff7e8;font-size:18px;letter-spacing:1px}
.tecla.limpar{background:#b3402e;color:#fff0ea}
/* ---- o carnê de parcelas ---- */
.carne{flex:1;min-width:340px;background:#fffaf0;border:2px solid #c9b586;border-radius:4px;
box-shadow:6px 8px 0 rgba(0,0,0,.35);position:relative;padding:16px 20px 14px 46px}
.carne:before{content:"";position:absolute;left:14px;top:12px;bottom:12px;width:16px;
background-image:radial-gradient(circle at 8px 8px,#3d5a46 5px,#d8c69c 6px,transparent 7px);
background-size:16px 34px;background-repeat:repeat-y}
.carne h2{margin:0 0 2px;font-variant:small-caps;letter-spacing:2px;font-size:20px}
.carne .cabecalho{font-size:13px;color:#6b5a33;border-bottom:2px solid #24352b;padding-bottom:8px}
.canhoto{display:flex;align-items:center;gap:12px;padding:7px 2px;
border-bottom:2px dashed #c9b586;font-size:14px}
.canhoto .num{font-family:'Courier New',monospace;font-weight:bold;background:#24352b;
color:#f7f0dc;border-radius:4px;padding:3px 8px;white-space:nowrap}
.canhoto .meio{flex:1;color:#5d4c2a;font-size:13px}
.canhoto .preco{font-family:'Courier New',monospace;font-size:17px;font-weight:bold;white-space:nowrap}
.canhoto .saldo{font-family:'Courier New',monospace;font-size:12px;color:#6b5a33;
width:118px;text-align:right;white-space:nowrap}
.totais{display:flex;justify-content:space-between;gap:12px;flex-wrap:wrap;
padding-top:10px;font-size:15px}
.carimbo{display:inline-block;border:3px solid #b3402e;color:#b3402e;font-weight:bold;
padding:3px 12px;transform:rotate(-3deg);border-radius:4px;letter-spacing:2px;font-size:13px}
/* ---- livro de dívidas ---- */
.livro{max-width:980px;margin:22px auto 0;background:#f7f0dc;border:2px solid #c9b586;
border-radius:4px;box-shadow:6px 8px 0 rgba(0,0,0,.35);padding:18px 24px}
.livro h2{margin:0 0 8px;font-variant:small-caps;letter-spacing:2px;font-size:20px}
.regua{background:#e8dfc8;border:1px solid #c9b586;height:22px;border-radius:4px;overflow:hidden}
.regua i{display:block;height:100%;background:repeating-linear-gradient(90deg,#b3402e 0 14px,#a03828 14px 28px)}
table{width:100%;border-collapse:collapse;font-size:15px;margin-top:10px}
td,th{padding:7px 8px;border-bottom:1px dashed #c9b586;text-align:left}
td.n,th.n{text-align:right;font-family:'Courier New',monospace}
.ordem{display:inline-block;background:#1f6f54;color:#f7f0dc;border-radius:50%;
width:24px;height:24px;line-height:24px;text-align:center;font-weight:bold}
.rodape{text-align:center;color:#b9cba4;margin-top:20px;font-size:13px;font-style:italic}
.erro{color:#b3402e;font-weight:bold}
</style></head><body>
<h1>ARA 568 — Crédito &amp; Empréstimos</h1>
<p class="sub">a calculadora de juros e o carnê de parcelas · simulações, taxas e saúde das dívidas · 100% local</p>
<div class="ressalva"><b>Simulação educacional e hipotética — não é oferta de crédito,
não é recomendação</b> e não substitui a leitura do contrato nem orientação profissional.
Seguros, impostos e encargos reais não entram nesta conta.</div>
<div class="mesa">
  <div class="calculadora">
    <div class="marca">ARA·568 · CALCULADORA DE JUROS</div>
    <div class="lcd">
      <div class="rotulo" id="lcd-rotulo">PARCELA PRICE (HIPOTÉTICA)</div>
      <div class="valor" id="lcd-valor">—</div>
      <div class="detalhe" id="lcd-detalhe">carregando a demo…</div>
    </div>
    <div class="campos">
      <label>VALOR (R$)<input id="principal" type="number" min="1" step="100"></label>
      <label>TAXA (%/MÊS)<input id="taxa" type="number" min="0" max="30" step="0.01"></label>
      <label>MESES<input id="meses" type="number" min="1" max="420" step="1"></label>
      <label>RENDA (R$/MÊS)<input id="renda" type="number" min="1" step="100"></label>
    </div>
    <div class="teclas">
      <button class="tecla ativa" id="bt-price">PRICE</button>
      <button class="tecla" id="bt-sac">SAC</button>
      <button class="tecla limpar" id="bt-demo" title="voltar à demo">C</button>
      <button class="tecla calcular" id="bt-calcular">= CALCULAR</button>
      <button class="tecla" id="bt-todas" title="mostrar todas as parcelas" style="font-size:13px">todas</button>
    </div>
  </div>
  <div class="carne">
    <h2>Carnê de parcelas</h2>
    <div class="cabecalho" id="carne-cabecalho">simulação hipotética · destaque na linha do picote</div>
    <div id="canhotos"></div>
    <div class="totais" id="totais"></div>
    <p style="text-align:right;margin:10px 0 2px"><span class="carimbo">NÃO É OFERTA</span></p>
  </div>
</div>
<div class="livro" id="livro"></div>
<p class="rodape">nenhuma instituição consultada, nenhuma taxa “de mercado” fingida:
os números são os que você digita, e ficam nesta máquina</p>
<script>
let dados=null, sistema="price", mostrarTodas=false;
const $=id=>document.getElementById(id);
const reais=v=>"R$ "+v.toFixed(2).replace(".",",").replace(/\B(?=(\d{3})+(?!\d))/g,".");
const pct=(v,c=1)=>v.toFixed(c).replace(".",",")+"%";
const esc=s=>s.replace(/&/g,"&amp;").replace(/</g,"&lt;");
async function carregar(){
  dados=await (await fetch("/api/demo")).json();
  $("principal").value=dados.entrada.principal;
  $("taxa").value=dados.entrada.taxa_mensal_pct;
  $("meses").value=dados.entrada.meses;
  $("renda").value=dados.entrada.renda_mensal;
  desenhar();
}
function desenhar(){
  const c=dados.comparacao, sim=c[sistema];
  $("bt-price").classList.toggle("ativa",sistema==="price");
  $("bt-sac").classList.toggle("ativa",sistema==="sac");
  $("lcd-rotulo").textContent="PARCELA "+sim.sistema.toUpperCase()+" (HIPOTÉTICA)"+
    (sistema==="sac"?" · 1ª DE "+sim.meses:" · FIXA");
  $("lcd-valor").textContent=reais(sim.primeira_parcela);
  $("lcd-detalhe").textContent="taxa "+pct(sim.taxa_mensal_pct,2)+"/mês = "+
    pct(sim.taxa_anual_pct)+" ao ano · juros totais "+reais(sim.total_juros);
  $("carne-cabecalho").textContent="simulação hipotética "+sim.sistema+" de "+
    reais(sim.principal)+" em "+sim.meses+" meses · destaque na linha do picote";
  const lista=mostrarTodas?sim.parcelas:sim.parcelas.slice(0,8);
  $("canhotos").innerHTML=lista.map(p=>
    `<div class="canhoto"><span class="num">${String(p.numero).padStart(2,"0")}/${sim.meses}</span>
     <span class="meio">juros ${reais(p.juros)} · amortização ${reais(p.amortizacao)}</span>
     <span class="preco">${reais(p.pagamento)}</span>
     <span class="saldo">saldo ${reais(p.saldo_apos)}</span></div>`).join("")+
    (!mostrarTodas&&sim.parcelas.length>8?
     `<div class="canhoto"><span class="meio">… e mais ${sim.parcelas.length-8} canhotos
      (tecla “todas” mostra o carnê inteiro)</span></div>`:"");
  $("totais").innerHTML=
    `<span>total pago <b>${reais(sim.total_pago)}</b></span>
     <span>juros <b>${reais(sim.total_juros)}</b></span>
     <span>Price − SAC em juros: <b>${reais(c.diferenca_juros_price_menos_sac)}</b></span>`;
  const s=dados.saude;
  $("livro").innerHTML=`<h2>Livro de dívidas — saúde do bolso</h2>
   <p>parcelas somam <b>${reais(s.total_parcelas)}/mês</b> sobre renda de
   <b>${reais(s.renda_mensal)}</b> = <b>${pct(s.comprometimento_pct)}</b> comprometidos ·
   faixa educacional: <b>${esc(s.faixa)}</b> · saldo total ${reais(s.total_saldo)} ·
   juros de um mês ${reais(s.juros_do_mes_total)}</p>
   <div class="regua"><i style="width:${Math.min(100,s.comprometimento_pct)}%"></i></div>
   <p style="margin:12px 0 0">Ordem de quitação por taxa (maior primeiro — o método
   “avalanche”; é uma ordem de leitura, não uma recomendação):</p>
   <table><tr><th>#</th><th>dívida</th><th class="n">saldo</th><th class="n">taxa/mês</th>
   <th class="n">parcela</th><th class="n">juros/mês</th><th class="n">quita em</th></tr>
   ${s.ordem_quitacao_por_taxa.map((d,i)=>
     `<tr><td><span class="ordem">${i+1}</span></td><td>${esc(d.nome)}</td>
      <td class="n">${reais(d.saldo)}</td><td class="n">${pct(d.taxa_mensal_pct,2)}</td>
      <td class="n">${reais(d.parcela_mensal)}</td><td class="n">${reais(d.juros_do_mes)}</td>
      <td class="n">${d.meses_para_quitar===null?"não cai ⚠":d.meses_para_quitar+" meses"}</td></tr>`
     ).join("")}</table>`;
}
async function calcular(){
  const corpo={renda_mensal:Number($("renda").value),
    simulacao:{principal:Number($("principal").value),
      taxa_mensal_pct:Number($("taxa").value),meses:Number($("meses").value)},
    dividas:dados.saude.ordem_quitacao_por_taxa.map(d=>({nome:d.nome,saldo:d.saldo,
      taxa_mensal_pct:d.taxa_mensal_pct,parcela_mensal:d.parcela_mensal}))};
  const r=await fetch("/api/simular",{method:"POST",
    headers:{"Content-Type":"application/json"},body:JSON.stringify(corpo)});
  const j=await r.json();
  if(!r.ok){$("lcd-detalhe").innerHTML='<span class="erro">'+esc(j.erro||"erro")+"</span>";return;}
  dados.comparacao=j.comparacao; dados.saude=j.saude; desenhar();
}
$("bt-price").onclick=()=>{sistema="price";desenhar();};
$("bt-sac").onclick=()=>{sistema="sac";desenhar();};
$("bt-calcular").onclick=calcular;
$("bt-demo").onclick=carregar;
$("bt-todas").onclick=()=>{mostrarTodas=!mostrarTodas;desenhar();};
carregar();
</script></body></html>
"#;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 {
        "200 OK"
    } else if codigo == 404 {
        "404 Not Found"
    } else {
        "400 Bad Request"
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara568\",\"porta\":5680}",
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/simular") => {
            let resultado = json::analisar(corpo)
                .and_then(|v| entrada_do_json(&v))
                .and_then(|e| analise_json(&e));
            match resultado {
                Ok(j) => responder(&mut stream, 200, "application/json; charset=utf-8", &j),
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 568 Crédito & Empréstimos em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    println!("simulação educacional — não é oferta nem recomendação");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
