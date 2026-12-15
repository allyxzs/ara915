use ara915::grafico::grafico_svg;
use ara915::nucleo::{avaliar, bibtex, demo_texto, licenca_aberta, pacote_demo, DADOS_EXEMPLO};
use ara915::sha256::sha256_hex;
use ara915::web::responder;

#[test]
fn sha256_vetores_conhecidos() {
    assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(sha256_hex(&vec![b'a'; 1_000_000]).len(), 64);
}

#[test]
fn checklist_demo_sete_de_oito() {
    let a = avaliar(&pacote_demo());
    assert_eq!(a.itens.len(), 8);
    assert_eq!(a.itens.iter().filter(|i| i.ok).count(), 7);
    assert!((a.percentual - 87.5).abs() < 1e-9);
    assert_eq!(a.selo, "QUASE LÁ");
    assert!(!a.itens[4].ok); // pré-registro faltando de propósito
}

#[test]
fn licencas_abertas_e_fechadas() {
    assert!(licenca_aberta("MIT"));
    assert!(licenca_aberta("CC-BY-4.0"));
    assert!(licenca_aberta("cc0"));
    assert!(!licenca_aberta("Todos os direitos reservados"));
    assert!(!licenca_aberta(""));
}

#[test]
fn bibtex_com_chave_e_campos() {
    let b = bibtex(&pacote_demo());
    assert!(b.contains("@misc{silva2026efeito"));
    assert!(b.contains("Maria Silva and João Souza"));
    assert!(b.contains("year = {2026}"));
}

#[test]
fn demo_deterministica_e_rotulada() {
    let d1 = demo_texto();
    assert_eq!(d1, demo_texto());
    assert!(d1.contains("fictícios"));
    assert!(d1.contains("87.5%"));
    assert!(d1.contains(&sha256_hex(DADOS_EXEMPLO.as_bytes())));
}

#[test]
fn grafico_deterministico_com_itens() {
    let g = grafico_svg();
    assert_eq!(g, grafico_svg());
    assert!(g.contains("Ciência Aberta"));
    assert!(g.contains("Pré-registro"));
    assert!(g.starts_with("<svg"));
}

#[test]
fn web_health_demo_e_404() {
    let (s, _, corpo) = responder("GET", "/api/health", "");
    assert_eq!(s, 200);
    assert!(corpo.contains("\"porta\":9150"));
    let (s, _, corpo) = responder("GET", "/api/demo", "");
    assert_eq!(s, 200);
    assert!(corpo.contains("87.5"));
    let (s, _, _) = responder("GET", "/nada", "");
    assert_eq!(s, 404);
    let (s, tipo, corpo) = responder("GET", "/", "");
    assert_eq!(s, 200);
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("estante"));
}

#[test]
fn web_avaliar_e_hash() {
    let corpo = r#"{"licenca":"MIT","dados":true,"codigo":true,"metodos":true,"preregistro":true,"ambiente":true}"#;
    let (s, _, resp) = responder("POST", "/api/avaliar", corpo);
    assert_eq!(s, 200);
    assert!(resp.contains("100.0"));
    assert!(resp.contains("ACESSO ABERTO COMPLETO"));
    let (s, _, resp) = responder("POST", "/api/hash", "abc");
    assert_eq!(s, 200);
    assert!(resp.contains("ba7816bf"));
}
