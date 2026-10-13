# Notas Operacionais — Sistema Portfólio EskCti

**Fonte**: `ddd-strategic-model.md`, `ddd-tactical-model.md` + análises do legado (`analysis/legacy-code-analysis.md`, `analysis/architecture-assessment.md`)
**Data**: 2026-10-11
**Skills aplicadas**: `req-ddd-modeling` (Fase 3 — Operacional) + `architecture-assessment` (insumo)

---

## Topologia Recomendada

**DEC-005 — Monólito modular Rust (Cargo workspace), não microserviços**

| Decisão | Detalhe |
|---|---|
| **Contexto** | Alternativas: (a) monólito modular — 1 binário Axum com um módulo por BC; (b) microserviços — 5 serviços por BC |
| **Decisão** | **(a) Monólito modular**: Cargo workspace com `crates/shared-kernel` + `crates/api` (binário único, porta 4000) contendo `modules/<bc>/` — fronteiras de BC impostas por módulos e dependências declaradas, **não** por rede |
| **Motivação (dados do legado)** | Ver justificativa abaixo |
| **Impactos** | 1 deploy, 1 DB (Postgres com schema por BC), 1 pipeline CI; splitting futuro para serviços é viável porque os módulos já são fronteiras (os BCs não se comunicam por SQL compartilhado, apenas via contratos) |
| **Ações decorrentes** | Scaffold com `config-project-rs`/`config-shared-core-rs`; arquitetura lint via Cargo workspace deps + clippy (§11) |

### Justificativa com dados do legado

| Critério | Evidência do legado | Monólito modular | Microserviços |
|---|---|---|---|
| **Equipe** | Sistema de 1 dono/usuário único administrador (delivery-inventory); ~3.100 LOC PHP | Adequado — 1 dev opera tudo | Desproporcional: 5 serviços, 5 pipelines, 5 deploys para 1 operador |
| **Volume de domínio** | 6 tabelas, ~20 endpoints, 0 jobs/crons, 0 API pública, 0 mobile (delivery-inventory "Ausências relevantes") | 7 agregados cabem em 1 binário com folga | Overhead de rede/serviço sem carga que justifique |
| **Cadência de deploy** | Deploy único (docker compose, 1 imagem); mudança típica = atualizar conteúdo + pequenos ajustes | 1 pipeline atende | Nenhum BC tem ritmo de deploy divergente |
| **Escala** | Site institucional one-page com carga baixa e uniforme | 1 réplica resolve; cache de render suficiente | Escalar por BC não traz ganho (nenhum BC tem pico isolado) |
| **Maturidade** | Domínio em exploração (migração, decisões PEND-002..021 abertas) | Fronteiras nos módulos; extração possível depois | Fixar fronteiras de rede agora amplia o custo das pendências |
| **Dor real do legado = modularização, não distribuição** | Duplicação 6× upload / 4× CRUD / 6× guard (DT-007); `conexao.php` com fan-in ≈23 (DT-008); God Row `config` (DDD-003) | Resolve a causa: módulos por BC + shared kernel + 1 guard/middleware | Não resolve nada das dívidas — e adiciona malhas, contratos de rede, resiliência |
| **Operabilidade** | Zero CI/testes hoje (RNF-007) — alvo precisa nascer testável | `cargo test --workspace`, 1 serviço no docker-compose, 1 DB | 5+ containers, service mesh prematura |

> Alinhado ao guardrail da skill ("comece com monólito modular — só recomende microserviços com evidência") e à conclusão da avaliação de arquitetura (`architecture-assessment.md` §5: "monólito modular bem fatiado, não microserviços nem reescrita"). **Não há nenhuma evidência no legado que justifique distribuição** (sem cargas divergentes, sem times distintos, sem ritmos de deploy distintos).

---

## Análise das 4 Dimensões (Checklist de Viabilidade Holística)

### Riscos e Recomendações

**Pessoas (Organizações):**
O sistema é operado por **uma pessoa** (dono da consultoria) e mantido por um desenvolvedor solo. A stack-alvo Rust/Axum tem curva de aprendizado — mitigação: aderência estrita às skills `-rs` deste repositório (scaffolds, padrões Result, camadas) reduz a superfície de decisão. Risco de bus factor: as decisões deste modelo (DEC-001..007) são documentadas justamente para sobreviver a troca de mantenedor. Recomendação: **monólito modular** (acima) — complexidade adequada a equipe de 1-2 devs; microserviços superariam a capacidade de operação.

**Tecnologia (Informação e Tecnologia):**
- **Segurança/LGPD**: o legado tem credencial default `'123'` em texto puro (DT-003), 17 endpoints AJAX sem autenticação (DT-002), SQL injection (DT-001) e dump com senha versionado. O alvo resolve por modelagem: hash Argon2id (INV-IA-1), sessão centralizada, SQLx com query params, BC Identity separado (DEC-003). Mensagens de contato contêm **dados pessoais** (nome, e-mail, telefone) — se persistir log (PEND-021), aplicar retenção/limpeza e informar no rodapé/política.
- **Sustentabilidade**: PHP 8.0rc EOL + MySQL 5.7 sem patches (DT-013) — o corte para Rust+Postgres elimina a dívida de stack; charset `utf8mb4` nativo no Postgres fecha DT-014.
- **Dependências**: todas open-source (Axum, SQLx, Postgres) — sem tecnologia proprietária nem custo oculto.
- **Auditoria**: adicionar log estruturado das mutações do admin (use cases de escrita) — hoje zero rastro (guardrail de auditoria ausente no legado).

**Parceiros e Fornecedores:**
- **SMTP transacional** (PEND-002): único ponto de dependência externa real (contato + reset de senha). Risco: provider cai → visitante não recebe confirmação e admin não recupera senha. Mitigações: port `MailerPort` com adapter substituível (nenhum BC conhece o provedor), retry/log de falhas (INV-CT-2), e **caminho alternativo** de reset (dono acessa DB/console) já que há 1 admin. Definir SLA mín. do provedor escolhido antes do go-live.
- **YouTube** (URLs embed) e **WhatsApp** (link derivado): Separate Ways — indisponibilidade degrada a apresentação, não o sistema. Sem risco de dependência.
- **CDNs** (Bootstrap/jQuery legado): no alvo, minimizar dependência de CDN para o painel (self-host dos assets) reduz risco de supply-chain — decisão de delivery-profile.

**Fluxos de Valor e Processos:**
- O fluxo valor ponta-a-ponta é: **admin publica conteúdo → visitante vê → visitante envia contato → admin é notificado**. O gargalo real do legado não é manual, é de **confiança**: endpoints abertos (DEF-001), e-mail de contato silenciosamente perdido (DT-009) e senha em claro. A migração **elimina** esses gargalos; atenção para não criar "gargalo digital" novo: ex. CSRF/rate-limit no form de contato (spam) e feedback honesto de falha de e-mail (PEND-012).
- Estrangulamento incremental (RNF-012): ordem pela ponte de dados (Strangler Fig) na seção abaixo — cada corte é reversível e o site público permanece disponível.
- Automação a não reintroduzir: seed-em-request (DT-004) vira migração/seed explícito de inicialização; não copiar o guard 6× (1 middleware).

---

## Mapeamento BC → Módulo → Skills de scaffold

| BC | Módulo no código (alvo) | Schema Postgres | Skills de scaffold/implantação |
|---|---|---|---|
| (núcleo) | `crates/shared-kernel/` | — | `config-shared-core-rs` |
| (núcleo) | `crates/api/` (binário, router, middleware) | — | `config-project-rs` + `backend-controller-rs` |
| Identity & Access | `crates/api/src/modules/identity-access/` | `identity_access` | `config-new-module-rs`, `core-entity-rs`, `core-value-object-rs`, `core-repository-rs`, `core-use-case-rs`, `backend-data-rs`, `config-sqlx-rs` |
| Site Settings | `crates/api/src/modules/site-settings/` | `site_settings` | idem |
| Content Publishing | `crates/api/src/modules/content-publishing/` | `content_publishing` | idem + `core-domain-service-rs` (se surgir policy) |
| Catalog | `crates/api/src/modules/catalog/` | `catalog` | idem |
| Contact | `crates/api/src/modules/contact/` | — (sem tabela; log opcional) | `config-new-module-rs`, `core-value-object-rs`, `core-use-case-rs`, adapter `MailerPort` |

**Layout canônico por módulo** (skills-standards §9):

```
crates/api/src/modules/<bc>/
├── domain/
│   ├── entity.rs                  # ex.: Banner  →  crate::modules::content_publishing::domain::Banner
│   ├── value_objects/…            # ex.: media_mode.rs → …::domain::MediaMode
│   └── ports/repository.rs        # async_trait: BannerRepository
├── application/                   # use cases + dto.rs
├── infrastructure/persistence/    # BannerRepositorySqlx
└── interfaces/http/               # handlers.rs, routes.rs
```

Erros: `shared_kernel::Result<T>` com `Err(Vec<DomainError>)` (§5.1) — VOs acumulam todas as violações (`try_new` + `combine2`); handlers mapeiam para HTTP com `{ errors: [...] }`.

---

## Prioridade de Implementação (Strangler Fig)

Ordem por risco × dependência (base: dívidas críticas DT-002/DT-003; prerequisite do God Row):

| # | Épico/BC | Por quê primeiro | Corte Strangler |
|---|---|---|---|
| **EP-000** | Infra: workspace, Postgres, migrações, CI, docker, middleware de sessão | Solo de tudo; sem CI não há cobertura ≥95% | Novo app sobe em paralelo (porta 4000) |
| **EP-001** | **Identity & Access** | Fecha as dívidas críticas (DT-002/DT-003/RN-001); prerequisite de toda superfície admin | `/sistema/` (login/reset) passa a ser servido pelo app alvo |
| **EP-002** | **Site Settings** | Quebra o God Row (DDD-003) — prerequisite de Contact e dos títulos de Content/Catalog | `painel/index.php` (config) → rota alvo; seed explícito |
| **EP-003** | **Content Publishing** | Core; maior blocos de telas (C.2/C.3/C.6) + seções `#intro/#about/#team` | CRUDs do painel + render das seções |
| **EP-004** | **Catalog** | Core; reaproveita mídia já pronta no shared kernel | CRUDs C.4/C.5 + `#services/#portfolio` |
| **EP-005** | **Contact** | Pequeno; depende de SiteSettings (destino) + Mailer (PEND-002) | `enviar.php` → `POST /contact` |
| **EP-006** | Corte do legado | Home one-page 100% no alvo; desligar nginx/PHP do compose | remoção do monólito PHP |

Regra de cada épico (Epic DoD — §9 Rust): `cargo test --workspace` verde, cobertura ≥95% domain+application (`cargo llvm-cov`), E2E do fluxo crítico, CI verde + job `memory-check` (LeakSanitizer/`check-memory-rs.sh`).

---

## Integração, Conformidade e Evolução do Modelo

### Integração
- **Entre BCs**: dentro do monólito, chamada direta de use cases/app layer (ex.: Contact consulta `SiteSettingsRepository` do BC upstream via contrato público do módulo) — **sem** SQL cross-schema. O Published Language do Site Settings para os consumidores é o DTO/VO `SiteSettingsView`/`SectionHeading` (Conformist).
- **Legado ↔ alvo**: Strangler Fig com **schema Postgres próprio** (não compartilhar tabelas com o MySQL legado depois do corte). Migração de dados: script dedicado (strings `'Imagem'/'Vídeo'`→enum, `instagram`→`github_url`, `twitter`→`wakatime_url`, limpeza RN-011/`**` — PEND-009, charset utf8mb4 — RNF-011).
- **Externa**: `MailerPort` (SMTP/TLS configurável, log de falhas — RNF-013). Nenhuma outra integração.

### Conformidade
- **Segurança** (herdada crítica): hash Argon2id, sessão httpOnly/Secure, CSRF + rate-limit no form de contato e no login, prepared statements (SQLx), sanitização de RichText (PEND-017), upload por MIME+nome do servidor (fecha DT-005/RCE), HTTPS (legado só porta 80 — RNF-008).
- **LGPD**: dados de contato do visitante = dado pessoal; se houver log (PEND-021): finalidade declarada, retenção limitada, possibilidade de exclusão; formulário com aviso. Credencial do admin: nunca em dump versionado (rotacionar — PEND-015).
- **Secrets**: credenciais SMTP/DB via environment (docker secrets), nunca no repo (o dump do legado já expôs a senha — não repetir).

### Evolução do modelo
- **Gatilhos para reabrir o modelo**: (1) multi-usuário/roles → Identity cresce (sessions por usuário, permissões; today 1 admin — INV-IA-3); (2) blog/news → novo BC de publicação ou extensão de Content Publishing; (3) múltiplos sites/tenancy → Site Settings vira coleção e o singleton quebra; (4) histórico de versões de conteúdo → publicação versionada em Content/Catalog.
- **Gatilho para extrair microserviços**: só com evidência — ex.: precisar escalar o site público isolado do painel (então separar **render/public site** como serviço consumindo os mesmos contratos), ou time >5 devs com ownership por BC. Os módulos do monólito são extraíveis porque não há SQL compartilhado entre BCs.
- **Riscos de derivação a vigiar no CI**: import de `infrastructure` pelo `domain` (clippy/arch lint), schemas cross-BC, VOs duplicados em vez de shared-kernel.

---

## Pendências operacionais abertas (T07 — desta fase)

| ID | Descrição | Tipo | Impacto | Responsável | Status |
|---|---|---|---|---|---|
| PEND-022 | Definir estratégia de cache da home pública (render a cada request vs cache por invalidação via `SiteSettingsUpdated`/`AboutPageUpdated`) | Técnica | Médio — performance e consistência | Usuário | Aberta |
| PEND-023 | Definir política de CSRF/rate-limit no form de contato e no login (anti-spam/brute-force — não existiam no legado) | Regra/Segurança | Alto — spam e força bruta | Usuário | Aberta |
| PEND-024 | Definir retenção/limpeza de logs de contato e auditoria (LGPD) caso PEND-021 decida persistir | Conformidade | Médio | Usuário | Aberta |
| PEND-002 (revisitada) | Provedor SMTP transacional + credenciais em secrets | Técnica | Alto — bloqueia EP-005 | Usuário | Aberta |
| PEND-004 (revisitada) | Destino das imagens no alvo (filesystem do container vs S3) — define `MediaStoragePort` adapter | Técnica | Alto — bloqueia uploads em EP-003 | Usuário | Aberta |

---

*Notas operacionais — modelagem DDD concluída (estratégico + tático + operacional).*
