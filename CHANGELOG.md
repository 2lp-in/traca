# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Inicialização do repositório em conformidade com a norma GOST v3.
- Contrato da Traça com o manifesto das automações do Cafofo (v1): documento permanente em `docs/contrato-manifesto.md`, tipos Rust do manifesto e do recibo em `src/contrato.rs` com validação fail-fast de erros nomeados, e teste de contrato contra pacote de exemplo (traca#2).
- CI externa no GitHub (onda 1): `.github/workflows/ci.yml` com os checks da crate (fmt, clippy, testes) na imagem hermética `ghcr.io/lumenpink/gost-ci-rust`, e o contrato do espelho em `docs/dev/ci-e-espelho-github.md` (traca#12).
