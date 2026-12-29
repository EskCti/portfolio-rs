## Context

Ver `proposal.md` — Why e `specs/identity-access/spec.md` — requisitos. O alvo já tem o BC Identity & Access completo (`AdminUser`, `PasswordHash` Argon2id, `AdminUserRepositorySqlx`, migration `identity_access.admin_user` com o índice parcial `admin_user_single_active` para INV-IA-3) e o `legacy-import --phase 1` em `crates/migration-tool`. Restrições: camadas de `crates/api/AGENTS.md` (domain sem sqlx/axum, application sem axum), `Result<T> = Result<T, Vec<DomainError>>`, contrato de erro, DoD com cobertura ≥95% em domain+application e `cargo clippy --workspace --all-targets -- -D warnings`. O legado tinha seed em request com senha `'123'` (DT-004/RN-015); o alvo não pode repetir isso.

## Goals / Non-Goals

**Goals:**
- Criar o administrador inicial de forma explícita, idempotente e segura em banco novo ou ambiente local sem MySQL legado.
- Reutilizar domínio, hash Argon2id, validação de e-mail e repositório SQLx existentes, sem duplicar regra de negócio.
- Manter a regra de negócio testável na camada `application` (dentro do gate de cobertura) e o CLI como adapter fino.

**Non-Goals:**
- Sem seed automático no boot da API, middleware ou requisição HTTP (DT-004).
- Sem senha default no código, `.env.example` ou migration (RN-015/PEND-015).
- Sem alterar, reativar ou redefinir senha de administrador existente.
- Sem seed de `site_settings`/conteúdo (EP-002/EP-004) e sem endpoint HTTP de bootstrap.
- Sem mudança no `legacy-import`, nas rotas de auth ou no esquema do banco.

## Decisions

1. **Subcomando `seed-admin` no binário `api`**
   - `crates/api/src/main.rs` ganha parsing com `clap` (`Option<Command>`): sem subcomando continua servindo HTTP; `api seed-admin` executa o seed e encerra.
   - Reusa `Settings::from_env` (`DATABASE_URL`), `sqlx::migrate!` no boot do comando (idempotente, funciona em banco vazio) e o `AdminUserRepositorySqlx` já existente.
   - Fica disponível na imagem de produção sem alterar `Dockerfile.api`: `docker compose run --rm api seed-admin` (envs passadas explicitamente).
   - Alternativas descartadas: binário no `crates/migration-tool` (não fica na imagem da API e mistura seed com import legado); auto-seed no boot via env (não explícito, risco de credencial involuntária); endpoint HTTP de setup (superfície de ataque); script SQL/psql (duplicaria validação e hash).

2. **Regra de negócio em um use case do BC**
   - Novo `SeedAdmin` em `crates/api/src/modules/identity_access/application/seed_admin.rs`, com `SeedAdminInput`/`SeedAdminOutput` em `application/dto.rs`, implementando `UseCase<SeedAdminInput, SeedAdminOutput>`.
   - `SeedAdminInput::validate` usa `Email::try_new` (lowercase) e exige senha não vazia, com pelo menos 8 caracteres e diferente de `'123'`; senha segue a política já usada em `ChangePassword`/`ConfirmPasswordReset`.
   - O use case gera `PasswordHash::hash_password` (Argon2id), cria `AdminUser::create` (status `active`) e persiste via `AdminUserRepository`.
   - Alternativa descartada: lógica no CLI/SQL — não testável no gate de cobertura e divergiria das regras do domínio.

3. **Idempotência e INV-IA-3**
   - Ordem do use case: `find_by_email` → se existe, retorna `SeedAdminOutput::AlreadyExists` sem alterar nada; `find_active` → se existe outro ativo, retorna `SeedAdminOutput::ActiveAdminExists` sem gravar; caso contrário, cria e salva.
   - Novo método `find_active(&self) -> Result<Option<AdminUser>>` no port `AdminUserRepository`, com implementação SQLx (`WHERE status = 'active' LIMIT 1`) e mocks atualizados.
   - O índice parcial `admin_user_single_active` continua sendo a garantia final contra corrida; `AdminUserRepositorySqlx::save` passa a mapear violação das constraints `admin_user_single_active` e `admin_user_email_key` para mensagens claras em vez de "erro interno".
   - Alternativa descartada: tentar `save` direto e capturar erro — perde a idempotência para admin existente com outro e-mail e não distingue conflito de falha de banco.

4. **Credenciais apenas por ambiente**
   - `SEED_ADMIN_EMAIL` e `SEED_ADMIN_PASSWORD` lidas do processo/`.env` (via `dotenvy`), sem defaults; ausência falha com mensagem clara. `DATABASE_URL` continua obrigatória.
   - Não há flag `--password` (evita vazamento em histórico/process list). Senha e hash nunca são impressos nem logados; a saída reporta apenas o resultado (`criado`/`já existe`/`seed ignorado`) e o e-mail quando aplicável.
   - `.env.example` recebe as variáveis com `SEED_ADMIN_PASSWORD=` vazio e comentário de uso local; `.env` segue ignorado pelo git.

5. **Testes e cobertura**
   - Unitários do use case e do DTO em `application/tests.rs`/`dto.rs`: criação, normalização lowercase, hash Argon2id, execução repetida, outro admin ativo, e-mail inválido, senha fraca/`'123'`/vazia e falhas dos ports.
   - Integração SQLx em `crates/api/tests/integration.rs` (`#[sqlx::test]`): seed cria admin e login HTTP funciona; segunda execução é idempotente; segundo admin ativo é ignorado; senha não aparece em claro no banco.
   - `main.rs`/`config.rs` e a infraestrutura ficam fora do gate de cobertura conforme regex do CI; a regra fica coberta em `application`.

## Risks / Trade-offs

- [Senha fraca passada pelo operador] → validação mínima de 8 caracteres e recusa explícita de `'123'`; `.env.example` sem valor e README orientando senha forte.
- [Corrida entre duas execuções do seed ou com o import] → `find_active`/`find_by_email` reduzem a janela; o índice parcial garante no máximo um ativo e o `save` mapeia a violação para erro claro.
- [Seed executado em produção por engano] → só roda com o subcomando explícito e as duas envs definidas; é idempotente e não altera o admin existente; senha nunca é logada.
- [Administrador existente inativo com o mesmo e-mail] → seed não reativa nem redefine senha; reporta que já existe (mudança de status/credencial exige fluxo próprio).
- [Variável `SEED_ADMIN_PASSWORD` esquecida no `.env`] → comando falha antes de conectar/gravar (validação de configuração) e não cria admin parcial.

## Migration Plan

1. Adicionar `find_active` ao port/repositório SQLx e atualizar mocks/testes de aplicação.
2. Implementar `SeedAdmin` + DTOs + testes unitários e de integração SQLx.
3. Adicionar o subcomando `seed-admin` no `main.rs` do `api` (clap) e atualizar `api/Cargo.toml`.
4. Atualizar `.env.example`, `README.md`, `crates/api/AGENTS.md` e o mapa do `AGENTS.md` raiz.
5. Validar: `docker compose up -d postgres`; definir `SEED_ADMIN_*`; `cargo run -p api -- seed-admin`; repetir o comando (idempotência); login via API/web; `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` e cobertura.
6. Rollback: não há migration de dados nem alteração de schema; reverter o commit remove o comando. Administradores já criados permanecem intactos e o `legacy-import` continua sendo o caminho de produção com legado.
