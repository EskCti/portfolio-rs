## Why

A US-000 entregou a fundação do alvo (workspace, shared-kernel, API, web SSR, Docker/CI), mas o Strangler Fig ainda não existe: não há como cortar rotas BC a BC nem reverter um cutover em segundos. Ao mesmo tempo, o legado PHP segue exposto publicamente (17 endpoints AJAX sem sessão — DEF-001; SQL injection — DT-001) e guarda a credencial `'123'` em texto puro (RN-015). Sem essas duas frentes a Fase 0 da migração não fecha e os épicos funcionais (EP-001+) não podem cortar tráfego com segurança.

A importação de dados (`legacy-import`) foi **adiada para uma change futura** (decisão de 2026-10-30): o Postgres alvo ainda só tem schemas BC vazios e os `LegacyXxxMapper` da ACL não existem, então o import não teria contrato de destino para validar.

## What Changes

- **Infraestrutura do Strangler (US-001)**:
  - `tools/flagctl.sh` (`on|off|list`) com a tabela das 6 flags (`FF_AUTH`, `FF_SETTINGS`, `FF_CONTACT`, `FF_CATALOG`, `FF_CONTENT`, `FF_HOME`) que gera `nginx/conf.d/strangler.conf` (AUTO-GERADO) usando `location =` (exato) e `^~` (prefixos), valida com `nginx -t` e recarrega com zero downtime.
  - Ponto de extensão no `nginx/conf.d/default.conf` do compose legado (`include /etc/nginx/strangler/*.conf;` + `location /api/` → `rust-api:4000`), rede compose compartilhada (PEND-M002) e blocos PHP/`try_files` preservados.
- **Patches de segurança do legado (US-002 — aprovada PEND-M003 em 2026-10-30)**:
  - **P1** guard central `sistema/painel/auth-guard.php` substituindo as 6 cópias e cobrindo os 17 endpoints AJAX (sem sessão → 401/redirect).
  - **P2** prepared statements (`PDO::prepare/execute`) nos pontos de escrita/leitura interpolados, com whitelist de `$tabela` por módulo.
  - **P8** hash de senha (`password_hash`/`password_verify`) + recuperação por token de uso único com expiração, remoção da senha em claro do form de config e do dump versionado, e rotação da credencial `'123'` (PEND-015).
- **BREAKING (legado)**: endpoint AJAX sem sessão deixa de responder dados; credencial default `'123'` deixa de funcionar após a rotação. Nenhuma rota é cortada nesta change (flags todas `off`).

## Capabilities

### New Capabilities

- `strangler-infra`: geração declarativa de `location` do nginx por flag, validação/reload sem downtime e ponte `include` + `/api/` no nginx legado.
- `legacy-security`: hardening do legado PHP — guard único de sessão, prepared statements e hash de senha com recuperação por token de uso único.

### Modified Capabilities

(nenhuma — `api-foundation`, `web-admin-shell`, `shared-kernel` e `workspace-ci-quality` não mudam de requisito nesta change; os gates de CI existentes passam a cobrir os novos alvos).

## Impact

- **Código**: novo `tools/flagctl.sh`, `nginx/strangler/` (flags + rotas) e alterações isoladas no repositório legado (`sistema/painel/auth-guard.php`, endpoints AJAX e `*.php` de escrita).
- **Infra**: compose legado ganha `include` + `location /api/` e rede compartilhada com o compose do alvo.
- **Dependências**: `shellcheck` no CI; sem novas crates de domínio.
- **Sistemas**: legado continua servindo 100% do tráfego (flags `off`); nenhum cutover nesta fase.
- **Aprovações/gates**: PEND-M003 aprovada em 2026-10-30; topologia nginx ↔ Rust (PEND-M002) e dono/data/critério de remoção das flags (PEND-M009) confirmados/documentados.
- **Referências**: `docs/planning/portfolio/backlog.md` US-001/US-002; `docs/migration/portfolio/migration-strategy.md` §3 e §5; `docs/migration/portfolio/acl-design.md` §2 e §5; `docs/migration/portfolio/risks.md` §3.
