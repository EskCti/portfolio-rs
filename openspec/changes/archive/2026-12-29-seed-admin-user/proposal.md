## Why

O BC Identity & Access já está implementado no alvo, mas a única forma de criar o administrador é o `legacy-import --phase 1`, que depende do MySQL legado. Em ambiente local, CI, testes ou instalação nova sem legado não há como autenticar em `/sistema/` — o operador fica trancado fora. O legado tinha seed automático com senha default `'123'` (RF-022/RN-015), que não deve ser reintroduzido (DT-004/PEND-015); a nota operacional do modelo (`ddd-operational-notes.md`) já prevê "seed explícito de inicialização". Além disso, o próximo BC (EP-002 Site Settings) exige administrador autenticado para os endpoints `/api/admin/*`.

## What Changes

- **Comando CLI `seed-admin`** (`api seed-admin`) explícito para criar o administrador inicial a partir de `SEED_ADMIN_EMAIL` e `SEED_ADMIN_PASSWORD`, sem seed automático no boot nem endpoint HTTP.
- **Use case `SeedAdmin`** em `identity_access/application`: valida e-mail (VO `Email`, lowercase) e senha (mínimo 8 caracteres; `'123'` recusada), gera hash Argon2id e cria `AdminUser` ativo; idempotente (se o e-mail já existe ou há outro admin ativo, não altera nada e respeita INV-IA-3).
- **Port `AdminUserRepository`** ganha `find_active` (implementação SQLx + mocks) para a checagem de administrador único ativo.
- **Configuração e documentação**: `SEED_ADMIN_EMAIL`/`SEED_ADMIN_PASSWORD` no `.env.example` e README; comando documentado para bootstrap local/novo; senha/hash nunca logados.
- **Testes**: unitários do use case/DTO e integração SQLx (criação, login com credencial semeada, idempotência, limite de 1 ativo, validação).
- **Fora de escopo**: seed automático em request/boot (DT-004), credencial default `'123'`, alterar/reativar admin existente, seed de conteúdo/settings (EP-002), endpoint HTTP ou permissões.

## Capabilities

### New Capabilities

- (nenhuma)

### Modified Capabilities

- `identity-access`: novo requisito de seed explícito do administrador via CLI, idempotente, com credencial forte e hash Argon2id, sem persistir texto puro e sem criar segundo ativo.

## Impact

- **Código**: `crates/api/src/modules/identity_access/application/{dto,seed_admin}.rs`, `domain/ports/admin_user_repository.rs`, `infrastructure/persistence/admin_user_repository_sqlx.rs`, `crates/api/src/main.rs` (subcomando `seed-admin`) e testes (`application/tests.rs`, `tests/integration.rs`).
- **Config/docs**: `.env.example`, `README.md`, `crates/api/AGENTS.md` e mapa do `AGENTS.md` raiz (comando de seed).
- **Dependências**: `clap` (já no workspace) no crate `api`; nenhuma migration ou dependência externa nova.
- **Sistemas**: comando local/container (`docker compose run --rm api seed-admin`) sem rota HTTP nem feature flag; não altera o `legacy-import` nem o fluxo de produção existente.
- **Referências**: `docs/planning/portfolio/backlog.md` EP-001/US-003 (AdminUser) e EP-002 (admin autenticado); `docs/modeling/portfolio/ddd-operational-notes.md`; `openspec/specs/identity-access/spec.md` (INV-IA-1/3, RN-015).
