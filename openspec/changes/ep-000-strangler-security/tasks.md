## 1. Pré-condições e governança

- [x] 1.1 Registrar dono, data e critério de remoção das 6 flags (`FF_AUTH`, `FF_SETTINGS`, `FF_CONTACT`, `FF_CATALOG`, `FF_CONTENT`, `FF_HOME`) no arquivo de flags — verificar `flagctl list` refletindo as 6 entradas (PEND-M009)
- [x] 1.2 Confirmar a topologia nginx ↔ Rust (rede compose compartilhada) no compose legado — verificar que o container da API é resolvível como `rust-api` a partir do nginx (PEND-M002)
- [x] 1.3 Registrar a aprovação PEND-M003 para os patches do legado antes de iniciar o grupo 5 — verificar evidência de aprovação anexada à issue

## 2. flagctl e strangler.conf (US-001)

- [x] 2.1 Criar `tools/flagctl.sh` com `on|off|list` sobre a tabela de rotas legadas → rotas alvo — verificar `flagctl list` mostrando as 6 flags `off`
- [x] 2.2 Implementar a geração do `nginx/conf.d/strangler.conf` (cabeçalho AUTO-GERADO, `location =` para URLs legadas e `^~` para prefixos) — verificar o conteúdo gerado nos casos on/off de uma flag
- [x] 2.3 Encadear validação `nginx -t` + `nginx -s reload` com aborto em falha — verificar que uma config inválida não é aplicada e a anterior permanece
- [x] 2.4 Adicionar shellcheck no `flagctl.sh` — verificar `shellcheck tools/flagctl.sh` sem erros

## 3. Ponto de extensão no nginx legado (US-001)

- [x] 3.1 Adicionar `include /etc/nginx/strangler/*.conf;` no `server :80` e os includes `home.inc`/`root-try-files.inc` no `location /` do compose legado, preservando PHP/`try_files` — verificar `nginx -t` verde e rotas PHP respondendo
- [x] 3.2 Adicionar `location /api/` → `rust-api:4000` com headers de proxy, timeouts curtos e `proxy_intercept_errors on` — verificar `GET /api/health` via nginx retornando `200`
- [x] 3.3 Configurar a rede compartilhada entre os composes — verificar resolução e acesso ao container da API a partir do nginx

## 4. Qualidade e CI (US-001)

- [x] 4.1 Adicionar job de CI que roda shellcheck no `flagctl.sh` e o smoke `scripts/flagctl-smoke.sh` — verificar job verde em PR
- [x] 4.2 Criar smoke E2E do flagctl em staging — verificar `nginx -t` após on/off
- [x] 4.3 Rodar `cargo test --workspace`, `cargo check --workspace`, `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` — verificar todos verdes

## 5. Patches de segurança do legado (US-002 — aprovada PEND-M003 em 2026-10-30)

- [x] 5.1 P1 — criar `sistema/painel/auth-guard.php` e substituir as 6 cópias, cobrindo os 17 endpoints AJAX — verificar `curl` sem cookie → 401/redirect e smoke do painel com sessão
- [x] 5.2 P2 — converter as queries com interpolação para prepared statements e whitelist de `$tabela` — verificar payloads de SQLi sem efeito e CRUDs operacionais
- [x] 5.3 P8 — armazenar/verificar senha por hash e rotacionar a credencial `'123'` — verificar login por hash, credencial default recusada e dump sem senha em claro
- [x] 5.4 P8 — recuperação por token de uso único com expiração, sem enviar senha em claro — verificar token expirado e token reutilizado recusados
- [x] 5.5 Remover a senha do form de configurações do painel — verificar que nenhum campo expõe a senha
- [x] 5.6 Smoke manual pós-patches (login, CRUD banner, exclusão, contato, recuperação de senha) — verificar evidências registradas
- [ ] 5.7 Registrar commits dos patches e checklist de rollback por `git revert` com data de aplicação (PEND-M003/PEND-015) — verificar documentação na issue

## 6. Fechamento

- [x] 6.1 Confirmar `flagctl list` com as 6 flags `off` e `nginx -t` verde com o include — verificar saída dos comandos
- [ ] 6.2 Atualizar o backlog (US-001/US-002) e sincronizar as tasks da change com a issue — verificar checkboxes e status no tracker

## Fora de escopo (adiado em 2026-10-30)

- `legacy-import` (`crates/migration-tool`, `--dry-run`/`--phase`/`--full`, `setval`, usuário MySQL `migrator`): adiado para change futura porque o alvo ainda não tem tabelas BC nem `LegacyXxxMapper`. Tasks 4.1–4.5 (numeração anterior) e os smoke/memory-check dependentes foram removidos.
