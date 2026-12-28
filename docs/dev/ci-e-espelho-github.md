# CI e espelho no GitHub

Contrato permanente de como a CI da traca se divide entre as duas forjas.
Nasce do ticket #12 (onda 1 da CI externa).

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/traca`): tickets, PRs,
ciclo cccp e merges nascem e fecham lá. O GitHub
(`github.com/lumenpink/traca`) é espelho público (vitrine) e runner
externo de checks, alimentado por push mirror da Gambi
(`sync_on_commit`). Issues e PRs vivem na Gambi. O verde do run do
espelho no GitHub, lido no head exato, é o canal oficial de prova de CI
pros merges.

## Workflows

- `.forgejo/workflows/ci.yml` — workflow canônico da Gambi, intocado
  neste ciclo. Roda o job de checks da crate (`cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`,
  `cargo test --all-targets`) e a auditoria GOST condicional.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions.
  Contém **somente** os checks da crate, na imagem hermética
  `ghcr.io/lumenpink/gost-ci-rust:latest` (pull anônimo, nenhum passo de
  instalação — CI hermética: o que faltar é da imagem, nunca do
  workflow). Nenhum segredo, nenhum job de publicação ou deploy.
  Diferenças admitidas em relação ao canônico:
  - a imagem vem do GHCR (`ghcr.io/lumenpink/gost-ci-*`), não do
    registro da Gambi;
  - o job tem a guarda `if: github.server_url == 'https://github.com'`:
    se a Forgejo ler este arquivo pelo fallback, o job é pulado sem
    custo, e a CI da Gambi não duplica;
  - logo após o checkout, um passo registra o workspace como
    `safe.directory` do git (`git config --global --add safe.directory
    "$GITHUB_WORKSPACE"`): em job de contêiner no GitHub Actions, o
    registro que o `actions/checkout` faz vale só pra HOME temporária
    dele, e sem este passo os comandos git do contêiner recusam o
    workspace por *dubious ownership*;
  - a auditoria `cccp check --strict` roda como passo informativo
    (`|| true`), como no espelho do kvant: a main carrega duas
    não-conformidades pré-existentes desde o Dia Zero (KOLLONTAI-018,
    hooks sob `core.hooksPath=/dev/null` no ambiente local; GOSPLAN-008,
    banner institucional ausente), que não são deste ciclo. A auditoria
    bloqueante continua sendo a do workflow canônico;
  - nenhum mapa `env` declara `no_proxy` e `NO_PROXY` juntos: o
    compilador de workflows do GitHub trata chaves de `env` sem
    distinguir maiúsculas e rejeita o arquivo inteiro. Este workflow não
    declara nenhum dos dois (a crate só depende do crates.io; o registro
    da Gambi não é usado). Se um dia uma dependência do registro entrar,
    a config do registro vai pros dois lugares (`$HOME/.cargo` e
    `$CARGO_HOME`, porque o GitHub força `HOME=/github/home` e a imagem
    fixa `CARGO_HOME` próprio) e o `env` mantém só `no_proxy`
    minúsculo.

## Concorrência

`concurrency` no grupo workflow+ref: runs de PR são cancelados quando um
commit novo chega (`cancel-in-progress` ativo fora da main); runs da
main serializam, sem cancelamento no meio.

## Clonável

Nada de endereço da infra da Tulipa hardcoded: imagem pública do GHCR,
nenhuma variável de repositório exigida. Quem clonar roda os mesmos
checks e vê verde sem a fábrica.

## Regra de sincronia

Quem mudar os checks da crate muda os dois arquivos no mesmo ciclo,
mantendo passos, comandos e ordem idênticos — fora as diferenças
admitidas acima (host da imagem, a guarda, o passo de `safe.directory`
e a auditoria informativa).
