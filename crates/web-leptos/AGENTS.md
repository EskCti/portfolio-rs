<!-- BEGIN:agents-md generated -->
# AGENTS.md — web-leptos

> Contrato local deste módulo. Para contexto do monorepo, leia o `AGENTS.md` da raiz (`../../AGENTS.md`).

## Papel

Frontend SSR (Leptos 0.8 + leptos_axum) na porta 3000 com duas superfícies: site público one-page (EP-006) e painel admin `/sistema` (AdminShell). Consome a API Axum via HTTP (repositórios tipados). Depende de `shared-kernel` (VOs/Result) e da API (`API_BASE_URL`).

- **Tipo**: app frontend

## Estado atual

Fundação pronta: SSR com Axum embutido, AdminShell (sidebar fuchsia dark com links do painel), componentes `app_footer`/`sidebar_menu`, páginas placeholder `home`, `login`, `section`, `dashboard`, `examples`. Camada de features vazia — entidades/use cases/repositórios HTTP nascem por feature conforme US-001+ do backlog (começando pelo login em US-003).

## Stack

| Item | Valor |
|------|-------|
| Linguagem | Rust 2021 (wasm32 no cliente + SSR) |
| Framework | Leptos 0.8 + leptos_axum 0.8 |
| Build tool | Cargo + cargo-leptos |
| Estilo | Tailwind CSS v4 (`style/main.css`) |
| Comunicação | reqwest → API Axum :4000 |

## Layout / camadas

```
crates/web-leptos/src/
├── main.rs / app.rs       ← bootstrap SSR e rotas
├── components/            ← app_footer, sidebar_menu
├── layouts/               ← admin_shell
├── pages/                 ← home, login, section, dashboard, examples
├── shared/                ← config, shell_navigation
└── features/<feature>/    ← entity, usecase, repository, page, form (por feature)
```

## Comandos

| Ação | Comando |
|------|---------|
| Build | `cargo build -p web-leptos` |
| Testes | `cargo test -p web-leptos` |
| Rodar local (SSR) | `cargo leptos serve` (requer `API_BASE_URL`) |
| Tailwind | input em `crates/web-leptos/style/main.css` (cargo-leptos gera) |
| Lint/Format | `cargo fmt -p web-leptos --check && cargo clippy -p web-leptos --all-targets -- -D warnings` |

## Onde está cada assunto

| Assunto | Onde ler |
|---------|----------|
| Telas alvo e fluxos (B.1/B.2/C.1–C.7) | `docs/discovery/portfolio/screens.md` |
| Tasks por tela (Agent+Prompt) | `docs/planning/portfolio/backlog.md` |
| Padrão entity→usecase→repository→page | `.opencode/skills/frontend-*-leptos/SKILL.md` |
| Contrato de erros `{errors:[...]}` da API | `.opencode/skills/skills-standards.md` |

## Definição de pronto

1. Testes da área alterada: `cargo test -p web-leptos`.
2. Suítes do workspace: `cargo test --workspace`.
3. Compila (SSR + wasm): `cargo check -p web-leptos` e `cargo check -p web-leptos --target wasm32-unknown-unknown`.
4. Lint/format: `cargo fmt --check` e `cargo clippy -p web-leptos --all-targets -- -D warnings`.
5. Cobertura ≥95% em `features/<f>/usecase` + `entity`.

## Convenções locais

- Cada feature segue a ordem: `frontend-entity-leptos` → `frontend-usecase-leptos` → `frontend-repository-leptos` → `frontend-page-leptos` / `frontend-form-leptos`.
- Use cases UI são structs puras (sem leptos::*), retorno `shared_kernel::Result`.
- Erros de negócio do Result exibidos inline no form (nunca `alert()`).
- Tailwind: tema fuchsia, mode dark no admin; pt-BR nos rótulos.
- URLs do admin seguem `/sistema/painel/<recurso>` (alvo do backlog).

## Skills aplicáveis

| Camada | Skills |
|--------|--------|
| Entity/VM | `frontend-entity-leptos` |
| Use case UI | `frontend-usecase-leptos` |
| Repository HTTP | `frontend-repository-leptos` |
| Page | `frontend-page-leptos` |
| Form | `frontend-form-leptos` |
| Qualidade | `test-unit-rs` |

## Limites

- **Não** importa de `api` (nem de `crates/api`); comunicação só via HTTP.
- `features/*` não acessa banco nem infraestrutura direta.
- Diretórios gerados: `target/`, `pkg/` (cargo-leptos).
<!-- END:agents-md generated -->
