# Proposal — bootstrap-portfolio-rs

## Why

O site portfólio EskCti legado (PHP+MySQL) precisa ser reimplementado em Rust com arquitetura limpa/hexagonal + DDD, migrado incrementalmente via Strangler Fig (decisões em `docs/migration/portfolio/migration-strategy.md`). Sem a fundação (workspace, shared-kernel, API, frontend SSR, Docker, CI), nenhum BC funcional (EP-001+) pode ser implementado sobre base consistente.

## What Changes

- Cria o Cargo workspace `portfolio-rs` com 3 crates: `shared-kernel`, `api` (Axum :4000) e `web-leptos` (Leptos SSR :3000).
- `shared-kernel` expõe `Result<T>` com lista de erros, traits `Entity`/`ValueObject`/`UseCase` e os 7 VOs compartilhados (DEC-006).
- `api` sobe com `GET /health`, pool Postgres via SQLx e `sqlx::migrate!` no boot; schemas dos 5 BCs criados (vazios).
- `web-leptos` serve site público (placeholder one-page) e admin `/sistema` com `AdminShell` (sidebar, topbar, rodapé) e placeholder de login.
- Dockerfiles multi-stage para api e web + `docker-compose.prod.yml` com Postgres e healthchecks.
- Pipeline CI GitHub Actions: fmt, clippy `-D warnings`, test workspace, gate de cobertura ≥95% em domain+application, arch-lint e memory-check.
- Smoke E2E: `/health` 200, rotas `/` e `/sistema` respondem.

**Fora do escopo** (épicos seguintes): auth (EP-001), settings (EP-002), strangler flagctl/nginx/legacy-import (US-001), patches de segurança do legado (US-002), qualquer BC funcional.

## Capabilities

### New Capabilities

- `shared-kernel`: primitivas de domínio compartilhadas (Result com múltiplos erros, Entity, ValueObject, UseCase, VOs de mídia/contato/texto).
- `api-foundation`: aplicação Axum com healthcheck, config via env, pool SQLx e migrations no boot.
- `web-admin-shell`: app Leptos SSR com superfícies pública e admin, AdminShell com navegação do painel.
- `workspace-ci-quality`: gates de qualidade do workspace (fmt, clippy, testes, cobertura, arch-lint, memória) e artefatos Docker.

### Modified Capabilities

(nenhuma — capacidade inédita)

## Impact

- **Código**: novo diretório `crates/{shared-kernel,api,web-leptos}`, `migrations/`, `docker-compose.yml`, `docker-compose.prod.yml`, `.github/workflows/`.
- **Dependências**: Axum 0.8, Leptos 0.8, SQLx 0.8, Postgres 16, Tailwind CSS v4.
- **Sistemas**: nenhuma rota do legado é cortada (flags todas `off` — Fase 0).
- **Referências**: `docs/planning/portfolio/backlog.md` US-000; `docs/modeling/portfolio/ddd-tactical-model.md` DEC-006.
