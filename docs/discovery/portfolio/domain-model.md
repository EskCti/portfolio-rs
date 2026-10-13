# Modelo de Domínio — Sistema Portfólio EskCti (preliminar)

> Modelo derivado do schema real (`scripts-data/portfolio.sql`), do código (`legacy-code-analysis.md`) e da análise DDD (`ddd-analysis.md`). **Preliminar** — será refinado por `req-ddd-modeling`. Nomenclatura de identificadores em inglês; termos do legado entre parênteses.

---

## Entidades por Bounded Context

### BC-001: Identity & Access

#### AdminUser

- id: integer (obrigatório) → candidato a VO: não (identity)
- email: Email (obrigatório) → candidato a VO: **sim**
- password_hash: PasswordHash (obrigatório) → candidato a VO: **sim**
- reset_token: PasswordResetToken? (opcional, alvo) → candidato a VO: **sim**
- reset_expires_at: DateTime? (opcional, alvo)
- Relações: nenhuma (contexto isolado)
- Aggregate Root: **sim**
- Regras de negócio internas: INV-IA-1 (hash obrigatório), INV-IA-2 (recuperação não revela existência nem envia senha)
- **Origem legado**: não existe tabela — credencial vive em `config.email`/`config.senha` (`portfolio.sql:55-56`, `autenticar.php:7`). No alvo: nova tabela `admin_user` (PEND-006).

### BC-002: Site Settings

#### SiteSettings (singleton)

- id: integer (fixo 1) 
- site_name: SiteName (obrigatório) → VO (legado: `nome` varchar 80)
- site_email: Email (obrigatório) → VO (legado: `email` varchar 50)
- phone: PhoneNumberBR? → VO (legado: `telefone` varchar 20)
- address: Address? → VO (legado: `endereco` varchar 100)
- theme_color: ThemeColor? → VO (legado: `cor` varchar 20)
- social_links: SocialLinks (5 URLs opcionais) → VO composto (legado: `instagram`=Github, `twitter`=Wakatime, `linkedin`, `facebook`, `youtube` — renomear, PEND-010)
- brand_assets: BrandAsset ×2 (logo, icone) → VO (legado: `logo`, `icone` varchar 80; caminho fixo RN-007)
- section_headings: SectionHeading ×4 (servicos, trabalhos, equipe, contato) → VO (legado: 8 colunas `titulo_*`/`subtitulo_*`)
- footer_text: FooterText? → VO (legado: `texto_rodape` varchar 1000)
- Relações: nenhum filho (row plana); consumida por todos os contexts de renderização
- Aggregate Root: **sim** (singleton — INV-SS-1)
- Regras de negócio internas: INV-SS-2 (sem credencial no alvo)
- **Origem legado**: tabela `config` (23 colunas, `portfolio.sql:52-76`); escrita global `UPDATE ... ` sem WHERE (RN-013).

### BC-003: Content Publishing

#### Banner

- id: integer (obrigatório)
- title: string(50)? → VO: BannerTitle (legado: `titulo`)
- subtitle: string(255)? → VO: BannerSubtitle (legado: `subtitulo`)
- image: ImageUpload/FileName (obrigatório) → VO: MediaRef (legado: `imagem` varchar 100; `sem-foto.jpg` default, RN-005)
- Relações: nenhuma FK
- Aggregate Root: **sim**
- Regras: RN-002 (se some se vazio), RN-010 (ordem desc)

#### AboutPage (singleton)

- id: integer (fixo 1)
- title: string(50) (obrigatório) → VO
- subtitle: string(255)? → VO
- rich_text: RichText (obrigatório) → VO (legado: `descricao` text com HTML do nicEdit — sanitizar, PEND-017)
- media: MediaRef (imagem OU video_url + mode) → VOs (legado: `imagem`, `video`, `exibir` varchar 20)
- Aggregate Root: **sim** (singleton — INV-CP-1)
- Regras: RN-003 (MediaMode), RN-012 (UPDATE sem WHERE)
- **Origem legado**: tabela `sobre` (`portfolio.sql:139-147`).

#### TeamMember

- id: integer (obrigatório)
- name: string(50) (obrigatório) → VO: PersonName
- role: string(50) (obrigatório) → VO: Role (legado: `cargo`)
- photo: FileName (obrigatório) → VO: MediaRef (legado: `imagem`)
- Aggregate Root: **sim**
- Regras: RN-002, RN-010 (ordem **asc**)
- **Origem legado**: tabela `equipe` (`portfolio.sql:91-96`).

### BC-004: Catalog

#### Service

- id: integer (obrigatório)
- title: string(100) (obrigatório) → VO
- rich_text: RichText (obrigatório) → VO (legado: `descricao` text)
- media: MediaRef + MediaMode → VO (legado: `imagem`, `video`, `exibir`)
- Aggregate Root: **sim**
- Regras: RN-002, RN-003, RN-010 (desc), INV-CAT-1/2
- **Origem legado**: tabela `servicos` (`portfolio.sql:114-121`).

#### PortfolioItem (legado: "trabalho")

- id: integer (obrigatório)
- title: string(100) (obrigatório) → VO
- rich_text: RichText? → VO (legado: `descricao` — nullable)
- media: MediaRef + MediaMode → VO
- external_url: ExternalUrl? → VO (legado: `link` varchar 100)
- git_url: GitUrl? → VO (legado: `git` varchar 100)
- Aggregate Root: **sim**
- Regras: idem Service + atributos de link
- **Origem legado**: tabela `trabalhos` (`portfolio.sql:162-171`).

### BC-005: Contact

#### ContactMessage (VO — não persiste)

- name: PersonName (obrigatório, min 4) → VO
- email: Email (obrigatório) → VO
- phone: PhoneNumberBR? → VO
- body: string (obrigatório) → VO: MessageBody
- **Origem legado**: form `index.php:451-498` → `enviar.php` (sem tabela).

---

## Diagrama de Aggregates

```
BC-001                          BC-002
┌─────────────────────┐         ┌──────────────────────────────┐
│ ▣ AdminUser (AR)    │         │ ▣ SiteSettings (AR, singleton)│
│  - Email            │         │  - SiteName, SiteEmail        │
│  - PasswordHash     │         │  - PhoneNumberBR, Address     │
│  - ResetToken?      │         │  - ThemeColor                 │
└─────────────────────┘         │  - SocialLinks (5×Url)        │
                                │  - BrandAsset (logo, icone)   │
BC-003                          │  - SectionHeading ×4          │
┌─────────────────────┐         │  - FooterText                 │
│ ▣ Banner (AR) ×N    │         └──────────────────────────────┘
│  - Title, Subtitle  │
│  - MediaRef         │         BC-004
├─────────────────────┐         ┌─────────────────────────────┐
│ ▣ AboutPage (AR,    │         │ ▣ Service (AR) ×N           │
│    singleton)       │         │  - Title, RichText          │
│  - RichText         │         │  - MediaRef + MediaMode     │
│  - MediaRef+Mode    │         ├─────────────────────────────┤
├─────────────────────┤  shared │ ▣ PortfolioItem (AR) ×N     │
│ ▣ TeamMember (AR)×N │◀───────▶│  - Title, RichText          │
│  - Name, Role       │ kernel  │  - MediaRef + MediaMode     │
│  - MediaRef         │  mídia  │  - ExternalUrl, GitUrl      │
└─────────────────────┘         └─────────────────────────────┘
        shared kernel de mídia: MediaMode · MediaRef · RichText · ImageUpload

BC-005
┌─────────────────────────────┐
│ ContactMessage (VO)         │──▶ Mailer (infra) + SiteEmail (BC-002)
└─────────────────────────────┘
```

---

## Mapeamento Entity ↔ Tabela (legado → alvo)

| Entity (alvo) | Tabela legado | Tabela sugerida (Postgres) | Observações |
|---|---|---|---|
| AdminUser | — (colunas em `config`) | `admin_user` | separar da config (PEND-006); `senha`→`password_hash` |
| SiteSettings | `config` | `site_settings` (row singleton) | remover colunas de credencial; renomear `instagram`→`github_url`, `twitter`→`wakatime_url` (PEND-010) |
| Banner | `banner` | `banners` | — |
| AboutPage | `sobre` | `about_page` (row singleton) | `exibir`→enum `media_mode` |
| TeamMember | `equipe` | `team_members` | — |
| Service | `servicos` | `services` | `exibir`→enum |
| PortfolioItem | `trabalhos` | `portfolio_items` | `exibir`→enum |
| ContactMessage | — | — (não persistir; opcional log) | decisão PEND-012 |
| MediaRef (VO) | colunas `imagem`/`video` | colunas `image_file`/`video_url` + `media_mode` | allowlist unificada (PEND-003) |

---

## Decisões de modelagem abertas (alimentam `req-ddd-modeling`)

1. SiteSettings/AboutPage como **row singleton** vs KV de settings (INV-SS-1/INV-CP-1).
2. BC-004 unificado (Services + Portfolio) vs dois BCs separados.
3. Formato do rich text no alvo (HTML sanitizado vs Markdown — PEND-017).
4. Hospedagem e naming das imagens no alvo (PEND-004/PEND-013) — hoje nome com timestamp+nome-original (RN-006).
5. Tratamento de dados legados corrompidos pelo workaround `**` (RN-011, PEND-009).
6. Charset `utf8mb4` e collation no Postgres (RNF-011).

---

*Modelo preliminar — nenhum arquivo do legado foi alterado.*
