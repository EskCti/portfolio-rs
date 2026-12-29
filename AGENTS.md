<!-- BEGIN:agents-md generated -->
# AGENTS.md — Portfolio EskCti (Rust)

> Instruções para agentes de IA neste repositório. Leia este arquivo antes de qualquer tarefa.
> Convenções globais detalhadas: `.opencode/skills/skills-standards.md` (submodule de skills).

## Visão do repositório

- **Tipo**: monorepo Cargo workspace + 1 submodule Git (`.opencode/skills`)
- **Descrição**: reimplementação do site/portfólio EskCti (legado PHP+MySQL) em Rust — backend Axum, frontend Leptos SSR, Postgres/SQLx — com migração incremental via Strangler Fig.
- **Módulos com build/test próprios**: 4 (`shared-kernel`, `api`, `web-leptos`, `migration-tool`)
- **Stacks**: Rust (Axum, Leptos 0.8, SQLx 0.8), SQL/Postgres, Shell (futuro flagctl), Tailwind CSS v4

## Estado do projeto

EP-000 (fundação + Strangler + patches P1/P2/P8) concluído; EP-001 Identity & Access implementado no alvo: BC `identity_access` (login/sessão/reset/troca de senha), seed explícito do admin (`api seed-admin`), import fase 1 (`migration-tool`) e ponte de sessão com o guard PHP. Análise do legado, modelo DDD, estratégia de migração e backlog em `docs/`. Código novo de BC nasce em `crates/api/src/modules/<bc>/` (estrutura-alvo: `docs/modeling/portfolio/ddd-tactical-model.md`).

## Mapa de módulos

| Módulo | Caminho | Stack | Papel | Build/Test | Porta | AGENTS.md |
|--------|---------|-------|-------|------------|-------|-----------|
| shared-kernel | `crates/shared-kernel` | Rust lib | Primitivas de domínio compartilhadas (Result, Entity, VOs) | `cargo test -p shared-kernel` | — | `crates/shared-kernel/AGENTS.md` |
| api | `crates/api` | Rust/Axum | Backend HTTP (BCs, :4000) + comando `seed-admin` | `cargo test -p api` | 4000 | `crates/api/AGENTS.md` |
| web-leptos | `crates/web-leptos` | Rust/Leptos SSR | Frontend público (one-page) + admin `/sistema` | `cargo test -p web-leptos` | 3000 | `crates/web-leptos/AGENTS.md` |
| migration-tool | `crates/migration-tool` | Rust bin | Import fase 1 do legado (MySQL → Postgres) | `cargo test -p migration-tool` | — | — |
| skills | `.opencode/skills` | submodule Git | Skills de IA (req-*, core-*, config-*, test-*) | n/a | — | — |

## Onde cada informação mora

- **O que o sistema faz** (requisitos, domínio, migração, backlog): documentos donos em `docs/` (discovery, modeling, migration, planning).
- **Como o código é escrito** (camadas, comandos, limites): este arquivo e os `AGENTS.md` dos módulos.
- **Specs e tickets**: GitHub Issues (Espelho do OpenSpec) e as changes OpenSpec em `openspec/` (`.md` canônico).
- Uma informação tem **um dono só**: os arquivos apontam para ele pelo nome do documento e da seção, sem repetir o conteúdo.

## Assunto → Onde ler

| Assunto | Onde ler |
|---------|----------|
| Requisitos funcionais e RNFs | `docs/discovery/portfolio/requirements.md` |
| Telas e fluxos do painel legado | `docs/discovery/portfolio/screens.md` |
| Inventário do legado e dívidas | `docs/discovery/portfolio/delivery-inventory.md`, `docs/discovery/portfolio/analysis/` |
| Modelo de domínio (subdomínios, BCs, context map) | `docs/modeling/portfolio/ddd-strategic-model.md` |
| Tático: agregados, VOs, eventos, invariantes | `docs/modeling/portfolio/ddd-tactical-model.md` |
| Estratégia de migração (fases, flags, parallel run) | `docs/migration/portfolio/migration-strategy.md` |
| Anti-Corruption Layer | `docs/migration/portfolio/acl-design.md` |
| Riscos | `docs/migration/portfolio/risks.md` |
| Backlog (épicos, stories, tasks com Agent+Prompt) | `docs/planning/portfolio/backlog.md` |
| Épicos e ordem de execução | `docs/planning/portfolio/epics-summary.md` |
| Perfil de entrega / tracker | `docs/planning/portfolio/delivery-profile.md`, `docs/planning/portfolio/tracker-profile.md` |

## Como trabalhar (fluxo recomendado)

```
requisito → análise → planejamento → desenvolvimento → testes → commit
```

1. **Requisito / Análise** — concluídos para todo o sistema (`docs/discovery`, `docs/modeling`, `docs/migration`); skills `req-*`/`analyse/*` só para mudanças de escopo.
2. **Planejamento** — backlog já existe; mudanças novas usam `openspec-propose` → change em `openspec/changes/`.
3. **Desenvolvimento** — seguir as tasks do backlog (cada task aponta Agent+Prompt), inside-out por BC:
   `domain:vo` → `domain:entity` → `domain:service` → `domain:repository` → `app:dto` → `app:usecase` → `infra:migration` → `infra:persistence` → `interface:controller` → frontend (entity→usecase→repository→page/form).
4. **Qualidade** — `test-unit` (≥95% domain+app) → `test-e2e` → CI verde.
5. **Entrega** — `git-organized-commits` (commits atômicos por área, nunca `git add .`); OpenSpec (`opsx-apply` → `opsx-archive`) para mudanças rastreadas.

## Convenções globais (resumo)

- Código/identificadores em **inglês**; UX/docs em português.
- `Result<T> = Result<T, Vec<DomainError>>` do `shared-kernel` (lista de erros, nunca só a primeira mensagem).
- **Cobertura ≥95%** em domain + application (gate no CI — `cargo llvm-cov`).
- Frontend: **Tailwind CSS**; tema fuchsia, mode dark (AdminShell).
- Rust: snake_case; modules BC em `crates/api/src/modules/<bc>/{domain,application,infrastructure,interfaces}` (rust-namespace-layout).
- Regras completas: `.opencode/skills/skills-standards.md`.

## Skills disponíveis (repo de skills)

| Categoria | Prefixo | Uso |
|-----------|---------|-----|
| Orquestrador | `config-project-fullstack` | bootstrap full-stack |
| Requisitos | `req-*` | discovery, modelagem DDD, migração, planejamento |
| Análise | `analyse/*` | legado, domínio, NFR, migração, stories, priorização |
| Config | `config-*` | projeto, módulo, docker, CI/CD, auth, SQLx |
| Domínio/Aplicação | `core-*` | entity, VO, service, repository, use case, DTO, CQRS |
| Backend | `backend-data-rs`, `backend-controller-rs` | persistência sqlx e controllers Axum |
| Frontend | `frontend-*-leptos` | entity→usecase→repository→page/form em Leptos |
| Qualidade | `test-unit-rs`, `test-e2e-rs` | unit + e2e |
| OpenSpec | `openspec-*` / `opsx-*` | proposta → apply → archive |
| Workflow | `git-organized-commits` | commits organizados |
| Contexto | `config-agents-md` | gera/atualiza estes AGENTS.md |

## Análise especialista (`analyse/*`) — quando o fluxo `req-*` estiver em uso

| Objetivo | Skill `analyse/` |
|----------|------------------|
| Preparar entrevistas/workshops | `requirements-elicitation` |
| Mapear stakeholders (poder × interesse) | `stakeholder-analysis` |
| Extrair requisitos/regras do legado | `legacy-code-analyzer` |
| Extrair modelo de domínio do legado | `domain-model-extractor` |
| Avaliar arquitetura (Clean/Hexagonal/DDD) | `architecture-assessment` |
| Definir RNFs mensuráveis | `nfr-specialist` |
| Estratégia de migração de legado | `migration-strategy-advisor` |
| Gerar User Stories | `user-story-generator` |
| Priorizar (MoSCoW/ROI) | `prioritization-agent` |
| Rastreabilidade requisito → teste | `traceability-matrix-builder` |
| Gate de qualidade / Definition of Ready | `validation-quality-gate` |
| Impacto de mudança de escopo | `change-impact-analyzer` |

## Rastreamento de tarefas (Jira / GitHub) — escolha do projeto

| Item | Valor |
|------|-------|
| Tracker | GitHub Issues |
| Transporte | CLI (`gh`) — MCP github com falha para criar projeto |
| Direção | 1 via (OpenSpec → tracker) |
| Modo GitHub | single-issue (1 issue por change com checklist) |
| Label de triagem | `ready-for-agent` |
| Bloqueios | texto no corpo da issue |
| Jira project | — |
| GitHub repo | `EskCti/portfolio-rs` (privado) |
| GitHub Projects | nº 2 — "Portfolio EskCti (Rust)" (`PVT_kwDOB-q1qM4BnYwp`) |

**Fluxo**: OpenSpec é canônico → `openspec-sync-issues` (usando `gh`) espelha change → issue e fecha no archive.
Profile detalhado: `docs/planning/portfolio/tracker-profile.md`.

**Fluxo de status** (quem transiciona é quem dispara o evento; IDs no tracker-profile):

| Evento OpenSpec | Status da issue |
|---|---|
| Change proposta + sync | Backlog |
| `opsx-apply` inicia | Em desenvolvimento |
| PR aberto / CI validando | Revisão |
| Archive (DoD satisfeito, merge feito) | Concluído + fechar (`state_reason=completed`) |

## Definição de pronto

Uma mudança só está concluída quando **todos** os itens abaixo passam:

1. Testes ligados ao código alterado passam durante o desenvolvimento: `cargo test -p <crate>`.
2. Todas as suítes passam: `cargo test --workspace`.
3. Compila sem erros: `cargo check --workspace`.
4. Lint/format passam: `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings`.
5. Cobertura ≥95% em domain+application quando a mudança toca essas camadas: `cargo llvm-cov --workspace --html`.

## Comandos transversais

```bash
# atualizar submódulos (skills)
git submodule update --init --recursive

# infra local (Postgres)
docker compose up -d

# rodar todos os testes (raiz)
cargo test --workspace

# API local (requer DATABASE_URL no .env)
cargo run -p api

# seed explícito do administrador (requer SEED_ADMIN_EMAIL e SEED_ADMIN_PASSWORD)
cargo run -p api -- seed-admin

# site local (SSR, requer API_BASE_URL)
cargo leptos serve
```

## Regras de ouro

- Leia o **AGENTS.md do módulo** antes de editar aquele módulo.
- Trabalhe **dentro do módulo** correto; `shared-kernel` é a única dependência permitida de domínio (`api` e `web-leptos` dependem dele; `api` e `web-leptos` não se dependem).
- Nunca use `git add .`; prefira `git-organized-commits`.
- Siga as tasks do `docs/planning/portfolio/backlog.md`, que já trazem Agent (skill) e Prompt por tarefa.
<!-- END:agents-md generated -->
