<!-- BEGIN:agents-md generated -->
# AGENTS.md — shared-kernel

> Contrato local deste módulo. Para contexto do monorepo, leia o `AGENTS.md` da raiz (`../../AGENTS.md`).

## Papel

Pacote/core compartilhado com as primitivas de domínio usadas por todos os contextos: `Result<T>` com lista de erros, traits `Entity`/`ValueObject`/`UseCase` e os 7 VOs compartilhados do DEC-006. **Não depende de nenhum crate do workspace** (nível mais baixo da arquitetura).

- **Tipo**: pacote/core compartilhado

## Estado atual

Fundação pronta: `Result`/`DomainError`/`AppError`, traits `Entity`, `ValueObject`, `UseCase` (async_trait) e VOs em `src/vo/`: `Email`, `PhoneNumberBr`, `PersonName`, `RichText` (sanitização via ammonia), `MediaMode`, `MediaRef`, `ImageFileName`. **Sem testes unitários ainda** — obrigatórios antes do fechamento da US-000 (gate ≥95%).

## Stack

| Item | Valor |
|------|-------|
| Linguagem | Rust 2021 |
| Framework | — (lib pura; só `ammonia`, `url`, `uuid`, `serde`, `thiserror`, `async-trait`) |
| Build tool | Cargo (workspace) |
| Persistência | — |

## Layout / camadas

```
crates/shared-kernel/src/
├── lib.rs
├── result.rs          ← Result<T> = Ok(T) | Err(Vec<DomainError>)
├── error.rs           ← DomainError, AppError
├── entity.rs          ← trait Entity
├── value_object.rs    ← trait ValueObject
├── use_case.rs        ← trait UseCase<I, O> (async_trait)
└── vo/                ← VOs compartilhados (dec-006)
    ├── email.rs
    ├── phone_number_br.rs
    ├── person_name.rs
    ├── rich_text.rs
    ├── media_mode.rs
    ├── media_ref.rs
    └── image_file_name.rs
```

## Comandos

| Ação | Comando |
|------|---------|
| Build | `cargo build -p shared-kernel` |
| Testes | `cargo test -p shared-kernel` |
| Cobertura | `cargo llvm-cov -p shared-kernel` |
| Lint/Format | `cargo fmt -p shared-kernel --check && cargo clippy -p shared-kernel -- -D warnings` |

## Onde está cada assunto

| Assunto | Onde ler |
|---------|----------|
| Decisão dos VOs compartilhados (DEC-006) | `docs/modeling/portfolio/ddd-tactical-model.md` |
| Invariantes e erros de domínio | `docs/modeling/portfolio/ddd-tactical-model.md` |
| Convenções gerais de Result/naming | `.opencode/skills/skills-standards.md` |

## Definição de pronto

1. Testes da área alterada passam: `cargo test -p shared-kernel`.
2. Todas as suítes passam: `cargo test --workspace`.
3. Compila: `cargo check --workspace`.
4. Lint/format: `cargo fmt --check` e `cargo clippy -p shared-kernel -- -D warnings`.
5. Cobertura ≥95% neste crate (domínio puro).

## Convenções locais

- Todo VO constrói via `try_new`/`new` retornando `Result<T>` (acumula erros, nunca panic em validação).
- `RichText` sanitiza HTML com allowlist (ammonia) — DEC-P05.
- `Result<T>` é o tipo de retorno de toda validação de domínio do workspace.

## Skills aplicáveis

| Camada | Skills |
|--------|--------|
| Domínio | `core-value-object-rs`, `core-entity-rs`, `core-use-case-rs` |
| Qualidade | `test-unit-rs` |

## Limites

- **Não** depende de `api`, `web-leptos` nem de frameworks HTTP/DB.
- **Não** contém regra de negócio de BC específico (cada BC tem seu domínio em `crates/api/src/modules/<bc>/domain`).
- **Não** importa `axum`, `sqlx`, `leptos`.
<!-- END:agents-md generated -->
