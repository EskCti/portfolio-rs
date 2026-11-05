## Context

Ver `proposal.md` — Why. O alvo já tem a fundação (EP-000) e o legado tem os patches P1/P2/P8; o BC Identity & Access é o primeiro BC funcional. Restrições: camadas de `crates/api/AGENTS.md` (domain sem sqlx/axum, application sem axum, BCs não se importam), contrato de erros `{errors:[...]}` e DoD (cobertura ≥95%). O legado já guarda `config.senha` em bcrypt (P8) e a sessão PHP é `$_SESSION`; a Fase 1 depende da ponte de sessão e do cutover `FF_AUTH` (`docs/migration/portfolio/migration-strategy.md` §Fase 1).

## Goals / Non-Goals

**Goals:**
- Entregar o BC Identity & Access completo (US-003..US-006) com sessão httpOnly, reset por token e troca de senha.
- Retomar o `legacy-import` apenas na fase 1 (credencial), com upgrade bcrypt→Argon2id no primeiro login.
- Deixar o cutover `FF_AUTH` pronto e reversível, com a ponte de sessão validada no painel PHP.

**Non-Goals:**
- Definir o provedor SMTP de produção (PEND-002): o adapter fica configurável por env.
- MFA, lockout/rate limit, múltiplos admins ativos, "lembrar-me" e OAuth.
- Import das demais fases (settings/catalog/content) — só a fase 1.
- Alterar o painel de conteúdo PHP além do guard de sessão.

## Decisions

1. **Hash de senha: Argon2id com compatibilidade bcrypt temporária**
   - `PasswordHash` guarda a string PHC (Argon2id) ou o hash bcrypt legado; `verify` detecta o prefixo `$2y$/$2b$`.
   - No login bem-sucedido com hash legado, `needs_rehash()` dispara re-hash Argon2id e `update_password`.
   - Parâmetros Argon2id: m=19456 KiB, t=2, p=1 (OWASP), configuráveis por env.
   - Alternativas descartadas: forçar reset no cutover (dependeria de SMTP/PEND-M005 e travaria o operador); manter bcrypt no alvo (viola DEC-P06/INV-IA-1).
   - O import copia o hash bcrypt do P8 (já hasheado); texto puro nunca é lido.

2. **Sessão opaca com hash no banco e cookie httpOnly**
   - Token de 32 bytes (base64url) no cookie `rs_session`; o banco guarda SHA-256 do token, `admin_user_id`, `expires_at` e `revoked_at`.
   - TTL de 8h (`SESSION_TTL_HOURS`), sem sliding; `Secure` por `SESSION_COOKIE_SECURE` (default true; false no compose local), `SameSite=Lax`, `HttpOnly`.
   - Login sempre cria um token novo (evita fixation); logout marca `revoked_at` e expira o cookie; troca de senha revoga as outras sessões do admin.
   - Guard: middleware único no `web-leptos` para `/sistema/painel/*` e extractor no `api` para rotas autenticadas; o web consulta `GET /api/auth/session/verify` server-side (nunca valida sessão no browser).
   - Alternativas descartadas: JWT stateless (não revoga no logout/troca de senha); sessão em memória (não sobrevive a restart/multi-instância).

3. **Fluxo SSR de login/reset via server functions do web-leptos**
   - O browser fala same-origin com o `web-leptos`; as server functions chamam a API (`API_BASE_URL`), repassam `Set-Cookie`/`Cookie` e devolvem `{errors:[...]}` para o form.
   - Em produção o nginx já roteia `/api/` para a API; o cookie fica no domínio do site. Em dev, as server functions fazem o proxy, evitando cookie cross-origin (:3000↔:4000).
   - O `AuthHttpRepository` é a única porta HTTP do frontend; use cases UI puros (sem `leptos::*`) e erros inline (sem `alert()`).

4. **Reset por token de uso único**
   - Token de 32 bytes aleatório; o banco guarda SHA-256, `expires_at` (30 min) e `used_at`; o request invalida tokens anteriores não usados do mesmo admin.
   - Consumo transacional (`UPDATE ... WHERE token_hash=$1 AND used_at IS NULL AND expires_at > now() RETURNING ...`); resposta sempre genérica no request (INV-IA-2); o token nunca é logado.
   - `MailerPort` em `identity-access/domain/ports`; `SmtpMailer` (lettre, env `MAILER_*`) e `FakeMailer`/`LogMailer` (testes/dev). Falha de envio é logada sem token; o request continua genérico. Extração para port compartilhada quando o BC Contact (EP-003) precisar.
   - PEND-002: o adapter real fica pronto por env; o provedor é configuração de deploy.

5. **Import fase 1 em `crates/migration-tool`**
   - Novo bin `legacy-import` com `--phase 1` e `--dry-run`, MySQL somente-SELECT (`LEGACY_DB_*`) e Postgres alvo.
   - Depende da lib `api` para reusar o domínio/ports de identity-access (evita divergência de validação/hash); o `LegacyCredentialMapper` lê `config.email`/`config.senha`, normaliza lowercase e copia o hash bcrypt.
   - Idempotente: se o e-mail já existe, reporta e não duplica; e-mail inválido vira exceção no relatório; `setval` não se aplica (UUID).
   - Alternativas descartadas: seed via env (perde a credencial existente e exige deploy manual); SQL manual (sem validação/relatório).

6. **Ponte de sessão PHP ↔ alvo**
   - `GET /api/auth/session/verify` exige `X-Bridge-Secret` (comparação constant-time, env compartilhado) e valida o cookie `rs_session`; retorna 200 com o e-mail ou 401.
   - `auth-guard.php` chama o endpoint server-side; em 200 define a sessão PHP espelho (`$_SESSION['nome']`) para as páginas restantes. Se o alvo estiver fora, mantém a sessão PHP existente (rollback); sem nenhuma, redireciona. O segredo nunca vai ao browser.
   - Alternativa descartada: validar o cookie no PHP (exigiria duplicar a lógica/segredo no PHP).

7. **Cutover `FF_AUTH` e rollback**
   - O mapeamento (`routes.tsv`) passa a declarar o alvo por rota: páginas do frontend (`/sistema/`, `/sistema/painel/*` etc.) vão para `rust-web:3000`; endpoints (`/api/*`) vão para `rust-api:4000`. O `flagctl` usa o alvo da rota no `proxy_pass`; `STRANGLER_UPSTREAM` fica como default para linhas sem alvo.
   - O compose do alvo anexa o `web` à rede `portfolio-shared` com alias `rust-web`; o nginx legado ganha `location ^~ /auth/` → `rust-web:3000` para os handlers de login/reset/logout (inclusive logout por GET do painel PHP).
   - `flagctl on FF_AUTH` mapeia as 5 locations legadas; exit criteria de 7 dias e `grep` sem leitura de `config.senha` (`migration-strategy.md` §Fase 1).
   - O change entrega o cutover e o checklist; a observação de 7 dias é operacional pós-merge. Rollback `flagctl off FF_AUTH` + reload; se a senha foi trocada no alvo, aplicar PEND-M005 (reset via console) antes de reabrir o PHP.
   - `config.senha` vira campo morto (não sincronizado).

## Risks / Trade-offs

- [bcrypt legado aceito no alvo] → upgrade no primeiro login + `needs_rehash`; monitorar contas que nunca logam.
- [SMTP real indefinido (PEND-002)] → adapter env + fake; request genérico; sem token em log.
- [Cookie cross-origin em dev] → server functions proxy no web-leptos; em prod, nginx same-origin.
- [Ponte de sessão adiciona latência/indisponibilidade do alvo] → timeout curto + fallback para sessão PHP válida; fail closed para o cookie do alvo.
- [Operador trancado fora no rollback] → PEND-M005 documentado + reset emergencial; restrição de troca de senha durante a janela.
- [Import com dump fictício/produção (PEND-M004/M006)] → `--dry-run` + relatório de exceções; produção só com dump validado.
- [CSRF em endpoints de escrita] → `SameSite=Lax` + server functions same-origin; evolução para token CSRF se necessário.
- [Cobertura ≥95%] → testes unitários por camada + integração SQLx/E2E com mailer fake.

## Migration Plan

1. Migration `identity_access` (`admin_user`, `session`, `password_reset_token`) e repositórios SQLx; testes de integração.
2. Domínio/aplicação (VOs, `AdminUser`, 5 use cases) + testes unitários; mailer fake.
3. Import fase 1 (`legacy-import --phase 1 --dry-run` → real) com relatório; validar hash bcrypt preservado.
4. Controllers/rotas Axum + middleware de sessão + `session/verify`; web-leptos (login/logout/reset/security) e testes.
5. Ponte PHP (`auth-guard.php`) + smoke de coexistência; cutover `FF_AUTH=on`; monitorar 7 dias.
6. Rollback: `flagctl off FF_AUTH`; se necessário, PEND-M005 (reset console) e `git revert` do guard.

## Open Questions

- Provedor SMTP real e remetente (PEND-002) — configuração de deploy; não muda o código.
- Dump de produção e janela do import (PEND-M004/M006) — validação operacional antes do cutover.
- `citext` vs lowercase (PEND-M007) — decidido lowercase (sem `citext`); reavaliar se houver e-mails com maiúsculas no dump.
