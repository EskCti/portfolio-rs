# Épicos — Sistema Portfólio EskCti

**Backlog**: `docs/planning/portfolio/backlog.md` (7 épicos, 20 stories US-000…US-019, 240 tasks)
**Perfil**: `docs/planning/portfolio/delivery-profile.md`
**Data**: 2026-10-11
**Estimativas**: Fibonacci (1/2/3/5/8/13 pontos)

## Visão geral por Release

| Release | Épicos | Fase da migração | Cutover |
|---|---|---|---|
| Release 0 — Bootstrap | EP-000 [TECH] | Fase 0 | Nenhum (flags `off`) |
| Release 1 — Generic + Supporting | EP-001, EP-002, EP-003 | Fases 1–2 | `FF_AUTH`, `FF_SETTINGS`, `FF_CONTACT` |
| Release 2 — Core com Parallel Run | EP-004, EP-005 | Fases 3–4 | `FF_CATALOG`, `FF_CONTENT` |
| Release 3 — Cutover final | EP-006 [TECH] | Fase 5 | `FF_HOME` + desligamento do legado |

## Épicos

| Épico | Tamanho | US | Pontos | Tasks | Dependências | Release |
|---|---|---|---|---|---|---|
| EP-000 [TECH] Bootstrap, Strangler e Segurança | G | US-000, US-001, US-002 | 18 | 22 | nenhuma | 0 |
| EP-001 Identity & Access | M | US-003, US-004, US-005, US-006 | 18 | 50 | EP-000 | 1 |
| EP-002 Site Settings | M | US-007, US-008, US-009, US-010 | 21 | 42 | EP-000, EP-001 (edição) | 1 |
| EP-003 Contact | P | US-011 | 5 | 18 | EP-002 | 1 |
| EP-004 Catalog | G | US-012, US-013, US-014 | 24 | 41 | EP-000, EP-001 (CRUD admin) | 2 |
| EP-005 Content Publishing | G | US-015, US-016, US-017, US-018 | 23 | 53 | EP-002, EP-004 (ordem §4) | 2 |
| EP-006 [TECH] Cutover e Desligamento | M | US-019 | 8 | 14 | EP-003, EP-004, EP-005 | 3 |

## User Stories (ordem de execução inside-out)

| US | Título | Épico | Estimativa | Prioridade | Bloqueada por |
|---|---|---|---|---|---|
| US-000 | Setup do workspace full-stack (Axum + Leptos + SQLx + Docker + CI) | EP-000 | 8 | Must | — |
| US-001 | Infraestrutura do Strangler Fig (flagctl + nginx + legacy-import) | EP-000 | 5 | Must | US-000 |
| US-002 | Patches de segurança do legado (P1 guard, P2 prepared statements, P8 hash+token) | EP-000 | 5 | Must | — (requer aprovação explícita — PEND-M003) |
| US-003 | Login do administrador com sessão httpOnly e middleware de guarda | EP-001 | 8 | Must | US-000, US-001, US-002 |
| US-004 | Logout do painel | EP-001 | 2 | Must | US-003 |
| US-005 | Recuperação de senha por token (solicitação + confirmação) | EP-001 | 5 | Must | US-003 |
| US-006 | Troca de senha autenticada (ChangePassword) | EP-001 | 3 | Should | US-003 |
| US-007 | Consulta das configurações do site (GetSiteSettings + import/sync) | EP-002 | 5 | Must | US-000 |
| US-008 | Edição das configurações gerais (UpdateSiteSettings) | EP-002 | 8 | Must | US-007, US-003 |
| US-009 | Edição dos títulos de seção (UpdateSectionHeading) | EP-002 | 3 | Must | US-007 |
| US-010 | Upload de logo e ícone (UploadBrandAsset) | EP-002 | 5 | Must | US-007, US-003 |
| US-011 | Envio da mensagem de contato pelo site público | EP-003 | 5 | Must | US-007 |
| US-012 | CRUD de Serviços | EP-004 | 8 | Must | US-000 |
| US-013 | CRUD de Trabalhos (PortfolioItem) | EP-004 | 8 | Must | US-012 |
| US-014 | Parallel Run e cutover do Catalog (FF_CATALOG) | EP-004 | 8 | Must | US-012, US-013 |
| US-015 | CRUD de Banners | EP-005 | 5 | Must | US-000 |
| US-016 | Edição da página Sobre (AboutPage singleton) | EP-005 | 5 | Must | US-015 |
| US-017 | CRUD de Equipe | EP-005 | 5 | Must | US-015 |
| US-018 | Parallel Run e cutover do Content Publishing (FF_CONTENT) | EP-005 | 8 | Must | US-015, US-016, US-017 |
| US-019 | Render da home one-page no alvo e desligamento do legado | EP-006 | 8 | Must | US-011, US-014, US-018 |

## Primeiras 3 US a executar

1. **US-000** — Setup do workspace full-stack (8 pts, sem bloqueios; orquestrada por `Config Project Full-Stack`).
2. **US-001** — Infraestrutura do Strangler Fig (5 pts, bloqueada por US-000).
3. **US-002** — Patches de segurança do legado (5 pts, sem bloqueio técnico, **condicionada à aprovação explícita do usuário — PEND-M003**; sem aprovação, pular para US-007/US-012/US-015, que dependem só de US-000).

## Pendências que dependem do usuário

| Pendência | Impacto no backlog | US afetada |
|---|---|---|
| PEND-M003 — aprovação dos patches P1/P2/P8 no legado | US-002 não pode iniciar sem aprovação | US-002 (e desbloqueio de US-003) |
| PEND-002 — SMTP de produção para e-mails | US-005 e US-011 enviam e-mails reais | US-005, US-011 |
| PEND-004 — MediaStoragePort (escolha de storage de mídia) | Upload/serve de imagens | US-010, US-012, US-013, US-016, US-017 |
| PEND-008/M006 — dump de produção do MySQL legado | Import/sync e Parallel Run | US-007, US-014, US-018 |
| PEND-M002 — rede nginx → Rust no compose de produção | Strangler encaminha tráfego | US-001 |
| PEND-M005 — reset emergencial de senha do admin legado | Plano de recuperação de acesso | US-002 |
| PEND-M009 — dono e data das flags de rollout | Responsável pelos cutovers | US-014, US-018, US-019 |

## Regras de dependência

- Nenhuma US de épicos funcionais inicia antes de US-000 (base do workspace).
- Edição de settings (US-008, US-010) e formulários autenticados exigem US-003 (login).
- Leitura de settings (US-007, US-009) e catálogo público não exigem auth.
- Cutovers (US-014, US-018) só após todos os CRUDs do respectivo épico estarem verdes.
- US-019 (desligamento) só após cutovers de Catalog, Content e funcionalidade de Contact.
