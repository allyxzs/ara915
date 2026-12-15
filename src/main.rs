use std::process::ExitCode;

use ara915::grafico::grafico_svg;
use ara915::nucleo::{avaliar, bibtex, demo_texto, licenca_aberta, pacote_demo};
use ara915::sha256::sha256_hex;
use ara915::web::servir;

const AJUDA: &str = "\
ARA 915 — Ciência Aberta (local e privado, só stdlib do Rust)
Uso: ara915 <comando>
  demo                 demo determinística com pacote de exemplo fictício
  grafico [arquivo]    gera o grafico.svg (padrão: assets/grafico.svg)
  serve                interface web em http://127.0.0.1:9150
  hash <arquivo>       SHA-256 de um arquivo (dataset)
  licenca <nome>       diz se a licença é aberta reconhecida (ex.: MIT, CC-BY-4.0)
  bibtex               BibTeX do pacote de exemplo
  checklist            checklist de reprodutibilidade do pacote de exemplo
  --version | --help
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match cmd {
        "demo" => { print!("{}", demo_texto()); ExitCode::SUCCESS }
        "grafico" => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_svg()) {
                Ok(()) => { println!("gráfico escrito em {destino}"); ExitCode::SUCCESS }
                Err(e) => { eprintln!("erro ao escrever {destino}: {e}"); ExitCode::FAILURE }
            }
        }
        "serve" => match servir() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("erro no servidor: {e}"); ExitCode::FAILURE }
        },
        "hash" => match args.get(1) {
            Some(caminho) => match std::fs::read(caminho) {
                Ok(bytes) => { println!("{}  {}", sha256_hex(&bytes), caminho); ExitCode::SUCCESS }
                Err(e) => { eprintln!("não li {caminho}: {e}"); ExitCode::FAILURE }
            },
            None => { eprintln!("uso: ara915 hash <arquivo>"); ExitCode::FAILURE }
        },
        "licenca" => match args.get(1) {
            Some(nome) => {
                println!("{}: {}", nome, if licenca_aberta(nome) { "licença aberta reconhecida" } else { "não reconhecida como aberta" });
                ExitCode::SUCCESS
            }
            None => { eprintln!("uso: ara915 licenca <nome>"); ExitCode::FAILURE }
        },
        "bibtex" => { print!("{}", bibtex(&pacote_demo())); ExitCode::SUCCESS }
        "checklist" => {
            let a = avaliar(&pacote_demo());
            for i in &a.itens {
                println!("[{}] {} — {}", if i.ok { "x" } else { " " }, i.nome, i.detalhe);
            }
            println!("Completude: {:.1}% — {}", a.percentual, a.selo);
            ExitCode::SUCCESS
        }
        "--version" | "-V" => { println!("ara915 1.0.0"); ExitCode::SUCCESS }
        "--help" | "-h" | "ajuda" => { print!("{AJUDA}"); ExitCode::SUCCESS }
        outro => { eprintln!("comando desconhecido: {outro}\n{AJUDA}"); ExitCode::FAILURE }
    }
}
