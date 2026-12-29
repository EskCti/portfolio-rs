## 1. Preparação e configuração

- [x] 1.1 Adicionar `clap` (workspace) às dependências do crate `api` — verificar `cargo check -p api`
- [x] 1.2 Adicionar `SEED_ADMIN_EMAIL` e `SEED_ADMIN_PASSWORD` (vazio) ao `.env.example` com comentário de uso local — verificar arquivo e `docker compose config`

## 2. Port e persistência

- [x] 2.1 Adicionar `find_active(&self) -> Result<Option<AdminUser>>` ao port `AdminUserRepository` — verificar `cargo check -p api`
- [x] 2.2 Implementar `find_active` em `AdminUserRepositorySqlx` (`WHERE status = 'active' LIMIT 1`) — verificar teste de integração SQLx
- [x] 2.3 Atualizar os mocks de `AdminUserRepository` em `application/test_support.rs` para o novo método — verificar `cargo test -p api` compilando
- [x] 2.4 Mapear violações das constraints `admin_user_single_active` e `admin_user_email_key` no `save` do `AdminUserRepositorySqlx` para mensagens claras — verificar teste de integração de segundo admin ativo

## 3. Aplicação (use case)

- [x] 3.1 Criar `SeedAdminInput` e `SeedAdminOutput` (`Created`, `AlreadyExists`, `ActiveAdminExists`) em `application/dto.rs`, com validação de e-mail (VO `Email`) e senha (não vazia, ≥ 8 caracteres e diferente de `'123'`) — verificar testes de validação em `dto.rs`
- [x] 3.2 Implementar `SeedAdmin` em `application/seed_admin.rs`: busca por e-mail, checa `find_active`, gera hash Argon2id, cria `AdminUser` ativo e persiste; idempotente e sem alterar existente — verificar testes unitários de criação, lowercase, hash, repetição, outro ativo e propagação de erros dos ports
- [x] 3.3 Expor `seed_admin` em `application/mod.rs` — verificar `cargo check -p api`

## 4. CLI `seed-admin`

- [x] 4.1 Adicionar parsing com `clap` em `crates/api/src/main.rs` (`Option<Command>`), mantendo `api` sem subcomando como servidor HTTP e `api seed-admin` como comando explícito — verificar `cargo run -p api -- --help` e `cargo run -p api -- seed-admin --help`
- [x] 4.2 Implementar `run_seed_admin` lendo `DATABASE_URL`, `SEED_ADMIN_EMAIL` e `SEED_ADMIN_PASSWORD`, rodando migrations no boot, executando `SeedAdmin` e reportando o resultado sem senha/hash; ausência de config ou erro de validação sai com código não-zero — verificar execução contra Postgres local
- [x] 4.3 Validar idempotência manual: primeira execução cria, segunda reporta que já existe e não altera o registro — verificar duas execuções consecutivas

## 5. Testes de integração

- [x] 5.1 Adicionar `#[sqlx::test]` em `crates/api/tests/integration.rs`: seed cria admin, hash Argon2id no banco sem texto puro e login HTTP com as credenciais semeadas retorna 200 — verificar `cargo test -p api seed_admin`
- [x] 5.2 Adicionar `#[sqlx::test]`: execução repetida é idempotente, outro admin ativo é ignorado (INV-IA-3) e `find_active` retorna o ativo — verificar suíte de integração verde

## 6. Documentação e qualidade

- [x] 6.1 Documentar o comando `seed-admin`, as variáveis `SEED_ADMIN_*`, a política de senha e a idempotência no `README.md`, `crates/api/AGENTS.md` e no mapa do `AGENTS.md` raiz — verificar documentação publicada
- [x] 6.2 Rodar `cargo fmt --all -- --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` — verificar todos verdes
- [x] 6.3 Rodar o gate de cobertura ≥95% em domain+application (`cargo llvm-cov`) — verificar relatório do gate
- [x] 6.4 Smoke local: subir Postgres, executar `cargo run -p api -- seed-admin` com credenciais de teste, autenticar em `/api/auth/login` e confirmar que `config.senha`/texto puro não aparece no banco nem nos logs — verificar evidências do smoke
