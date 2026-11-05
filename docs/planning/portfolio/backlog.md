# Backlog — Sistema Portfólio EskCti

**Baseado em**: `docs/discovery/portfolio/{requirements,screens,delivery-inventory}.md` + `docs/modeling/portfolio/ddd-tactical-model.md` + `docs/migration/portfolio/{migration-strategy,acl-design}.md`
**Análise DDD**: `docs/modeling/portfolio/ddd-strategic-model.md` + `ddd-tactical-model.md` (7 agregados, 5 BCs, 18 use cases)
**Data**: 2026-10-11
**Total**: 7 épicos (5 bounded contexts + 2 técnicos), 20 stories (US-000…US-019), 240 tasks
**Perfil de entrega**: `docs/planning/portfolio/delivery-profile.md`
**Stack**: Axum (Rust) :4000 · Leptos SSR :3000 (2 superfícies) · Mobile Nenhum · SQLx + Postgres — **fixa**

## Roadmap

### Release 0 — Bootstrap (Fase 0 da migração)

- EP-000 [TECH]: Bootstrap do workspace, infraestrutura strangler e segurança do legado

### Release 1 — Generic + Supporting (Fases 1–2)

- EP-001: Identity & Access
- EP-002: Site Settings
- EP-003: Contact

### Release 2 — Core com Parallel Run (Fases 3–4)

- EP-004: Catalog *(entregue antes de Content Publishing — ordem da migration-strategy §4)*
- EP-005: Content Publishing

### Release 3 — Cutover final (Fase 5)

- EP-006 [TECH]: Cutover do site público e desligamento do legado

---

## EP-000 [TECH]: Bootstrap, Infraestrutura Strangler e Segurança do Legado

**Descrição**: solo técnico do alvo (`~/Projetos/EskCti/portfolio-rs`) — Cargo workspace (shared-kernel + api Axum + web-leptos), Postgres/SQLx, Docker, CI, ponto de extensão nginx + flagctl + `legacy-import`, e patches de segurança aprovados no legado. Nenhum corte de rota (flags todas `off`).
**Tamanho**: G
**Dependências**: nenhuma
**Release**: 0
**OpenSpec**: mudança sugerida `bootstrap-portfolio-rs`

### US-000: Setup do workspace full-stack (Axum + Leptos + SQLx + Docker + CI)

> Como equipe técnica, quero o workspace Rust configurado com backend Axum, app Leptos SSR, Postgres/SQLx, Docker e CI, para que os épicos funcionais implementem domínio e telas sobre uma base consistente.

**Prioridade**: Must
**Estimativa**: 8 pontos
**Ref**: RNF-012, DEC-P01, DEC-P06
**Bloqueada por**: Nenhuma (pode começar)

**Critérios de Aceitação**:

- Dado o repositório `portfolio-rs` recém-criado, quando executado `cargo test --workspace`, então todos os crates compilam e os testes passam no CI.
- Dado o compose do alvo, quando `docker compose up`, então Postgres, API Axum (healthcheck `GET /health` em :4000) e app Leptos (:3000) sobem saudáveis.
- Dado o crate `shared-kernel`, quando publicado, então expõe `Result<T>`/`DomainError`, base de Entity e os VOs compartilhados `Email`, `PhoneNumberBr`, `PersonName`, `RichText`, `MediaMode`, `MediaRef`, `ImageFileName` (DEC-006 do modelo tático).
- Dado o CI, quando um PR é aberto, então rodam `fmt`, `clippy -D warnings`, `cargo test --workspace` e gate de cobertura ≥ 95% em `domain`+`application` (cargo llvm-cov).
- Dado o admin em `/sistema` no Leptos, quando acessado sem sessão, então o `AdminShell` redireciona para o login (estrutura pronta; auth vem em EP-001).

**Tasks (inside-out)**:

- [x] `infra:fullstack` Orquestrar bootstrap full-stack Rust (~1h)
  - **Agent:** `Config Project Full-Stack`
  - **Prompt:** "Configure o projeto portfolio-rs com Backend Axum (Rust) e Frontend Leptos SSR no mesmo workspace Cargo, sem mobile. Docker e CI/CD no bootstrap. Usar OpenSpec com mudança bootstrap-portfolio-rs."
- [x] `infra:setup` Bootstrap do backend Axum (workspace Cargo) (~2h)
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "Crie o Cargo workspace em ~/Projetos/EskCti/portfolio-rs com crates/shared-kernel, crates/api (Axum :4000, rota /health, layers) e crates/web-leptos como membro. Layout por módulo BC em crates/api/src/modules/<bc>/ conforme rust-namespace-layout."
- [x] `domain:shared` Criar shared kernel com primitivas e VOs de mídia (~3h)
  - **Agent:** `Config Shared Core (Rust)`
  - **Prompt:** "Configure crates/shared-kernel: Result<T> = Result<T, Vec<DomainError>>, trait Entity base, VOs Email (lowercase), PhoneNumberBr (com whatsapp_link() → 55+dígitos), PersonName (1-50), RichText (HTML sanitizado allowlist de tags — DEC-P05), MediaMode (Image|Video), MediaRef (Image(ImageFileName)|Video(EmbedUrl) com invariante de coerência), ImageFileName (allowlist png|jpg|jpeg|gif|webp, MIME via finfo, nome gerado no servidor, placeholder sem-foto.jpg)."
- [x] `infra:migration` Configurar SQLx + Postgres e schemas por BC (~2h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Configure SQLx + Postgres no compose do alvo com DATABASE_URL; crie migrations iniciais com schemas identity_access, site_settings, catalog, content_publishing, contact; sqlx::migrate! no boot da API; timezone UTC nos timestamptz."
- [x] `infra:setup` Bootstrap do app Leptos SSR (~2h)
  - **Agent:** `Config Project (Leptos)`
  - **Prompt:** "Bootstrap crates/web-leptos com cargo-leptos e Tailwind v4 apontando para http://localhost:4000 (API_BASE_URL). Duas superfícies no mesmo app: rotas públicas (one-page) e /sistema (admin)."
- [x] `infra:shell-web` Shell admin Leptos (AdminShell) (~2h)
  - **Agent:** `Config Shared Web (Leptos)`
  - **Prompt:** "Inicialize o shared web Leptos (theme fuchsia, mode dark) e integre o AdminShell em app.rs: sidebar com links Configurações, Banner, Sobre, Serviços, Trabalhos, Equipe e Sair; topbar; placeholder de página de login em /sistema."
- [x] `infra:docker` Dockerfiles multi-stage de produção (~1h)
  - **Agent:** `Config Docker (Rust)`
  - **Prompt:** "Crie Dockerfiles multi-stage para api Axum e app Leptos (SSR) + docker-compose.prod.yml com Postgres; healthchecks; imagens finais sem toolchain."
- [x] `infra:cicd` Pipeline CI/CD GitHub Actions (~2h)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "CI em PR: cargo fmt --check, cargo clippy --workspace -- -D warnings, cargo test --workspace, gate coverage ≥95% domain+application via cargo llvm-cov, job arch-lint verificando deps do workspace (domain só depende de shared-kernel) e job memory-check. CD em main: build Docker."
- [x] `test:e2e` Smoke E2E do bootstrap (~1h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Crie E2E com tower::oneshot/reqwest: GET /health retorna 200 e rotas /sistema e / respondem (shell/home placeholder). Smoke de composição docker compose up + curl."
- [x] `quality:ci-verify` Validar pipeline CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Push de PR de bootstrap: validar fmt, clippy -D warnings, test, coverage e arch-lint verdes. Corrigir falhas."
- [x] `quality:memory-leak` Verificar vazamento de memória (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode bash config-cicd-rs/scripts/check-memory-rs.sh após test:e2e. Corrija Arc/tasks/pools se houver vazamento. Confirme job memory-check no CI."

### US-001: Infraestrutura do Strangler Fig (flagctl + nginx + legacy-import)

> Como técnico de migração, quero o ponto de extensão do nginx, o flagctl e a ferramenta `legacy-import`, para cortar rotas BC a BC com rollback em segundos e importar dados com relatório de exceções.

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: RNF-012, DEC-P03, DEC-P04, PEND-M002
**Bloqueada por**: US-000

**Critérios de Aceitação**:

- Dado o `nginx/conf.d/default.conf` do compose legado com `include /etc/nginx/strangler/*.conf;` e `location /api/` → `rust-api:4000`, quando `nginx -t`, então a config é válida e o legado continua servindo tudo (flags `off`).
- Dado o `tools/flagctl.sh`, quando executado `flagctl on FF_AUTH`, então gera as `location` exatas no `strangler.conf` (AUTO-GENERADO), valida com `nginx -t` e recarrega com zero downtime; `flagctl off` reverte em segundos.
- Dado o bin `legacy-import` (crates/migration-tool), quando executado `--dry-run` contra o MySQL (usuário somente-SELECT), então emite relatório de exceções por linha sem gravar nada no Postgres.
- Dado o usuário `migrator` do MySQL, quando concedido, então possui apenas `GRANT SELECT ON portfolio.*`.
- Toda flag gerada tem dono, data e critério de remoção no arquivo de flags (PEND-M009).

**Telas e fluxos (web)**: não aplicável (operação técnica via CLI/nginx; nenhuma superfície web).

**Tasks (inside-out)**:

- [x] `infra:setup` Criar tabela de rotas/flags e tools/flagctl.sh (~2h)
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "Crie tools/flagctl.sh (on|off|list) com tabela das 6 flags (FF_AUTH, FF_SETTINGS, FF_CONTACT, FF_CATALOG, FF_CONTENT, FF_HOME) mapeando URLs legadas PHP → rotas alvo Rust; gera nginx/conf.d/strangler.conf com cabeçalho AUTO-GENERADO usando location = (exatas) e ^~ (prefixos novos); inclui proxy_connect_timeout/read_timeout curtos e proxy_intercept_errors on (5xx do Rust NÃO cai no PHP)."
- [x] `infra:setup` Patch de extensão do nginx + rede compose (~2h)
  - **Agent:** `Config Docker (Rust)`
  - **Prompt:** "No compose legado (apenas infra, com aprovação — anexo a decisão), adicione include /etc/nginx/strangler/*.conf no server :80, location /api/ → proxy_pass http://rust-api:4000 com headers X-Real-IP/X-Forwarded-Proto, rede compartilhada com o compose do portfolio-rs (resolver PEND-M002). Preservar blocos PHP/try_files intactos."
- [ ] `infra:persistence` Bin legacy-import com mappers da ACL (~3h) *(adiado em 2026-10-30 — fora do escopo da change ep-000)*
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Crie crates/migration-tool com bin legacy-import: driver MySQL somente-SELECT + Postgres, modos --dry-run/--phase/--full, consome os LegacyXxxMapper da ACL (por fase), roda setval das sequences após load, relata exceções (URL inválida, ''→NULL, '**' suspeto, charset) por execução."
- [ ] `test:e2e` Smoke do flagctl e do legacy-import (~1h) *(flagctl/nginx validado em `scripts/flagctl-smoke.sh` e `scripts/flagctl-nginx-smoke.sh`; parte legacy-import adiada)*
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Teste: flagctl on/off regenera o strangler.conf e o nginx aceita (nginx -t em container staging); legacy-import --dry-run contra dump de teste emite relatório e não grava (checar Postgres vazio)."
- [x] `quality:ci-verify` Validar CI após tools (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Adicione job de CI que roda shellcheck no flagctl.sh e valida compilação do crates/migration-tool."
- [ ] `quality:memory-leak` Verificar migration-tool (~30min) *(adiado junto com o legacy-import)*
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode bash config-cicd-rs/scripts/check-memory-rs.sh cobrindo também o bin legacy-import com carga de teste pequena."

### US-002: Patches de segurança do legado (P1 guard, P2 prepared statements, P8 hash+token)

> Como dono do sistema, quero aplicar os quick-wins de segurança no legado enquanto a migração ocorre, para eliminar a exposição pública confirmada (endpoints sem autenticação, SQL injection, credencial em texto puro).

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: DEF-001, DEF-003, RN-001, RN-008, RN-015, PEND-014, PEND-015, PEND-M003
**Bloqueada por**: Nenhuma — **requer aprovação explícita do usuário (PEND-M003) antes do início**
**Ressalva T07**: patches aplicados apenas após aprovação; rollback por git revert.

**Critérios de Aceitação**:

- Dado o painel PHP patchado com P1 (`sistema/painel/auth-guard.php` central), quando um endpoint AJAX de mutação/listagem é chamado sem sessão, então retorna 401/redirect (fecha DEF-001).
- Dado o código patchado com P2, quando há parâmetros em queries, então todos usam prepared statements/`PDO::prepare` (fecha SQL injection — DT-001).
- Dado P8, quando o operador loga, então a senha é verificada via hash (Argon2id no alvo / compat legada), a recuperação envia token com expiração e uso único em vez de senha em claro, e a credencial `'123'` é rotacionada (fecha RN-015/PEND-015).
- Dado o smoke test manual aprovado (login, CRUD banner, excluir, contato), quando executado após os patches, então todos os fluxos do painel continuam funcionando.

**Telas e fluxos (web)**: não aplicável (modifica código legado existente — telas B.1/B.2/C.1–C.7 preservam comportamento; fluxos 2/3/4/5 de `requirements.md` devem continuar operacionais).

**Tasks (inside-out)**:

- [x] `infra:setup` P1 — guard central de sessão (~2h)
  - **Agent:** `Config Project (Rust)` *(sem skill PHP equivalente — aplicar manualmente conforme prompt; revisar diff)*
  - **Prompt:** "Substituir as 6 cópias do guard em sistema/painel/*.php por include de sistema/painel/auth-guard.php (checa $_SESSION['nome']; sem sessão → redirect ../index.php). Aplicar também nos endpoints AJAX (listar/salvar/excluir/scripts): sem sessão → 401 JSON/redirect. Smoke test manual obrigatório."
- [x] `infra:setup` P2 — prepared statements (~3h)
  - **Agent:** `Config Project (Rust)` *(manual — legado PHP; seguir risks.md §3)*
  - **Prompt:** "Converter todas as queries com concatenação de input em PDO::prepare/execute nos endpoints AJAX e enviar.php/recuperar.php/autenticar.php. Manter comportamento HTTP idêntico. Smoke test manual."
- [x] `infra:setup` P8 — hash de senha + token de recuperação (~3h)
  - **Agent:** `Config Project (Rust)` *(manual — legado PHP)*
  - **Prompt:** "Deixar de enviar a senha em texto claro por e-mail: gerar token aleatório com expiração e uso único (tabela ou arquivo), e-mail com link. Rotacionar credencial '123' (PEND-015) e remover senha do dump versionado. Login passa a comparar hash."
- [x] `test:e2e` Smoke manual pós-patches (~1h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Roteiro de verificação curl+navegador: login OK/falha, CRUD banner completo, exclusão, form contato, recuperação de senha com token; endpoints AJAX sem cookie → 401; queries com aspas não quebram. Registrar evidências."
- [x] `quality:ci-verify` Registrar verificação e rollback (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Documentar commits dos patches no legado com mensagem convencional, checklist de rollback por git revert e data de aplicação (fechando PEND-M003/PEND-015 com evidência)."

---

## EP-001: Identity & Access

**Bounded Context**: BC-001 (Generic)
**Descrição**: Credencial do administrador única do sistema — login, sessão por cookie httpOnly, recuperação de senha por token (nunca em claro) e troca de senha. Quebra o God Row: `config.email`/`config.senha` migram para tabela `identity_access.admin_user` com Argon2id (DEC-P06).
**Tamanho**: M
**Dependências**: EP-000
**Release**: 1 (Fase 1 da migração — cutover via `FF_AUTH`)

### US-003: Login do administrador com sessão httpOnly e middleware de guarda

> Como operador do painel, quero autenticar-me com e-mail e senha em `/sistema/` e ter minha sessão validada por middleware, para acessar com segurança as telas administrativas.

**Prioridade**: Must
**Estimativa**: 8 pontos
**Ref**: RF-012, RF-025, RN-001 (substituída por INV-IA-1), INV-IA-1, INV-IA-3
**Bloqueada por**: US-000, US-001, US-002

**Critérios de Aceitação**:

- Dado cadastro `admin_user` com e-mail normalizado e hash Argon2id, quando `POST /api/auth/login` com credenciais corretas, então retorna sessão em cookie `rs_session` httpOnly/secure com expiração e redireciona para `/sistema/painel`.
- Dado credenciais incorretas, quando o login é tentado, então retorna erro genérico "Dados Incorretos" (sem revelar qual campo falhou) e não cria sessão.
- Dado acesso a `/sistema/painel/*` sem sessão válida, quando a rota é requisitada, então o middleware Axum redireciona para `/sistema/` (guard única — elimina as 6 cópias legadas, DT-007).
- Dado o guard PHP patchado (P1), quando o operador está logado no alvo, então `GET /api/auth/session/verify` (protegido por segredo compartilhado) valida o cookie `rs_session` e as páginas PHP restantes aceitam a sessão (ponte de coexistência).
- Dado usuário em `/sistema` no Leptos, quando submete e-mail+senha válidos, então navega ao painel; quando inválidos, então vê mensagem de erro no form (sem `alert()` de JS — comportamento legado não replicado).
- Dado o import inicial, quando `legacy-import --phase 1` roda, então `config.email` → `AdminUser.email` (lowercase) e `config.senha` → hash Argon2id **no ato** (texto puro nunca entra no Postgres); coluna legada `senha` vira campo morto.

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/` (B.1) | Operador | login e-mail+senha | `POST /api/auth/login` | Sim |
| `/sistema/painel/*` (guard) | Operador | acesso autenticado | middleware sessão + `GET /api/auth/session/verify` | Não |

**Navegação**: menu público "Área Restrita" → `/sistema/`; sem sessão em `/sistema/painel/*` → redirect `/sistema/`; sucesso → `/sistema/painel` (Configurações).

**Entidades / use cases UI**: `LoginVm { email, password }` → `LoginUseCase` via `AuthHttpRepository`; logo de `SiteSettings` no card de login.

**Tasks (inside-out)**:

- [x] `infra:setup` Scaffold do módulo identity-access (~1h)
  - **Agent:** `Config New Module (Rust)`
  - **Prompt:** "Crie o módulo crates/api/src/modules/identity-access/ com camadas domain/application/infrastructure/interfaces::http vazias conforme rust-namespace-layout."
- [x] `domain:vo` Criar VOs PasswordHash, SessionToken, PasswordResetToken (~2h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie PasswordHash (Argon2id hash/verify; proibido armazenar/comparar texto puro — INV-IA-1), SessionToken (token opaco aleatório, expiração) e PasswordResetToken (32 bytes, uso único, expiração) em identity-access::domain."
- [x] `domain:entity` Criar entidade AdminUser (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie a entidade AdminUser (aggregate root): id UUID, email: Email, password_hash: PasswordHash, reset_token: Option<PasswordResetToken>, reset_expires_at, status. Método Create() com Result<T>. Exatamente 1 admin ativo (INV-IA-3)."
- [x] `domain:repository` Criar ports AdminUserRepository e PasswordResetTokenRepository (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Crie traits async_trait: AdminUserRepository {find_by_email, find_by_id, save, update_password, attach_reset_token} e PasswordResetTokenRepository {store, consume} em domain/ports."
- [x] `app:dto` Criar LoginInput/Output e SessionOutDto (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie LoginInDto {email, password} e LoginOutDto {session_token, expires_at} para AuthenticateAdmin."
- [x] `app:usecase` Criar AuthenticateAdmin (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie AuthenticateAdminUseCase: normaliza email, busca AdminUser, verifica Argon2id, gera SessionToken, retorna LoginOutDto ou DomainError::InvalidCredentials (mensagem genérica — INV-IA-2)."
- [x] `infra:migration` Migration admin_user + índices (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Crie migration identity_access: tabela admin_user (id uuid pk, email varchar(50) unique not null, password_hash text not null, reset_token, reset_expires_at, status, created_at/updated_at timestamptz UTC) e tabela password_reset_token."
- [x] `infra:persistence` AdminUserRepositorySqlx + PasswordResetTokenRepositorySqlx (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente os repositórios SQLx nos schemas identity_access; Dbo separado do domínio com mapeadores ToDomain/FromDomain; consume do token marca uso único transacionalmente."
- [x] `infra:persistence` Import inicial da credencial via legacy-import (~1h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Adicione ao legacy-import a fase 1: lê config.email/config.senha pelo LegacyCredentialAdapter/Mapper, normaliza lowercase, hasheia Argon2id no ato, grava admin_user; relata exceção se e-mail inválido. Texto puro nunca persiste."
- [x] `interface:controller` POST /api/auth/login + middleware de sessão + session/verify (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie rotas: POST /api/auth/login (AuthenticateAdmin, seta cookie httpOnly/secure rs_session), middleware Axum de sessão aplicado a /sistema/painel/* (redirect /sistema/ sem sessão) e GET /api/auth/session/verify protegido por segredo (ponte com o guard PHP P1)."
- [x] `interface:entity` Criar LoginVm no Leptos (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie LoginVm { email, password } com Result compartilhado, espelhando o LoginInDto do backend, em web-leptos entity."
- [x] `interface:usecase` Criar LoginUseCase no Leptos (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie LoginUseCase injetando IAuthRepository; retorna Result e trata 401 como erro de credenciais."
- [x] `interface:repository` Criar AuthHttpRepository no Leptos (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Crie AuthHttpRepository implementando IAuthRepository: POST /api/auth/login preservando o corpo JSON {errors:[...]}; map DTO→Vm; catch → Result.err."
- [x] `interface:page` Criar página de login /sistema (~2h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Crie a página /sistema com card de login (logo, email, senha, botão Login, link Recuperar Senha) dentro do AdminShell; sucesso → redirect /sistema/painel; erro → mensagem inline."
- [x] `interface:form-web` Criar LoginForm (~1h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Crie LoginForm com validação client (email required, senha required) injetando LoginUseCase; exibe erros de negócio do Result (sem alert JS)."
- [x] `test:unit-web` Testes do LoginUseCase Leptos (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie testes do LoginUseCase com AuthRepository mockado: sucesso, 401 e falha de rede → Result.err."

### US-004: Logout do painel

> Como operador, quero encerrar minha sessão com o botão Sair, para proteger o painel em máquinas compartilhadas.

**Prioridade**: Must
**Estimativa**: 2 pontos
**Ref**: RF-024
**Bloqueada por**: US-003

**Critérios de Aceitação**:

- Dado operador autenticado, quando `POST /api/auth/logout`, então a sessão é invalidada, o cookie `rs_session` é limpo e há redirect para `/sistema/`.
- Dado operador em `/sistema/painel` com sessão expirada, quando acessa qualquer tela, então é redirecionado ao login (já coberto pelo middleware — regressão monitorada).

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel` — botão Sair (C.7) | Operador | logout | `POST /api/auth/logout` | Não |

**Navegação**: Sair → `/sistema/` (login).

**Entidades / use cases UI**: `LogoutUseCase` via `AuthHttpRepository`.

**Tasks (inside-out)**:

- [x] `app:usecase` Criar LogoutUseCase (~1h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie LogoutUseCase que invalida a sessão atual do token (repositório de sessão) e prepara limpeza do cookie."
- [x] `interface:controller` POST /api/auth/logout (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie POST /api/auth/logout (autenticado): chama LogoutUseCase, expira cookie rs_session, 204."
- [x] `interface:usecase` LogoutUseCase Leptos (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie LogoutUseCase frontend chamando IAuthRepository::logout e redirecionando para /sistema/."
- [x] `interface:repository` Extender AuthHttpRepository com logout (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Adicione logout() ao AuthHttpRepository: POST /api/auth/logout; tratar falha como erro recuperável."
- [x] `test:unit-web` Testes do LogoutUseCase Leptos (~30min)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Teste logout com repo mockado: sucesso redireciona; falha exibe estado de erro."

### US-005: Recuperação de senha por token (solicitação + confirmação)

> Como operador, quero recuperar meu acesso esquecendo a senha, recebendo por e-mail um link de redefinição de uso único — sem que o sistema reveja minha identidade nem envie a senha em claro.

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: RF-013, RN-008 (substituída por INV-IA-2), INV-IA-2, PEND-M005
**Bloqueada por**: US-003

**Critérios de Aceitação**:

- Dado o modal em `/sistema/`, quando o operador submete um e-mail (existe ou não), então a resposta é sempre a mensagem genérica "Se o e-mail existir, você receberá instruções" (fecha INV-IA-2 — sem "Email não Cadastrado!!").
- Dado e-mail cadastrado, quando a solicitação processa, então é gerado `PasswordResetToken` (32 bytes, expiração, uso único) e um e-mail é enviado via `MailerPort` com link `/sistema/recuperar/{token}` — a senha em claro nunca é enviada (RN-008 eliminada).
- Dado o link com token válido e não expirado, quando `POST /api/auth/password-reset/confirm` com nova senha, então a senha é re-hasheada, o token é consumido (uso único) e `PasswordResetCompleted` é emitido (log de auditoria).
- Dado token inválido/expirado/já usado, quando confirmado, então retorna erro claro "link inválido ou expirado" e instrução para solicitar novo.
- Dado o usuário em `/sistema/recuperar/{token}` no Leptos, quando submete nova senha válida, então vê sucesso e é levado ao login; senha inválida (vazia) exibe erro no form.
- Dado o procedimento de emergência (PEND-M005), quando documentado, então há reset via console SQL para destravar operador (rollback Fase 1).

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/` — modal Recuperar Senha (B.2) | Operador | pede token | `POST /api/auth/password-reset/request` | Sim |
| `/sistema/recuperar/{token}` (nova) | Operador | define nova senha | `POST /api/auth/password-reset/confirm` | Sim |

**Navegação**: modal do login → feedback genérico; e-mail → `/sistema/recuperar/{token}` → sucesso → `/sistema/`.

**Entidades / use cases UI**: `PasswordResetRequestVm { email }`, `PasswordResetConfirmVm { token, new_password }` → `RequestPasswordResetUseCase`/`ConfirmPasswordResetUseCase` via `AuthHttpRepository`.

**Tasks (inside-out)**:

- [x] `domain:entity` Estender AdminUser com attach/consume de reset (~1h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Adicione a AdminUser os métodos request_reset(token) e confirm_reset(new_hash) invalidando token anterior e emitindo PasswordResetRequested/PasswordResetCompleted (3 domain events)."
- [x] `app:dto` Criar DTOs de reset (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie PasswordResetRequestInDto {email} e PasswordResetConfirmInDto {token, new_password}."
- [x] `app:usecase` Criar RequestPasswordReset (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie RequestPasswordResetUseCase: resposta sempre genérica (INV-IA-2); se e-mail existir, gera token, persiste e despacha e-mail via MailerPort com link de reset. Nunca logar o token."
- [x] `app:usecase` Criar ConfirmPasswordReset (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie ConfirmPasswordResetUseCase: valida/consome token (uso único, expiração), hasheia nova senha Argon2id, atualiza AdminUser, emite PasswordResetCompleted."
- [x] `infra:migration` Ajustes de colunas de reset (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Garanta colunas reset_token/reset_expires_at em admin_user e tabela password_reset_token com uso único (índice + constraint)."
- [x] `infra:persistence` Estender repositórios para reset (~1h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente attach_reset_token e consume (transacional, marca usado) em AdminUserRepositorySqlx/PasswordResetTokenRepositorySqlx."
- [x] `infra:persistence` Adapter MailerPort (SMTP) (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Crie MailerPort no domínio Contact/Identity (port compartilhada) e adapter SMTP/TLS configurável por env (PEND-002 — provider a definir; usar lettre). Logar falhas (INV-CT-2 aplicável)."
- [x] `interface:controller` Rotas de reset (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Crie POST /api/auth/password-reset/request (sempre 200 genérico) e POST /api/auth/password-reset/confirm com validação de token; GET /sistema/recuperar/{token} servido pelo Leptos."
- [x] `interface:entity` VMs de reset no Leptos (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie PasswordResetRequestVm e PasswordResetConfirmVm."
- [x] `interface:usecase` Use cases UI de reset (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie RequestPasswordResetUseCase e ConfirmPasswordResetUseCase frontend via IAuthRepository."
- [x] `interface:repository` Extender AuthHttpRepository (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Adicione requestPasswordReset/confirmPasswordReset ao AuthHttpRepository preservando contrato {errors:[...]}."
- [x] `interface:page` Modal B.2 + página /sistema/recuperar/{token} (~2h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Implemente o modal Recuperar Senha na página de login (feedback genérico verde/vermelho) e a página de confirmação com form nova senha e estados de token inválido/expirado."
- [x] `interface:form-web` Forms de reset (~1h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Forms: modal {email required}; confirmação {new_password required min 8, confirmação}; exibem erros do Result."
- [x] `test:unit-web` Testes UI de reset (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Testes dos use cases UI de reset com repo mockado: feedback genérico, token inválido, sucesso."
- [x] `test:e2e` E2E do fluxo de recuperação (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E (tower/reqwest + mailer fake): request com e-mail inexistente → 200 genérico; request válido → token no mailer fake; confirm → senha trocada, reuso do token falha; expiração falha."

### US-006: Troca de senha autenticada (ChangePassword)

> Como operador autenticado, quero alterar minha senha de dentro do painel, mantendo-a forte e sem depender do e-mail de recuperação.

**Prioridade**: Should
**Estimativa**: 3 pontos
**Ref**: INV-IA-1, domínio `ChangePassword`
**Bloqueada por**: US-003

**Critérios de Aceitação**:

- Dado operador autenticado, quando `POST /api/auth/change-password` com senha atual correta e nova senha válida, então a senha é re-hasheada e `PasswordChanged` é emitido.
- Dado senha atual incorreta, quando tenta trocar, então retorna erro sem alterar nada.
- Dado o painel, quando não há tela dedicada no legado, então é criada entrada no menu do `AdminShell` (Configurações → Segurança) com form funcional.

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/security` (nova) | Operador | trocar senha | `POST /api/auth/change-password` | Sim |

**Navegação**: sidebar AdminShell → Segurança.

**Entidades / use cases UI**: `ChangePasswordVm { current_password, new_password }` → `ChangePasswordUseCase` via `AuthHttpRepository`.

**Tasks (inside-out)**:

- [x] `app:usecase` Criar ChangePassword (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie ChangePasswordUseCase: valida senha atual via verify, hasheia nova, persiste, emite PasswordChanged."
- [x] `interface:controller` POST /api/auth/change-password (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Rota autenticada POST /api/auth/change-password (middleware de sessão) chamando ChangePasswordUseCase."
- [x] `interface:entity` ChangePasswordVm (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie ChangePasswordVm { current_password, new_password }."
- [x] `interface:usecase` ChangePasswordUseCase UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Crie use case UI com IAuthRepository::changePassword."
- [x] `interface:repository` Extender AuthHttpRepository (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Adicione changePassword ao AuthHttpRepository."
- [x] `interface:page` Página Segurança (~1h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Crie /sistema/painel/security no AdminShell com form de troca de senha e feedback de sucesso/erro."
- [x] `interface:form-web` ChangePasswordForm (~1h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Form com confirmação de nova senha e erros do Result."
- [x] `test:unit-web` Testes UI (~30min)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Teste use case UI: sucesso, senha atual errada, rede falha."

**Fechamento do épico EP-001**:

- [x] `test:unit` Testes unitários de VO/entidades/use cases (~3h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Crie testes para PasswordHash/SessionToken/PasswordResetToken, AdminUser e os 5 use cases (AuthenticateAdmin, Logout, RequestPasswordReset, ConfirmPasswordReset, ChangePassword). Mock dos repositories. Cobrir fluxo feliz, INV-IA-1/2/3 e erros."
- [x] `test:coverage` Cobertura ≥95% domain+application (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Execute cargo llvm-cov; ajuste até ≥95% em domain+application do módulo identity-access."
- [x] `test:e2e` E2E do módulo (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E HTTP: login OK/falha, guard 401 em /sistema/painel, logout, change-password; ponte session/verify."
- [x] `quality:ci-verify` CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Validar fmt, clippy -D warnings, test, coverage ≥95%, arch-lint no módulo."
- [x] `quality:memory-leak` Memória (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Rode bash config-cicd-rs/scripts/check-memory-rs.sh após test:e2e; corrija Arc/tasks."
- [x] `infra:strangler` Cutover FF_AUTH + sync de credencial (~2h)
  - Executado em 2026-11-05 com upstream por rota (web `rust-web:3000` vs API `rust-api:4000`), proxy `/auth/`/`/pkg/` no nginx legado e ponte de sessão validada; observar 7 dias e remover a flag após 30 dias estáveis.
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "flagctl on FF_AUTH: locations = /sistema/, =/sistema/index.php, =/sistema/autenticar.php, =/sistema/recuperar.php, =/sistema/painel/logout.php → Rust. Checklist de exit criteria da Fase 1 (7 dias, grep sem leitura de config.senha, CI ≥95%)."

---
## EP-002: Site Settings

**Bounded Context**: BC-002 (Supporting)
**Descrição**: quebra do God Row `config` (23 colunas) no agregado singleton `SiteSettings` — identidade, contatos, redes (com renomeação semântica instagram→github, twitter→wakatime — RN-014), tema, títulos de seção, rodapé e brand assets. Credencial NÃO migra para cá (INV-SS-2).
**Tamanho**: M
**Dependências**: EP-001
**Release**: 1 (Fase 2 — cutover via `FF_SETTINGS`)

### US-007: Consulta das configurações do site (GetSiteSettings + import/sync)

> Como sistema, quero carregar o singleton SiteSettings a partir do Postgres (e espelhá-lo para o MySQL durante a coexistência), para que o painel e o render usem sempre a fonte da verdade do alvo.

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: RF-011, RF-009, RF-010, RN-009, RN-013, RN-014, INV-SS-1..4
**Bloqueada por**: US-000

**Critérios de Aceitação**:

- Dado o Postgres com a linha singleton (CHECK id=1), quando `GET /api/admin/settings` é chamado autenticado, então retorna `SiteSettingsOutDto` com todas as seções públicas (sem credencial — INV-SS-2).
- Dado o import (`legacy-import --phase 2`), quando roda, então as 22 colunas públicas de `config` viram `SiteSettings` (God Row dividida pelo mapper DEC-003; URLs inválidas → None + relatório de exceção; `instagram`→`github_url`, `twitter`→`wakatime_url`).
- Dado o telefone preenchido, quando o domínio deriva o link, então `whatsapp_link()` retorna `https://api.whatsapp.com/send?phone=55<digitos>` (INV-SS-3).
- Dado o sync `target_to_legacy` ativo após cutover, quando settings mudam no alvo, então a tabela `config` do MySQL é atualizada (on-change ≤ 1 min) — coluna `senha` nunca sincronizada.
- Dado o admin em `/sistema/painel/config`, quando carrega, então o form exibe os atuais valores (sem campo de senha — DT-003 não replicado).

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/config` (C.1 — carga inicial) | Operador | visualizar config | `GET /api/admin/settings` | Sim (em US-008) |
| `#bottom-widget` / rodapé / tema (EP-006) | Visitante | render público | leitura do agregado | Não |

**Navegação**: sidebar AdminShell → Configurações.

**Entidades / use cases UI**: `SiteSettingsVm` (espelho do form C.1 sem senha) → `GetSiteSettingsUseCase` via `SiteSettingsHttpRepository`.

**Tasks (inside-out)**:

- [ ] `infra:setup` Scaffold do módulo site-settings (~1h)
  - **Agent:** `Config New Module (Rust)`
  - **Prompt:** "Crie crates/api/src/modules/site-settings/ com camadas vazias."
- [ ] `domain:vo` VOs do BC SiteSettings (~3h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie SiteName (1-80), Address (≤100, Option), ThemeColor (hex #RRGGBB, placeholder #00c1c1), SectionHeading {title, subtitle opcional} + enum SectionKey {Services, Portfolio, Team, Contact}, FooterText (≤1000), SocialLinks {facebook, github, wakatime, linkedin, youtube — todas Option<Url> renomeadas (RN-014)}, BrandAsset {logo, icone: ImageFileName PNG}."
- [ ] `domain:entity` Criar entidade SiteSettings (singleton) (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie SiteSettings (aggregate root, id fixo 1, CHECK): site_name, site_email, phone, address, theme_color, social_links, section_headings (4), footer_text, brand_assets. Métodos update(...)/update_section_heading(key)/update_brand_assets() preservando INV-SS-1..4."
- [ ] `domain:repository` Port SiteSettingsRepository (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Trait async_trait SiteSettingsRepository {load_singleton, save (com lock/transação)}."
- [ ] `app:dto` SiteSettingsIn/OutDto (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie SiteSettingsOutDto (todos os campos públicos) e UpdateSiteSettingsInDto (US-008)."
- [ ] `app:usecase` Criar GetSiteSettings (~1h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie GetSiteSettingsUseCase retornando SiteSettingsOutDto do singleton (erro se ausente após import)."
- [ ] `infra:migration` Migration site_settings (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Tabela site_settings.site_settings (id=1 CHECK, colunas públicas, social_links JSONB ou 5 colunas, section_headings, brand_assets, timestamptz)."
- [ ] `infra:persistence` SiteSettingsRepositorySqlx + LegacySiteSettingsAdapter/Mapper/Writer (~3h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente o repositório SQLx (singleton com lock) e a ACL: LegacySiteSettingsAdapter (leitura MySQL), LegacySiteSettingsMapper (God Row → SiteSettings + exceções), LegacySiteSettingsWriter (UPDATE config sincronizado, sem senha) para o sync target_to_legacy."
- [ ] `infra:persistence` Fase 2 do legacy-import (~1h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Adicione --phase 2 ao legacy-import usando o LegacySiteSettingsMapper: 22 colunas → site_settings; relatório de exceções."
- [ ] `interface:controller` GET /api/admin/settings (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "GET /api/admin/settings (autenticado via middleware) → GetSiteSettingsUseCase."
- [ ] `interface:entity` SiteSettingsVm (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie SiteSettingsVm espelhando o OutDto (sem senha)."
- [ ] `interface:usecase` GetSiteSettingsUseCase UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Use case UI de carga do singleton."
- [ ] `interface:repository` SiteSettingsHttpRepository (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "GET /api/admin/settings preservando {errors:[...]}."
- [ ] `test:unit-web` Testes UI de carga (~30min)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Teste carga com repo mockado e estado de erro."

### US-008: Edição das configurações gerais (UpdateSiteSettings)

> Como operador, quero editar as configurações gerais do site (identidade, contatos, redes, cor, rodapé) em `/sistema/painel/config`, para manter o site atualizado sem tocar em código.

**Prioridade**: Must
**Estimativa**: 8 pontos
**Ref**: RF-019, RF-011, RF-010, RN-007, RN-013, RN-014, INV-SS-1, INV-SS-2
**Bloqueada por**: US-007, US-003

**Critérios de Aceitação**:

- Dado o form C.1 válido, quando salva, então `PUT /api/admin/settings` persiste o singleton, emite `SiteSettingsUpdated` e reflete no render público (tema/rodapé/widgets) em ≤ 1 min (via sync legado durante coexistência).
- Dado campo inválido (cor fora de hex, e-mail inválido, redes com URL inválida), quando salva, então retorna a lista de erros por campo exibida no form (padrão Result múltiplo — skills-standards §5.1).
- Dado o form, quando carrega, então **não há campo de senha** (credencial sai do settings — INV-SS-2/DT-003).
- Dado renomeação semântica, quando o operador edita, então os campos aparecem como **Github** e **Wakatime** (RN-014 resolvida no alvo).
- Dado o endereço vazio, quando salvo, então widget de endereço fica oculto no público (condicional RN-009/INV-SS-4).

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/config` (C.1) | Operador | editar nome, email, telefone, endereco, 5 redes, cor, titulo/subtitulo_contato, texto_rodape | `PUT /api/admin/settings` | Sim |

**Navegação**: sidebar → Configurações; guarda de sessão (EP-001).

**Entidades / use cases UI**: `SiteSettingsVm` → `UpdateSiteSettingsUseCase` via `SiteSettingsHttpRepository`.

**Tasks (inside-out)**:

- [ ] `app:usecase` Criar UpdateSiteSettings (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie UpdateSiteSettingsUseCase: valida VOs, atualiza singleton, persiste, emite SiteSettingsUpdated; retorna erros múltiplos por campo."
- [ ] `interface:controller` PUT /api/admin/settings (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "PUT autenticado mapeando corpo para UpdateSiteSettingsInDto; 200 com SiteSettingsOutDto; 422 com {errors:[...]}."
- [ ] `interface:usecase` UpdateSiteSettingsUseCase UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Use case UI de update com validação por campo."
- [ ] `interface:repository` Estender SiteSettingsHttpRepository (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Adicione update() com PUT preservando contrato de erros."
- [ ] `interface:page` Página C.1 completa (~3h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Preencha /sistema/painel/config: seções Identidade (nome, email), Contato (telefone, endereco), Redes (github, wakatime, linkedin, facebook, youtube), Aparência (cor com preview), Rodapé (titulo/subtitulo_contato, texto_rodape). Sem campo de senha. Feedback de sucesso/erro por seção."
- [ ] `interface:form-web` SiteSettingsForm (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Form com validações (email, ThemeColor hex, URLs) e exibição de erros do Result por campo."
- [ ] `test:unit-web` Testes do form/use case UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Testes: salvar com sucesso, erros por campo, falha de rede."

### US-009: Edição dos títulos de seção (UpdateSectionHeading)

> Como operador, quero editar os títulos/subtítulos das seções Serviços, Trabalhos, Equipe e Contato a partir das telas de conteúdo, para manter os textos do site sem sair do fluxo de trabalho.

**Prioridade**: Must
**Estimativa**: 3 pontos
**Ref**: RF-020, RN-013
**Bloqueada por**: US-007

**Critérios de Aceitação**:

- Dado o form de títulos em C.4/C.5/C.6, quando salva, então `PATCH /api/admin/settings/section-headings/{key}` atualiza apenas o `SectionHeading` correspondente no agregado SiteSettings (fronteira preservada — persistência no BC Site Settings, UI nas telas de conteúdo).
- Dado chave desconhecida, quando chamada, então retorna 404 com erro claro.
- Dado o sync ativo, quando títulos mudam, então o form legado `salvar-{servicos,trabalhos,equipe}.php` (via location FF_SETTINGS) continua refletindo na home legada.

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/services` — form de seção (C.4) | Operador | títulos seção serviços | `PATCH /api/admin/settings/section-headings/services` | Sim |
| `/sistema/painel/portfolio` — form de seção (C.5) | Operador | títulos seção trabalhos | `PATCH …/portfolio` | Sim |
| `/sistema/painel/team` — form de seção (C.6) | Operador | títulos seção equipe | `PATCH …/team` | Sim |
| `/sistema/painel/config` (C.1 — contato) | Operador | títulos seção contato | `PUT /api/admin/settings` | Sim |

**Navegação**: forms no topo das telas de CRUD (C.4/C.5/C.6); persistência cross-BC na camada de apresentação.

**Entidades / use cases UI**: `SectionHeadingVm { key, title, subtitle }` → `UpdateSectionHeadingUseCase` via `SiteSettingsHttpRepository`.

**Tasks (inside-out)**:

- [ ] `app:usecase` Criar UpdateSectionHeading (~1h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie UpdateSectionHeadingUseCase: valida SectionKey, atualiza o heading no singleton, persiste."
- [ ] `interface:controller` PATCH section-headings/{key} (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "PATCH autenticado /api/admin/settings/section-headings/{key}; 404 para chave inválida."
- [ ] `interface:entity` SectionHeadingVm (~30min)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie SectionHeadingVm { key, title, subtitle }."
- [ ] `interface:usecase` UpdateSectionHeadingUseCase UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Use case UI com ISettingsRepository::updateSectionHeading."
- [ ] `interface:repository` Estender SiteSettingsHttpRepository (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Adicione updateSectionHeading(key) com PATCH."
- [ ] `interface:form-web` SectionHeadingForm reutilizável (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Componente de form (titulo, subtitulo) usável nas telas C.4/C.5/C.6 com feedback por resultado JSON (não string mágica — DT-016)."
- [ ] `test:unit-web` Testes UI (~30min)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Teste update de heading e chave inválida."

### US-010: Upload de logo e ícone (UploadBrandAsset)

> Como operador, quero enviar o logo e o ícone do site (PNG) pela tela de configurações, para manter a marca atualizada com paridade visível no legado durante a migração.

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: RF-019, RF-021, RN-004, RN-007, INV-SS-2
**Bloqueada por**: US-007, US-003

**Critérios de Aceitação**:

- Dado upload de PNG válido (allowlist única + MIME via finco, INV-SS-2/INV-CP-5), quando salva, então `MediaStoragePort` grava no caminho legado (`img/logo.png`, `img/icone.png` — `LegacySharedMediaStorage`, RN-007) e atualiza `BrandAsset`.
- Dado arquivo não-PNG ou MIME divergente, quando enviado, então retorna erro por campo no form (fecha PEND-003 com allowlist única).
- Dado o card de login e o site legado, quando logo muda, então ambos exibem o novo arquivo (paridade de coexistência).
- **Não replicar**: senha preenchida no form (DT-003) nem sobrescrevimento silencioso sem validação (DT-005 legado).

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/config` (C.1 — campos logo/icone) | Operador | upload PNG | `POST /api/admin/settings/brand-assets` | Sim |

**Navegação**: mesma tela C.1; preview após upload.

**Entidades / use cases UI**: `BrandAssetVm { logo, icon }` → `UploadBrandAssetUseCase` via `SiteSettingsHttpRepository` (multipart).

**Tasks (inside-out)**:

- [ ] `app:usecase` Criar UploadBrandAsset (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie UploadBrandAssetUseCase: valida PNG (allowlist+MIME), gera nome no servidor, grava via MediaStoragePort, atualiza BrandAsset no singleton."
- [ ] `infra:persistence` LegacySharedMediaStorage (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente MediaStoragePort com adapter LegacySharedMediaStorage gravando em img/logo.png e img/icone.png do volume legado (visível ao nginx PHP durante coexistência)."
- [ ] `interface:controller` POST brand-assets (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "POST autenticado multipart /api/admin/settings/brand-assets; valida ContentType; 422 com {errors}."
- [ ] `interface:entity` BrandAssetVm (~30min)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie BrandAssetVm { logo, icon }."
- [ ] `interface:usecase` UploadBrandAssetUseCase UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Use case UI com upload via FormData e progresso."
- [ ] `interface:repository` Estender SiteSettingsHttpRepository (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Adicione uploadBrandAsset (multipart) preservando {errors}."
- [ ] `interface:form-web` Campos de upload com preview (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Inputs file (accept=.png) com preview de logo/ícone e erro por campo."
- [ ] `test:unit-web` Testes UI de upload (~30min)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Teste upload válido, arquivo rejeitado e falha de rede."

**Fechamento do épico EP-002**:

- [ ] `test:unit` Testes do BC SiteSettings (~3h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Testes de todos os VOs (ThemeColor, SocialLinks com renomeação, SectionHeading/Key...), SiteSettings e use cases (Get/Update/UpdateSectionHeading/UploadBrandAsset) com mocks; invariantes INV-SS-1..4."
- [ ] `test:coverage` ≥95% domain+application (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "cargo llvm-cov; ajustar até ≥95%."
- [ ] `test:e2e` E2E do módulo (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: GET/PUT settings, PATCH headings, upload multipart; diff-render da home (tema/rodapé/widgets) sem divergência vs legado."
- [ ] `quality:ci-verify` CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Validar pipeline completo no módulo."
- [ ] `quality:memory-leak` Memória (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "check-memory-rs.sh pós-e2e."
- [ ] `infra:strangler` Cutover FF_SETTINGS + sync target_to_legacy (~2h)
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "flagctl on FF_SETTINGS: =/sistema/painel/index.php → /sistema/painel/config; =…/salvar-config.php → PUT /api/admin/settings; 3 locations exatas para salvar-{servicos,trabalhos,equipe}.php → PATCH headings. Ativar LEGACY_SYNC_DIRECTION=target_to_legacy (config 22 colunas, sem senha). Exit criteria Fase 2."

---

## EP-003: Contact

**Bounded Context**: BC-005 (Supporting)
**Descrição**: envio do formulário público de contato (`#contact`) para o e-mail do site via `MailerPort` SMTP — sem persistência (sem tabela legada; PEND-021 opcional futura). Fecha header-injection (DT-010) e falha silenciosa (DEF-003/PEND-012).
**Tamanho**: P
**Dependências**: EP-002 (precisa `site_email` do SiteSettings)
**Release**: 1 (Fase 2 — cutover via `FF_CONTACT`)

### US-011: Envio da mensagem de contato pelo site público

> Como visitante, quero enviar minha mensagem pelo formulário de contato do site, recebendo confirmação real de que ela foi entregue ao dono do site.

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: RF-007, RF-008, RN-008, DT-009, DT-010, DEF-003, INV-CT-1..3, DEC-P08
**Bloqueada por**: US-007

**Critérios de Aceitação**:

- Dado o form `#contact` válido (nome ≥ 4, email válido, telefone opcional, mensagem não vazia — validação **server-side** INV-CT-3), quando `POST /api/contact`, então a mensagem é enviada via `MailerPort` para o `site_email` do SiteSettings (**nunca** `From:` do visitante — fecha DT-010/header-injection) e o visitante vê "Enviado com Sucesso!".
- Dado o envio falhar (SMTP indisponível), quando responde, então o visitante vê mensagem de erro (fecha PEND-012/DEF-003 — não sucesso silencioso) e a falha é logada (INV-CT-2).
- Dado campos inválidos submetidos via curl (sem client-side), quando POST, então retorna 422 com `{errors:[...]}` por campo (fecha DEF-003 de validação client-only).
- Dado o cutover `FF_CONTACT`, quando `=/enviar.php` é apontado ao Rust, então o form da home legada funciona **sem alterar a home**.
- Dado usuário no form público Leptos, quando submete, então vê estados idle/submitting/success/error (padrão Result múltiplo).

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/` — seção `#contact` (A.2) | Visitante | enviar mensagem | `POST /api/contact` | Sim |

**Navegação**: âncora `#contact` na home; sem autenticação (endpoint público com rate limit futuro).

**Entidades / use cases UI**: `ContactFormVm { name, email, phone, message }` → `SendContactMessageUseCase` via `ContactHttpRepository`.

**Tasks (inside-out)**:

- [ ] `infra:setup` Scaffold do módulo contact (~1h)
  - **Agent:** `Config New Module (Rust)`
  - **Prompt:** "Crie crates/api/src/modules/contact/ (domínio sem agregado — VO + use case; processo transacional)."
- [ ] `domain:vo` Criar ContactMessage e MessageBody (~1h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie MessageBody (não vazio, ≤4000) e ContactMessage (composição PersonName ≥4 validado server-side, Email, Option<PhoneNumberBr>, MessageBody) — INV-CT-3."
- [ ] `app:dto` ContactInDto (~30min)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie ContactInDto { name, email, phone: Option, message }."
- [ ] `app:usecase` Criar SendContactMessage (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie SendContactMessageUseCase: valida ContactMessage, resolve destinatário via GetSiteSettings (site_email — INV-CT-1, nunca do request), monta EmailMessage, envia via MailerPort; sucesso → ContactMessageSent, falha → log + DomainError::Infrastructure (INV-CT-2/DEC-P08)."
- [ ] `infra:persistence` Garantir MailerPort/SMTP (compartilhado com EP-001) (~1h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Confirme o adapter SMTP/TLS (lettre, env-configurável — PEND-002) registrado no DI do Axum para o módulo contact; mailer fake para testes/E2E."
- [ ] `interface:controller` POST /api/contact (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Rota pública POST /api/contact: 200 sucesso, 422 {errors:[...]}, 502 falha de envio com mensagem amigável."
- [ ] `interface:entity` ContactFormVm (~30min)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie ContactFormVm { name, email, phone, message }."
- [ ] `interface:usecase` SendContactMessageUseCase UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Use case UI com estados idle/submitting/success/error."
- [ ] `interface:repository` ContactHttpRepository (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "POST /api/contact preservando {errors:[...]}; erros de rede → Result.err."
- [ ] `interface:page` Seção #contact na home (~2h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Implemente a seção #contact da one-page Leptos (título/subtítulo de SiteSettings) com o form e feedback inline (sucesso/falha)."
- [ ] `interface:form-web` ContactForm (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Form com validações espelhando o server (nome min 4, email, mensagem required) e mensagens de erro por campo."
- [ ] `test:unit-web` Testes UI do form (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Testes: sucesso, 422 com erros por campo, falha 502, rede."
- [ ] `test:unit` Testes do use case backend (~1h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "Teste SendContactMessage com mailer fake e settings mock: destino = site_email; inválidos → 422; falha mailer → erro logado."
- [ ] `test:coverage` ≥95% domain+application (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "cargo llvm-cov no módulo contact."
- [ ] `test:e2e` E2E do contato (~1h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E: POST /api/contact válido → mailer fake recebe; inválido → 422; mailer quebrado → 502."
- [ ] `quality:ci-verify` CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Validar pipeline."
- [ ] `quality:memory-leak` Memória (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "check-memory-rs.sh."
- [ ] `infra:strangler` Cutover FF_CONTACT (~1h)
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "flagctl on FF_CONTACT: =/enviar.php → POST /api/contact. Form da home legada passa a ser atendido pelo Rust sem alterar a home."

---

## EP-004: Catalog

**Bounded Context**: BC-004 (Core)
**Descrição**: `Service` e `PortfolioItem` — os CRUDs de serviços e trabalhos com mídia alternável (imagem/vídeo), rich text e links externos/git. Parallel Run obrigatório (shadow + diff-render + replay) antes do cutover `FF_CATALOG`.
**Tamanho**: G
**Dependências**: EP-002
**Release**: 2 (Fase 3 — 2 sprints + 1 sprint de Parallel Run)

### US-012: CRUD de Serviços

> Como operador, quero criar, editar e excluir serviços (título, descrição rica, imagem ou vídeo) em `/sistema/painel/services`, para alimentar a seção de serviços do site.

**Prioridade**: Must
**Estimativa**: 8 pontos
**Ref**: RF-016, RF-004, RF-023, RN-003, RN-004, RN-005, RN-006, RN-010, RN-011 (eliminada), INV-CAT-1..4
**Bloqueada por**: US-000

**Critérios de Aceitação**:

- Dado serviço válido (título ≤100, rich text sanitizado, MediaMode coerente com MediaRef — INV-CAT-1), quando cria/edita, então persiste e aparece na listagem (ordem desc — INV-CAT-4) e na seção `#services` (render em EP-006).
- Dado `exibir = Vídeo`, quando salva sem URL de embed, então retorna erro (INV-CAT-1 — coerência obrigatória).
- Dado upload de imagem, quando enviado, então usa allowlist única + MIME + nome do servidor (INV-CAT-3; `LegacySharedMediaStorage` em `sistema/img/servicos/` durante coexistência) e `sem-foto.jpg` como placeholder (RN-005).
- Dado excluir, quando confirmado, então remove registro e arquivo órfão.
- Dado usuário em `/sistema/painel/services`, quando opera, então vê listagem paginada/busca + modal criar/editar + confirmação de exclusão com feedback por JSON (não string mágica — DT-016).
- Descrições com aspas/HTML são exibidas **literalmente** via escape correto (INV-CAT-2 — workaround `**` do RN-011 eliminado no alvo).
- Títulos de seção da tela delegam a `UpdateSectionHeading` (EP-002).

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/services` (C.4) | Operador | CRUD serviços + títulos da seção | `GET/POST/PUT/DELETE /api/admin/services[/{id}]` + `PATCH …/section-headings/services` | Sim |

**Navegação**: sidebar → Serviços; modal CRUD; modal exclusão.

**Entidades / use cases UI**: `ServiceVm { id, title, rich_text, media_mode, video_url, image }` → `ListServicesUseCase`/`CreateServiceUseCase`/`UpdateServiceUseCase`/`DeleteServiceUseCase` via `ServiceHttpRepository`; componente de CRUD por mídia compartilhado (elimina duplicação DT-007).

**Tasks (inside-out)**:

- [ ] `infra:setup` Scaffold do módulo catalog (~1h)
  - **Agent:** `Config New Module (Rust)`
  - **Prompt:** "Crie crates/api/src/modules/catalog/ com camadas vazias."
- [ ] `domain:vo` VOs ServiceTitle, ExternalUrl, GitUrl (~1h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "Crie ServiceTitle/PortfolioTitle (≤100), ExternalUrl e GitUrl (URL http(s) válida, Option)."
- [ ] `domain:entity` Criar entidade Service (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie Service (aggregate root): id, title, rich_text, media: MediaRef + media_mode; Create() com Result<T> validando INV-CAT-1."
- [ ] `domain:repository` Port ServiceRepository (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Trait ServiceRepository {list_desc, find_by_id, save, delete_by_id}."
- [ ] `app:dto` ServiceIn/OutDto (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "Crie CreateServiceInDto/UpdateServiceInDto e ServiceOutDto."
- [ ] `app:usecase` Use cases CRUD de Service (~3h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Crie CreateService/UpdateService/DeleteServiceUseCases com validações de mídia (INV-CAT-1), RichText sanitizado (DEC-P05) e media storage para imagem."
- [ ] `app:query` ListServicesQuery (~1h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Crie ListServicesQuery retornando página de ServiceOutDto ordenada desc (INV-CAT-4)."
- [ ] `infra:migration` Migration catalog.services (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Tabela catalog.services (id identity preservando legado, titulo, descricao text, media_mode, imagem, video, created/updated)."
- [ ] `infra:persistence` ServiceRepositorySqlx + LegacyServiceAdapter/Mapper (~3h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Repositório SQLx com Dbo; ACL: LegacyServiceAdapter (SELECT MySQL), LegacyServiceMapper ('Imagem'/'Vídeo' → MediaMode, ''→None, relatório '**'), e fase 3 do legacy-import."
- [ ] `interface:controller` Rotas /api/admin/services (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "GET (lista paginada), POST (201), PUT /{id}, DELETE /{id} autenticados; erros 422 {errors:[...]}."
- [ ] `interface:entity` ServiceVm (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Crie ServiceVm."
- [ ] `interface:usecase` Use cases UI de Service (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "List/Create/Update/Delete ServiceUseCases via IServiceRepository."
- [ ] `interface:repository` ServiceHttpRepository (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "ServiceHttpRepository CRUD + upload de mídia preservando {errors:[...]}."
- [ ] `interface:page` Página C.4 (~3h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "/sistema/painel/services: form de títulos (SectionHeadingForm), listagem paginada com busca, modais criar/editar/excluir; componente de CRUD por mídia compartilhado."
- [ ] `interface:form-web` ServiceForm (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Form com título, rich text (sanitizado), select exibir (Imagem/Vídeo), URL vídeo condicional, upload de foto; erros por campo."
- [ ] `test:unit-web` Testes UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Testes CRUD UI com repo mockado."
- [ ] `test:e2e` E2E + diff-render parcial (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "E2E CRUD services via HTTP; seed diff-render da seção #services (shadow — US-017)."

### US-013: CRUD de Trabalhos (PortfolioItem)

> Como operador, quero gerenciar trabalhos do portfólio (título, descrição, mídia, link externo e repositório git), para alimentar o grid de portfólio com links e atributo GitHub.

**Prioridade**: Must
**Estimativa**: 8 pontos
**Ref**: RF-017, RF-005, RN-003, RN-004, RN-005, RN-010, RN-011 (eliminada), INV-CAT-1..4
**Bloqueada por**: US-012 (componente de CRUD por mídia compartilhado)

**Critérios de aceitação**:

- Dado trabalho válido, quando cria/edita, então persiste com `link`/`git` opcionais validados como URL http(s) (`Option<ExternalUrl>`/`Option<GitUrl>` — `''` → None) e aparece no grid `#portfolio` (render EP-006) com atributo `data-git`.
- Dado `exibir = Vídeo`, quando salva, então coerceência INV-CAT-1 validada.
- Dado ordenação pública, quando lista, então desc (INV-CAT-4).
- Dado usuário em `/sistema/painel/portfolio`, quando opera, então usa o mesmo padrão C.4 + campos extras link/git; lightbox de pré-visualização de imagem/vídeo.
- Exclusão remove registro e arquivo; feedback por JSON.

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/portfolio` (C.5) | Operador | CRUD trabalhos + títulos | `GET/POST/PUT/DELETE /api/admin/portfolio[/{id}]` + `PATCH …/section-headings/portfolio` | Sim |

**Navegação**: sidebar → Trabalhos; modais idênticos a C.4.

**Entidades / use cases UI**: `PortfolioItemVm { … + external_url, git_url }` → use cases UI via `PortfolioHttpRepository`.

**Tasks (inside-out)**:

- [ ] `domain:entity` Criar entidade PortfolioItem (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Crie PortfolioItem (aggregate root): id, title, rich_text, media, external_url: Option<ExternalUrl>, git_url: Option<GitUrl>; Create() com Result<T>."
- [ ] `domain:repository` Port PortfolioItemRepository (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Trait PortfolioItemRepository {list_desc, find_by_id, save, delete_by_id}."
- [ ] `app:dto` PortfolioItemIn/OutDto (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "DTOs de entrada/saída com links opcionais."
- [ ] `app:usecase` Use cases CRUD de PortfolioItem (~3h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Create/Update/Delete PortfolioItemUseCases (mídia + links)."
- [ ] `app:query` ListPortfolioItemsQuery (~1h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Lista paginada desc."
- [ ] `infra:migration` Migration catalog.portfolio_item (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Tabela catalog.portfolio_item (id preservado, titulo, descricao, media_mode, imagem, video, link, git, timestamps)."
- [ ] `infra:persistence` PortfolioItemRepositorySqlx + LegacyPortfolioItemAdapter/Mapper (~3h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Repositório + ACL (mapa acl-design §3.6) + sync writer e fase 3 do import."
- [ ] `interface:controller` Rotas /api/admin/portfolio (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "CRUD autenticado /api/admin/portfolio."
- [ ] `interface:entity` PortfolioItemVm (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Vm com links."
- [ ] `interface:usecase` Use cases UI (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "CRUD UI via IPortfolioRepository."
- [ ] `interface:repository` PortfolioHttpRepository (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "CRUD HTTP + mídia."
- [ ] `interface:page` Página C.5 (~3h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "/sistema/painel/portfolio com SectionHeadingForm, listagem, modais (incl. lightbox de preview e campos link/git)."
- [ ] `interface:form-web` PortfolioItemForm (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Form + campos link/git validados como URL."
- [ ] `test:unit-web` Testes UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "CRUD UI tests."

### US-014: Parallel Run e cutover do Catalog (FF_CATALOG)

> Como técnico de migração, quero rodar o Parallel Run do catálogo (shadow read, diff-render, replay) e cortar as rotas para o alvo, garantindo paridade antes de inverter a fonte da verdade.

**Prioridade**: Must
**Estimativa**: 8 pontos
**Ref**: RNF-012, migration-strategy §5 Fase 3, PEND-008, PEND-009
**Bloqueada por**: US-012, US-013
**Ressalva T07**: exit criteria exige 7 dias sem divergência (PEND-M008).

**Critérios de Aceitação**:

- Dado `SHADOW_RENDER_CATALOG=on` + sync `legacy_to_target`, quando o MySQL muda, então o Postgres é atualizado (≤ 1 min) e os VMs do alvo montam a partir do Postgres.
- Dado o job `diff-render`, quando roda diário, então compara snapshots de `#services`/`#portfolio` e listagens legado vs alvo e reporta divergências; 7 dias limpos exigidos (PEND-M008).
- Dado o job `legacy-replay`, quando roda, então relê tabelas pelo ACL e detecta linhas divergentes.
- Dado `flagctl on FF_CATALOG`, quando ativo, então admin de serviços/trabalhos opera 100% no alvo e a sync inverte para `target_to_legacy`; uploads novos ficam visíveis na home legada (LegacySharedMediaStorage).
- Dado rollback, quando `flagctl off FF_CATALOG` + `legacy_to_target`, então admin volta ao PHP sem perda (escritas do alvo já espelhadas).
- Import: produção validada (PEND-008), `**` limpos (PEND-009), `''`→NULL, sequences ajustadas.

**Telas e fluxos (web)**: não aplicável (rotas C.4/C.5 já entregues em US-012/US-013; esta US opera flags/sync/jobs).

**Tasks (inside-out)**:

- [ ] `infra:persistence` Sync legacy_to_target/target_to_legacy do catalog (~3h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Implemente o loop de sincronização do catálogo (on-change ≤1min, idempotente, reversible) com escritor MySQL por menor privilégio (migrator_sync_catalog: só servicos/trabalhos); nunca escreve na fonte da verdade."
- [ ] `infra:persistence` Jobs diff-render e legacy-replay (~3h)
  - **Agent:** `Backend Data (Rust)`
  - "Crie os jobs: diff-render compara snapshots HTTP do legado com view models do alvo (#services/#portfolio + listagens); legacy-replay relê tabelas pelo ACL e compara com Postgres; ambos emitem relatório diário."
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Jobs com exit code != 0 em divergência para o CI/scheduler."
- [ ] `interface:controller` Endpoints de shadow render (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Endpoints internos que montam os VMs das seções a partir do Postgres quando SHADOW_RENDER_CATALOG=on (comparáveis por diff-render)."
- [ ] `infra:strangler` Cutover FF_CATALOG + inversão da sync (~2h)
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "flagctl on FF_CATALOG: =/sistema/painel/servicos.php, =/sistema/painel/trabalhos.php, ^~/sistema/painel/servicos/, ^~/sistema/painel/trabalhos/, =…/salvar-servicos.php, =…/salvar-trabalhos.php → Rust. LEGACY_SYNC_DIRECTION=target_to_legacy. Checklist de exit criteria 3b (7 dias, walkthrough aprovado, simulação de rollback)."
- [ ] `test:e2e` Validação do cutover em staging (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Executar diff-render/replay em staging, simular inversão e rollback da sync com sucesso registrado."

**Fechamento do épico EP-004**:

- [ ] `test:unit` Testes do módulo catalog (~3h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "VOs, entities, use cases CRUD + queries; invariantes INV-CAT-1..4."
- [ ] `test:coverage` ≥95% domain+application (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "cargo llvm-cov."
- [ ] `test:e2e` E2E do módulo (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "CRUD completo via HTTP nos dois recursos."
- [ ] `quality:ci-verify` CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Pipeline completo."
- [ ] `quality:memory-leak` Memória (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "check-memory-rs.sh."

---

## EP-005: Content Publishing

**Bounded Context**: BC-003 (Core)
**Descrição**: `Banner` (coleção desc), `AboutPage` (singleton) e `TeamMember` (coleção asc) — carrossel do topo, seção "Sobre" e equipe. Parallel Run obrigatório antes do cutover `FF_CONTENT`.
**Tamanho**: G
**Dependências**: EP-004
**Release**: 2 (Fase 4 — 2 sprints + 1 sprint de Parallel Run)

### US-015: CRUD de Banners

> Como operador, quero gerenciar os banners do carrossel (título, subtítulo, imagem), para controlar o topo do site.

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: RF-014, RF-002, RN-002, RN-004, RN-005, RN-006, RN-010, INV-CP-3, INV-CP-4, INV-CP-5
**Bloqueada por**: US-000

**Critérios de Aceitação**:

- Dado banner válido (titulo ≤50 Option, subtitulo ≤255 Option, imagem required), quando cria/edita, então persiste e aparece na listagem (desc) e no carrossel `#intro` (primeiro slide `active` — RN-002/INV-CP-4; render EP-006).
- Dado upload, quando enviado, então allowlist+MIME+nome do servidor (INV-CP-5) com storage em `sistema/img/banners/` (coexistência).
- Dado excluir, quando confirmado, então remove registro e arquivo; se 0 banners, carrossel omitido no render.
- Dado usuário em `/sistema/painel/banner`, quando opera, então listagem + modal CRUD + exclusão com feedback JSON.

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/banner` (C.2) | Operador | CRUD banners | `GET/POST/PUT/DELETE /api/admin/banners[/{id}]` | Sim |

**Navegação**: sidebar → Banner; modais.

**Entidades / use cases UI**: `BannerVm { id, title, subtitle, image }` → use cases UI via `BannerHttpRepository`.

**Tasks (inside-out)**:

- [ ] `infra:setup` Scaffold do módulo content-publishing (~1h)
  - **Agent:** `Config New Module (Rust)`
  - **Prompt:** "Crie crates/api/src/modules/content-publishing/."
- [ ] `domain:vo` VOs BannerTitle/BannerSubtitle (~1h)
  - **Agent:** `Core Value Object (Rust)`
  - **Prompt:** "BannerTitle (≤50, Option), BannerSubtitle (≤255, Option)."
- [ ] `domain:entity` Criar entidade Banner (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "Banner (aggregate root): id, title, subtitle, image: MediaRef; Create() Result<T>."
- [ ] `domain:repository` Port BannerRepository (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Trait BannerRepository {list_desc, find_by_id, save, delete_by_id}."
- [ ] `app:dto` BannerIn/OutDto (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "DTOs de entrada/saída."
- [ ] `app:usecase` Use cases CRUD de Banner (~3h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Create/Update/Delete BannerUseCases com upload (INV-CP-5) e media storage."
- [ ] `app:query` ListBannersQuery (~1h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Lista desc."
- [ ] `infra:migration` Migration content_publishing.banner (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Tabela content_publishing.banner (id preservado, titulo, subtitulo, imagem, timestamps)."
- [ ] `infra:persistence` BannerRepositorySqlx + LegacyBannerAdapter/Mapper (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Repositório + ACL banner (acl-design §3.1) + fase 4 do import + writer para sync."
- [ ] `interface:controller` Rotas /api/admin/banners (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "CRUD autenticado."
- [ ] `interface:entity` BannerVm (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Vm."
- [ ] `interface:usecase` Use cases UI (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "CRUD UI."
- [ ] `interface:repository` BannerHttpRepository (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "CRUD HTTP + upload."
- [ ] `interface:page` Página C.2 (~2h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "/sistema/painel/banner com listagem e modais."
- [ ] `interface:form-web` BannerForm (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Form título/subtítulo/foto."
- [ ] `test:unit-web` Testes UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "CRUD UI tests."

### US-016: Edição da página Sobre (AboutPage singleton)

> Como operador, quero editar o conteúdo singleton "Sobre" (título, subtítulo, descrição rica, imagem ou vídeo), para manter a seção institucional atualizada.

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: RF-018, RF-003, RN-003, RN-012, INV-CP-1, INV-CP-2, PEND-017
**Bloqueada por**: US-015 (componentes de mídia do módulo)

**Critérios de Aceitação**:

- Dado AboutPage singleton (CHECK id=1 — INV-CP-1), quando salva, então persiste única linha com coerência MediaMode↔MediaRef (INV-CP-2) e atualiza `#about` (render EP-006).
- Dado HTML do nicEdit (com `<font>`/`<div>`), quando importado/salvo, então `RichText` sanitiza pela allowlist (DEC-P05/PEND-017) preservando o render.
- Dado usuário em `/sistema/painel/about`, quando edita, então form singleton (título, subtítulo, rich text, select exibir, URL vídeo, foto) com preview.
- Se `exibir=Vídeo` sem URL, então erro de validação.

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/about` (C.3) | Operador | editar singleton sobre | `PUT /api/admin/about` | Sim |

**Navegação**: sidebar → Sobre.

**Entidades / use cases UI**: `AboutPageVm` → `UpdateAboutPageUseCase` via `AboutHttpRepository`.

**Tasks (inside-out)**:

- [ ] `domain:entity` Criar entidade AboutPage (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "AboutPage (singleton id=1): title, subtitle, rich_text, media + media_mode; Update() com Result<T>."
- [ ] `domain:repository` Port AboutPageRepository (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Trait AboutPageRepository {load_singleton, save}."
- [ ] `app:dto` AboutPageIn/OutDto (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "DTOs."
- [ ] `app:usecase` Criar UpdateAboutPage (~2h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "UpdateAboutPageUseCase com sanitização RichText e validação de mídia."
- [ ] `infra:migration` Migration content_publishing.about_page (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Singleton id=1 CHECK."
- [ ] `infra:persistence` AboutPageRepositorySqlx + LegacyAboutPageAdapter/Mapper (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Repositório + ACL sobre (acl-design §3.5; >1 linha → exceção)."
- [ ] `interface:controller` PUT /api/admin/about (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Rota autenticada de update do singleton."
- [ ] `interface:entity` AboutPageVm (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Vm."
- [ ] `interface:usecase` UpdateAboutPageUseCase UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Use case UI."
- [ ] `interface:repository` AboutHttpRepository (~1h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "GET/PUT about."
- [ ] `interface:page` Página C.3 (~2h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Form singleton com rich text, select exibir, vídeo, foto."
- [ ] `interface:form-web` AboutPageForm (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Form com editor rich text e mídia alternável."
- [ ] `test:unit-web` Testes UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "Update UI tests."

### US-017: CRUD de Equipe

> Como operador, quero cadastrar integrantes da equipe (nome, cargo, foto), para manter a seção de equipe do site.

**Prioridade**: Must
**Estimativa**: 5 pontos
**Ref**: RF-015, RF-006, RN-004, RN-005, RN-010, INV-CP-4, INV-CP-5
**Bloqueada por**: US-015

**Critérios de Aceitação**:

- Dado integrante válido (nome 1-50, cargo 1-50, foto), quando cria/edita, então persiste e aparece na listagem (**asc** — INV-CP-4) e nos cards `#team` (render EP-006).
- Dado upload, quando enviado, então INV-CP-5 com storage em `sistema/img/equipe/`.
- Dado usuário em `/sistema/painel/team`, quando opera, então CRUD + títulos de seção (SectionHeadingForm → EP-002).

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/sistema/painel/team` (C.6) | Operador | CRUD equipe + títulos | `GET/POST/PUT/DELETE /api/admin/team[/{id}]` + `PATCH …/section-headings/team` | Sim |

**Navegação**: sidebar → Equipe.

**Entidades / use cases UI**: `TeamMemberVm` → use cases UI via `TeamHttpRepository`.

**Tasks (inside-out)**:

- [ ] `domain:entity` Criar entidade TeamMember (~2h)
  - **Agent:** `Core Entity (Rust)`
  - **Prompt:** "TeamMember: id, name: PersonName, role: Role (1-50), photo: MediaRef; Create() Result<T>."
- [ ] `domain:repository` Port TeamMemberRepository (~1h)
  - **Agent:** `Core Repository (Rust)`
  - **Prompt:** "Trait TeamMemberRepository {list_asc, find_by_id, save, delete_by_id}."
- [ ] `app:dto` TeamMemberIn/OutDto (~1h)
  - **Agent:** `Core DTO (Rust)`
  - **Prompt:** "DTOs."
- [ ] `app:usecase` Use cases CRUD de TeamMember (~3h)
  - **Agent:** `Core Use Case (Rust)`
  - **Prompt:** "Create/Update/Delete com upload (INV-CP-5)."
- [ ] `app:query` ListTeamMembersQuery (~1h)
  - **Agent:** `Core Query CQRS (Rust)`
  - **Prompt:** "Lista asc (única seção asc — INV-CP-4)."
- [ ] `infra:migration` Migration content_publishing.team_member (~1h)
  - **Agent:** `Config SQLx (Rust)`
  - **Prompt:** "Tabela equipe com id preservado."
- [ ] `infra:persistence` TeamMemberRepositorySqlx + LegacyTeamMemberAdapter/Mapper (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Repositório + ACL equipe (acl-design §3.3)."
- [ ] `interface:controller` Rotas /api/admin/team (~2h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "CRUD autenticado."
- [ ] `interface:entity` TeamMemberVm (~1h)
  - **Agent:** `Frontend Entity (Leptos)`
  - **Prompt:** "Vm."
- [ ] `interface:usecase` Use cases UI (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "CRUD UI."
- [ ] `interface:repository` TeamHttpRepository (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "CRUD HTTP + upload."
- [ ] `interface:page` Página C.6 (~2h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "/sistema/painel/team com SectionHeadingForm e CRUD."
- [ ] `interface:form-web` TeamMemberForm (~2h)
  - **Agent:** `Frontend Form (Leptos)`
  - **Prompt:** "Form nome/cargo/foto."
- [ ] `test:unit-web` Testes UI (~1h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "CRUD UI tests."

### US-018: Parallel Run e cutover do Content Publishing (FF_CONTENT)

> Como técnico de migração, quero rodar o Parallel Run do conteúdo (shadow, diff-render, replay) e cortar banner/sobre/equipe para o alvo, deixando o painel 100% no Rust.

**Prioridade**: Must
**Estimativa**: 8 pontos
**Ref**: RNF-012, migration-strategy §5 Fase 4
**Bloqueada por**: US-015, US-016, US-017
**Ressalva T07**: 7 dias sem divergência (PEND-M008).

**Critérios de Aceitação**:

- Dado `SHADOW_RENDER_CONTENT=on` + sync `legacy_to_target`, quando MySQL muda, então Postgres atualiza e VMs do alvo montam do Postgres.
- Dado `diff-render`, quando roda diário sobre `#intro`/`#about`/`#team`, então 7 dias limpos antes do cutover.
- Dado `legacy-replay`, quando roda, então detecta divergências de escrita perdida.
- Dado `flagctl on FF_CONTENT`, quando ativo, então todo o painel admin opera no alvo (nenhuma tela PHP de CRUD restante) e sync inverte (`target_to_legacy` inclui banner/sobre/equipe + catálogo/config continuam).
- Singleton `sobre`: cutover do admin primeiro + sync única (mitigação do UPDATE sem WHERE do legado).
- Rollback: `flagctl off FF_CONTENT` + `legacy_to_target` sem perda.

**Telas e fluxos (web)**: não aplicável (rotas C.2/C.3/C.6 já entregues).

**Tasks (inside-out)**:

- [ ] `infra:persistence` Sync do content-publishing (~3h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Loop de sync banner/sobre/equipe (on-change, idempotente) com writer de menor privilégio (migrator_sync_content)."
- [ ] `infra:persistence` Jobs diff-render/replay do conteúdo (~2h)
  - **Agent:** `Backend Data (Rust)`
  - **Prompt:** "Estenda diff-render (#intro/#about/#team) e legacy-replay às tabelas banner/sobre/equipe."
- [ ] `interface:controller` Shadow render do conteúdo (~1h)
  - **Agent:** `Backend Controller (Rust)`
  - **Prompt:** "Endpoints de VMs shadow das 3 seções."
- [ ] `infra:strangler` Cutover FF_CONTENT + inversão (~2h)
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "flagctl on FF_CONTENT: =banner.php, =sobre.php, =equipe.php, ^~/sistema/painel/banner/, ^~/sistema/painel/equipe/, =…/salvar-sobre.php, =…/salvar-equipe.php → Rust. Sincronização target_to_legacy. Checklist 4b."
- [ ] `test:e2e` Validação do cutover (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Diff/replay em staging + walkthrough de leitura do painel novo aprovado."

**Fechamento do épico EP-005**:

- [ ] `test:unit` Testes do módulo (~3h)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "VOs, entities (3 agregados), use cases; INV-CP-1..5."
- [ ] `test:coverage` ≥95% domain+application (~30min)
  - **Agent:** `Unit Tests (Rust)`
  - **Prompt:** "cargo llvm-cov."
- [ ] `test:e2e` E2E do módulo (~2h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "CRUDs banner/about/team via HTTP."
- [ ] `quality:ci-verify` CI verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "Pipeline completo."
- [ ] `quality:memory-leak` Memória (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "check-memory-rs.sh."

---

## EP-006 [TECH]: Cutover do Site Público e Desligamento do Legado

**Descrição**: Fase 5 — a home one-page passa a ser servida pelo alvo (composição dos 5 BCs), encerra-se a replicação, remove-se a ACL, arquiva-se o dump final e param-se os containers PHP/MySQL.
**Tamanho**: M
**Dependências**: EP-003, EP-004, EP-005 (e critérios de desligamento por BC satisfeitos — 30 dias cada)
**Release**: 3

### US-019: Render da home one-page no alvo e desligamento do legado

> Como dono do site, quero que o site público seja servido pela nova aplicação com paridade visual validada, e que o legado PHP/MySQL seja desligado com segurança, para eliminar a stack EOL e a superfície de ~20 endpoints PHP expostos.

**Prioridade**: Must
**Estimativa**: 8 pontos
**Ref**: RF-001..RF-011, RN-002, RN-009, RN-010, RN-014, PEND-004, PEND-019, migration-strategy §5 Fase 5
**Bloqueada por**: US-011, US-014, US-018
**Ressalva T07**: mídia final depende de PEND-004; PEND-019 (seções vazias → omitir, default RN-002).

**Critérios de Aceitação**:

- Dado o alvo com todos os BCs, quando `FF_HOME` liga `location /` → Rust, então a one-page renderiza âncoras `#intro` (banners desc, omitido se 0 — RN-002), `#about` (singleton + mídia), `#services` (carrossel com indicadores), `#portfolio` (grid + lightbox + `data-git`), `#team` (asc), `#contact` (form), `#bottom-widget` (endereço condicional, WhatsApp `55…` — INV-SS-3, e-mail), rodapé + redes condicionais (renomeações github/wakatime) e tema `theme_color` (~12 blocos CSS).
- Dado diff de screenshots, quando comparado com o legado, então não há divergência estrutural e o operador aprova visualmente.
- Dado o smoke público+admin completo, quando executado, então verde (home, contato, login, todos os CRUDs).
- Dado 14 dias com `FF_HOME=on`, quando verificado no access log do nginx, então nenhum acesso a PHP registrado (saída do Parallel Run global — PEND-M008).
- Dado o encerramento, quando executado, então `LEGACY_SYNC_DIRECTION=off`, ACL removida (`grep -r "legacy" crates/api/src/modules/` vazio), `portfolio-final-<data>.sql` arquivado **sem credenciais**, containers `app`/`db` parados e `dbdata` em backup externo; `MediaStoragePort` final substitui `LegacySharedMediaStorage` (PEND-004) com cópia das imagens mantendo nomes (URLs indexadas).
- Rollback documentado: `flagctl off FF_HOME` enquanto PHP+MySQL vivos; após parar, restore do backup testado em staging.

**Telas e fluxos (web)**:

| Rota / tela | Persona | Ação | API | Form? |
|-------------|---------|------|-----|-------|
| `/` (A.1 completa) | Visitante | navegação one-page | composição dos 5 BCs no server | Não (exceto #contact) |
| rotas legadas de painel | Operador | 301 → rotas novas | redirecionamentos nginx | Não |

**Navegação**: âncoras do menu público; "Área Restrita" → `/sistema/` (EP-001).

**Entidades / use cases UI**: composição de view models públicos (banners, about, services, portfolio, team, settings) em uma página Leptos SSR — sem HTTP direto, via use cases UI compartilhados.

**Tasks (inside-out)**:

- [ ] `interface:page` Composição da home one-page (~4h)
  - **Agent:** `Frontend Page (Leptos)`
  - **Prompt:** "Monte a one-page SSR com as 6 seções + widgets/rodapé consumindo os use cases UI de cada BC; omitir seções vazias (RN-002/PEND-019); tema dinâmico via ThemeColor; lightbox de portfolio; carrossel de banner/serviços; WhatsApp link."
- [ ] `interface:usecase` Use cases UI de leitura pública (~2h)
  - **Agent:** `Frontend UseCase (Leptos)`
  - **Prompt:** "ListBanners/GetAbout/ListServices/ListPortfolio/ListTeam/GetSiteSettings UI (públicos, cache leve)."
- [ ] `interface:repository` Repositórios públicos (~2h)
  - **Agent:** `Frontend Repository (Leptos)`
  - **Prompt:** "Extends/repositórios de leitura pública (sem auth) para os 5 BCs."
- [ ] `test:e2e` Diff-render final + smoke completo (~3h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "diff-render da home completa vs legado + smoke público/admin (home, contato, login, todos os CRUDs) em staging."
- [ ] `infra:strangler` Cutover FF_HOME + 301s + desligamento (~3h)
  - **Agent:** `Config Project (Rust)`
  - **Prompt:** "flagctl on FF_HOME (location / → Rust); 301 das URLs legadas de painel para rotas novas; após 14 dias: LEGACY_SYNC_DIRECTION=off, remoção da ACL (pastas infrastructure/legacy + ports legados), dump final portfolio-final-<data>.sql sem credenciais, parada dos containers app/db, dbdata em backup externo; MediaStoragePort final (PEND-004) + cópia de imagens mantendo nomes. Critérios globais de desligamento da migration-strategy §5."
- [ ] `test:e2e` Smoke pós-desligamento (~1h)
  - **Agent:** `E2E Tests (Rust)`
  - **Prompt:** "Smoke completo em staging com compose apenas do alvo + nginx: home, contato, login, CRUDs."
- [ ] `quality:ci-verify` Pipeline final verde (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "CI final sem jobs legados; coverage global ≥95%; arch-lint sem referências legacy."
- [ ] `quality:memory-leak` Verificação final de memória (~30min)
  - **Agent:** `Config CI/CD (Rust)`
  - **Prompt:** "check-memory-rs.sh no estado final."

---

## Gate de Qualidade e Validação (T11 + matriz)

### Checklist de Prontidão (resumo por épico)

| Épico | Necessidade clara | CA Given/When/Then | Regras/Regras de negócio | Dependências | Dúvidas | Viabilidade | Prioridade | Validador | Veredito |
|-------|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|---|
| Épico | Necessidade clara | CA Given/When/Then | Regras/negócio | Dependências | Dúvidas | Viabilidade | Prioridade | Validador | Veredito |
|-------|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|---|
| EP-000 | Sim | Sim | Sim (RNF/DEC-P01…P08) | Nenhuma | 1 (PEND-M003 p/ US-002) | Sim | Must | Tech Lead | Aprovado (US-002 condicionada) |
| EP-001 | Sim | Sim | Sim (RNF-001…005, PEND-006→DEC-P06) | EP-000 | 2 (PEND-M002, M005) | Sim | Must | Product Owner | Aprovado |
| EP-002 | Sim | Sim | Sim (RNF-014…020, DEC-P08) | EP-000, EP-001 (edição) | 2 (PEND-002 SMTP, PEND-004 storage p/ US-010) | Sim | Must | Product Owner | Aprovado |
| EP-003 | Sim | Sim | Sim (RNF-021…024) | EP-002 (rótulos/títulos) | 1 (PEND-002 SMTP) | Sim | Should | Product Owner | Aprovado |
| EP-004 | Sim | Sim | Sim (RNF-025…040) | EP-000 (+EP-001 p/ CRUD admin) | 2 (PEND-008/M006 dump, PEND-004 storage) | Sim (Parallel Run) | Must | Product Owner | Aprovado |
| EP-005 | Sim | Sim | Sim (RNF-041…062) | EP-002 (+EP-004 p/ ordem da migration-strategy §4) | 2 (PEND-015 seed, PEND-017 RichText parcial) | Sim (Parallel Run) | Must | Product Owner | Aprovado |
| EP-006 | Sim | Sim | Sim (RNF-063…070, critérios migration-strategy §5) | EP-003, EP-004, EP-005 | 3 (PEND-002/004 finais, PEND-M009 dono/data das flags) | Sim | Must | Product Owner + Tech Lead | Aprovado |

### Critérios globais de encerramento (migration-strategy §5)

- [ ] `quality:coverage` Cobertura global ≥ 95% em `domain`+`application` (cargo llvm-cov)
- [ ] `quality:ci-verify` Pipeline verde sem jobs do legado
- [ ] `quality:arch-lint` Zero referências a `legacy/` no alvo (exceto pasta `infrastructure/legacy` removida)
- [ ] `test:e2e` Diff-render aprovado em staging (home one-page vs legado) + smoke completo
- [ ] `infra:strangler` Todas as flags ligadas (`FF_AUTH`, `FF_SETTINGS`, `FF_CONTACT`, `FF_CATALOG`, `FF_CONTENT`, `FF_HOME`) e legado desligado (containers `app`/`db` parados; `dbdata` em backup externo)
- [ ] `docs:handoff` Runbook de operação do alvo entregue ao cliente
