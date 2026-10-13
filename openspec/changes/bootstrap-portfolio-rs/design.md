# Design — bootstrap-portfolio-rs

## Contexto e decisões

- **Arquitetura**: Clean/Hexagonal + DDD tático sobre Cargo workspace; modelo completo em `docs/modeling/portfolio/ddd-tactical-model.md` (BCs, agregados, VOs, DEC-006).
- **Migração**: Strangler Fig por fases com flags (`docs/migration/portfolio/migration-strategy.md`); nesta change **nenhuma rota é cortada** (Fase 0, flags `off`).
- **Convenções de código**: donas em `AGENTS.md` (raiz + módulos) e `.opencode/skills/skills-standards.md` — este design aponta, não repete.

## Estrutura

```
portfolio-rs/
├── crates/
│   ├── shared-kernel/   ← Result/Entity/VOs (DEC-006); sem deps de framework
│   ├── api/             ← Axum :4000; modules/<bc>/ (rust-namespace-layout)
│   └── web-leptos/      ← Leptos SSR :3000; /sistema (AdminShell) + pública
├── migrations/          ← SQLx; schemas dos 5 BCs
├── docker-compose.yml   ← dev (Postgres)
├── docker-compose.prod.yml + Dockerfiles multi-stage
└── .github/workflows/   ← CI (fmt, clippy, test, coverage, arch-lint, memory)
```

## Fluxo de dados

```
browser → web-leptos (:3000, SSR) → HTTP → api (:4000) → SQLx pool → Postgres
                                        ↳ use cases ← domain (BC) → shared-kernel
```

## Pontos-chave

1. **shared-kernel no topo da hierarquia**: único crate sem dependências internas; `Result<T> = Result<T, Vec<DomainError>>` propaga erros acumulados até a borda HTTP (422 `{errors:[...]}` — padrão skills-standards §5.1, contratado no backlog).
2. **API stateless**: `AppState { db: PgPool }`; migrations rodam no boot antes do `serve`; módulos BC vazios prontos para inside-out (EP-001+).
3. **SSR único com duas superfícies**: um binário Leptos serve pública e `/sistema`; hidratação wasm; `API_BASE_URL` injeta a base da API.
4. **AdminShell**: layout com sidebar/topbar/rodapé, tema fuchsia dark (decisão visual já aplicada no commit AdminShell).
5. **CI como gate de arquitetura**: arch-lint via script/clippy restringindo imports (domain → só shared-kernel; api ⇏ web-leptos).
6. **Docker**: multi-stage (builder com toolchain → runtime enxuto); healthcheck da API em `/health`.

## Testes

- **Unitários** (`test-unit-rs`): VOs do shared-kernel (casos de erro de cada VO), health handler.
- **E2E** (`test-e2e-rs`): smoke `/health`, `/`, `/sistema` via tower/reqwest contra composition.
- **Gate**: cobertura ≥95% em domain+application (`cargo llvm-cov`); memória via `config-cicd-rs/scripts/check-memory-rs.sh`.

## Riscos e mitigações

| Risco | Mitigação |
|-------|-----------|
| Hidratação wasm divergir do SSR | CI com `cargo check --target wasm32-unknown-unknown` no crate web |
| Migrations quebram boot | `sqlx::migrate!` idempotente + smoke E2E com banco vazio |
| Deriva de fronteiras (arch-lint ausente) | job CI dedicado desde o bootstrap |
