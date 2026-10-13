# Tasks — bootstrap-portfolio-rs

> Espelho executável da US-000 (`docs/planning/portfolio/backlog.md`). Tasks concluídas durante o bootstrap anterior estão marcadas; o que resta segue a ordem.

## 1. Workspace e shared-kernel

- [x] 1.1 Criar Cargo workspace com crates `shared-kernel`, `api`, `web-leptos` (Config Project Rust)
- [x] 1.2 Implementar `Result<T>`/`DomainError`/`AppError`, traits `Entity`/`ValueObject`/`UseCase` (Config Shared Core Rust)
- [x] 1.3 Implementar os 7 VOs do DEC-006 (Email, PhoneNumberBr, PersonName, RichText, MediaMode, MediaRef, ImageFileName)
- [ ] 1.4 Criar testes unitários dos VOs do shared-kernel (cobertura ≥95%)

## 2. API Axum

- [x] 2.1 Bootstrap da API: config env, tracing, pool SQLx, `GET /health`
- [x] 2.2 Migration inicial com schemas dos 5 BCs + `sqlx::migrate!` no boot
- [ ] 2.3 Smoke E2E de `/health` (tower/reqwest)

## 3. Web Leptos SSR

- [x] 3.1 Bootstrap do app SSR com cargo-leptos e Tailwind v4 (`API_BASE_URL`)
- [x] 3.2 AdminShell (sidebar/topbar/rodapé, fuchsia dark) + placeholder de login em `/sistema`
- [x] 3.3 Páginas placeholder home, login e section + navegação do painel
- [ ] 3.4 Smoke E2E das rotas `/` e `/sistema`

## 4. Docker

- [ ] 4.1 Dockerfile multi-stage da API (builder → runtime enxuto)
- [ ] 4.2 Dockerfile multi-stage do web-leptos SSR
- [ ] 4.3 `docker-compose.prod.yml` com Postgres + api + web e healthchecks

## 5. CI/CD

- [ ] 5.1 Workflow PR: fmt, clippy `-D warnings`, test workspace
- [ ] 5.2 Job de cobertura ≥95% domain+application (`cargo llvm-cov`)
- [ ] 5.3 Job arch-lint (domain → só shared-kernel; api ⇄ web-leptos proibido)
- [ ] 5.4 Job memory-check (`check-memory-rs.sh`)

## 6. Qualidade e fechamento

- [ ] 6.1 Validar pipeline CI verde em PR de bootstrap
- [ ] 6.2 Rodar check de memória pós-E2E e corrigir vazamentos se houver
- [ ] 6.3 Marcar tasks concluídas no backlog US-000 e arquivar change (`opsx-archive`)
