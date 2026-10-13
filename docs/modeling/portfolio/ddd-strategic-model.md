# Modelo Estratégico — Sistema Portfólio EskCti

**Fonte**: `docs/discovery/portfolio/` (`requirements.md`, `ddd-analysis.md`, `screens.md`, `delivery-inventory.md`, `domain-model.md`, `analysis/legacy-code-analysis.md`, `analysis/architecture-assessment.md`)
**Data da modelagem**: 2026-10-11
**Skills aplicadas**: `domain-model-extractor` (extração do domínio latente) + `req-ddd-modeling` (Fase 1 — Estratégico)
**Convenção**: identificadores em inglês; termos de negócio em pt-BR; evidências do legado em `arquivo:linha`. Nenhum arquivo do legado foi alterado.

---

## Domínio

| Campo | Conteúdo |
|---|---|
| **Nome** | Sistema Portfólio EskCti — presença institucional + gestão de conteúdo de consultoria |
| **Propósito** | Publicar um site institucional one-page (banner, sobre, serviços, portfólio, equipe, contato) totalmente gerenciável por um painel administrativo de usuário único, com segurança e consistência ausentes no legado |
| **Escopo (dentro)** | Site público de página única, painel admin em `/sistema`, autenticação do admin, configurações singleton do site, CRUDs de conteúdo (banner/sobre/equipe/serviços/trabalhos), envio de e-mail de contato |
| **Escopo (fora)** | Multi-tenant, roles/multi-usuário, app mobile, API pública de terceiros, jobs/crons/filas, CMS genérico, e-commerce, pagamentos, SEO avançado, blog |
| **Alvo decidido** | 1 app Rust (Axum, porta 4000) com 2 superfícies (site público + painel em `/sistema`), SQLx + Postgres, migração Strangler Fig incremental (RNF-012) |

---

## Subdomínios

| Subdomínio | Tipo | Responsabilidade | Complexidade | Estratégia |
|---|---|---|---|---|
| **Content Publishing** | **Core** | Publicar o conteúdo editorial institucional: banners do carrossel, seção "Sobre" (singleton) e equipe — é o que o site existe para exibir | Média | Build |
| **Catalog** | **Core** | Apresentar a oferta (serviços) e as provas/realizações (trabalhos = portfólio, com links externos e GitHub) — diferencial competitivo da consultoria | Média | Build |
| **Site Settings** | Supporting | Identidade, contatos, redes sociais, tema (cor), títulos das seções, rodapé e assets de marca (logo/ícone) do site | Média | Build |
| **Contact** | Supporting | Receber a mensagem do visitante do formulário público e notificar o administrador por e-mail (processo transacional, sem persistência) | Baixa | Build |
| **Identity & Access** | Generic | Autenticação do administrador único, sessão, logout e recuperação de senha (commodity; usuário único justifica build leve) | Baixa | Build (com nota: candidato a Buy se evoluir para multi-usuário) |

> Classificação justificada: o site **existe** para publicar conteúdo (Content Publishing) e demonstrar oferta/realização (Catalog) — são Core. Configurações, contato e autenticação suportam ou são commodity (Generic/Supporting).

---

## Bounded Contexts

| BC | Subdomínio(s) | Cardinalidade | Responsabilidade | Módulo no código (alvo) |
|---|---|---|---|---|
| **Identity & Access** | Identity & Access | 1:1 | Credencial do admin (hash), sessão, login/logout, recuperação de senha por token | `crates/api/src/modules/identity-access/` |
| **Site Settings** | Site Settings | 1:1 | Agregado singleton de configuração do site (identidade, contatos, redes, tema, títulos de seção, rodapé, logo/ícone) | `crates/api/src/modules/site-settings/` |
| **Content Publishing** | Content Publishing | **N:1** | Banner (coleção), AboutPage (singleton editorial) e TeamMember (coleção) | `crates/api/src/modules/content-publishing/` |
| **Catalog** | Catalog | **N:1** | Service (coleção) e PortfolioItem (coleção) | `crates/api/src/modules/catalog/` |
| **Contact** | Contact | 1:1 | Validação e envio da mensagem do visitante ao e-mail do site (port `MailerPort`) | `crates/api/src/modules/contact/` |

### Decisões de agrupamento/unificação de BCs (T06)

> Regra prática da skill: **1:1 é o default**; N:1 apenas com justificativa. As duas uniões abaixo são N:1 justificadas.

**DEC-001 — Unificar Banner + Sobre + Equipe em um único BC "Content Publishing" (N:1)**

- **Contexto**: o legado separa banner (`painel/banner.php` + `banner/*`), sobre (`painel/sobre.php` + `scripts/salvar-sobre.php`) e equipe (`painel/equipe.php` + `equipe/*`) em pastas distintas, mas com o mesmo padrão de CRUD idêntico copiado (`legacy-code-analysis.md` §5.3: `listar.php` 4×, `excluir.php` 4×, upload 6×) e a mesma superfície de entrega (seções do one-page + telas do painel).
- **Decisão**: 1 BC `Content Publishing` com 3 agregados (`Banner`, `AboutPage`, `TeamMember`).
- **Motivação**: mesmo ciclo de vida editorial (mesmo operador, mesma cadência, mesmo processo de publicação); sem regras distintas que justifiquem fronteira; eliminar a duplicação 4-6× que já gerou divergência real (RN-004, DT-007).
- **Impactos**: um módulo no lugar de três; repositórios individuais por agregado preservam a granularidade de persistência.

**DEC-002 — Unificar Serviços + Trabalhos em um único BC "Catalog" (N:1)**

- **Contexto**: `Service` (`servicos`) e `PortfolioItem` (`trabalhos`) têm estrutura idêntica (título, rich text, `exibir`/`video`/`imagem`) copiada 4× no legado; `trabalhos` só acrescenta `link` e `git` (`domain-model.md` BC-004).
- **Decisão**: 1 BC `Catalog` com 2 agregados (`Service`, `PortfolioItem`).
- **Motivação**: mesma linguagem (oferta vs realização), mesma superfície admin, mesma regra de mídia; dois BCs separados dobrariam o custo sem ganho de fronteira — o legado os separou apenas por pastas (DT-017: organização por técnica, não por domínio).
- **Impactos**: alternativa descartada documentada — separar `Services` vs `Portfolio` só faz sentido se evoluírem ritmos/preços/clientes distintos (fora do escopo atual).

**DEC-003 — Separar Site Settings de Identity & Access (quebra do God Row `config`)**

- **Contexto**: `config` tem 23 colunas misturando identidade do site **e** credencial do admin (`portfolio.sql:52-76`, DDD-003, RN-001/RN-013).
- **Decisão**: credencial migra para `Identity & Access` (tabela `admin_user`, PEND-006); `Site Settings` herda só configuração pública.
- **Motivação**: prerequisite de auth saudável (recomendação nº 1 de `ddd-analysis.md`); fecha DT-003 e INV-SS-2.
- **Impactos**: migração de dados na Strangler Fig; login deixa de ler `config`.

**DEC-004 — Manter Contact como BC próprio**

- **Decisão**: `Contact` permanece BC isolado (sem entity, sem tabela).
- **Motivação**: processo puramente transacional, público (visitante anônimo), único ponto que depende de e-mail externo (RNF-013, PEND-002); isolar limita o blast radius de falhas de SMTP e spam/header-injection (DT-010).
- **Alternativa descartada**: absorver em `Site Settings` — criaria acoplamento entre "configuração" e "fluxo de entrada de dados externo" sem coesão.

**DEC-006 — Shared kernel mínimo em `crates/shared-kernel`**

- **Decisão**: `Result<T>`/`DomainError` + VOs de mídia (`MediaMode`, `MediaRef`, `RichText`, `ImageFileName`) e primitivas de contato (`Email`, `PhoneNumberBr`, `PersonName`) vivem no `shared-kernel`, conforme §9 Rust Stack Standards.
- **Motivação**: o legado materializou o compartilhamento por cópia de código (upload 6× — DT-007); no alvo o compartilhamento vira dependência declarada (compilador bloqueia arestas indevidas).
- **Impactos**: shared kernel exige acordo de mudança conjunta entre os BCs consumidores (Content Publishing, Catalog, Contact, Identity, Site Settings) — ver PEND-020.

**DEC-007 — Singletons explícitos como agregado singleton**

- **Decisão**: `SiteSettings` e `AboutPage` são agregados singleton (row única com id fixo, invariantes `INV-SS-1`/`INV-CP-1` no domínio) — não tabelas coleção nem KV store.
- **Motivação**: preserva o comportamento observado (RN-012/RN-013) sem herdar o defeito (`UPDATE` sem WHERE desaparece; escrita passa por `save` do agregado).
- **Impactos**: repositório com `load_singleton()`/`save()`; race condition mitigada por transação + `SELECT ... FOR UPDATE` ou constraint de row única.

---

## Context Map

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                            CONTEXT MAP (alvo)                                │
│                                                                              │
│                 ┌────────────────────────────┐                               │
│   site name ───▶│ BC Identity & Access       │──[OHS: session/token]──▶      │
│   (cosmético)   │ (Generic)                  │          Superfícies           │
│        ▲        └────────────────────────────┘          Admin (/sistema)      │
│        │ [Conformist]                                              ▲          │
│        │                                                           │          │
│ ┌──────┴─────────────────┐   [Published Language: SiteSettingsView] │          │
│ │ BC Site Settings       │◀──────────────┬──────────────────────────┤          │
│ │ (Supporting, singleton)│               │                          │          │
│ └──────▲─────────────────┘               │                          │          │
│        │                                 │                          │          │
│        │ SectionHeading, theme,          │ CRUDs + render           │          │
│        │ contact info (Conformist)       │                          │          │
│        │                                 ▼                          │          │
│ ┌──────┴─────────────────┐  [Shared Kernel: MediaMode/MediaRef/     │          │
│ │ BC Content Publishing  │───────────────RichText/ImageFileName]────┤  ▲       │
│ │ (Core) Banner/About/   │◀──────────────┐                         │  │       │
│ │ TeamMember             │               │                         │  │       │
│ └────────────────────────┘               │                         │  │       │
│ ┌────────────────────────┐               │                         │  │       │
│ │ BC Catalog             │───────────────┘                         │  │       │
│ │ (Core) Service/        │◀──── siteEmail, siteName (Conformist)───┤  │       │
│ │ PortfolioItem          │────────────────────────────────────────▶│  │       │
│ └────────────────────────┘                                         │  │       │
│ ┌────────────────────────┐     SendContactMessage                 │  │       │
│ │ BC Contact             │─────────────────┐                       │  │       │
│ │ (Supporting)           │                 │                       │  │       │
│ └────────────────────────┘                 ▼                       │  │       │
│                              ┌──────────────────────────┐          │  │       │
│                              │ Infra: MailerPort (SMTP) │          │  │       │
│                              │ (adapter — não é BC)     │          │  │       │
│                              └──────────────────────────┘          │  │       │
│                                                                    │  │       │
│  YouTube embed / WhatsApp link: Separate Ways (só URL, sem modelo) │  │       │
└──────────────────────────────────────────────────────────────────────────────┘
```

### Tabela de relações

| De (downstream) | Para (upstream) | Relação | Dados/contrato |
|---|---|---|---|
| Superfícies (público + `/sistema`) | Todos os BCs | Downstream + composition | A home one-page é **camada de composição** em `interfaces::http` (não é BC) que monta o view a partir dos 5 BCs |
| Content Publishing | Site Settings | **Conformist** | Adota `SectionHeading`/tema do upstream sem tradução (títulos das seções viram de Settings — DEC-003) |
| Catalog | Site Settings | **Conformist** | Idem (títulos de serviços/trabalhos) |
| Contact | Site Settings | **Conformist** | Adota `Email` (siteEmail como destino) e `SiteName` |
| Identity & Access | Site Settings | **Conformist** (cosmético) | Exibe nome/logo do site na tela de login (A.1/B.1) |
| Content Publishing | Catalog | **Shared Kernel** | `MediaMode`, `MediaRef`, `RichText`, `ImageFileName` (hoje copiados 6× — DT-007) |
| Contact | Mailer (infra) | **Ports & Adapters** | `MailerPort` (outbound); SMTP configurável (RNF-013) |
| BCs autenticados | Identity & Access | **OHS** | Middleware Axum valida sessão/token; API interna de auth estável |
| Qualquer BC | YouTube / WhatsApp | **Separate Ways** | Só URL de embed/link derivado (RN-003/RN-009) — sem modelo compartilhado |
| Legado PHP | Novo app (Strangler) | **Shared Dataset transitório** (migração) | Coexistência controlada durante a estrangulação; eliminar no corte (RNF-012) |

> **ACL não foi adotada**: não há upstream externo com modelo próprio sendo traduzido (YouTube é URL opaca). O único ponto de tradução de modelo ocorre na **migração de dados** do legado (strings `'Imagem'/'Vídeo'` → enum `MediaMode`, `instagram`→`github`, `twitter`→`wakatime` — RN-014/PEND-010), que é script de migração, não ACL permanente.

---

## Linguagem Ubíqua

### Glossário legado → alvo (global)

| Termo legado | Código legado | Significado no domínio | Termo alvo (código) | Inconsistência apontada |
|---|---|---|---|---|
| banner | tabela `banner` | Slide do carrossel inicial | `Banner` | — |
| sobre | tabela `sobre` | Seção institucional singleton "quem somos" | `AboutPage` | — |
| serviço | tabela `servicos` | Item da oferta de consultoria | `Service` | — |
| trabalho | tabela `trabalhos` | Item do portfólio (case/prova) | `PortfolioItem` | "trabalho" é ambíguo (task vs case) — alvo usa `PortfolioItem` |
| equipe | tabela `equipe` | Membro da equipe exibido no site | `TeamMember` | — |
| config | tabela `config` (23 colunas) | God Row de configurações do site | `SiteSettings` | Misturava credencial do admin (DDD-003) — separada em DEC-003 |
| senha (do site) | `config.senha` | Credencial do painel (repurposada como "senha do site") | `PasswordHash` (BC Identity) | Nome enganoso: não é configuração pública |
| exibir | coluna `exibir` ('Imagem'/'Vídeo') | Modo de mídia do registro | `MediaMode` (enum `Image`/`Video`) | Strings pt-BR no banco |
| seção | `titulo_*`/`subtitulo_*` em config | Bloco do one-page com título/subtítulo próprios | `SectionHeading` + `SectionKey` | 8 colunas soltas |
| painel | `/sistema/painel` | Área administrativa | Admin (`/sistema`) | — |
| (coluna `instagram`) | `painel/index.php:59-66` | Guarda URL do **Github** | `githubUrl` | Semântica repurposada (RN-014/DT-015) |
| (coluna `twitter`) | `painel/index.php:59-66` | Guarda **Wakatime** | `wakatimeUrl` | Semântica repurposada (RN-014/DT-015) |
| salvar/listar/excluir | `*/salvar.php` etc. | Endpoints AJAX sem contrato | Use cases + handlers Axum (JSON) | String mágica "Salvo com Sucesso" (DT-016) |
| sem-foto.jpg | `banner/salvar.php:11-14` | Imagem padrão quando sem upload | `ImageFileName::placeholder()` | — |

### Linguagem Ubíqua — BC "Identity & Access"

| Termo | Significado neste contexto |
|---|---|
| Admin | O usuário único autenticado do painel (não confundir com "admin" genérico de infra) |
| Credential | Par email + password_hash do `AdminUser` — **nunca** "senha do site" |
| Session | Token de sessão do admin em cookie httpOnly (hoje `$_SESSION['nome']`) |
| Password reset | Fluxo por token de uso único e expiração (hoje: senha enviada em claro — RN-008, não replicar) |

### Linguagem Ubíqua — BC "Site Settings"

| Termo | Significado neste contexto |
|---|---|
| SiteSettings | Singleton: identidade + contatos + redes + tema + títulos + rodapé + logo/ícone |
| SectionHeading | Título/subtítulo de uma seção do one-page, identificada por `SectionKey` |
| ThemeColor | Cor do tema aplicada ao CSS (hoje ~12 blocos inline — `index.php:26-95`) |
| BrandAsset | Logo e ícone (PNG) do site (hoje caminho fixo sobrescrito — RN-007) |

### Linguagem Ubíqua — BC "Content Publishing"

| Termo | Significado neste contexto |
|---|---|
| Banner | Slide do carrossel `#intro` (título, subtítulo, imagem) |
| AboutPage | Singleton editorial da seção `#about` (rich text + mídia alternável) |
| TeamMember | Card da seção `#team` (nome, cargo, foto; ordenação **asc** — RN-010) |
| Publication | Ato de tornar um item visível no site público (seções vazias são omitidas — RN-002) |

### Linguagem Ubíqua — BC "Catalog"

| Termo | Significado neste contexto |
|---|---|
| Service | Item da oferta exibido no carrossel `#services` |
| PortfolioItem | Card do grid `#portfolio` (case com mídia, link externo opcional, repositório Git opcional) |
| ExternalUrl / GitUrl | Links do trabalho (legado: `link` / `git`, atributo `data-git`) |

### Linguagem Ubíqua — BC "Contact"

| Termo | Significado neste contexto |
|---|---|
| ContactMessage | Mensagem validada do visitante (nome ≥4, email, telefone opcional, mensagem) — VO, não entity |
| Recipient | Sempre o `siteEmail` do SiteSettings — nunca o informado pelo visitante (INV-CT-1) |
| Delivery | Envio via `MailerPort`; falha **reportada** (hoje silenciada — PEND-012) |

---

## Pendências estratégicas abertas (T07 — desta fase)

| ID | Descrição | Tipo | Impacto se não resolver | Responsável | Status |
|---|---|---|---|---|---|
| PEND-019 | Confirmar com o dono se **RN-002** (seções vazias omitidas do site) é comportamento desejado no alvo ou se seção vazia deve exibir placeholder | Regra | Médio — afeta render da home e testes E2E | Usuário | Aberta |
| PEND-020 | Acordo de mudança do **shared kernel** (mídia + primitivas de contato): quem aprova alterações que afetam Content Publishing + Catalog + Contact | Governança | Médio — sem dono, o kernel vira novo "god module" | Usuário | Aberta |
| PEND-021 | Decidir se o BC Contact **persiste log** das mensagens enviadas (anti-spam, auditoria, reenvio) — hoje não persiste nada | Regra | Médio — depende da política de e-mail (PEND-002) | Usuário | Aberta |
| PEND-011 (revisitada) | Stack web do app Axum (Leptos vs Vue) — não altera os BCs, mas define se a apresentação é SSR no próprio Axum ou SPA consumindo JSON | Decisão | Crítico para delivery-profile | Usuário | Aberta |
| PEND-006 (revisitada) | Confirmar `admin_user` como tabela própria do BC Identity (recomendado) vs coluna `senha_hash` em `site_settings` | Decisão | Alto — fronteira do DEC-003 | Usuário | Aberta |

---

*Modelo estratégico — próximo passo: `ddd-tactical-model.md` (Fase 2).*
