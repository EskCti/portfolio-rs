# Modelo Tático — Sistema Portfólio EskCti

**Fonte**: `ddd-strategic-model.md` + discovery (`domain-model.md`, `screens.md`, `delivery-inventory.md`)
**Data da modelagem**: 2026-10-11
**Skills aplicadas**: `domain-model-extractor` + `req-ddd-modeling` (Fase 2 — Tática)
**Convenção Rust (skills-standards §9)**: pasta do BC em kebab-case (`modules/<bc>/`), namespaces `customers::domain::Customer` (sem segmento redundante), camadas `domain → application → infrastructure → interfaces::http`, `shared_kernel::Result<T>` com `Err(Vec<DomainError>)`, ports `async_trait` em `domain::ports`, adapters `*RepositorySqlx`, identificadores em inglês.

---

## Síntese de contagens

| Conceito | Total | Detalhe |
|---|---|---|
| **Agregados** | **7** | `AdminUser`, `SiteSettings`, `Banner`, `AboutPage`, `TeamMember`, `Service`, `PortfolioItem` |
| **Entidades** | **7** | As mesmas 7 raízes de agregado — nenhum legado tem filhas com identidade (todas as tabelas são planas) |
| **Value Objects** | **25** (distinct) | 7 hospedados no `shared-kernel` (`Email`, `PhoneNumberBr`, `PersonName`, `RichText`, `MediaMode`, `MediaRef`, `ImageFileName`) reutilizados entre BCs |
| **Domain Services** | 0 | As regras cabem nas aggregates/VOs; derivação de link WhatsApp vira método do VO `PhoneNumberBr` |
| **Domain Events** | 5 | Só onde há reação cross-context/clara (guardrail da skill) |
| **Ports** | 9 (+1 opcional) | 8 de repositório + 1 `MailerPort` (+ `ContactLogRepository` opcional — PEND-021) |
| **Use cases** | 18 | 5 IA + 4 SS + 5 CP + 3 Catalog + 1 Contact |

---

## BC-01: Identity & Access

**Módulo**: `crates/api/src/modules/identity-access/` | **Subdomínio**: Generic | **Origem legado**: nenhuma tabela — credencial era coluna da `config` (`autenticar.php:7`, `conexao.php:32-36`)

### Domínio (backend)

#### Agregados e Entities

| Aggregate (root) | Entity | Atributos | Identity? |
|---|---|---|---|
| `AdminUser` [AR] | `AdminUser` | `id` (UUID), `email: Email`, `password_hash: PasswordHash`, `reset_token: Option<PasswordResetToken>`, `reset_expires_at: Option<DateTime>`, `status` | Sim — `id` (nunca o e-mail) |

> **Nota**: no legado não existe entity — o "admin" era `config.email`/`config.senha` comparados com `==`. `AdminUser` é a primeira entity real do sistema.

#### Value Objects

| VO | Regras (validação) | Origem legada |
|---|---|---|
| `Email` (shared-kernel) | formato válido, normalizado lowercase | `config.email` (varchar 50) |
| `PasswordHash` | Argon2id (alvo); **proibido** armazenar/comparar texto puro | `config.senha` em claro (DT-003) |
| `PasswordResetToken` | token aleatório (32 bytes), uso único, expiração | — (alvo; hoje a senha vai em claro — RN-008) |
| `SessionToken` | token opaco, httpOnly/secure cookie, expiração | `$_SESSION['nome']` |

#### Domain Events

| Evento | Quando | Reação |
|---|---|---|
| `PasswordResetRequested` | token gerado | dispara e-mail via `MailerPort` (fora do domínio) |
| `PasswordResetCompleted` | senha trocada por token | invalida token; log de auditoria |
| `PasswordChanged` | troca autenticada | invalida outras sessões (futuro) |

#### Invariantes (T05)

| ID | Invariante | Substitui (legado) |
|---|---|---|
| INV-IA-1 | Credencial **nunca** em texto puro (hash Argon2id; comparação via `verify`) | RN-001, RN-008, RN-015, DT-003 |
| INV-IA-2 | Recuperação de senha **não revela** se o e-mail existe e **nunca envia a senha** — envia link com token | RN-008 (envio em claro), "Email não Cadastrado!!" (`recuperar.php`) |
| INV-IA-3 | Só existe exatamente 1 `AdminUser` (constraint de unicidade na migração; modelo aceita N para evolução) | usuário único observado |

#### Ports (domain::ports)

| Port | Operações (async_trait) | Adapter (infrastructure) |
|---|---|---|
| `AdminUserRepository` | `find_by_email`, `find_by_id`, `save`, `update_password`, `attach_reset_token` | `AdminUserRepositorySqlx` |
| `PasswordResetTokenRepository` | `store`, `consume` (uso único) | `PasswordResetTokenRepositorySqlx` |

#### Use cases (application)

`AuthenticateAdmin` · `Logout` · `RequestPasswordReset` · `ConfirmPasswordReset` · `ChangePassword`

### Superfícies de entrega

| API REST (interna JSON) | Web público | Web admin (`/sistema`) | Mobile |
|---|---|---|---|
| Sim (auth endpoints) | Não | **Sim** | Não |

### Apresentação — Web

#### Site público: não participa diretamente
- A.1 → link "Área Restrita" do menu navega para o login (composição, não domínio).

#### Painel `/sistema` (screens.md)

| Tela (screen) | Rota alvo (Axum) | Ação | Use case |
|---|---|---|---|
| **B.1 Login** | `GET/POST /sistema/` | form email+senha → autentica | `AuthenticateAdmin` |
| **B.2 Modal "Recuperar Senha"** | `POST /sistema/recuperar` | pede token por e-mail; feedback **genérico** ("Se o e-mail existir, você receberá instruções" — fecha INV-IA-2) | `RequestPasswordReset` |
| **(novo) Confirmar reset** | `GET/POST /sistema/recuperar/{token}` | form nova senha com token | `ConfirmPasswordReset` |
| **C.7 Logout** | `POST /sistema/logout` | destrói sessão | `Logout` |
| **Guard de C.1–C.6** | middleware Axum em `/sistema/painel/*` | 401/redirect sem sessão — **uma** implementação (elimina as 6 cópias de guard, DT-007) | — |

- **Entidades UI (projeção)**: `LoginVm { email, password }`, `PasswordResetRequestVm { email }`, `PasswordResetConfirmVm { token, new_password }`.
- **Use cases UI**: submit de login, abrir modal recuperar, exibir resultado genérico.
- **Não replicar do legado**: senha preenchida no form (`painel/index.php:31`), mensagem "Email não Cadastrado!!", alert de redirecionamento por JS.

---

## BC-02: Site Settings

**Módulo**: `crates/api/src/modules/site-settings/` | **Subdomínio**: Supporting | **Origem legado**: tabela `config` — God Row de 23 colunas (`portfolio.sql:52-76`, DDD-003)

### Domínio (backend)

#### Agregados e Entities

| Aggregate (root) | Entity | Atributos | Singleton? |
|---|---|---|---|
| `SiteSettings` [AR] | `SiteSettings` | `id` (fixo 1), `site_name`, `site_email`, `phone`, `address`, `theme_color`, `social_links`, `section_headings`, `footer_text`, `brand_assets` | **Sim** (INV-SS-1) |

#### Value Objects

| VO | Regras | Origem legada |
|---|---|---|
| `SiteName` | não vazio, ≤ 80 | `nome` |
| `SiteEmail` = `Email` (shared) | formato | `email` |
| `PhoneNumberBr` (shared) | DDD+numero BR; **método `whatsapp_link()`** implementa RN-009 (`'55' + dígitos`) | `telefone`, `conexao.php:54` |
| `Address` | opcional, ≤ 100 | `endereco` |
| `ThemeColor` | formato hex `#RRGGBB` | `cor` (placeholder `#00c1c1`) |
| `SectionHeading` | `title` + `subtitle` opcional, pareados com `SectionKey` | 8 colunas `titulo_*`/`subtitulo_*` |
| `SectionKey` (enum) | `Services` \| `Portfolio` \| `Team` \| `Contact` | nomes das seções |
| `FooterText` | ≤ 1000 | `texto_rodape` |
| `SocialLink` / `SocialLinks` | 5 URLs opcionais **renomeadas**: `facebookUrl`, `githubUrl`, `wakatimeUrl`, `linkedinUrl`, `youtubeUrl` | `facebook`, **`instagram`→github**, **`twitter`→wakatime** (RN-014), `linkedin`, `youtube` |
| `BrandAsset` | filename de logo/ícone (PNG; allowlist única — PEND-003) | `logo`, `icone` (RN-007: caminho fixo) |

> Contagem: 9 VOs neste BC (`SiteName`, `PhoneNumberBr`, `Address`, `ThemeColor`, `SectionHeading`, `SectionKey`, `FooterText`, `SocialLinks`, `BrandAsset`; `SiteEmail` é o `Email` do shared-kernel).

#### Domain Events

| Evento | Quando | Reação |
|---|---|---|
| `SiteSettingsUpdated` | qualquer save do agregado | invalida cache de render da home; notifica consumidores (títulos/tema) |

#### Invariantes (T05)

| ID | Invariante | Substitui (legado) |
|---|---|---|
| INV-SS-1 | Exatamente 1 `SiteSettings` ativo (row única; escrita via `save` do agregado) | RN-013 (`UPDATE ...` sem WHERE) |
| INV-SS-2 | **Proibido** conter credencial/qualquer dado de autenticação neste BC | RN-001, DDD-003, DEC-003 |
| INV-SS-3 | `whatsapp_link()` deriva do `phone` com DDD BR (55) | RN-009 |
| INV-SS-4 | Redes sociais: cada link opcional; se vazio, o item não é renderizado | RN-010 (condicional) |

#### Ports

| Port | Operações | Adapter |
|---|---|---|
| `SiteSettingsRepository` | `load_singleton`, `save` (com lock/transação) | `SiteSettingsRepositorySqlx` |

#### Use cases (application)

`GetSiteSettings` · `UpdateSiteSettings` · `UpdateSectionHeading` · `UploadBrandAsset`

### Superfícies de entrega

| API REST (interna JSON) | Web público | Web admin (`/sistema`) | Mobile |
|---|---|---|---|
| Sim | Sim (render) | **Sim** | Não |

### Apresentação — Web

#### Site público (screens.md A.1)

| Seção da home | Uso de SiteSettings |
|---|---|
| `#bottom-widget` | endereço (condicional), telefone → link WhatsApp (`api.whatsapp.com/send?phone=55...`), e-mail |
| rodapé | `footer_text` + redes sociais (`<li>` só se URL não vazia) |
| tema | `theme_color` aplicado ao CSS |
| login (B.1) | `logo` do BrandAsset |

#### Painel `/sistema` (screens.md C.1)

| Tela | Rota alvo | Ações | Use case |
|---|---|---|---|
| **C.1 Configurações gerais** | `GET/POST /sistema/painel/config` | editar nome, email, telefone, endereço, 5 redes, cor, títulos/subtítulo do contato, texto do rodapé, logo, ícone | `UpdateSiteSettings`, `UploadBrandAsset` |

- **Entidades UI**: `SiteSettingsVm` (espelho dos campos do form C.1, **sem campo de senha** — DT-003 não replicado), `BrandAssetVm { logo, icon }`.
- **Use cases UI**: carregar form singleton, salvar, upload de PNG com preview.
- **Fora do escopo desta tela**: edição de títulos de serviços/trabalhos/equipe — no alvo migra para `UpdateSectionHeading` exposto nas telas C.4/C.5/C.6 mas **persistindo neste BC** (fronteira preservada; ver apresentação do Catalog/Content).

---

## BC-03: Content Publishing

**Módulo**: `crates/api/src/modules/content-publishing/` | **Subdomínio**: Core | **Origem legado**: tabelas `banner`, `sobre`, `equipe` | **Decisão**: DEC-001 (N:1)

### Domínio (backend)

#### Agregados e Entities

| Aggregate (root) | Entity | Atributos | Origem legado |
|---|---|---|---|
| `Banner` [AR] | `Banner` | `id`, `title`, `subtitle`, `image: MediaRef` | tabela `banner` |
| `AboutPage` [AR] | `AboutPage` | `id` (fixo 1), `title`, `subtitle`, `rich_text: RichText`, `media: MediaRef` + `media_mode` | tabela `sobre` (singleton — RN-012) |
| `TeamMember` [AR] | `TeamMember` | `id`, `name: PersonName`, `role`, `photo: MediaRef` | tabela `equipe` |

#### Value Objects

| VO | Regras | Origem |
|---|---|---|
| `RichText` (shared-kernel) | HTML sanitizado (allowlist de tags — PEND-017) | `descricao` nicEdit |
| `MediaMode` (shared-kernel) | enum `Image` \| `Video` | `'Imagem'/'Vídeo'` (RN-003) |
| `MediaRef` (shared-kernel) | `ImageRef(ImageFileName)` **ou** `VideoEmbed(EmbedUrl)`; invariante: modo coerente com o dado presente (INV-CP-2) | `imagem`/`video`/`exibir` |
| `ImageFileName` (shared-kernel) | nome gerado pelo servidor (nunca do cliente — fecha RN-006/DT-005); allowlist unificada `png\|jpg\|jpeg\|gif\|webp` (PEND-003); placeholder `sem-foto.jpg` | upload 6× duplicado |
| `PersonName` (shared-kernel) | não vazio, ≤ 50 | `equipe.nome`, form contato |
| `BannerTitle` / `BannerSubtitle` | ≤ 50 / ≤ 255 | `titulo`/`subtitulo` |
| `Role` | não vazio, ≤ 50 | `cargo` |

#### Domain Events

| Evento | Quando | Reação |
|---|---|---|
| `AboutPageUpdated` | save do singleton | invalida cache da seção `#about` |
| `TeamMemberOrderChanged` | reordenação (se exposta) | re-render `#team` |

> `Banner`/`TeamMember` CRUD não geram eventos cross-context claros — persistência + query direta bastam (guardrail: eventos são opcionais).

#### Invariantes (T05)

| ID | Invariante | Substitui (legado) |
|---|---|---|
| INV-CP-1 | `AboutPage` é singleton (row única) | RN-012 |
| INV-CP-2 | Se `MediaMode = Video`, `EmbedUrl` obrigatória (e vice-versa) | RN-003 sem validação |
| INV-CP-3 | Seção visível no site só com ≥ 1 registro (regra da **apresentação**, não do domínio — ver PEND-019) | RN-002 |
| INV-CP-4 | Ordenação: `Banner` desc, `TeamMember` asc | RN-010 |
| INV-CP-5 | Upload usa allowlist única + MIME (`finfo`) + nome aleatório do servidor | RN-004/RN-005/RN-006, DT-005 |

#### Ports

| Port | Operações | Adapter |
|---|---|---|
| `BannerRepository` | `list_desc`, `find_by_id`, `save`, `delete_by_id` | `BannerRepositorySqlx` |
| `AboutPageRepository` | `load_singleton`, `save` | `AboutPageRepositorySqlx` |
| `TeamMemberRepository` | `list_asc`, `find_by_id`, `save`, `delete_by_id` | `TeamMemberRepositorySqlx` |
| (infra, fora do domínio) | `MediaStoragePort` (put/delete) — upload de imagem | `MediaStorageFsSqlx` (PEND-004) |

#### Use cases (application)

`CreateBanner`/`UpdateBanner`/`DeleteBanner` · `UpdateAboutPage` · `CreateTeamMember`/`UpdateTeamMember`/`DeleteTeamMember`

### Superfícies de entrega

| API REST (interna JSON) | Web público | Web admin (`/sistema`) | Mobile |
|---|---|---|---|
| Sim | Sim (render) | **Sim** | Não |

### Apresentação — Web

#### Site público (screens.md A.1)

| Seção | Conteúdo vindo do BC |
|---|---|
| `#intro` | carrossel de Banners (primeiro slide `active`; omitido se 0 — RN-002) |
| `#about` | AboutPage: título, subtítulo, rich text + `<img>` ou `<iframe>` conforme `MediaMode` |
| `#team` | cards de TeamMember (foto, nome, cargo; ordem asc) |

#### Painel `/sistema` (screens.md C.2, C.3, C.6)

| Tela | Rota alvo | Ações | Use case |
|---|---|---|---|
| **C.2 Banner** | `/sistema/painel/banner` | listagem (paginação/busca) + modal criar/editar (título, subtítulo, foto) + excluir | `Create/Update/DeleteBanner` |
| **C.3 Sobre** | `/sistema/painel/sobre` | form singleton (título, subtítulo, rich text, select modo mídia, URL vídeo, foto) | `UpdateAboutPage` |
| **C.6 Equipe** | `/sistema/painel/equipe` | CRUD (nome, cargo, foto) + **form de títulos da seção** → delega a `UpdateSectionHeading` (BC Site Settings) | `Create/Update/DeleteTeamMember` + `UpdateSectionHeading` (cross-BC na camada de apresentação) |

- **Entidades UI**: `BannerVm`, `AboutPageVm`, `TeamMemberVm` (DTOs espelho; sem regra de negócio na UI).
- **Use cases UI**: listagem paginada, modal de form com upload, confirmação de exclusão (feedback por resultado JSON, não string mágica — DT-016).
- **Não replicar do legado**: workaround `**` para aspas (RN-011/PEND-009), guard de sessão copiado, DataTables server-side em HTML.

---

## BC-04: Catalog

**Módulo**: `crates/api/src/modules/catalog/` | **Subdomínio**: Core | **Origem legado**: tabelas `servicos`, `trabalhos` | **Decisão**: DEC-002 (N:1)

### Domínio (backend)

#### Agregados e Entities

| Aggregate (root) | Entity | Atributos | Origem legado |
|---|---|---|---|
| `Service` [AR] | `Service` | `id`, `title`, `rich_text`, `media: MediaRef` + `media_mode` | tabela `servicos` |
| `PortfolioItem` [AR] | `PortfolioItem` | `id`, `title`, `rich_text`, `media`, `external_url: Option<ExternalUrl>`, `git_url: Option<GitUrl>` | tabela `trabalhos` |

#### Value Objects

| VO | Regras | Origem |
|---|---|---|
| `RichText`, `MediaMode`, `MediaRef`, `ImageFileName` | (shared-kernel — idem Content Publishing) | `descricao`, `exibir`, `imagem`, `video` |
| `ExternalUrl` | URL http(s) válida, opcional | `link` |
| `GitUrl` | URL http(s) válida, opcional (alimenta atributo `data-git` do grid) | `git` |
| `ServiceTitle` / `PortfolioTitle` | ≤ 100 | `titulo` |

#### Domain Events

Nenhum obrigatório — reações são de render/cache no mesmo app (query direta). `CatalogChanged` pode ser adicionado junto com estratégia de cache (PEND-019).

#### Invariantes (T05)

| ID | Invariante | Substitui (legado) |
|---|---|---|
| INV-CAT-1 | `MediaMode` decide o render (imagem/iframe) com coerência de dados (INV-CP-2 estendida) | RN-003 |
| INV-CAT-2 | Descrições com aspas/HTML são exibidas **literalmente** via escape correto na apresentação — o truque `**` não existe no alvo | RN-011, DT-006 |
| INV-CAT-3 | Upload: mesma allowlist/MIME/nome do servidor do Content Publishing (shared kernel — fecha a divergência RN-004) | RN-004, DDD-005 |
| INV-CAT-4 | Ordenação pública: desc | RN-010 |

#### Ports

| Port | Operações | Adapter |
|---|---|---|
| `ServiceRepository` | `list_desc`, `find_by_id`, `save`, `delete_by_id` | `ServiceRepositorySqlx` |
| `PortfolioItemRepository` | `list_desc`, `find_by_id`, `save`, `delete_by_id` | `PortfolioItemRepositorySqlx` |

#### Use cases (application)

`CreateService`/`UpdateService`/`DeleteService` · `CreatePortfolioItem`/`UpdatePortfolioItem`/`DeletePortfolioItem`

### Superfícies de entrega

| API REST (interna JSON) | Web público | Web admin (`/sistema`) | Mobile |
|---|---|---|---|
| Sim | Sim (render) | **Sim** | Não |

### Apresentação — Web

#### Site público (screens.md A.1)

| Seção | Conteúdo |
|---|---|
| `#services` | carrossel de Services com indicadores (título, rich text, mídia alternável) |
| `#portfolio` | grid de PortfolioItems (imagem; clique abre lightbox imagem/vídeo; links externos e `data-git`) |

#### Painel `/sistema` (screens.md C.4, C.5)

| Tela | Rota alvo | Ações | Use case |
|---|---|---|---|
| **C.4 Serviços** | `/sistema/painel/services` | CRUD (título, rich text, modo mídia, vídeo, foto) + form de títulos da seção → `UpdateSectionHeading` (Site Settings) | `Create/Update/DeleteService` |
| **C.5 Trabalhos** | `/sistema/painel/portfolio` | CRUD idem + `link` externo + `git` + form de títulos → `UpdateSectionHeading` | `Create/Update/DeletePortfolioItem` |

- **Entidades UI**: `ServiceVm`, `PortfolioItemVm`.
- **Use cases UI**: listagem, modal form com upload, lightbox de pré-visualização, exclusão com confirmação.
- **Nota**: C.4 e C.5 duplicam 4× no legado (DT-007); no alvo compartilham componente de CRUD via mídia do shared kernel.

---

## BC-05: Contact

**Módulo**: `crates/api/src/modules/contact/` | **Subdomínio**: Supporting | **Origem legado**: `enviar.php` (sem tabela)

### Domínio (backend)

#### Agregados e Entities

Nenhum — processo puramente transacional modelado por VO + use case (sem persistência; ver PEND-021).

#### Value Objects

| VO | Regras | Origem |
|---|---|---|
| `ContactMessage` | composição validada: `PersonName` (≥ 4 chars — valida **server-side**, fechando o gap do `data-rule` client-only), `Email`, `Option<PhoneNumberBr>`, `MessageBody` (não vazio) | form `index.php:451-498` |
| `MessageBody` | não vazio, ≤ 4000 | `mensagem` |
| `Email` / `PersonName` / `PhoneNumberBr` | (shared-kernel) | — |

#### Domain Events

| Evento | Quando | Reação |
|---|---|---|
| `ContactMessageSent` | `MailerPort` confirmou entrega | resposta de sucesso ao visitante; log |
| `ContactMessageFailed` | falha do mailer | resposta de erro ao visitante (**não** "sucesso" silencioso — PEND-012) + log |

#### Invariantes (T05)

| ID | Invariante | Substitui (legado) |
|---|---|---|
| INV-CT-1 | Destinatário é **sempre** o `site_email` do SiteSettings (via consulta ao BC upstream); nunca o informado pelo request (anti header-injection) | DT-010, `enviar.php:9` |
| INV-CT-2 | Falha de envio é reportada ao usuário e logada | DT-009 (`@mail()`), PEND-012 |
| INV-CT-3 | Validações do form ocorrem no **serviço** (o client-side é só UX) | DEF-003 |

#### Ports

| Port | Operações | Adapter |
|---|---|---|
| `MailerPort` | `send(EmailMessage) -> Result<()>` | `MailerSmtpSqlx` (SMTP/TLS — RNF-013/PEND-002) |
| `ContactLogRepository` (opcional) | `append` | `ContactLogRepositorySqlx` (PEND-021) |

#### Use cases (application)

`SendContactMessage`

### Superfícies de entrega

| API REST (interna JSON) | Web público | Web admin (`/sistema`) | Mobile |
|---|---|---|---|
| Sim (endpoint público de envio) | **Sim** | Não | Não |

### Apresentação — Web

#### Site público (screens.md A.2)

| Elemento | Detalhe |
|---|---|
| Form `#contact` (`POST /contact`) | campos nome*, email*, telefone, mensagem*; valida no servidor; feedback de sucesso **ou falha** (fecha PEND-012) |

- **Entidades UI**: `ContactFormVm { name, email, phone, message }`.
- **Use cases UI**: submit com estados (idle/submitting/success/error + lista de erros — padrão `Result` com múltiplas mensagens, skills-standards §5.1).
- **Não replicar do legado**: `From:` = e-mail do visitante (header injection), `@mail()` silencioso, `alert()` de JS.

---

## Mapa de dependências internas (camadas)

```
interfaces::http  ──▶  application  ──▶  domain  ──▶  shared-kernel
   (handlers)         (use cases)      (entities/VOs/ports)   (Result, mídia, primitivas)
        │                                     ▲
        └── (Axum extractors, session)        │ infrastructure (adapters *Sqlx, Mailer, Storage)
                                              │ implements ports (async_trait)
```

Regra (skills-standards §11): `domain → apenas shared-kernel`; `application → domain`; `infrastructure → domain/application (ports)`; `interfaces → application`. Enforced por Cargo workspace deps + clippy no CI.

---

*Modelo tático — próximo passo: `ddd-operational-notes.md` (Fase 3).*
