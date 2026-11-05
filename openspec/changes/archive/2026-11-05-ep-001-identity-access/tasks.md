## 1. Pré-condições e contratos

- [x] 1.1 Adicionar ao workspace as dependências de identidade (`argon2`, `bcrypt`, `lettre`, `rand`, `base64`, `sha2`, `subtle`) e o driver MySQL do SQLx — verificar `cargo check --workspace`
- [x] 1.2 Criar o crate `crates/migration-tool` como membro do workspace e registrá-lo no mapa do `AGENTS.md` e no CI — verificar `cargo metadata` listando o crate e `cargo check -p migration-tool`
- [x] 1.3 Documentar no `.env.example`/README as variáveis `SESSION_TTL_HOURS`, `SESSION_COOKIE_SECURE`, `BRIDGE_SECRET`, `MAILER_*` e `LEGACY_DB_*` — verificar `.env.example` completo e `docker compose config` sem erro
- [x] 1.4 Registrar as decisões de 2026-11-05 no README (bcrypt→Argon2id no primeiro login; SMTP por env + fake; lowercase sem `citext`) — verificar seção de decisões/rollback publicada

## 2. Domínio do BC Identity & Access

- [x] 2.1 Scaffold do módulo `identity-access` com `domain/application/infrastructure/interfaces` vazios — verificar estrutura criada e `cargo check -p api`
- [x] 2.2 Criar `PasswordHash` (Argon2id, verificação de bcrypt legado e `needs_rehash`) — verificar testes de hash/verify/upgrade (INV-IA-1)
- [x] 2.3 Criar `SessionToken` (32 bytes, expiração, hash para persistência) — verificar testes de geração/expiração
- [x] 2.4 Criar `PasswordResetToken` (32 bytes, uso único, expiração, hash) — verificar testes de expiração e reuso
- [x] 2.5 Criar a entidade `AdminUser` (`create`, `request_reset`, `confirm_reset`, `change_password`, `upgrade_legacy_hash`) — verificar testes das invariantes INV-IA-1/3
- [x] 2.6 Criar os ports `AdminUserRepository`, `SessionRepository`, `PasswordResetTokenRepository` e `MailerPort` — verificar `cargo check` e mocks compilando
- [x] 2.7 Emitir os eventos `PasswordResetRequested`, `PasswordResetCompleted` e `PasswordChanged` — verificar testes de emissão sem dados sensíveis

## 3. Aplicação (use cases)

- [x] 3.1 Criar os DTOs de login, sessão, reset e troca de senha com validação — verificar testes de serialização/validação
- [x] 3.2 Criar `AuthenticateAdmin` (email normalizado, verify Argon2id/bcrypt, upgrade no primeiro login, sessão e erro genérico) — verificar testes de sucesso, senha errada, inativo e `'123'` recusada
- [x] 3.3 Criar `Logout` (revoga a sessão atual e prepara a limpeza do cookie) — verificar teste de revogação
- [x] 3.4 Criar `RequestPasswordReset` (resposta genérica, token 32 bytes/30 min, invalida tokens anteriores, dispara e-mail) — verificar testes de e-mail existente/inexistente e ausência de senha no e-mail
- [x] 3.5 Criar `ConfirmPasswordReset` (consome token de uso único, re-hasheia Argon2id, emite evento) — verificar testes de token válido/expirado/reutilizado
- [x] 3.6 Criar `ChangePassword` (confere senha atual, re-hasheia, revoga as outras sessões) — verificar testes de sucesso e senha atual errada

## 4. Persistência e migrations

- [x] 4.1 Migration `identity_access.admin_user` (UUID, e-mail lowercase único, hash, status e índice parcial de 1 ativo) — verificar `sqlx migrate` e teste da constraint (INV-IA-3)
- [x] 4.2 Migration `identity_access.session` (hash do token único, expiração, revogação, FK) — verificar `sqlx migrate` e teste de índice
- [x] 4.3 Migration `identity_access.password_reset_token` (hash único, expiração, uso único, FK) — verificar `sqlx migrate` e teste de índice
- [x] 4.4 Implementar `AdminUserRepositorySqlx` com Dbo e mapeadores ToDomain/FromDomain — verificar testes de integração CRUD/busca por e-mail
- [x] 4.5 Implementar `SessionRepositorySqlx` (`create`, `find_valid`, `revoke`, `revoke_others`) — verificar testes de integração de expiração/revogação
- [x] 4.6 Implementar `PasswordResetTokenRepositorySqlx` (`store`, `consume` transacional, invalidar anteriores) — verificar testes de integração de uso único

## 5. Import fase 1 da credencial

- [x] 5.1 Criar o bin `legacy-import` (`--phase 1`, `--dry-run`, MySQL somente-SELECT e relatório de exceções) — verificar execução contra o dump local
- [x] 5.2 Implementar `LegacyCredentialMapper` (e-mail lowercase, cópia do hash bcrypt, idempotência e e-mail inválido no relatório) — verificar teste com fixture sem texto puro
- [x] 5.3 Criar/documentar o usuário MySQL `migrator` somente-SELECT e executar o import real no ambiente local — verificar `admin_user` criado e relatório de exceções

## 6. Interface HTTP, sessão e e-mail

- [x] 6.1 Estender `AppState`/`Settings` com mailer, TTL de sessão, flags de cookie e `BRIDGE_SECRET` — verificar `cargo check` e boot com envs
- [x] 6.2 Criar `POST /api/auth/login` com cookie `rs_session` httpOnly/secure/SameSite e contrato `{errors:[...]}` — verificar testes de header e erro genérico
- [x] 6.3 Criar `POST /api/auth/logout` e `POST /api/auth/change-password` protegidos por sessão — verificar testes 204/401/422
- [x] 6.4 Criar `POST /api/auth/password-reset/request` (sempre 200 genérico) e `POST /api/auth/password-reset/confirm` — verificar testes de token válido/inválido
- [x] 6.5 Criar `GET /api/auth/session/verify` com `X-Bridge-Secret` em comparação constant-time — verificar testes 200/401 e segredo inválido
- [x] 6.6 Implementar `SmtpMailer` (lettre/env), `FakeMailer` e `LogMailer` sem logar token/senha — verificar testes com o fake e log de falha sem token

## 7. Ponte de sessão no legado

- [x] 7.1 Atualizar `sistema/painel/auth-guard.php` para chamar `session/verify` server-side, criar a sessão PHP espelho em 200 e manter o fallback PHP — verificar smoke com login no alvo
- [x] 7.2 Validar a coexistência: alvo logado → painel PHP 200; sem sessão → redirect; alvo fora → fallback PHP; segredo ausente do HTML/JS — verificar evidências do smoke

## 8. Frontend Leptos

- [x] 8.1 Criar `LoginVm`, `PasswordResetRequestVm`, `PasswordResetConfirmVm` e `ChangePasswordVm` — verificar testes de validação
- [x] 8.2 Criar os use cases UI de login, logout, reset (request/confirm) e troca de senha — verificar testes com repositório mockado
- [x] 8.3 Criar `AuthHttpRepository` e server functions com forwarding de cookie e `{errors:[...]}` — verificar testes de sucesso/401/rede
- [x] 8.4 Implementar a página `/sistema/` com login real e modal de recuperação genérico — verificar render SSR e mensagem inline (sem `alert()`)
- [x] 8.5 Implementar `/sistema/recuperar/{token}`, `/sistema/painel/security` e a ação Sair — verificar testes de página e navegação
- [x] 8.6 Implementar o guard SSR de `/sistema/painel/*` com redirect para `/sistema/` — verificar teste sem/com cookie

## 9. Qualidade, cutover e fechamento

- [x] 9.1 Cobrir domain+application do módulo com ≥95% (`cargo llvm-cov`) — verificar relatório do gate
- [x] 9.2 Criar testes de integração SQLx e E2E HTTP (login, guard, logout, reset, troca e `session/verify`) com mailer fake — verificar suíte verde
- [x] 9.3 Rodar `cargo fmt --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e `cargo check -p web-leptos --target wasm32-unknown-unknown` — verificar todos verdes
- [x] 9.4 Rodar o memory-check no API e no `migration-tool` — verificar script sem vazamento
- [x] 9.5 Atualizar README (import, PEND-M005 reset emergencial, rollback `FF_AUTH`) e `AGENTS.md` (4º módulo e estado do BC) — verificar documentação publicada
- [x] 9.6 Adicionar alvo por rota no `nginx/strangler/routes.tsv` e no `flagctl` (web vs API) — verificar `scripts/flagctl-smoke.sh` e `scripts/flagctl-nginx-smoke.sh` verdes
- [x] 9.7 Expor o web como `rust-web` na rede `portfolio-shared` e adicionar `location ^~ /auth/` no nginx legado (logout GET incluso) — verificar `/sistema/` e `/auth/login` via nginx
- [x] 9.8 Executar `flagctl on FF_AUTH` com checklist de 7 dias, `grep` sem leitura de `config.senha` e rollback `flagctl off` documentado — verificar evidências do cutover
- [x] 9.9 Atualizar o backlog (US-003..US-006) e sincronizar as tasks com a issue/tracker — verificar checkboxes e status
- [x] 9.10 No archive, atualizar o Purpose da spec `web-admin-shell` (placeholder → login real) — verificar `openspec validate --specs --strict`
