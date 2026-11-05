## Context

Ver `proposal.md` — Why. Esta change fecha a Fase 0 da migração: o alvo (workspace, API Axum, web SSR, Docker/CI) já existe desde a US-000, mas faltam o ponto de extensão do nginx, o controle de flags e os patches de segurança do legado; o legado PHP segue exposto. Convenções de código, camadas e comandos são donas de `AGENTS.md` (raiz + módulos) e `.opencode/skills/skills-standards.md`; a estratégia de migração e o mapeamento de rotas são donos de `docs/migration/portfolio/{migration-strategy,acl-design}.md`.

## Goals / Non-Goals

**Goals:**
- Cortar/rollback rotas por flag em segundos, sem editar e sem downtime no nginx.
- Fechar a exposição pública do legado (P1/P2/P8) mantendo o painel operacional.
- Preparar a ponte de sessão (`auth-guard.php` validando o cookie do alvo) para a Fase 1.

**Non-Goals:**
- Nenhum cutover de tráfego: as 6 flags permanecem `off` ao final desta change.
- Nenhum módulo BC funcional (auth/settings/catalog/content) no alvo.
- **Importação de dados (`legacy-import`) — adiada para change futura** (decisão de 2026-10-30): o alvo não tem tabelas BC nem `LegacyXxxMapper`.
- Substituir o storage de mídia (PEND-004) ou a topologia final do nginx.

## Decisions

1. **Geração declarativa das `location` (flagctl) em vez de blocos manuais**
   - Tabela única de rotas (`flag → URL legada → rota alvo → tipo de location`) + arquivo de estado das flags.
   - `location =` para URLs legadas exatas e `location ^~` para prefixos novos, evitando depender de regex legada.
   - Alternativa descartada: editar o `default.conf` manualmente por cutover (erro humano e rollback lento).

2. **`strangler.conf` gerado e validado antes do reload**
   - Fluxo sempre: regenerar → `nginx -t` → `nginx -s reload`; falha de validação aborta e mantém a config anterior.
   - Cabeçalho AUTO-GERADO para impedir edição manual.

3. **Ponto de extensão mínimo no `default.conf`**
   - Apenas `include /etc/nginx/strangler/*.conf;` + `location ^~ /api/` → `rust-api:4000`, com headers de proxy, timeouts curtos e `proxy_intercept_errors on` (5xx do Rust não cai no PHP).
   - `FF_HOME` não pode ser `location ^~ /` no mesmo `server` (nginx rejeita `location /` duplicado). O `location /` legado passa a incluir `home.inc` (`proxy_pass` quando `FF_HOME=on`) e `root-try-files.inc` (`try_files` quando `off`), preservando o comportamento legado com a flag desligada; `FF_HOME=on` desativa o `try_files` (Fase 5).
   - Rede compartilhada entre os composes resolve PEND-M002: o compose de produção do alvo cria `portfolio-shared` e anexa `api` com alias `rust-api`; o compose legado entra na rede externa `portfolio-shared` e monta `${STRANGLER_CONF_DIR:-../portfolio-rs/nginx/conf.d}` em `/etc/nginx/strangler:ro`.
   - O proxy usa `resolver 127.0.0.11` (DNS embutido do Docker) + `proxy_pass` com variável, para o nginx legado subir mesmo com a API fora do ar (coexistência/rollback) e resolver o alias em tempo de request.
   - Nenhum bloco PHP é alterado.

4. **Patches do legado na ordem P1 → P2 → P8, com aprovação prévia**
   - P1 primeiro (menor diff, mata a exposição anônima e vira alicerce da ponte de sessão); P2 depois (defesa em profundidade); P8 por último (maior patch, toca UX e e-mail, e prototipa a Fase 1).
   - Cada patch é commit isolado no repositório legado, com smoke manual e `git revert` como rollback.
   - PEND-M003 aprovada em 2026-10-30; a change entrega US-001 e US-002.

5. **Importação de dados adiada**
   - `crates/migration-tool`/`legacy-import` não entram nesta change: sem tabelas BC no Postgres e sem `LegacyXxxMapper`, o import não tem contrato de destino nem fonte única de tradução.
   - A retomada exige uma change própria, depois que os BCs criarem tabelas/mappers; o desenho de referência continua em `docs/migration/portfolio/migration-strategy.md` §6.

## Risks / Trade-offs

- [Patch do guard quebra o painel] → Smoke manual obrigatório antes/depois + rollback por `git revert`.
- [Rede nginx ↔ Rust (PEND-M002)] → Rede `portfolio-shared` com alias `rust-api`, resolver Docker e validação `/api/health` pelo nginx no mesmo PR.
- [Regeneração de nginx com config inválida] → `nginx -t` bloqueia reload e mantém a config anterior.
- [Flag sem dono/critério de remoção] → Validação de governança (PEND-M009) no arquivo de flags.
- [Segredo de ambiente (MySQL/SMTP) vazando no repositório] → `.env`/segredos fora do versionamento; dump final sem credenciais.
- [Import adiado atrasa a validação de dados] → Registrado como follow-up; não bloqueia o corte de tráfego nem os patches.

## Migration Plan

1. Criar `tools/flagctl.sh` + tabela de flags + geração do `strangler.conf`; validar `flagctl list` (6 flags `off`) e `nginx -t`.
2. Adicionar o `include` + `location ^~ /api/` + rede compartilhada (`portfolio-shared`, alias `rust-api`) no compose legado; validar `/api/health` via nginx.
3. Com PEND-M003 aprovado: aplicar P1 → smoke → P2 → smoke → P8 → smoke; registrar commits e checklist de rollback.
4. CI: shellcheck no `flagctl.sh`, smoke do flagctl e gates do workspace.

Rollback: `flagctl off` não tem efeito nesta fase (flags `off`); patches do legado revertidos por `git revert`; o `include`/`location ^~ /api/` é aditivo e removível sem afetar o tráfego legado.

## Open Questions

- Transporte de e-mail usado pelo fluxo de token do P8 (SMTP de produção é PEND-002) — até a definição, usar mailer de teste no ambiente de validação.
