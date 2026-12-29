<!-- BEGIN:agents-md generated -->
# AGENTS.md — api

> Contrato local deste módulo. Para contexto do monorepo, leia o `AGENTS.md` da raiz (`../../AGENTS.md`).

## Papel

Backend HTTP (Axum) na porta 4000: rotas `/api/*`, middlewares, persistência SQLx/Postgres e os Bounded Contexts da migração. Sobe com `sqlx::migrate!` no boot. Depende de `shared-kernel` e do Postgres.

- **Tipo**: backend

## Estado atual

Identity & Access (EP-001) implementado: `modules/identity_access/` com `AdminUser` (Argon2id + upgrade bcrypt), sessão `rs_session`, login/logout, recuperação por token e troca de senha; endpoints `/api/auth/*`, migrations em `migrations/`, import fase 1 em `crates/migration-tool` e seed explícito do admin via `api seed-admin` (`SEED_ADMIN_EMAIL`/`SEED_ADMIN_PASSWORD`, idempotente). Próximo BC: `site_settings` (EP-002).

## Stack

| Item | Valor |
|------|-------|
| Linguagem | Rust 2021 |
| Framework | Axum 0.8 + tower-http 0.6 |
| Build tool | Cargo (workspace) |
| Persistência | SQLx 0.8 + Postgres (pool em `AppState`) |
| Migrations | `sqlx::migrate!("../../migrations")` no boot |

## Layout / camadas

```
crates/api/src/
├── main.rs            ← bootstrap (dotenv, tracing, pool, migrate, serve)
├── config.rs          ← Settings::from_env (BIND_ADDR, DATABASE_URL)
├── lib.rs             ← router(), AppState
└── modules/
    ├── mod.rs
    └── <bc>/          ← cada BC (rust-namespace-layout)
        ├── domain/          ← entidades, VOs, services, ports (regras puras)
        ├── application/     ← DTOs, use cases
        ├── infrastructure/  ← repositórios sqlx, adapters externos
        └── interfaces/
            └── http/        ← controllers/rotas Axum
```

## Comandos

| Ação | Comando |
|------|---------|
| Build | `cargo build -p api` |
| Testes | `cargo test -p api` |
| Rodar local | `cargo run -p api` (requer `DATABASE_URL` no `.env`) |
| Seed admin | `cargo run -p api -- seed-admin` (requer `SEED_ADMIN_EMAIL` e `SEED_ADMIN_PASSWORD`; senha ≥ 8, `'123'` recusada) |
| Migrations | aplicadas no boot (`sqlx::migrate!`); criar novas em `migrations/` |
| Lint/Format | `cargo fmt -p api --check && cargo clippy -p api --all-targets -- -D warnings` |

## Onde está cada assunto

| Assunto | Onde ler |
|---------|----------|
| Estrutura-alvo dos BCs e agregados | `docs/modeling/portfolio/ddd-tactical-model.md` |
| Fluxo de cada story (tasks Agent+Prompt) | `docs/planning/portfolio/backlog.md` |
| Contrato de erros HTTP `{errors:[...]}` | `.opencode/skills/skills-standards.md` |
| Schema dos schemas BC | `migrations/` |

## Definição de pronto

1. Testes da área alterada: `cargo test -p api`.
2. Suítes do workspace: `cargo test --workspace`.
3. Compila: `cargo check --workspace`.
4. Lint/format: `cargo fmt --check` e `cargo clippy -p api --all-targets -- -D warnings`.
5. Cobertura ≥95% em `modules/<bc>/domain` + `application`.

## Convenções locais

- Novo BC começa com `Config New Module (Rust)` (scaffold das 4 camadas vazias).
- Controllers só em `interfaces/http`; retornam `Result` do use case mapeado para status HTTP (422 com `{errors:[...]}` para falha de domínio).
- Repositórios SQLx em `infrastructure` mapeiam Dbo ↔ domínio (ToDomain/FromDomain); domínio nunca vê sqlx.
- Erros de domínio nunca são logados como token/senha.
- Seed do admin é comando explícito (`api seed-admin`), sem auto-seed no boot/request; senha/hash nunca são logados e o seed é idempotente (INV-IA-3).

## Skills aplicáveis

| Camada | Skills |
|--------|--------|
| Scaffold do BC | `config-new-module-rs` |
| Domínio | `core-entity-rs`, `core-value-object-rs`, `core-domain-service-rs`, `core-repository-rs` |
| Aplicação | `core-use-case-rs`, `core-dto-rs`, `core-query-cqrs-rs` |
| Infra | `config-sqlx-rs`, `backend-data-rs` |
| Interface | `backend-controller-rs` |
| Qualidade | `test-unit-rs`, `test-e2e-rs` |

## Limites

- **Não** importa de `web-leptos` (front chama via HTTP).
- `domain/` não importa sqlx/axum; `application/` não importa axum.
- BCs não se importam diretamente entre si (comunicação via application/API ou shared-kernel).
- Diretórios gerados: `target/`.
<!-- END:agents-md generated -->
