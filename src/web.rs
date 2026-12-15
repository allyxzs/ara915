//! Servidor local 127.0.0.1:9150 — estante de biblioteca pública.
//! UI-objeto: prateleiras de madeira com lombadas e selos de acesso aberto.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::nucleo::{avaliacao_json, escapar_json, pacote_demo, Pacote};
use crate::sha256::sha256_hex;

pub const PORTA: u16 = 9150;

pub fn pagina() -> String {
    r#"<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 915 · Ciência Aberta</title><style>
body{margin:0;background:#2e1f12;font-family:Georgia,'Times New Roman',serif;color:#f3e9d2}
.estante{max-width:900px;margin:24px auto;background:linear-gradient(#5a3a1e,#4a2f1b);border:10px solid #3a2413;border-radius:8px;padding:22px 30px 30px;box-shadow:0 18px 50px #000a}
h1{margin:0;text-align:center;font-size:34px;letter-spacing:1px}
.sub{text-align:center;color:#d9bc85;margin:6px 0 18px}
.prateleira{display:flex;align-items:flex-end;gap:10px;border-bottom:16px solid #6b4423;padding:0 12px;min-height:210px}
.livro{flex:1;border-radius:5px 5px 0 0;border:2px solid #2e1f12;position:relative;transition:height .5s;text-align:center}
.livro .faixa{height:12px;background:#e8d5a8;margin-top:14px}
.livro .selo{width:34px;height:34px;margin:14px auto;border:3px solid #fff3d6;border-radius:50%;line-height:34px;font-size:18px;color:#fff3d6}
.livro .nome{writing-mode:vertical-rl;margin:8px auto;font-size:14px;letter-spacing:1px}
.rotulos{display:flex;gap:10px;padding:8px 12px 0}.rotulos div{flex:1;text-align:center;font-size:12.5px;color:#e8d5a8}
.placa{margin:20px auto 0;background:#f3e9d2;color:#4a2f1b;border-radius:6px;padding:16px 20px;max-width:760px}
.placa h2{margin:0 0 8px;font-size:20px}
label{display:block;margin:6px 0;font-size:15px}
input[type=text]{width:220px;padding:5px;font-family:inherit}
button{background:#8c3b2e;color:#fff3d6;border:0;border-radius:20px;padding:9px 22px;font-family:inherit;font-size:16px;cursor:pointer}
#resultado{font-weight:bold;margin-top:10px}
textarea{width:100%;height:56px;font-family:monospace}
.aviso{font-size:13px;color:#7a5a35}
</style></head><body><div class="estante">
<h1>📚 Ciência Aberta</h1>
<p class="sub">estante da biblioteca pública · ARA 915 · local e privado, nada sai da máquina</p>
<div class="prateleira" id="prateleira"></div>
<div class="rotulos" id="rotulos"></div>
<div class="placa"><h2>Carimbe o seu pacote</h2>
<label>Licença: <input type="text" id="licenca" value="CC-BY-4.0"></label>
<label><input type="checkbox" id="dados" checked> dados abertos</label>
<label><input type="checkbox" id="codigo" checked> código aberto</label>
<label><input type="checkbox" id="metodos" checked> métodos descritos</label>
<label><input type="checkbox" id="preregistro"> pré-registro</label>
<label><input type="checkbox" id="ambiente" checked> ambiente documentado</label>
<button onclick="avaliar()">Avaliar completude</button>
<p id="resultado"></p>
<h2>Hash SHA-256 de um texto/dataset</h2>
<textarea id="texto">id,grupo,valor
1,controle,10</textarea>
<button onclick="hash()">Calcular SHA-256</button>
<p id="hashout" style="font-family:monospace;word-break:break-all"></p>
<p class="aviso">O pacote inicial é um exemplo fictício rotulado. O checklist aplica regras explícitas de abertura/reprodutibilidade — não é uma certificação oficial.</p>
</div></div>
<script>
const cores=['#8c3b2e','#2e6b6b','#c98a2d','#4a5d8c','#6b8c3b','#7a4a7e','#a85a2d','#3b6b8c'];
function desenhar(itens){
  const p=document.getElementById('prateleira'),r=document.getElementById('rotulos');
  p.innerHTML='';r.innerHTML='';
  itens.forEach((it,i)=>{
    const d=document.createElement('div');d.className='livro';
    d.style.background=cores[i];d.style.height=(it.ok?205:110)+'px';
    d.innerHTML='<div class="faixa"></div><div class="selo">'+(it.ok?'✓':'?')+'</div><div class="nome">'+it.nome+'</div>';
    p.appendChild(d);
    const l=document.createElement('div');l.textContent=it.nome;r.appendChild(l);
  });
}
async function avaliar(){
  const corpo={licenca:document.getElementById('licenca').value,
    dados:document.getElementById('dados').checked,codigo:document.getElementById('codigo').checked,
    metodos:document.getElementById('metodos').checked,preregistro:document.getElementById('preregistro').checked,
    ambiente:document.getElementById('ambiente').checked};
  const r=await fetch('/api/avaliar',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(corpo)});
  const j=await r.json();desenhar(j.itens);
  document.getElementById('resultado').textContent='Completude: '+j.percentual.toFixed(1)+'% — selo: '+j.selo;
}
async function hash(){
  const r=await fetch('/api/hash',{method:'POST',body:document.getElementById('texto').value});
  const j=await r.json();
  document.getElementById('hashout').textContent='SHA-256: '+j.sha256;
}
fetch('/api/demo').then(r=>r.json()).then(j=>{desenhar(j.itens);
  document.getElementById('resultado').textContent='Exemplo fictício: '+j.percentual.toFixed(1)+'% — '+j.selo;});
</script></body></html>"#.to_string()
}

fn bool_json(corpo: &str, chave: &str) -> bool {
    let padrao = format!("\"{chave}\":true");
    let padrao2 = format!("\"{chave}\": true");
    corpo.contains(&padrao) || corpo.contains(&padrao2)
}

fn texto_json(corpo: &str, chave: &str) -> String {
    let marca = format!("\"{chave}\"");
    if let Some(pos) = corpo.find(&marca) {
        let resto = &corpo[pos + marca.len()..];
        if let Some(ini) = resto.find('"') {
            let resto2 = &resto[ini + 1..];
            if let Some(fim) = resto2.find('"') {
                return resto2[..fim].to_string();
            }
        }
    }
    String::new()
}

/// Roteador testável: (status, content-type, corpo).
pub fn responder(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (200, "application/json",
            format!("{{\"status\":\"ok\",\"agente\":\"ara915\",\"porta\":{PORTA}}}")),
        ("GET", "/api/demo") => (200, "application/json", avaliacao_json(&pacote_demo())),
        ("POST", "/api/avaliar") => {
            let mut p: Pacote = pacote_demo();
            let lic = texto_json(corpo, "licenca");
            if !lic.is_empty() { p.licenca = lic; }
            p.dados_abertos = bool_json(corpo, "dados");
            p.codigo_aberto = bool_json(corpo, "codigo");
            p.metodos_descritos = bool_json(corpo, "metodos");
            p.preregistro = bool_json(corpo, "preregistro");
            p.ambiente_documentado = bool_json(corpo, "ambiente");
            (200, "application/json", avaliacao_json(&p))
        }
        ("POST", "/api/hash") => (200, "application/json",
            format!("{{\"sha256\":\"{}\",\"bytes\":{}}}", sha256_hex(corpo.as_bytes()), corpo.len())),
        ("GET", "/api/bibtex") => (200, "text/plain; charset=utf-8", crate::nucleo::bibtex(&pacote_demo())),
        _ => (404, "application/json",
            format!("{{\"erro\":\"rota não encontrada: {}\"}}", escapar_json(caminho))),
    }
}

pub fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 915 Ciência Aberta em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    for fluxo in listener.incoming() {
        let mut fluxo = match fluxo { Ok(f) => f, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let n = fluxo.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut partes = req.splitn(2, "\r\n\r\n");
        let cabecalho = partes.next().unwrap_or("");
        let corpo = partes.next().unwrap_or("").to_string();
        let mut linha = cabecalho.split_whitespace();
        let metodo = linha.next().unwrap_or("GET");
        let caminho = linha.next().unwrap_or("/");
        let (status, tipo, resposta) = responder(metodo, caminho, &corpo);
        let texto_status = if status == 200 { "OK" } else { "Not Found" };
        let _ = write!(fluxo,
            "HTTP/1.1 {status} {texto_status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resposta}",
            resposta.len());
    }
    Ok(())
}
