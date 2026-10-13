# Anti-Corruption Layer — Sistema Portfólio EskCti

**Baseado em**: `migration-strategy.md` + `docs/modeling/portfolio/{ddd-strategic-model,ddd-tactical-model}.md` + schema real `scripts-data/portfolio.sql`
**Data**: 2026-10-11
**Natureza**: **ACL temporária de migração** — não é ACL permanente (o contexto estratégico confirmou que não há upstream externo a traduzir; o único ponto de tradução é o legado PHP/MySQL durante a coexistência). Cada componente tem data de remoção: Fase 5 da migração.
**Convenção**: identificadores em inglês; componentes `LegacyXxxAdapter` / `LegacyXxxMapper` / ports `IXxxLegacyPort` no lado Rust; mapeamento campo-a-campo apoiado no dump real.

---

## 1. Papel da ACL

O modelo legado é **flat, anêmico e com vocabulário contaminado** (God Row `config`, strings `'Imagem'/'Vídeo'`, colunas `instagram`/`twitter` repurposadas — RN-014, credencial misturada com configuração — DDD-003). Sem ACL, o domínio Rust herdaria esses defeitos. A ACL garante:

1. **Tradução de modelo**: linha MySQL → DTO legado → VOs/Entities do domínio (nunca o contrário sem passar pelo mapper);
2. **Isolamento de vocabulário**: nomes legados (`senha`, `exibir`, `trabalhos`, `instagram`) **nunca** aparecem no domínio/alto nível — só dentro da pasta `infrastructure/legacy/`;
3. **Serviço duplo**: os mesmos mappers sustentam (a) a importação única (`legacy-import`), (b) a leitura shadow no Parallel Run e (c) a replicação pós-cutover (target → legacy);
4. **Remoção limpa**: ao fim da Fase 5, pastas, ports e adapters legados são apagados do workspace — o domínio fica puro.

```
Legado (MySQL)                     ACL (lado Rust)                          Domínio novo
─────────────────                  ────────────────────────                 ─────────────────
linha `banner`      ──SQLx read──▶ LegacyBannerAdapter      ─┐
{ id, titulo, ... }                (infrastructure/legacy)   ├──▶ LegacyBannerMapper ──▶ Banner (AR) + VOs
                                                          ◀─┘        (inverse)              │
linha `banner` ◀──SQLx write──── LegacyBannerWriter ◀─────────────── DTO legado ◀───────────┘
(replicação pós-cutover)          (mesmo módulo legacy)
```

---

## 2. Localização no Workspace

```
crates/api/src/modules/<bc>/
├── domain/
│   ├── entity.rs / value_objects/…
│   └── ports/
│       ├── repository.rs
│       └── legacy.rs                    # trait IXxxLegacyPort (domain puro, sem SQL)
└── infrastructure/
    ├── persistence/                     # repositórios SQLx do alvo (não são ACL)
    └── legacy/
        ├── legacy_<bc>_adapter.rs       # LegacyXxxAdapter (SQLx MySQL, somente leitura)
        ├── legacy_<bc>_writer.rs        # escrita no MySQL (só usado na replicação)
        └── legacy_<bc>_mapper.rs        # LegacyXxxMapper (linha → DTO → domínio)

crates/migration-tool/                   # bin legacy-import — consome os mesmos mappers
```

Regra de dependência: `domain::ports::legacy` é puro (async_trait); só `infrastructure::legacy` conhece MySQL/SQLx — o compilador impede vazamento (o mesmo mecanismo do DEC-006).

---

## 3. Mapeamento Campo-a-Campo (dump real `scripts-data/portfolio.sql`)

> Coluna "Regra" contém a transformação imposta pelo mapper. "VO/Entity alvo" conforme `ddd-tactical-model.md`.

### 3.1 — Tabela `banner` → BC Content Publishing / `Banner` (`portfolio.sql:30-35`)

| Campo legado | Tipo legado | Conceito DDD | VO/Entity alvo | Regra de tradução |
|---|---|---|---|---|
| `id` | int(11) AI | identity | `Banner.id: i32` | preservar id (paridade de coexistência) |
| `titulo` | varchar(50) NULL | título do slide | `BannerTitle` (≤50, Option) | trim; `''`→`None` |
| `subtitulo` | varchar(255) NULL | subtítulo | `BannerSubtitle` (≤255, Option) | trim; `''`→`None` |
| `imagem` | varchar(100) NOT NULL | mídia do slide | `MediaRef::Image(ImageFileName)` | arquivo deve existir em `sistema/img/banners/`; default `sem-foto.jpg` (`ImageFileName::placeholder()` — RN-005); nome mantido (RN-006) durante coexistência |

Ordem de leitura pública: `ORDER BY id DESC` (RN-010 / INV-CP-4) — **no repositório do alvo**, não no mapper.

### 3.2 — Tabela `config` → BC Site Settings / `SiteSettings` + BC Identity / `AdminUser` (`portfolio.sql:52-76`)

A God Row é **dividida** pelo mapper (DEC-003): 1 row → 1 `SiteSettings` + 1 `AdminUser`.

| Campo legado | Tipo legado | Conceito DDD | VO/Entity alvo | Regra de tradução |
|---|---|---|---|---|
| `id` | int(11) | singleton | `SiteSettings.id = 1` fixo (INV-SS-1) | id fixo; `CHECK (id = 1)` |
| `nome` | varchar(80) NOT NULL | identidade | `SiteName` (não vazio, ≤80) | validação de VO rejeita vazio → exceção no relatório |
| `email` | varchar(50) NOT NULL | e-mail do site **e** identidade do admin | `SiteEmail` = `Email` (shared) **e** `AdminUser.email` | **normalizar lowercase**; mesma origem para os 2 BCs (a credencial migra na Fase 1 — `admin_user`) |
| `senha` | varchar(50) NOT NULL | credencial do painel | `AdminUser.password_hash: PasswordHash` | **hash Argon2id no ato do mapper**; texto puro nunca persiste no alvo; valor `'123'` (RN-015) é rotacionado no Fase 0/P8; após import, coluna legada ignorada (campo morto) |
| `telefone` | varchar(20) NULL | contato BR | `PhoneNumberBr` | dígitos normalizados; `whatsapp_link()` deriva `55…` (RN-009 → INV-SS-3) |
| `endereco` | varchar(100) NULL | endereço | `Address` (Option) | trim; `''`→`None` |
| `logo` | varchar(80) NOT NULL | asset de marca | `BrandAsset.logo: ImageFileName` | arquivo `img/logo.png` (RN-007) |
| `icone` | varchar(80) NOT NULL | asset de marca | `BrandAsset.icone: ImageFileName` | arquivo `img/icone.png` |
| `instagram` | varchar(80) NULL | **Github** (repurposado!) | `SocialLinks.github_url: Option<Url>` | **renomear** (RN-014/DT-015); URL inválida (ex.: `'aaaa'` no dump `:83`) → `None` + exceção no relatório |
| `twitter` | varchar(80) NULL | **Wakatime** (repurposado!) | `SocialLinks.wakatime_url: Option<Url>` | idem |
| `linkedin` | varchar(80) NULL | rede social | `SocialLinks.linkedin_url` | URL inválida → `None` + relatório |
| `facebook` | varchar(80) NULL | rede social | `SocialLinks.facebook_url` | idem |
| `youtube` | varchar(80) NULL | rede social | `SocialLinks.youtube_url` | idem |
| `cor` | varchar(20) NULL | tema | `ThemeColor` (hex `#RRGGBB`) | validação de formato; placeholder `#00c1c1` |
| `titulo_servicos` / `subtitulo_servicos` | varchar(50)/varchar(255) NULL | título da seção | `SectionHeading { key: Services }` | par title+subtitle (RN-020) |
| `titulo_trabalhos` / `subtitulo_trabalhos` | idem | título da seção | `SectionHeading { key: Portfolio }` | **renomear semântica**: "trabalhos" → `Portfolio` (linguagem ubíqua) |
| `titulo_equipe` / `subtitulo_equipe` | idem | título da seção | `SectionHeading { key: Team }` | — |
| `titulo_contato` / `subtitulo_contato` | idem | título da seção | `SectionHeading { key: Contact }` | — |
| `texto_rodape` | varchar(1000) NULL | rodapé | `FooterText` (≤1000) | — |

> Invariante da ACL: **nada de `senha`/credencial entra em `SiteSettings`** (INV-SS-2) — o mapper é o ponto exato da quebra do God Row.

### 3.3 — Tabela `equipe` → BC Content Publishing / `TeamMember` (`portfolio.sql:91-96`)

| Campo legado | Tipo legado | Conceito DDD | VO/Entity alvo | Regra de tradução |
|---|---|---|---|---|
| `id` | int(11) AI | identity | `TeamMember.id: i32` | preservar id |
| `nome` | varchar(50) NOT NULL | nome da pessoa | `PersonName` (não vazio, ≤50) | validação de VO |
| `cargo` | varchar(50) NOT NULL | função | `Role` (não vazio, ≤50) | validação de VO |
| `imagem` | varchar(100) NOT NULL | foto | `MediaRef::Image(ImageFileName)` | arquivo em `sistema/img/equipe/`; placeholder `sem-foto.jpg` |

Ordem pública: `ORDER BY id ASC` (RN-010 — única seção asc) — no repositório, não no mapper.

### 3.4 — Tabela `servicos` → BC Catalog / `Service` (`portfolio.sql:114-121`)

| Campo legado | Tipo legado | Conceito DDD | VO/Entity alvo | Regra de tradução |
|---|---|---|---|---|
| `id` | int(11) AI | identity | `Service.id: i32` | preservar id |
| `titulo` | varchar(100) NOT NULL | título | `ServiceTitle` (≤100) | validação de VO |
| `descricao` | text NOT NULL | texto rico (nicEdit) | `RichText` | sanitização (allowlist — PEND-017); verificar padrão `' ** '` residual (RN-011/PEND-009 — ver §5) |
| `imagem` | varchar(100) NULL | mídia | `MediaRef::Image(ImageFileName)` | `''`/NULL + `exibir='Imagem'` → placeholder |
| `video` | varchar(100) NULL | embed | `MediaRef::Video(EmbedUrl)` | `''` (dump `:129`) → `None`; URL deve ser de embed (YouTube) |
| `exibir` | varchar(20) NOT NULL | modo de mídia | `MediaMode` enum | `'Imagem'→Image`, `'Vídeo'→Video` (RN-003); outro valor → exceção; coerência `MediaRef`↔`MediaMode` (INV-CP-2) validada no mapper |

### 3.5 — Tabela `sobre` → BC Content Publishing / `AboutPage` (singleton) (`portfolio.sql:139-147`)

| Campo legado | Tipo legado | Conceito DDD | VO/Entity alvo | Regra de tradução |
|---|---|---|---|---|
| `id` | int(11) | singleton | `AboutPage.id = 1` fixo (INV-CP-1) | `CHECK (id = 1)`; mais de 1 linha no dump → exceção |
| `titulo` | varchar(50) NOT NULL | título | Title VO | validação |
| `subtitulo` | varchar(255) NULL | subtítulo | Subtitle VO (Option) | — |
| `descricao` | text NOT NULL | texto rico | `RichText` | sanitização; contém HTML de nicEdit com `<font>`/`<div>` (dump `:154`) — allowlist precisa cobrir o render atual ou converter (PEND-017) |
| `imagem` | varchar(100) NULL | mídia | `MediaRef` | coerente com `exibir` |
| `video` | varchar(100) NULL | embed | `EmbedUrl` | — |
| `exibir` | varchar(20) NOT NULL | modo | `MediaMode` | idem §3.4 |

### 3.6 — Tabela `trabalhos` → BC Catalog / `PortfolioItem` (`portfolio.sql:162-171`)

| Campo legado | Tipo legado | Conceito DDD | VO/Entity alvo | Regra de tradução |
|---|---|---|---|---|
| `id` | int(11) AI | identity | `PortfolioItem.id: i32` | preservar id |
| `titulo` | varchar(100) NOT NULL | título | `PortfolioTitle` (≤100) | validação |
| `descricao` | text NULL | texto rico | `RichText` (Option) | idem §3.4 (RN-011) |
| `imagem` | varchar(100) NOT NULL | mídia | `MediaRef::Image` | — |
| `video` | varchar(100) NULL | embed | `EmbedUrl` | `''` → `None` |
| `exibir` | varchar(20) NOT NULL | modo | `MediaMode` | idem §3.4 |
| `link` | varchar(100) NULL | link externo | `ExternalUrl` (Option) | `''` (dump `:178`) → `None`; validação de URL http(s) |
| `git` | varchar(100) NULL | repositório | `GitUrl` (Option) | `''` → `None`; alimenta o atributo `data-git` na apresentação |

### 3.7 — BC Contact

**Não há ACL de dados**: o legado não persiste mensagens (sem tabela). A tradução é apenas do formulário → `ContactMessage` (VO), feita no handler HTTP do alvo. O destinatário vem do `SiteSettings` do alvo (INV-CT-1) — nunca do request.

### 3.8 — BC Identity (import-only)

A leitura de `config.email`/`config.senha` acontece **apenas na importação** (§3.2) — depois do cutover da Fase 1 não há runtime legado de autenticação. Portanto: `IIdentityLegacyPort` existe **só dentro do `legacy-import`** (via `LegacyCredentialAdapter`/`LegacyCredentialMapper`), não como dependência de runtime do módulo.

---

## 4. Componentes da ACL por BC

| Port (trait, em `domain/ports/legacy.rs`) | Adapter (read/shadow) | Writer (sync pós-cutover) | Mapper | Consumidores | Existe da fase | Removido em |
|---|---|---|---|---|---|---|
| `IIdentityLegacyPort` | `LegacyCredentialAdapter` | — (nunca escreve no legado) | `LegacyCredentialMapper` | `legacy-import` | Fase 0 (import) | Fase 1 (após import validado) |
| `ISiteSettingsLegacyPort` | `LegacySiteSettingsAdapter` | `LegacySiteSettingsWriter` | `LegacySiteSettingsMapper` | shadow Fase 2a, sync Fase 2+ | Fase 2 | Fase 5 |
| `ICatalogLegacyPort` | `LegacyServiceAdapter`, `LegacyPortfolioItemAdapter` | `LegacyCatalogWriter` | `LegacyServiceMapper`, `LegacyPortfolioItemMapper` | shadow Fase 3a, sync Fase 3b+ | Fase 3 | Fase 5 |
| `IContentLegacyPort` | `LegacyBannerAdapter`, `LegacyAboutPageAdapter`, `LegacyTeamMemberAdapter` | `LegacyContentWriter` | `LegacyBannerMapper`, `LegacyAboutPageMapper`, `LegacyTeamMemberMapper` | shadow Fase 4a, sync Fase 4b+ | Fase 4 | Fase 5 |
| (não é port legado) `MediaStoragePort` ← `LegacySharedMediaStorage` | grava uploads no diretório legado (`sistema/img/*`, `img/logo.png`) | — | — | BCs de conteúdo na coexistência | Fase 2 | Fase 5 (substituído pelo storage final — PEND-004) |
| `ContactMessage` | sem componente legado (sem tabela) | — | handler HTTP | BC Contact | Fase 2 | — |

Detalhes de implementação:

- **Conexão MySQL do alvo**: usuário dedicado `migrator` com `SELECT` apenas (import/shadow); para os `*Writer` (replicação pós-cutover), usuário separado com `INSERT/UPDATE` **somente nas tabelas do BC replicado** (ex.: `migrator_sync_catalog` com acesso só a `servicos`/`trabalhos`) — princípio do menor privilégio limita o dano de um bug de sync.
- **Erros**: adapters retornam `shared_kernel::Result` com `DomainError::Infrastructure`; nenhuma falha de leitura legada vira panic; no Parallel Run, divergência vira item do relatório `legacy-replay`, não exceção.
- **Idempotência**: writers aplicam `INSERT … ON CONFLICT (id) DO UPDATE` (Postgres → MySQL via `REPLACE`/`INSERT … ON DUPLICATE KEY UPDATE`) — o sync pode ser re-executado sem dano.

---

## 5. Roteamento nginx de Cutover — Rotas Legadas vs `/api/*`

### 5.1 — Ponto de extensão (única alteração estrutural no nginx, Fase 0)

No `nginx/conf.d/default.conf` do compose legado (patch aprovado — PEND-M003):

```nginx
server {
    listen 80;
    # … bloco atual (root, error/access_log, fastcgi) preservado …

    # ponte de extensão do strangler (Fase 0):
    include /etc/nginx/strangler/*.conf;   # location blocks GERADOS pelo flagctl

    location /api/ {                       # API interna Rust (não há /api legado — delivery-inventory)
        proxy_pass http://rust-api:4000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-Proto $scheme;
    }

    location ~ \.php$ { /* inalterado */ }
    location / { try_files $uri $uri/ /index.php?$query_string; }  /* inalterado */
}
```

### 5.2 — Mecanismo das flags (`tools/flagctl.sh`)

- Tabela de rotas (abaixo) + estado das flags (arquivo `strangler/flags.env`) → gera `nginx/conf.d/strangler.conf` **AUTO-GENERADO** (cabeçalho "não editar");
- ordem de precedência do nginx resolvida por **`location =` (exato)** para URLs legadas e **`location ^~`** para prefixes novos do alvo — nada depende de regex legada (que continua valendo para os PHP não migrados);
- ativação: `flagctl on FF_CATALOG` → regenera → `nginx -t` → `nginx -s reload` (zero downtime);
- rollback: `flagctl off FF_CATALOG` → regenera → reload (segundos);
- toda location gerada inclui `proxy_connect_timeout`/`proxy_read_timeout` curtos e `proxy_intercept_errors on` com fallback: erro 5xx do Rust → **não** cai no PHP automaticamente (evita estado fantasma); o operador recebe alerta e decide rollback (mitigação de risco R-07).

### 5.3 — Tabela de rotas por fase

| Fase | Flag | Rota legada (URL PHP) | Método | Rota alvo (Rust) | location gerada (resumo) |
|---|---|---|---|---|---|
| 0 | — | (todas) | — | `/api/*` somente | `location /api/` (permanente) |
| 1 | `FF_AUTH` | `/sistema/`, `/sistema/index.php` | GET | `GET /sistema/` (login UI) | `location = /sistema/ { proxy_pass http://rust-api:4000/sistema/; }` |
| 1 | `FF_AUTH` | `/sistema/autenticar.php` | POST | `POST /api/auth/login` | `location = /sistema/autenticar.php { proxy_pass http://rust-api:4000/api/auth/login; }` |
| 1 | `FF_AUTH` | `/sistema/recuperar.php` | POST | `POST /api/auth/password-reset/request` | `location = /sistema/recuperar.php { … }` |
| 1 | `FF_AUTH` | `/sistema/painel/logout.php` | POST | `POST /api/auth/logout` | `location = /sistema/painel/logout.php { … }` |
| 2 | `FF_CONTACT` | `/enviar.php` | POST | `POST /api/contact` | `location = /enviar.php { proxy_pass http://rust-api:4000/api/contact; }` — **o form da home legada funciona sem alterar a home** |
| 2 | `FF_SETTINGS` | `/sistema/painel/index.php` | GET/POST | `/sistema/painel/config` | `location = /sistema/painel/index.php { proxy_pass http://rust-api:4000/sistema/painel/config; }` |
| 2 | `FF_SETTINGS` | `/sistema/painel/scripts/salvar-config.php` | POST | `PUT /api/admin/settings` | `location = /sistema/painel/scripts/salvar-config.php { … }` |
| 2 | `FF_SETTINGS` | `/sistema/painel/scripts/salvar-{servicos,trabalhos,equipe}.php` | POST | `PATCH /api/admin/settings/section-headings/{key}` | 3 locations exatas (títulos de seção — domínio Site Settings) |
| 3 | `FF_CATALOG` | `/sistema/painel/servicos.php`, `/sistema/painel/trabalhos.php` | GET | `/sistema/painel/services`, `/sistema/painel/portfolio` | 2 locations exatas |
| 3 | `FF_CATALOG` | `/sistema/painel/{servicos,trabalhos}/{listar,salvar,excluir}.php` | POST | `GET/POST/DELETE /api/admin/{services\|portfolio}[/{id}]` | `location ^~ /sistema/painel/servicos/ { proxy_pass … }` + idem (prefixos não colidem com `\.php$` legado por serem mais específicos) |
| 4 | `FF_CONTENT` | `/sistema/painel/banner.php`, `sobre.php`, `equipe.php` | GET | `/sistema/painel/{banner,about,team}` | 3 locations exatas |
| 4 | `FF_CONTENT` | `/sistema/painel/banner/{listar,salvar,excluir}.php`, `equipe/{…}.php`, `scripts/salvar-sobre.php` | POST | `/api/admin/{banners\|about\|team}` | prefixos/exatas conforme acima |
| 5 | `FF_HOME` | `/` (fallback `try_files … /index.php`) | GET | render público no alvo | `location / { proxy_pass http://rust-api:4000; }` — substitui o `try_files`; rotas legadas de painel viram `return 301` para as rotas novas |

### 5.4 — Pontes de coexistência (não são cutover, mas entram nas regras)

| Item | Mecanismo | Fase |
|---|---|---|
| Guard do painel PHP validando sessão do alvo | `auth-guard.php` (quick win P1) chama `GET /api/auth/session/verify` com segredo compartilhado quando `$_SESSION['nome']` vazio | Fase 1 |
| Uploads do alvo visíveis na home PHP | `LegacySharedMediaStorage` grava nos diretórios legados | Fase 2–4 |
| Espelhamento de dados | `LEGACY_SYNC_DIRECTION` (ver `migration-strategy.md` §7) | Fase 2–5 |

### 5.5 — Regras de ouro da ACL

1. Vocabulário legado (`Imagem`, `Vídeo`, `trabalhos`, `instagram`, `senha`) só existe dentro de `infrastructure/legacy/` — violação é erro de arquitetura no CI (clippy/arch lint).
2. Nenhum repositório do alvo consulta MySQL depois que o BC cutover (o writer de sync é o único autor legado, e só na direção alvo → legado).
3. Toda location gerada tem flag, dono, data e critério de remoção (PEND-M009).
4. A remoção da ACL (Fase 5) é verificável: `grep -r "legacy" crates/api/src/modules/` deve voltar vazio (exceto CHANGELOG/docs).

---

*ACL temporária — componentes removidos na Fase 5 da migração. Nenhum arquivo do legado foi alterado.*
