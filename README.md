# ARA 915 — Ciência Aberta

![Demonstração do ARA 915](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 915: estante com selo de acesso aberto">

> **Papers, dados e reprodutibilidade para todos — carimbados na sua máquina.**

O ARA 915 é uma ferramenta **local e privada** (Rust, só a biblioteca padrão, sem crates externas e sem rede) para conferir se um pacote de pesquisa está realmente aberto e reproduzível: checklist de 8 itens, verificação de licença, completude de metadados, hashes SHA-256 dos datasets (implementação própria, FIPS 180-4) e geração de BibTeX. A interface é uma **estante de biblioteca pública**: cada item do checklist é um livro, e os cumpridos ganham o selo de acesso aberto.

> ⚠️ **Honestidade:** o pacote da demo é um **exemplo fictício rotulado**. O checklist aplica regras explícitas de abertura/reprodutibilidade — não é uma certificação oficial nem julga a qualidade científica do trabalho.

## O que ele faz

- **Checklist de reprodutibilidade** (8 itens): licença aberta, dados abertos, código aberto, métodos descritos, pré-registro, ambiente documentado, metadados completos e hashes dos datasets — com percentual de completude e selo (FECHADO / EM CONSTRUÇÃO / QUASE LÁ / ACESSO ABERTO COMPLETO).
- **Verificação de licença**: reconhece licenças abertas de código e dados (MIT, Apache-2.0, GPL, BSD, CC-BY-4.0, CC0, MPL-2.0 etc.).
- **SHA-256 de datasets**: hash de qualquer arquivo local para registrar a integridade dos dados.
- **BibTeX**: gera a entrada `@misc` a partir dos metadados do pacote.
- **Completude do pacote**: título, autores, ano, licença e repositório presentes e válidos.

## Demo determinística

```console
$ ./bin/ara915 demo
ARA 915 — Ciência Aberta (demo determinística, dados de exemplo fictícios)
Pacote: Efeito de exemplo em dados fictícios (2026)
Autores: Maria Silva, João Souza
Licença: CC-BY-4.0 (aberta: sim)
[x] Licença aberta — CC-BY-4.0 é uma licença aberta reconhecida
[x] Dados abertos — datasets publicados para reuso
[x] Código aberto — código de análise publicado
[x] Métodos descritos — protocolo/métodos documentados
[ ] Pré-registro — sem pré-registro
[x] Ambiente documentado — versões/dependências anotadas
[x] Metadados completos — título, autores, ano, licença e repositório presentes
[x] Hashes dos datasets — 1 dataset(s) com SHA-256 válido
Completude: 87.5% — selo: QUASE LÁ
SHA-256 dados-exemplo.csv: 1f2cac57f6a9313a5e74c2dc1bec5390d5d65902643c7bd67cbb7d1810b9f683
BibTeX:
@misc{silva2026efeito,
  title = {Efeito de exemplo em dados fictícios},
  author = {Maria Silva and João Souza},
  year = {2026},
  howpublished = {\url{https://exemplo.invalid/pacote-aberto}},
  note = {Licença: CC-BY-4.0}
}
```

O pacote de exemplo cumpre **7 de 8 itens (87,5% — QUASE LÁ)**; falta o pré-registro, de propósito, para mostrar a lombada baixa na estante.

![Print da estante do ARA 915](assets/print.png)

![Gráfico do checklist gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust/cargo. Sem dependências externas.

```console
./bin/ara915 demo                                  # demo determinística
./bin/ara915 checklist                             # checklist do pacote de exemplo
./bin/ara915 hash exemplo/dados-exemplo.csv        # SHA-256 de um dataset
./bin/ara915 licenca CC-BY-4.0                     # a licença é aberta?
./bin/ara915 bibtex                                # BibTeX do pacote de exemplo
./bin/ara915 grafico assets/grafico.svg            # regenera o gráfico
./bin/ara915 serve                                 # interface web local
./bin/ara915 --help
```

## Interface web

```console
./bin/ara915 serve
# ARA 915 Ciência Aberta em http://127.0.0.1:9150
```

Só escuta em `127.0.0.1:9150`. Na estante você marca os itens do seu pacote, informa a licença e vê os livros subirem com o selo; também calcula o SHA-256 de um texto/dataset colado.

### API JSON

| Rota | Descrição |
|---|---|
| `GET /` | interface (estante) |
| `GET /api/health` | `{"status":"ok","agente":"ara915","porta":9150}` |
| `GET /api/demo` | avaliação do pacote de exemplo fictício |
| `POST /api/avaliar` | JSON `{licenca, dados, codigo, metodos, preregistro, ambiente}` → checklist e completude |
| `POST /api/hash` | corpo em texto → `{"sha256": "...", "bytes": n}` |
| `GET /api/bibtex` | BibTeX do pacote de exemplo |

## Testes

```console
make test    # cargo test — 8 testes
make check   # testes + gráfico byte a byte + demo
```

Os testes cobrem vetores conhecidos do SHA-256, o checklist 7/8 da demo, licenças abertas/fechadas, BibTeX, determinismo da demo e do gráfico, e as rotas web (health, demo, avaliar, hash, 404).

## Privacidade

Tudo roda na sua máquina: sem nuvem, sem CDN, sem telemetria, sem rede externa. Seus arquivos só são lidos localmente para o cálculo do hash.

## Estrutura

```
src/nucleo.rs    checklist, licenças, metadados, BibTeX, demo
src/sha256.rs    SHA-256 (FIPS 180-4) só com stdlib
src/grafico.rs   gera assets/grafico.svg
src/web.rs       servidor 127.0.0.1:9150 + UI estante
src/main.rs      CLI
exemplo/         pacote fictício + dataset de exemplo
tools/           geração de print.png/demo.gif (PIL)
```

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
