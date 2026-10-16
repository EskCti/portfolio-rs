# Delta Spec — workspace-ci-quality

## Purpose

Pipeline de qualidade do repositório: gates de CI em PR, fronteiras de dependência, imagens Docker multi-stage e smoke E2E do bootstrap.

## ADDED Requirements

### Requirement: Pipeline CI em PR
O repositório SHALL ter workflow GitHub Actions que, em PR, executa `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e o gate de cobertura ≥95% em `domain`+`application` via `cargo llvm-cov`.

#### Scenario: PR com violação de formato
- **WHEN** um PR contém código não formatado
- **THEN** o job de fmt falha e o PR não pode ser mergeado

#### Scenario: cobertura abaixo do gate
- **WHEN** a cobertura de domain+application cai abaixo de 95%
- **THEN** o job de coverage falha

### Requirement: Arch-lint de dependências
O pipeline SHALL verificar as fronteiras de dependência: crates de domínio dependem apenas de `shared-kernel`; `api` e `web-leptos` não se importam entre si.

#### Scenario: dependência proibida
- **WHEN** um crate de domínio importa axum/sqlx ou `web-leptos` importa `api`
- **THEN** o job arch-lint falha

### Requirement: Imagens Docker multi-stage
O repositório SHALL prover Dockerfiles multi-stage para a API (runtime sem toolchain) e para o app SSR Leptos, com `docker-compose.prod.yml` subindo Postgres + api + web com healthchecks.

#### Scenario: compose prod saudável
- **WHEN** `docker compose -f docker-compose.prod.yml up` é executado
- **THEN** Postgres, API (healthcheck `/health`) e web sobem saudáveis

### Requirement: Smoke E2E do bootstrap
O repositório SHALL ter teste E2E (tower/reqwest) cobrindo `GET /health` → 200 e a resposta das rotas `/` e `/sistema`.

#### Scenario: smoke passa
- **WHEN** a suíte E2E roda com API e web compositionados
- **THEN** health retorna 200 e as duas rotas respondem com HTML
