## Why

O EP-000 fechou a fundação do alvo e endureceu o legado, mas o BC-001 Identity & Access ainda não existe no alvo: login, sessão, logout, recuperação e troca de senha continuam no PHP, a credencial segue na God Row `config` (agora em hash) e a sessão é `$_SESSION`. Sem esse BC a Fase 1 da migração não pode ligar `FF_AUTH` nem validar a ponte de sessão com o painel legado.

O `legacy-import` foi adiado no EP-000; esta change retoma apenas a fase 1 (credencial) porque o destino `identity_access.admin_user` passa a existir. Decisão de 2026-11-05: importar o hash bcrypt do P8 como credencial legada e re-hashear Argon2id no primeiro login bem-sucedido (texto puro nunca persiste); SMTP (PEND-002) entra como `MailerPort` configurável por env + fake nos testes.

## What Changes

- **BC Identity & Access (US-003..US-006)** no alvo:
  - agregado `AdminUser` (UUID, `Email` normalizado lowercase, `PasswordHash` Argon2id, status, reset token/expiração) e VOs `PasswordHash`, `SessionToken`, `PasswordResetToken`; ports `AdminUserRepository`, `SessionRepository`, `PasswordResetTokenRepository` e `MailerPort`.
  - use cases `AuthenticateAdmin`, `Logout`, `RequestPasswordReset`, `ConfirmPasswordReset`, `ChangePassword`; eventos `PasswordResetRequested`, `PasswordResetCompleted` e `PasswordChanged`.
  - migrations `identity_access.admin_user` (no máximo 1 ativo — INV-IA-3), `identity_access.session` e `identity_access.password_reset_token`; repositórios SQLx com Dbo↔domínio.
- **Sessão**: token opaco persistido com expiração, cookie `rs_session` httpOnly/secure/SameSite, middleware Axum único em `/sistema/painel/*` (302 para `/sistema/`), logout invalida a sessão e limpa o cookie.
- **Recuperação e troca de senha**: request sempre genérico (INV-IA-2), token de 32 bytes de uso único com 30 min, e-mail via `MailerPort` (SMTP por env + fake/log), confirmação com re-hash Argon2id e consumo transacional; `POST /api/auth/change-password` autenticado.
- **Import fase 1**: `crates/migration-tool`/`legacy-import --phase 1` (MySQL somente-SELECT) lê `config.email` e `config.senha`; grava e-mail lowercase e o hash bcrypt como credencial legada; no primeiro login válido re-hasheia Argon2id e atualiza `admin_user`. Texto puro nunca entra no Postgres; a coluna legada vira campo morto.
- **Ponte de sessão e cutover**: `GET /api/auth/session/verify` protegido por segredo compartilhado; `auth-guard.php` (P1) passa a aceitar `rs_session`; `flagctl on FF_AUTH` corta `/sistema/`, `/sistema/index.php`, `/sistema/autenticar.php`, `/sistema/recuperar.php` e `/sistema/painel/logout.php` para o Rust, com exit criteria de 7 dias e rollback documentado.
- **Infra do cutover**: o mapeamento de rotas passa a declarar o alvo por rota (`rust-web:3000` para páginas e `rust-api:4000` para endpoints), o compose do alvo expõe o web como `rust-web` na rede compartilhada e o nginx legado encaminha `/auth/` para o web.
- **Frontend Leptos**: login real em `/sistema/` (sem `alert()`), modal de recuperação genérico, página `/sistema/recuperar/{token}`, botão Sair e página `/sistema/painel/security`, com entity→usecase→repository tipados e erros inline.
- **BREAKING (legado)**: após `FF_AUTH=on`, `autenticar.php`/`recuperar.php` deixam de ser o caminho ativo; o rollback exige que a senha não tenha sido trocada no alvo (procedimento emergencial PEND-M005 documentado).

## Capabilities

### New Capabilities

- `identity-access`: credencial do admin, sessão, login/logout, recuperação/troca de senha e import fase 1 no alvo.

### Modified Capabilities

- `web-admin-shell`: a página placeholder de login vira login real; inclui logout, recuperação e página de segurança, com guard de sessão e erros inline.
- `legacy-security`: adiciona a ponte de sessão do guard PHP com `/api/auth/session/verify` durante a coexistência do `FF_AUTH`.
- `strangler-infra`: o mapeamento declara o alvo por rota (web/API) e o `strangler.conf` usa o alvo da rota; o nginx legado ganha o proxy `/auth/`.

## Impact

- **Código**: `crates/api/src/modules/identity-access/` (4 camadas), `crates/migration-tool` (novo bin), `crates/web-leptos/src/features/auth/` e páginas, `migrations/`, e no legado `sistema/painel/auth-guard.php`.
- **Infra/CI**: 3 tabelas novas no Postgres; `MAILER_*`, `SESSION_SECRET` e `LEGACY_DB_*` no `.env`; CI cobre o módulo e o bin (coverage ≥95%, E2E, memory-check).
- **Dependências**: `argon2`, `bcrypt` (legado), `lettre`, driver MySQL, `uuid`/`rand`; SMTP real pendente (PEND-002).
- **Sistemas**: cutover `FF_AUTH` no fim da change; o legado continua servindo o painel de conteúdo via ponte de sessão.
- **Pendências**: PEND-002 (SMTP real), PEND-M005 (reset emergencial), PEND-M004/M006 (janela e dump de produção) e PEND-M007 (lowercase sem `citext`, assumido).
- **Referências**: `docs/planning/portfolio/backlog.md` US-003..US-006; `docs/modeling/portfolio/ddd-tactical-model.md` §BC-01; `docs/migration/portfolio/migration-strategy.md` §Fase 1; `docs/migration/portfolio/acl-design.md` §3.2; `docs/discovery/portfolio/screens.md` B.1/B.2/C.7.
