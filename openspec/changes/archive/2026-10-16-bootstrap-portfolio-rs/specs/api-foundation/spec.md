# Delta Spec — api-foundation

## Purpose

Contrato de fundação da API Axum: healthcheck, configuração por ambiente, migrations no boot e layout de módulos por Bounded Context.

## ADDED Requirements

### Requirement: Healthcheck HTTP
A API SHALL expor `GET /health` respondendo `200` com JSON `{"status": "ok"}` sem exigir banco.

#### Scenario: health responde ok
- **WHEN** `GET /health` é chamado
- **THEN** a resposta é `200` com corpo `{"status":"ok"}`

### Requirement: Configuração via ambiente
A API SHALL carregar `BIND_ADDR` (default `0.0.0.0:4000`) e `DATABASE_URL` (obrigatória) do ambiente via `.env`, falhando no boot com erro claro quando `DATABASE_URL` estiver ausente.

#### Scenario: DATABASE_URL ausente
- **WHEN** a API sobe sem `DATABASE_URL`
- **THEN** o processo termina com erro `DATABASE_URL is required`

### Requirement: Migrations aplicadas no boot
A API SHALL aplicar as migrations de `migrations/` (SQLx) contra o Postgres antes de aceitar conexões, criando os schemas dos 5 BCs (`identity_access`, `site_settings`, `catalog`, `content_publishing`, `contact`) com timestamps `timestamptz` em UTC.

#### Scenario: boot com banco vazio
- **WHEN** a API inicia contra um Postgres sem migrations aplicadas
- **THEN** todas as migrations são aplicadas e o log registra `database migrations applied`

#### Scenario: idempotência
- **WHEN** a API reinicia com migrations já aplicadas
- **THEN** o boot completa sem reexecutar migrations nem falhar

### Requirement: Layout de módulos por BC
A API SHALL organizar código de BC em `crates/api/src/modules/<bc>/{domain,application,infrastructure,interfaces}`, com dependência de domínio restrita a `shared-kernel`.

#### Scenario: novo BC nasce no layout
- **WHEN** um novo bounded context é criado
- **THEN** suas camadas nascem nos diretórios previstos do rust-namespace-layout
