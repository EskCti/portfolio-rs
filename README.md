# Portfolio EskCti (Rust)

Site/portfólio reimplementado em Rust a partir de um legado PHP, sem parar a operação: migração incremental via Strangler Fig, com feature flags por rota, cutover controlado e rollback imediato.

**Problema:** sistema legado PHP difícil de evoluir, com autenticação antiga (bcrypt) e risco em qualquer mudança.
**Solução:** backend Axum + frontend Leptos SSR + Postgres/SQLx, arquitetura limpa (domain/application/infra), sessão com token opaco (SHA-256 no banco), senhas Argon2id com upgrade automático do hash legado no primeiro login.
**Qualidade:** clippy sem warnings (`-D warnings`), cobertura ≥95% em domain+application, CI, migrations e Docker.

Stack: Rust · Axum · Leptos · SQLx/Postgres · Docker · nginx

> Modernização de legado é o meu trabalho: Protheus/ADVPL/TLPP e sistemas PHP/Java/C# para arquitetura limpa com DDD, usando agentes de IA com padrão. Skills e agentes em [skills-ddd-clean-arch-hex](https://github.com/EskCti/skills-ddd-clean-arch-hex).

## Pré-requisitos

- Rust stable (edition 2021)
- Docker + Docker Compose
- Node.js (apenas para o Tailwind, opcional)
- `cargo-leptos` para rodar o frontend SSR

## Setup local

```bash
cp .env.example .env
docker compose up -d postgres
cargo run -p api          # API em :4000 (aplica migrations no boot)
cargo run -p api -- seed-admin  # cria o admin local (defina SEED_ADMIN_* no .env)
cargo leptos serve        # web SSR em :3000
```

O site público fica em `http://localhost:3000` e o painel em `/sistema`. Em produção o nginx encaminha `/api/` para a API Rust e o login é servido pelo alvo.

## Testes e qualidade

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo llvm-cov --workspace --html
```

A cobertura de `domain` + `application` deve ficar ≥95%. O CI também roda shellcheck/smokes do flagctl e o memory-check.

## Identity & Access (EP-001)

Variáveis relevantes (veja `.env.example`):

| Variável | Uso |
|---|---|
| `SESSION_TTL_HOURS` | validade da sessão `rs_session` (default 8h) |
| `SESSION_COOKIE_SECURE` | `true` em produção (HTTPS); `false` no compose local |
| `BRIDGE_SECRET` | segredo compartilhado com o guard PHP (ponte de sessão) |
| `APP_BASE_URL` | base do link de recuperação enviado por e-mail |
| `MAILER_*` | SMTP (PEND-002); `MAILER_HOST` vazio usa `LogMailer` |
| `LEGACY_DB_*` | MySQL do legado, usuário somente-SELECT para o import |
| `SEED_ADMIN_EMAIL` / `SEED_ADMIN_PASSWORD` | seed explícito do administrador (apenas `api seed-admin`; senha mínima 8, `'123'` recusada) |

O login grava um token opaco no cookie httpOnly `rs_session`; o banco guarda apenas o SHA-256 do token. A senha é Argon2id; o hash bcrypt do legado é aceito e re-hasheado no primeiro login bem-sucedido (decisão de 2026-11-05).

### Import fase 1

```bash
cargo run -p migration-tool -- --phase 1 --dry-run
cargo run -p migration-tool -- --phase 1
```

O import lê `config.email`/`config.senha` do MySQL legado, normaliza o e-mail para lowercase e copia o hash bcrypt (texto puro nunca entra no Postgres). É idempotente e reporta exceções (ex.: e-mail inválido). O usuário MySQL deve ser somente-SELECT:

```sql
CREATE USER 'migrator'@'%' IDENTIFIED BY '<senha-forte>';
GRANT SELECT ON portfolio_ka.* TO 'migrator'@'%';
```

### Seed do administrador (bootstrap local/novo)

Quando não há MySQL legado (dev, testes ou ambiente novo), crie o administrador explicitamente:

```bash
# defina no .env ou exporte:
# SEED_ADMIN_EMAIL=admin@example.com
# SEED_ADMIN_PASSWORD=<senha-forte-com-8+>
cargo run -p api -- seed-admin
```

O comando aplica as migrations, valida o e-mail (normalizado em lowercase) e a senha (mínimo 8 caracteres; `'123'` recusada), gera hash Argon2id e cria um `AdminUser` ativo. É idempotente: se o e-mail já existe ou há outro administrador ativo, nada é alterado e o seed é ignorado (INV-IA-3). Não há seed automático no boot nem endpoint HTTP; em produção com legado, o caminho continua sendo o `legacy-import --phase 1`. No container: `docker compose -f docker-compose.prod.yml run --rm -e SEED_ADMIN_EMAIL=... -e SEED_ADMIN_PASSWORD=... api seed-admin`. Nunca commite `.env` nem use `'123'`.

### Reset emergencial (PEND-M005)

Se o operador ficar trancado fora após o cutover/rollback, redefina a credencial pelo console do MySQL legado (e reabra a rota PHP com `flagctl off FF_AUTH`) ou gere um novo hash Argon2id e atualize `identity_access.admin_user` no Postgres. Nunca registre senha/token em log.

## Strangler Fig / cutover

As 6 flags começam `off`:

```bash
tools/flagctl.sh list
tools/flagctl.sh on FF_AUTH
tools/flagctl.sh off FF_AUTH
```

O mapeamento declara o alvo por rota: páginas em `rust-web:3000` e endpoints em `rust-api:4000`. O compose de produção expõe o web como `rust-web` na rede `portfolio-shared`; o nginx legado proxya `/auth/` (handlers) e `/pkg/` (assets) para o web.

O `FF_AUTH` corta `/sistema/`, `/sistema/index.php`, `/sistema/autenticar.php`, `/sistema/recuperar.php`, `/sistema/painel/logout.php`, `/sistema/painel`, `/sistema/painel/security` e o prefixo `/sistema/recuperar/` para o alvo. Antes do cutover valide login/reset/logout, a ponte de sessão no painel PHP e o `grep` sem leitura de `config.senha` no caminho ativo; acompanhe por 7 dias. Rollback: `flagctl off FF_AUTH` + reload. Se a senha foi trocada no alvo durante a coexistência, aplique o reset emergencial antes de reabrir o PHP.

No ambiente local o cutover foi executado com `NGINX_TEST_CMD='docker exec <nginx> nginx -t' NGINX_RELOAD_CMD='docker exec <nginx> nginx -s reload' tools/flagctl.sh on FF_AUTH`. O estado atual é `FF_AUTH=on`; as demais flags seguem `off`.

## Decisões da change EP-001 (2026-11-05)

- Import da credencial legada copia o hash bcrypt e faz upgrade para Argon2id no primeiro login.
- SMTP entra como `MailerPort` configurável por env + fake/log; o provedor real é configuração de deploy (PEND-002).
- E-mail normalizado lowercase, sem `citext` (PEND-M007).
