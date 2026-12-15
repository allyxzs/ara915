//! grafico.svg gerado pelo próprio código: prateleiras do checklist.

use crate::nucleo::{avaliar, pacote_demo};

pub fn grafico_svg() -> String {
    let p = pacote_demo();
    let a = avaliar(&p);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#f3e9d2\"/>\n");
    s.push_str("<text x=\"410\" y=\"42\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"26\" fill=\"#4a2f1b\">ARA 915 · Ciência Aberta — checklist de reprodutibilidade</text>\n");
    s.push_str(&format!("<text x=\"410\" y=\"70\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#7a5a35\">pacote de exemplo fictício · completude {:.1}% · {}</text>\n", a.percentual, a.selo));
    // 8 lombadas de livro, uma por item; altura cheia = ok, meia = faltando
    let cores = ["#8c3b2e", "#2e6b6b", "#c98a2d", "#4a5d8c", "#6b8c3b", "#7a4a7e", "#a85a2d", "#3b6b8c"];
    for (i, item) in a.itens.iter().enumerate() {
        let x = 70 + i * 86;
        let altura = if item.ok { 240 } else { 120 };
        let y = 380 - altura;
        s.push_str(&format!("<rect x=\"{x}\" y=\"{y}\" width=\"62\" height=\"{altura}\" rx=\"5\" fill=\"{}\" stroke=\"#4a2f1b\" stroke-width=\"2\"/>\n", cores[i]));
        s.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"62\" height=\"10\" fill=\"#e8d5a8\"/>\n", x, y + 14));
        if item.ok {
            s.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"15\" fill=\"none\" stroke=\"#fff3d6\" stroke-width=\"3\"/>\n", x + 31, y + 52));
            s.push_str(&format!("<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"15\" fill=\"#fff3d6\">✓</text>\n", x + 31, y + 58));
        } else {
            s.push_str(&format!("<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"17\" fill=\"#fff3d6\">?</text>\n", x + 31, y + 58));
        }
        // rótulo quebrado em duas linhas
        let palavras: Vec<&str> = item.nome.split_whitespace().collect();
        let meio = (palavras.len() + 1) / 2;
        s.push_str(&format!("<text x=\"{}\" y=\"404\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"12.5\" fill=\"#4a2f1b\">{}</text>\n", x + 31, palavras[..meio].join(" ")));
        if meio < palavras.len() {
            s.push_str(&format!("<text x=\"{}\" y=\"420\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"12.5\" fill=\"#4a2f1b\">{}</text>\n", x + 31, palavras[meio..].join(" ")));
        }
    }
    s.push_str("<rect x=\"50\" y=\"380\" width=\"720\" height=\"14\" fill=\"#6b4423\"/>\n");
    s.push_str("<rect x=\"50\" y=\"394\" width=\"720\" height=\"6\" fill=\"#4a2f1b\"/>\n");
    s.push_str("<text x=\"410\" y=\"446\" text-anchor=\"middle\" font-size=\"12\" fill=\"#7a5a35\">lombada alta com selo = item cumprido · lombada baixa = faltando · dados de exemplo</text>\n");
    s.push_str("</svg>\n");
    s
}
