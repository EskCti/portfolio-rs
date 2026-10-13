# Análise DDD / Clean Architecture — Sistema Portfólio EskCti

**Baseado em**: `requirements.md`, `analysis/legacy-code-analysis.md`, `analysis/architecture-assessment.md`, schema `scripts-data/portfolio.sql` e inspeção via curl
**Data da análise**: 2026-10-11
**Observação**: o legado não possui DDD algum (modelo anêmico, DDD-001..006); esta análise **extrai o domínio latente** para orientar a modelagem alvo (Rust/Axum + Postgres), a ser aprofundada por `req-ddd-modeling`.

---

## Context Map

```
┌────────────────────────────────────────────────────────────────────┐
│                         CONTEXT MAP (alvo)                         │
│                                                                    │
│  ┌──────────────────┐  autentica   ┌──────────────────────────┐   │
│  │ BC-001 Identity  │─────────────▶│ Superfície Admin         │   │
│  │ & Access         │              │ (/sistema — UI Axum)     │   │
│  │ (upstream)       │              └───────────▲──────────────┘   │
│  └──────────────────┘                          │ gerencia         │
│         ▲                                      │                  │
│         │ credencial                           ▼                  │
│  ┌──────────────────┐              ┌──────────────────────────┐   │
│  │ BC-002 Site      │◀────────────│ BC-003 Content           │   │
│  │ Settings         │  títulos/   │ Publishing               │   │
│  │ (singleton)      │  tema       │ (banner, sobre, equipe)  │   │
│  └──────────────────┘              └───────────▲──────────────┘   │
│         ▲                                      │                  │
│         │ textos/títulos                       │ mídias           │
│         │                      ┌───────────────┴──────────────┐   │
│         └──────────────────────│ BC-004 Catalog               │   │
│                                │ (serviços, trabalhos)        │   │
│                                └───────────────▲──────────────┘   │
│                                                │                  │
│  ┌──────────────────┐              ┌───────────┴──────────────┐   │
│  │ BC-005 Contact   │──usa e-mail─│ Infra: Mailer (adapter)  │   │
│  │ (visitante)      │              └──────────────────────────┘   │
│  └──────────────────┘                                             │
│                                                                    │
│  Relações: ──▶ downstream consome upstream                        │
│             BC-002 ◀──▶ BC-003/BC-004 (shared kernel de Mídia)    │
└────────────────────────────────────────────────────────────────────┘
```

**Legenda de relações**:
- BC-001 Identity & Access é **upstream** da superfície admin (fornece sessão/autenticação).
- BC-002 Site Settings é consumido por todos os contextos de renderização (cor, textos, títulos).
- BC-003 Content Publishing e BC-004 Catalog compartilham um **shared kernel** de comportamento de mídia (imagem/vídeo, RN-003) — o legado materializou isso por cópia de código (DT-007); no alvo deve virar componente/VOShared.
- BC-005 Contact é isolado: só envia e-mail, não persiste.

---

## Bounded Contexts

### BC-001: Identity & Access

**Descrição**: autenticação do administrador único, sessão e recuperação de senha. Separa-se do conteúdo porque a credencial hoje é coluna da tabela `config` (God Row, DDD-003) — no alvo torna-se contexto próprio.
**Relação**: upstream da superfície admin; consumidor de BC-002 apenas para exibir o nome do site no login (cosmético).

#### Entities

| Entity | Atributos Principais | Aggregate Root? |
|---|---|---|
| AdminUser | id, email, password_hash | Sim |

> No legado **não existe** como entity: credencial é `config.email` + `config.senha` comparadas com `==` (`sistema/autenticar.php:7`). No alvo, `AdminUser` torna-se a primeira entity real (PEND-006: coluna hash vs tabela `admin_user`).

#### Value Objects

| VO | Tipo | Validação |
|---|---|---|
| Email | string | formato RFC, lowercase |
| PasswordHash | string | Argon2id/bcrypt (alvo) |
| PasswordResetToken | string + expiry | uso único, expira (alvo — hoje não existe; senha vai em claro, RN-008) |
| Session | token + expiry | cookie httpOnly/secure (alvo) |

#### Invariantes

- **INV-IA-1**: Credencial nunca em texto puro (elimina RN-001/RN-008/RN-015 do legado).
- **INV-IA-2**: Recuperação de senha nunca revela se o e-mail existe (hoje revela — "Email não Cadastrado!!") e nunca envia a senha (hoje envia).

#### Repository Ports

| Repository | Operações |
|---|---|
| AdminUserRepository | findByEmail, updatePassword, createResetToken, consumeResetToken |

#### Use Cases

| Use Case | Tipo | Descrição |
|---|---|---|
| AuthenticateAdmin | comando | valida credencial, cria sessão |
| Logout | comando | encerra sessão |
| RequestPasswordReset | comando | gera token e dispara e-mail |
| ConfirmPasswordReset | comando | troca senha via token |

---

### BC-002: Site Settings (Identidade e Configuração do Site)

**Descrição**: configurações singleton do site — identidade (nome, e-mail), contato (telefone, endereço), redes sociais, tema (cor), textos institucionais (títulos/subtítulos das seções, texto do rodapé) e assets de marca (logo, ícone). Hoje é a God Row `config` (23 colunas, `portfolio.sql:52-76`).
**Relação**: consumido por BC-003/BC-004 (títulos de seção) e pela superfície pública (renderização).

#### Entities

| Entity | Atributos Principais | Aggregate Root? |
|---|---|---|
| SiteSettings | id (fixo 1), identity, contactInfo, socialLinks, theme, sectionTexts, brandAssets | Sim (singleton) |

> Candidata a ser tratada como **singleton pattern** no alvo (RN-012/RN-013: `UPDATE` sem WHERE). Alternativa a validar no `req-ddd-modeling`: quebrar em VOs ricos dentro do agregado, mantendo uma única row ou um KV settings.

#### Value Objects

| VO | Tipo | Validação |
|---|---|---|
| SiteName | string(80) | não vazio |
| SiteEmail | Email | — |
| PhoneNumber BR | string | DDD+numero; base do WhatsApp (RN-009) |
| Address | string(100) | opcional |
| ThemeColor | string/rgb | formato cor hex (placeholder `#00c1c1`) |
| SectionHeading | titulo + subtitulo | títulos de seção (servicos/trabalhos/equipe/contato) |
| FooterText | string(1000) | — |
| SocialLinks | 5 URLs opcionais | **renomear no alvo**: facebook, youtube, linkedin, github (hoje coluna `instagram`), wakatime (hoje coluna `twitter`) — RN-014 |
| BrandAsset | filename | logo.png / icone.png (RN-007: caminho fixo) |

#### Invariantes

- **INV-SS-1**: Existe exatamente um `SiteSettings` ativo.
- **INV-SS-2**: Corrente legada: credencial do admin mora aqui — **proibido no alvo** (migrar para BC-001, PEND-006).

#### Use Cases

| Use Case | Tipo | Descrição |
|---|---|---|
| GetSiteSettings | query | carrega config para renderização |
| UpdateSiteSettings | comando | atualiza identidade/contatos/redes/tema/textos |
| UpdateSectionHeading | comando | atualiza título/subtítulo de uma seção |
| UploadBrandAsset | comando | logo/ícone (só PNG, RN-007 — ou revisar, PEND-003) |

---

### BC-003: Content Publishing (Conteúdo Institucional)

**Descrição**: conteúdo editorial do site — banners (carrossel), "sobre" (singleton editorial) e equipe. Sempre presentes no site; gerenciados no painel.
**Relação**: consome títulos de BC-002; compartilha shared kernel de mídia com BC-004.

#### Entities

| Entity | Atributos Principais | Aggregate Root? |
|---|---|---|
| Banner | id, title, subtitle, image | Sim |
| AboutPage | id (fixo 1), title, subtitle, richText, media | Sim (singleton) |
| TeamMember | id, name, role, photo | Sim |

#### Value Objects (shared kernel de mídia com BC-004)

| VO | Tipo | Validação |
|---|---|---|
| RichText | HTML string | sanitização (alvo; nicEdit hoje) — PEND-017 |
| MediaMode | enum {Image, Video} | legado: strings 'Imagem'/'Vídeo' (RN-003) |
| MediaRef | image filename + optional embed URL | se Image: arquivo; se Video: URL embed YouTube |
| ImageUpload | file + extension | allowlist unificada (RN-004 — PEND-003); MIME via finfo (alvo) |

#### Invariantes

- **INV-CP-1**: `AboutPage` é singleton (RN-012).
- **INV-CP-2**: Se `MediaMode = Video`, a URL embed é obrigatória (hoje não validada — RN-003 exceção).
- **INV-CP-3**: Seções só renderizam se houver ≥1 registro (RN-002).
- **INV-CP-4**: Ordenação: banners desc, equipe asc (RN-010).

#### Repository Ports

| Repository | Operações |
|---|---|
| BannerRepository | listDesc, create, update, deleteById |
| AboutPageRepository | get, update |
| TeamMemberRepository | listAsc, create, update, deleteById |

---

### BC-004: Catalog (Serviços e Portfólio)

**Descrição**: oferta da consultoria (serviços) e realização/provas (trabalhos = portfólio). Compartilham estrutura (título, descrição rica, mídia alternável); trabalhos acrescenta `link` e `git`.
**Relação**: shared kernel de mídia com BC-003; consome títulos de BC-002.

#### Entities

| Entity | Atributos Principais | Aggregate Root? |
|---|---|---|
| Service | id, title, richText, media | Sim |
| PortfolioItem | id, title, richText, media, externalUrl, gitUrl | Sim |

> Alternativa a validar no `req-ddd-modeling`: dois BCs separados (Services vs Portfolio) — hoje são separados só fisicamente (telas/pastas), com estrutura idêntica copiada 4× (DT-007). Unificação em um BC "Offerings" é a hipótese preliminar.

#### Value Objects

| VO | Tipo | Validação |
|---|---|---|
| RichText, MediaMode, MediaRef, ImageUpload | (shared kernel — ver BC-003) | — |
| ExternalUrl | URL | link do trabalho |
| GitUrl | URL | repositório (atributo `data-git` no grid) |

#### Invariantes

- **INV-CAT-1**: `MediaMode` decide render (imagem/iframe) — RN-003.
- **INV-CAT-2**: Descrições exibem aspas literalmente (hoje via workaround `**` — RN-011; no alvo, escape correto de HTML/JS elimina a regra).

#### Repository Ports

| Repository | Operações |
|---|---|
| ServiceRepository | listDesc, create, update, deleteById |
| PortfolioItemRepository | listDesc, create, update, deleteById |

---

### BC-005: Contact

**Descrição**: recebimento da mensagem do visitante e notificação por e-mail para o administrador. Não persiste dados (sem tabela).
**Relação**: consome `SiteEmail`/`SiteName` de BC-002; usa adapter de Mailer (infra).

#### Entities

Nenhuma (processo puramente transacional).

#### Value Objects

| VO | Tipo | Validação |
|---|---|---|
| ContactMessage | name (min 4), email, phone?, body (required) | espelha validações client-side de `index.php:451-498` (RN do form: required/minlen/email) |
| EmailAddress | Email | remetente e destinatário |

#### Invariantes

- **INV-CT-1**: Destino é sempre o e-mail do site (`SiteSettings.siteEmail`); nunca o informado pelo visitante (anti header-injection — DT-010).
- **INV-CT-2**: Falha de envio deve ser reportada (hoje silenciada — PEND-012).

#### Use Cases

| Use Case | Tipo | Descrição |
|---|---|---|
| SendContactMessage | comando | valida e dispara e-mail ao administrador |

---

## Mapeamento de Camadas (Clean Architecture — alvo)

| Camada | Artefatos Identificados (legado → alvo) | Elemento Rust/Axum |
|---|---|---|
| Domain | Entities/VOs/Invariantes acima (hoje: SQL + ifs em templates) | crates `domain` puro, sem dependência de infra |
| Application | Use Cases acima (hoje: scripts `salvar.php` ad-hoc) | crates `app` com handlers de caso de uso |
| Infrastructure | PDO→SQLx/Postgres, `mail()`→Mailer trait, `move_uploaded_file`→upload adapter, sessão→middleware | crates `infra` com adapters concretos |
| Interface | `index.php`/`painel/*.php` (hoje) → superfícies Axum: site público + `/sistema` | Axum routers, extractors, templates (Leptos ou Vue) |

---

## Dependências entre Contexts

| De | Para | Tipo | Dados Compartilhados |
|---|---|---|---|
| BC-003 Content | BC-002 Settings | downstream | títulos/subtítulos de seção, cor, textos |
| BC-004 Catalog | BC-002 Settings | downstream | títulos/subtítulos de seção |
| BC-003 Content | BC-004 Catalog | shared kernel | MediaMode, MediaRef, RichText, ImageUpload |
| BC-005 Contact | BC-002 Settings | downstream | siteEmail, siteName |
| Superfície Admin | BC-001 Identity | downstream | sessão autenticada |
| BC-001 Identity | BC-002 Settings | convite (cosmético) | nome do site na tela de login |

---

## Linguagem Ubíqua (Glossário)

| Termo (legado) | Significado no domínio | Termo sugerido no alvo |
|---|---|---|
| banner | slide do carrossel inicial | Banner (Slide) |
| sobre | seção institucional singleton "quem somos" | AboutPage |
| serviço | item da oferta de consultoria | Service |
| trabalho | item do portfólio (case) | PortfolioItem |
| equipe | membro da equipe exibido no site | TeamMember |
| config | god row de configurações do site | SiteSettings |
| exibir | modo de mídia (Imagem/Vídeo) | MediaMode |
| seção | bloco do one-page com título/subtítulo próprios | SectionHeading |
| painel | área administrativa `/sistema/painel` | Admin (em `/sistema`) |
| (instagram) | **na verdade** Github | githubUrl |
| (twitter) | **na verdade** Wakatime | wakatimeUrl |

---

## Recomendações Arquiteturais

1. **Separar BC-001 de BC-002 desde o dia 1 da migração** — é o ponto de quebra natural do God Row (PEND-006) e prerequisite de auth saudável.
2. **Shared kernel de mídia único** (MediaMode/MediaRef/ImageUpload) elimina a duplicação 6× de upload e a divergência RN-004 (DT-007).
3. **Singletons explícitos** (SiteSettings, AboutPage) com invariantes no domínio, não no SQL (UPDATE sem WHERE desaparece).
4. **ContactMessage como VO validado no domínio** — validações hoje só client-side migram para o server (fecha DT-010).
5. **Estrangler Fig**: estrangular primeiro BC-002+BC-001 (config/auth são o coração das dívidas críticas), mantendo o site público servido pelo legado até que BC-003/BC-004 estejam completos (RNF-012).

---

## Entidades do Legado → Candidatas a Entity/VO (síntese)

| Tabela legado | Candidata DDD | Tipo |
|---|---|---|
| `banner` | Banner | Entity (AR) |
| `config` (identidade/contatos/redes/tema/textos) | SiteSettings | Entity singleton (AR) |
| `config` (email+senha) | AdminUser (BC-001) | Entity (AR) — separar |
| `equipe` | TeamMember | Entity (AR) |
| `servicos` | Service | Entity (AR) |
| `sobre` | AboutPage | Entity singleton (AR) |
| `trabalhos` | PortfolioItem | Entity (AR) |
| (form contato) | ContactMessage | VO |
| coluna `exibir` | MediaMode | VO/enum |
| colunas `imagem`/`video` | MediaRef | VO |
| `descricao` | RichText | VO |

---

*Análise DDD extraída do legado; nenhum arquivo do sistema foi alterado.*
