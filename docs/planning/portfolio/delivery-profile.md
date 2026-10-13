# Perfil de entrega — Sistema Portfólio EskCti

**Data**: 2026-10-11
**Legado**: `/home/eskokado/Projetos/EskCti/portfolio` (PHP 8.0rc procedural + MySQL, nginx :80)
**Combinação**: Rust full-stack **sem mobile** — variante custom da triade `rust-leptos-flutter` (sem a camada Flutter; inventário confirma ausência total de app mobile)
**Inventário**: `docs/discovery/portfolio/delivery-inventory.md`
**Modelo tático**: `docs/modeling/portfolio/ddd-tactical-model.md`
**Estratégia de migração**: `docs/migration/portfolio/migration-strategy.md` (Strangler Fig + ACL temporária + Parallel Run)

> Resolve a PEND-011 (Leptos vs Vue): **Leptos SSR** escolhido — mesma linguagem do backend (Rust), SSR nativo para o site público (SEO institucional), workspace Cargo único sem polyglot, e a cadeia `frontend-*-leptos` já existe no repositório de skills.

---

## Stack alvo (fixa — uma opção por linha)

| Camada | Escolha | Tecnologia | Pasta no monorepo |
|--------|---------|------------|-------------------|
| Backend | Rust | Axum :4000, monólito modular por BC | `crates/api` |
| Web (2 superfícies) | Leptos SSR | Site público + painel admin `/sistema` no **mesmo** app Leptos | `crates/web-leptos` |
| Mobile | **Nenhum** | — | — |
| Banco | SQLx + Postgres | migrations SQLx, schemas por BC | `crates/api/migrations` |
| Shared | Rust | `Result<T>`/`DomainError` + VOs compartilhados (DEC-006) | `crates/shared-kernel` |
| Migração | Rust | bin `legacy-import` (reutiliza mappers da ACL) | `crates/migration-tool` |
| Infra | Docker + nginx façade | nginx :80 estrangulador + `flagctl` feature flags | compose legado patchado (PEND-M003) |

**Sufixo de skills**: `-rs` (backend Rust) e `*-leptos` (web).
**Repositório alvo**: irmão `~/Projetos/EskCti/portfolio-rs` (legado intocado; este repo fica só com `docs/`).

**Ambiente dev**: MySQL legado :3350 (fonte durante coexistência) · Rust API :4000 · Leptos :3000 (`cargo leptos watch` + Tailwind CLI) · Postgres alvo (compose do alvo) · nginx :80 (única porta pública).

**Qualidade (meta do projeto)**: cobertura ≥ 95% em `domain`+`application` (cargo llvm-cov), `cargo clippy -- -D warnings`, E2E com tower/reqwest (fluxos HTTP), job `memory-check` (LeakSanitizer) no CI.

**Detalhe web**: uma app Leptos SSR com 2 superfícies — site público one-page (âncoras `#intro`…`#contact`) e painel admin sob `/sistema` com `AdminShell` (sidebar + topbar). Auth por cookie httpOnly `rs_session` + middleware Axum.

---

## Superfícies por Bounded Context (releases 0–2)

| BC / Épico | API REST | Web público | Web admin | Mobile | Observação |
|------------|----------|-------------|-----------|--------|------------|
| EP-000 Bootstrap [TECH] | Sim (health) | Sim (shell vazio) | Sim (shell `AdminShell`) | Não | workspace + docker + CI + strangler |
| EP-001 Identity & Access | Sim | Parcial (link "Área Restrita" → login) | **Sim** (B.1, B.2, C.7) | Não | usuário único, sem RBAC |
| EP-002 Site Settings | Sim | Sim (tema, widgets, rodapé, redes — render em EP-006) | **Sim** (C.1 + títulos nas telas C.4/C.5/C.6) | Não | singleton `SiteSettings` |
| EP-003 Contact | Sim (endpoint público) | **Sim** (form `#contact`) | Não | Não | sem persistência (sem tabela legada) |
| EP-004 Catalog | Sim | Sim (`#services`, `#portfolio` — render em EP-006) | **Sim** (C.4, C.5) | Não | Core; Parallel Run obrigatório |
| EP-005 Content Publishing | Sim | Sim (`#intro`, `#about`, `#team` — render em EP-006) | **Sim** (C.2, C.3, C.6) | Não | Core; Parallel Run obrigatório |
| EP-006 Cutover e desligamento [TECH] | — | **Sim** (home completa) | — | Não | Fase 5 da migração |

> **Nota de superfície**: o render público das seções de conteúdo é **composição transversal** entregue no EP-006 (Fase 5 da estratégia de migração); cada BC funcional entrega API + admin durante as Fases 1–4, com a home legada continuando de pé via MySQL espelhado.

---

## Resumo do inventário de UI (legado)

- **Web público**: 1 one-page `index.php` (~24 KB) com âncoras `#intro` (carrossel banner), `#about` (singleton), `#services` (carrossel), `#portfolio` (grid + lightbox + `data-git`), `#team` (cards asc), `#contact` (form), `#bottom-widget` (widgets/WhatsApp), rodapé + redes + cor dinâmica.
- **Web admin**: `/sistema/` login (B.1) + modal recuperar senha (B.2); `/sistema/painel/` com `AdminShell` legado — Configurações (C.1 singleton), Banner (C.2 CRUD), Sobre (C.3 singleton), Serviços (C.4 CRUD + títulos), Trabalhos (C.5 CRUD + títulos), Equipe (C.6 CRUD + títulos), Logout (C.7). ~20 endpoints PHP executáveis diretos (sem front controller).
- **Mobile**: nenhum artefato, rota ou menção no repo.
- **Somente API**: nenhum contrato JSON/REST a preservar (endpoints AJAX retornam fragmentos HTML).

---

## Decisões de entrega (T06)

| ID | Data | Tema | Decisão | Motivação | Impactos |
|----|------|------|---------|-----------|----------|
| DEC-P01 | 2026-10-11 | Stack web | **Leptos SSR** (fecha PEND-011) | Linguagem única com backend, SSR para SEO, workspace Cargo único, cadeia de skills `*-leptos` pronta | define agents `Frontend * (Leptos)`; elimina polyglot |
| DEC-P02 | 2026-10-11 | Mobile | **Nenhum** | inventário: zero artefatos mobile | backlog sem tasks `interface:mobile-*` |
| DEC-P03 | 2026-10-11 | Migração | Strangler Fig + ACL temporária + Parallel Run (herdada da `migration-strategy.md`) | 0 testes no legado; site deve permanecer disponível (RNF-012) | EP-000 cria flagctl/nginx; EP-004/EP-005 têm Parallel Run |
| DEC-P04 | 2026-10-11 | URLs do admin | **Manter URLs legadas** `/sistema/...` via locations nginx exatas (fecha PEND-016) | operador não muda bookmarks; rollback trivial | tasks `infra:strangler` por BC geram `location =` exatas |
| DEC-P05 | 2026-10-11 | Rich text | **HTML sanitizado com allowlist de tags** (default provisório; fecha parcialmente PEND-017) | paridade de render com nicEdit sem inventar conversão Markdown; allowlist cobre `<b><i><u><a><ul><ol><li><p><br><img><h1..h4><font><div>` | VO `RichText` valida/sanitiza; US-023 valida com dados reais |
| DEC-P06 | 2026-10-11 | Credencial admin | Nova tabela `identity_access.admin_user` (herdada do DEC-003 do modelo tático; fecha PEND-006) | quebra o God Row; Argon2id nativo | EP-001; `config.senha` vira campo morto |
| DEC-P07 | 2026-10-11 | Segurança do legado | Patches quick-win P1/P2/P8 entram como US-003 do EP-000 (não aplicados sem aprovação — PEND-M003) | exposição pública confirmada por curl durante toda a migração | US-003 bloqueada até aprovação do usuário |
| DEC-P08 | 2026-10-11 | Feedback de contato | Falha de e-mail é **reportada ao visitante** e logada (fecha PEND-012 no alvo) | legado falha silenciosa (DEF-003) | US-017 exige estados success/error no form |

---

## Pendências remanescentes (T07) — **pendentes, não bloqueiam o início**

| ID | Descrição | Tipo | Impacto se não resolver | Marco |
|----|-----------|------|-------------------------|-------|
| PEND-002 | Definir provedor SMTP/TLS do alvo | Técnica | Alto | antes da US-017 (EP-003) |
| PEND-004 | Destino final de mídia (filesystem do container vs S3) | Técnica | Alto | EP-006 (substitui `LegacySharedMediaStorage`) |
| PEND-008 / PEND-M006 | Confirmar que dump de produção (não o versionado) é base do import | Validação | Alto | antes da US-010 (import Identity) |
| PEND-009 | Limpar descrições corrompidas por `**` (RN-011) na import | Regra | Médio | import EP-004 |
| PEND-015 | Rotacionar credencial `'123'` e remover do dump versionado | Ação | Crítico | US-003 |
| PEND-017 | Confirmar allowlist do `RichText` com dados reais do `sobre` | Decisão | Médio | US-023 |
| PEND-019 | Comportamento de seções vazias (default: omitir — RN-002) | Regra | Baixo | EP-006 |
| PEND-021 | Persistir log de mensagens de contato (opcional) | Decisão | Baixo | pós-US-017 |
| PEND-M001 | Dump tem 6 tabelas; contexto mencionou 7 — confirmar tabela faltante | Validação | Alto | Fase 0 |
| PEND-M002 | Como nginx alcança o Rust (rede compartilhada vs `host.docker.internal`) | Técnica | Alto | US-002 |
| PEND-M003 | Aprovar patches P1/P2/P8 no legado | Decisão | Crítico | US-003 |
| PEND-M004 | Aceitar janela de manutenção do cutover do dump (~5 min) | Decisão | Médio | US-010 |
| PEND-M005 | Procedimento de emergência de reset de auth (console SQL) | Regra | Alto | US-005 |
| PEND-M007 | `citext` vs normalização lowercase em `admin_user.email` | Técnica | Baixo | US-005 |
| PEND-M008 | Dias de estabilidade para desligar flags (rec.: 7 Parallel Run / 30 BC / 14 containers) | Regra | Médio | EP-004/EP-005/EP-006 |
| PEND-M009 | Dono e data de cada feature flag | Governança | Médio | US-002 |

---

## Regras para o `backlog.md`

1. EP-000 conforme a sequência de bootstrap da stack `rust-leptos` (sem Flutter): `Config Project Full-Stack` orquestra → `Config Project (Rust)` → `Config SQLx (Rust)` → `Config Project (Leptos)` → `Config Shared Web (Leptos)` → `Config Docker (Rust)` → `Config CI/CD (Rust)` → `Config Shared Core (Rust)`.
2. Cada US respeita as colunas **API | Web público | Web admin** desta tabela — chain Leptos completa (`entity → usecase → repository → page → form-web`) sempre que Web = Sim.
3. Sem skills `Config Auth *` para Rust (`-rs` inexistente): auth é implementada com agents `Core * (Rust)` + `Backend Controller (Rust)` + middleware Axum.
4. Não usar linha "Template full-stack" — expandir tasks com Agent + Prompt.
5. Estimativas em Fibonacci (1/2/3/5/8/13); prioridade MoSCoW.
6. Fechamento de cada épico funcional: `test:unit` + `test:coverage` + `test:e2e` + `quality:ci-verify` + `quality:memory-leak` (Rust).
