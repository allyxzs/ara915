//! Núcleo do ARA 915 — Ciência Aberta.
//! Checklist de reprodutibilidade, verificação de licença, completude de
//! metadados, geração de BibTeX e hashes SHA-256 de datasets.
//! Tudo local e determinístico; nenhum dado sai da máquina.

use crate::sha256::sha256_hex;

#[derive(Debug, Clone)]
pub struct Pacote {
    pub titulo: String,
    pub autores: Vec<String>,
    pub ano: i32,
    pub licenca: String,
    pub repositorio: String,
    pub dados_abertos: bool,
    pub codigo_aberto: bool,
    pub metodos_descritos: bool,
    pub preregistro: bool,
    pub ambiente_documentado: bool,
    /// (nome do arquivo, hash SHA-256 declarado)
    pub datasets: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemChecklist {
    pub nome: &'static str,
    pub ok: bool,
    pub detalhe: String,
}

#[derive(Debug, Clone)]
pub struct Avaliacao {
    pub itens: Vec<ItemChecklist>,
    pub percentual: f64,
    pub selo: &'static str,
    pub licenca_aberta: bool,
    pub metadados_completos: bool,
}

/// Licenças reconhecidas como abertas (código ou dados).
pub fn licenca_aberta(licenca: &str) -> bool {
    let l = licenca.trim().to_ascii_uppercase().replace(' ', "-");
    matches!(
        l.as_str(),
        "MIT" | "APACHE-2.0" | "GPL-3.0" | "GPL-2.0" | "BSD-3-CLAUSE" | "BSD-2-CLAUSE"
            | "CC-BY-4.0" | "CC-BY" | "CC0-1.0" | "CC0" | "CC-BY-SA-4.0" | "MPL-2.0"
            | "LGPL-3.0" | "UNLICENSE" | "ODBL-1.0" | "PDDL-1.0"
    )
}

pub fn metadados_completos(p: &Pacote) -> bool {
    !p.titulo.trim().is_empty()
        && !p.autores.is_empty()
        && p.autores.iter().all(|a| !a.trim().is_empty())
        && (1900..=2100).contains(&p.ano)
        && !p.licenca.trim().is_empty()
        && !p.repositorio.trim().is_empty()
}

fn hash_valido(h: &str) -> bool {
    h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

pub fn avaliar(p: &Pacote) -> Avaliacao {
    let lic_ok = licenca_aberta(&p.licenca);
    let meta_ok = metadados_completos(p);
    let hashes_ok = !p.datasets.is_empty()
        && p.datasets.iter().all(|(_, h)| hash_valido(h));
    let itens = vec![
        ItemChecklist { nome: "Licença aberta", ok: lic_ok,
            detalhe: if lic_ok { format!("{} é uma licença aberta reconhecida", p.licenca) }
                     else { format!("'{}' não está na lista de licenças abertas", p.licenca) } },
        ItemChecklist { nome: "Dados abertos", ok: p.dados_abertos,
            detalhe: if p.dados_abertos { "datasets publicados para reuso".into() } else { "datasets não publicados".into() } },
        ItemChecklist { nome: "Código aberto", ok: p.codigo_aberto,
            detalhe: if p.codigo_aberto { "código de análise publicado".into() } else { "código de análise não publicado".into() } },
        ItemChecklist { nome: "Métodos descritos", ok: p.metodos_descritos,
            detalhe: if p.metodos_descritos { "protocolo/métodos documentados".into() } else { "métodos sem descrição".into() } },
        ItemChecklist { nome: "Pré-registro", ok: p.preregistro,
            detalhe: if p.preregistro { "hipóteses registradas antes da coleta".into() } else { "sem pré-registro".into() } },
        ItemChecklist { nome: "Ambiente documentado", ok: p.ambiente_documentado,
            detalhe: if p.ambiente_documentado { "versões/dependências anotadas".into() } else { "ambiente sem documentação".into() } },
        ItemChecklist { nome: "Metadados completos", ok: meta_ok,
            detalhe: if meta_ok { "título, autores, ano, licença e repositório presentes".into() }
                     else { "faltam campos de metadados".into() } },
        ItemChecklist { nome: "Hashes dos datasets", ok: hashes_ok,
            detalhe: if hashes_ok { format!("{} dataset(s) com SHA-256 válido", p.datasets.len()) }
                     else { "sem datasets ou hash SHA-256 inválido".into() } },
    ];
    let ok = itens.iter().filter(|i| i.ok).count();
    let percentual = ok as f64 * 100.0 / itens.len() as f64;
    let selo = if percentual >= 100.0 {
        "ACESSO ABERTO COMPLETO"
    } else if percentual >= 75.0 {
        "QUASE LÁ"
    } else if percentual >= 50.0 {
        "EM CONSTRUÇÃO"
    } else {
        "FECHADO"
    };
    Avaliacao { itens, percentual, selo, licenca_aberta: lic_ok, metadados_completos: meta_ok }
}

fn escapar_bibtex(s: &str) -> String {
    s.replace('\\', "").replace('{', "(").replace('}', ")").replace('&', "\\&")
}

fn chave_bibtex(p: &Pacote) -> String {
    let sobrenome = p.autores.first()
        .and_then(|a| a.split_whitespace().last())
        .unwrap_or("autor")
        .to_lowercase()
        .chars().filter(|c| c.is_ascii_alphabetic()).collect::<String>();
    let palavra = p.titulo.split_whitespace().next().unwrap_or("trabalho")
        .to_lowercase().chars().filter(|c| c.is_ascii_alphabetic()).collect::<String>();
    format!("{sobrenome}{}{palavra}", p.ano)
}

pub fn bibtex(p: &Pacote) -> String {
    let autores = p.autores.iter().map(|a| escapar_bibtex(a)).collect::<Vec<_>>().join(" and ");
    format!(
        "@misc{{{},\n  title = {{{}}},\n  author = {{{}}},\n  year = {{{}}},\n  howpublished = {{\\url{{{}}}}},\n  note = {{Licença: {}}}\n}}\n",
        chave_bibtex(p),
        escapar_bibtex(&p.titulo),
        autores,
        p.ano,
        escapar_bibtex(&p.repositorio),
        escapar_bibtex(&p.licenca),
    )
}

/// Dataset de exemplo (fictício, rotulado) usado pela demo determinística.
pub const DADOS_EXEMPLO: &str = "id,grupo,valor\n1,controle,10\n2,controle,12\n3,tratamento,15\n4,tratamento,17\n";

pub fn pacote_demo() -> Pacote {
    Pacote {
        titulo: "Efeito de exemplo em dados fictícios".into(),
        autores: vec!["Maria Silva".into(), "João Souza".into()],
        ano: 2026,
        licenca: "CC-BY-4.0".into(),
        repositorio: "https://exemplo.invalid/pacote-aberto".into(),
        dados_abertos: true,
        codigo_aberto: true,
        metodos_descritos: true,
        preregistro: false,
        ambiente_documentado: true,
        datasets: vec![("dados-exemplo.csv".into(), sha256_hex(DADOS_EXEMPLO.as_bytes()))],
    }
}

pub fn demo_texto() -> String {
    let p = pacote_demo();
    let a = avaliar(&p);
    let mut s = String::new();
    s.push_str("ARA 915 — Ciência Aberta (demo determinística, dados de exemplo fictícios)\n");
    s.push_str(&format!("Pacote: {} ({})\n", p.titulo, p.ano));
    s.push_str(&format!("Autores: {}\n", p.autores.join(", ")));
    s.push_str(&format!("Licença: {} (aberta: {})\n", p.licenca, if a.licenca_aberta { "sim" } else { "não" }));
    for item in &a.itens {
        s.push_str(&format!("[{}] {} — {}\n", if item.ok { "x" } else { " " }, item.nome, item.detalhe));
    }
    s.push_str(&format!("Completude: {:.1}% — selo: {}\n", a.percentual, a.selo));
    for (nome, hash) in &p.datasets {
        s.push_str(&format!("SHA-256 {nome}: {hash}\n"));
    }
    s.push_str("BibTeX:\n");
    s.push_str(&bibtex(&p));
    s
}

pub fn escapar_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub fn avaliacao_json(p: &Pacote) -> String {
    let a = avaliar(p);
    let itens: Vec<String> = a.itens.iter()
        .map(|i| format!("{{\"nome\":\"{}\",\"ok\":{},\"detalhe\":\"{}\"}}",
            escapar_json(i.nome), i.ok, escapar_json(&i.detalhe)))
        .collect();
    format!(
        "{{\"titulo\":\"{}\",\"percentual\":{:.1},\"selo\":\"{}\",\"licenca_aberta\":{},\"metadados_completos\":{},\"itens\":[{}]}}",
        escapar_json(&p.titulo), a.percentual, a.selo, a.licenca_aberta, a.metadados_completos,
        itens.join(",")
    )
}
