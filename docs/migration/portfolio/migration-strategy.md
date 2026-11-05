# Estratégia de Migração — Sistema Portfólio EskCti

**Baseado em**: `docs/discovery/portfolio/{requirements,ddd-analysis,screens,delivery-inventory,domain-model}.md` + `docs/discovery/portfolio/analysis/{legacy-code-analysis,architecture-assessment}.md` + `docs/modeling/portfolio/{ddd-strategic-model,ddd-tactical-model,ddd-operational-notes}.md`
**Data**: 2026-10-11
**Skills aplicadas**: `analyse/migration-strategy-advisor` + `req-migration-strategy`
**Padrão escolhido**: **Strangler Fig** (façade no nginx, corte por path) + **ACL temporária de migração** + **Parallel Run obrigatório antes do cutover dos BCs Core**
**Legado**: monólito PHP procedural em `/home/eskokado/Projetos/EskCti/portfolio` (somente leitura — nenhum arquivo alterado nesta análise)
**Alvo**: repositório irmão `~/Projetos/EskCti/portfolio-rs` — Cargo workspace (`crates/shared-kernel` + `crates/api`), Axum na porta 4000, SQLx + Postgres, monólito modular por BC (5 BCs), duas superfícies web (site público + painel `/sistema`)
**Convenção**: identificadores em inglês; evidências do legado em `arquivo:linha`; pendências desta fase em T07 (`PEND-Mxxx`); impacto por fase em T09.

---

## 1. Diagnóstico do Legado (Fase 1 do skill)

### 1.1 — Classificação do estado atual

| Dimensão | Sinal observado | Impacto na migração |
|---|---|---|
| **Cobertura de testes** | **0%** (RNF-007: zero testes, zero CI) | Alto risco de regressão silenciosa → exige Parallel Run + render diff para os BCs Core |
| **Acoplamento** | `conexao.php` fan-in ≈ 23 (DT-008); `index.php` god page 663 LOC com 7 queries (CLN-001); duplicação upload 6× / CRUD 4× / guard 6× (DT-007) | Extração só é segura por fronteira de BC; cópia de código não pode ser herdados pelo alvo |
| **Banco compartilhado** | 1 schema MySQL 5.7 com 6 tabelas; God Row `config` com 23 colunas misturando credencial + identidade (DDD-003, `portfolio.sql:52-76`) | Exige Strangler + schema separation no alvo; quebra do God Row na Fase 1-2 (DEC-003) |
| **Documentação** | Agora existe (discovery + modelagem completos) | Reduz incerteza de domínio; restam pendências de dados (PEND-008) |
| **Dependências externas** | `mail()` sem SMTP/TLS (DT-010), YouTube embed, WhatsApp link, CDNs | Só o e-mail exige adapter (`MailerPort`); demais são Separate Ways |
| **Tráfego/uso** | Site institucional, 1 operador, volume baixo (RNF-012: site deve permanecer disponível) | Janelas de manutenção baratas, mas downtime público deve ser ~0 → corte por path, nunca do todo |

### 1.2 — Risco por Bounded Context

| BC | Risco | Complexidade | Valor (subdomínio) | Dependências no legado | Cobertura de testes |
|---|---|---|---|---|---|
| BC-001 Identity & Access | Baixo | Baixa | **Generic** | `config.email`/`config.senha`, `autenticar.php`, `recuperar.php`, guards 6× | 0% |
| BC-002 Site Settings | Médio | Média | Supporting | God Row `config` (23 colunas), 4 scripts `salvar-*.php` de títulos, uploads logo/ícone | 0% |
| BC-005 Contact | Baixo | Baixa | Supporting | `enviar.php` + `mail()`; destinatário vem de `config.email` | 0% |
| BC-004 Catalog | **Alto (Core)** | Média | **Core** | tabelas `servicos`/`trabalhos`, CRUDs 2× duplicados, RN-011 (`**`), títulos em `config` | 0% |
| BC-003 Content Publishing | **Alto (Core)** | Média | **Core** | tabelas `banner`/`sobre`/`equipe`, singletons, RN-002/RN-010, upload 3× | 0% |

---

## 2. Padrão de Migração — Strangler Fig

### 2.1 — Desenho escolhido

O **nginx (porta 80) permanece como façade único** durante toda a migração: continua executando o PHP-FPM do legado e ganha **proxy reverso por path** para a API Rust (`:4000`). O corte é feito **rota a rota, BC a BC**, com feature flags que geram os `location` do nginx (rollback em segundos via `nginx -s reload`).

```
                    cliente (navegador)
                          │  porta 80
                          ▼
              ┌───────────────────────┐
              │  nginx (façade)       │  location blocks GERADOS por flagctl
              │  (legado, porta 80)   │  (nginx/conf.d/strangler.conf)
              └──────────┬────────────┘
        rota flagada     │      demais rotas
        (BC migrado)     │      (BC pendente)
              ▼          │          ▼
   ┌──────────────────┐  │   ┌──────────────────┐
   │ API Rust (Axum)  │  │   │ PHP-FPM legado   │──▶ MySQL 5.7
   │ :4000            │  │   │ index.php, painel│    (fonte da verdade
   │ modules/<bc>/    │◀─┼─────── sync (ACL) ──┼──▶  até o cutover do BC)
   │ Postgres         │  │   └──────────────────┘
   └──────────────────┘
```

Pilares do desenho:

1. **Façade única (nginx)** — o visitante nunca muda de URL; o operador também não (as URLs legadas do painel são mapeadas para as rotas novas no nginx).
2. **Corte por BC** — cada fase desliga o caminho legado de um subdomínio, preservando o resto.
3. **ACL temporária de migração** — componentes `LegacyXxxAdapter`/`LegacyXxxMapper`/`IXxxLegacyPort` no lado Rust traduzem o modelo MySQL (flat, strings `'Imagem'/'Vídeo'`, colunas repurposadas) para o domínio; detalhe em `acl-design.md`.
4. **Fonte da verdade explícita por fase** — antes do cutover de um BC, o MySQL é a fonte da verdade e replica para o Postgres; depois do cutover, inverte (ver §7).
5. **Parallel Run obrigatório para os BCs Core** (Catalog e Content Publishing) — shadow read + diff de render + replay de divergências antes de inverter a fonte da verdade.

### 2.2 — Alternativas descartadas (e por quê)

| Alternativa | Por que foi descartada |
|---|---|
| **Big Bang (reescrita total + troca de uma vez)** | Viola o guardrail da skill e a RNF-012 (site deve permanecer disponível). O sistema tem 0% de testes — não há rede de segurança para validar paridade de uma vez só; qualquer erro de modelagem (ex.: perda do workaround RN-011, `**`) só se manifestaria em produção. Custo de rollback: voltar o mundo inteiro. |
| **Branch by Abstraction sozinho** | Cabe apenas para trocar uma implementação atrás de uma interface **dentro** do mesmo processo. O legado não tem nenhuma porta/interface (HEX-001: zero ocorrências de `interface`) — não há abstração atrás da qual se esconder. Só faria sentido *dentro* do alvo Rust (ex.: trocar `MediaStoragePort`), não como estratégia de migração do todo. |
| **Blue-Green do sistema inteiro** | Exigiria manter o sistema novo em paridade 100% antes do primeiro corte — com 0 testes e 6 tabelas de domínio latente, o tempo de "paridade" é indeterminado e o primeiro corte vira um big bang disfarçado. Strangler entrega valor (segurança) já na Fase 1. |
| **Dual-write universal desde a Fase 0** | Duplaria a complexidade de escrita de todos os BCs (inclusive os que só lerão dados) sem necessidade: o site público é somente leitura sobre as tabelas de conteúdo; a inversão de sincronização por fase (§7) é suficiente e mais barata. |
| **Migrar tudo para framework PHP (Laravel/Symfony) e manter PHP** | Não resolve as dependências EOL (PHP 8.0rc EOL desde dez/2023, MySQL 5.7 EOL — DT-013) nem a decisão já tomada de alvo Rust/Axum; reescreveria o domínio duas vezes. A avaliação de arquitetura já descartou reescrita em framework (`architecture-assessment.md` §5). |
| **Microserviços por BC** | DESC-005 (`ddd-operational-notes.md`): 1 operador, 6 tabelas, 0 jobs, 0 API pública — distribuição multiplicaria custo operacional sem evidência de carga/times divergentes. O monólito modular mantém as fronteiras de BC por módulos e dependências, com splitting futuro viável. |

### 2.3 — Parallel Run (obrigatório para BCs Core)

Antes de inverter a fonte da verdade de **Catalog (Fase 3)** e **Content Publishing (Fase 4)**:

1. **Shadow read**: replicação MySQL → Postgres contínua; o Rust monta os view models (listagens do painel e seções da home) a partir do Postgres.
2. **Render diff**: job `diff-render` compara snapshots HTTP do legado (`/` e fragmentos do painel) com os gerados a partir do alvo; relata divergências.
3. **Replay check**: job `legacy-replay` relê as tabelas legadas pelo ACL e detecta linhas divergentes entre os dois lados (pega escrita perdida pela sincronização).
4. **Saída do Parallel Run**: N dias consecutivos (recomendado 7) sem divergência + walkthrough de leitura do painel novo aprovado pelo operador. Só então o cutover do BC inverte a sincronização (Postgres → MySQL).

---

## 3. Topologia da Coexistência

| Elemento | Durante a migração | Depois do cutover total (Fase 5) |
|---|---|---|
| nginx :80 | Façade PHP + proxy reverso por path para Rust (location blocks gerados) | Façade somente Rust (`location /` → `:4000`) |
| PHP-FPM + MySQL 5.7 | Ativos no compose legado (`docker-compose.yml`) até a Fase 5 | Parados; dump final arquivado |
| Postgres | Fonte da verdade dos BCs já migrados | Fonte única |
| Rust `:4000` | Container `portfolio-rs-api` alcançável pelo nginx (rede compartilhada ou `host.docker.internal` — PEND-M002) | Idem |

### 3.1 — Feature flags (duas camadas)

| Camada | Mecanismo | Exemplos | Rollback |
|---|---|---|---|
| **Roteamento (nginx)** | `tools/flagctl.sh` gera `nginx/conf.d/strangler.conf` (AUTO-GENERADO) a partir de uma tabela de rotas + flags ativas; `nginx -t && nginx -s reload` | `FF_AUTH`, `FF_SETTINGS`, `FF_CONTACT`, `FF_CATALOG`, `FF_CONTENT`, `FF_HOME` | `flagctl off <flag>` + reload (segundos) |
| **App (Rust)** | variáveis de ambiente do `portfolio-rs-api` | `LEGACY_SYNC_DIRECTION=legacy_to_target\|target_to_legacy\|off`, `SHADOW_RENDER_CATALOG=on`, `SHADOW_RENDER_CONTENT=on` | Reiniciar container com env anterior |

Regra: **uma flag por rota cortevel**; toda flag tem dono, data de ativação e critério de remoção (após estabilidade, a location permanente substitui a flag).

### 3.2 — Sessão durante a coexistência (ponte legado ↔ alvo)

Após o cutover da Fase 1, o login vive no alvo (`rs_session`, cookie httpOnly). As páginas PHP restantes do painel ainda checam `$_SESSION['nome']` (guard copiado 6×). A ponte:

- O **quick win P1** (ver `risks.md`) substitui os 6 guards por um único `sistema/painel/auth-guard.php`;
- esse guard aceita **duas** origens: `$_SESSION['nome']` (legado) **ou** cookie `rs_session` validado via `GET /api/auth/session/verify` (endpoint interno do Rust protegido por segredo compartilhado).
- O operador loga **uma vez** no login novo; as páginas PHP ainda não migradas continuam funcionando.

---

## 4. Sequência de Migração (Fases 0 → 5)

Ordem definida: **Generic/Identity → Supporting/Settings+Contact → Core/Catalog (com Parallel Run) → Content Publishing (com Parallel Run) → cutover do site público e desligamento**.

| Fase | BC / Escopo | Tipo | Risco | Estimativa | Dependências |
|---|---|---|---|---|---|
| **0** | Bootstrap: workspace `portfolio-rs`, shared-kernel, Postgres+migrações SQLx, CI, docker, flagctl + nginx estrangulador, ferramenta `legacy-import`, quick wins P1/P2/P8 no legado (com aprovação) | TECH | Baixo | 1 sprint | — |
| **1** | **Identity & Access** (Generic) — `admin_user`, Argon2id, login/reset/logout, middleware de sessão, ponte de sessão | Generic | Baixo | 1 sprint | Fase 0 |
| **2** | **Site Settings + Contact** (Supporting) — quebra do God Row, painel de config, endpoint de contato + `MailerPort` | Supporting | Médio | 1–2 sprints | Fase 1 |
| **3** | **Catalog** (Core) — `Service` + `PortfolioItem`; **Parallel Run → cutover** | Core | Alto | 2 sprints + 1 sprint de Parallel Run | Fase 2 |
| **4** | **Content Publishing** (Core) — `Banner` + `AboutPage` + `TeamMember`; **Parallel Run → cutover** | Core | Alto | 2 sprints + 1 sprint de Parallel Run | Fase 3 |
| **5** | **Cutover do site público + desligamento do legado** — home one-page no alvo, encerramento da replicação, arquivamento de tabelas, parada de PHP/MySQL | Core/Final | Médio | 0,5 sprint | Fase 4 |

---

## 5. Detalhe por Fase

> Cada fase segue o mesmo contrato: escopo → entregas → feature flags → coexistência → fonte da verdade → exit criteria (T09 resumido) → critérios de desligamento do legado do BC → rollback.

### Fase 0 — Bootstrap (TECH)

**Escopo**: solo técnico do alvo e preparação do legado. Nenhum corte de rota ainda (flags todas `off`).

**Entregas**:
- `~/Projetos/EskCti/portfolio-rs`: Cargo workspace `crates/shared-kernel` (Result/DomainError + VOs de mídia e primitivas — DEC-006) + `crates/api` (router Axum, middleware de sessão, 5 pastas `modules/<bc>/` vazias por scaffold);
- Postgres no compose do alvo + migrações SQLx iniciais (schemas por BC: `identity_access`, `site_settings`, `catalog`, `content_publishing`);
- CI: `cargo test --workspace`, `cargo clippy`, job de arquitetura (deps do workspace) e `memory-check`;
- `tools/flagctl.sh` + ponto de extensão no nginx (`include` de `strangler.conf` + `location /api/`);
- bin `legacy-import` (reutiliza os `LegacyXxxMapper` — ver §6) com usuário MySQL somente-SELECT (`GRANT SELECT`);
- quick wins de segurança **aprovados pelo usuário** no legado: P1 (guard central), P2 (prepared statements), P8 (hash + token) — ordem e detalhes em `risks.md`.

**Feature flags criadas (todas off)**: `FF_AUTH`, `FF_SETTINGS`, `FF_CONTACT`, `FF_CATALOG`, `FF_CONTENT`, `FF_HOME`.

**Coexistência**: nenhum tráfego para o Rust ainda; legado intocado funcionalmente.

**Fonte da verdade**: MySQL (tudo).

**T09 — Impacto**: processos = nenhum; sistemas = nginx ganha include (reversível); dados = criação do Postgres vazio; segurança = **melhora** (P1/P2/P8); testes = smoke script manual do legado antes/depois dos patches; prazo = 1 sprint; riscos = patch do guard quebrar painel (mitigado: smoke test + rollback por git revert).

**Exit criteria**:
- [ ] `cargo test --workspace` verde no CI; app sobe em `:4000` com healthcheck;
- [ ] `legacy-import --dry-run` roda contra o MySQL de produção e emite relatório de exceções sem gravar nada;
- [ ] `flagctl list` mostra 6 flags off; `nginx -t` verde com o include;
- [ ] smoke test do painel legado aprovado **após** P1/P2/P8 (login, CRUD banner, excluir, contato);
- [ ] credencial do legado rotacionada e `'123'` eliminada (PEND-015 encerrada).

**Critérios de desligamento do legado (fase)**: não aplicável (fase de solo).

**Rollback**: reverter os patches do legado por git (arquivos pequenos e isolados); `flagctl` sem efeito (flags off); alvo pode permanecer inativo sem impacto.

---

### Fase 1 — Identity & Access (Generic)

**Escopo**: primeira extração BC — toda a superfície de autenticação.

**Entregas**:
- módulo `modules/identity-access/`: `AdminUser` (UUID, `password_hash` Argon2id, `reset_token`+`reset_expires_at`), use cases `AuthenticateAdmin`, `Logout`, `RequestPasswordReset`, `ConfirmPasswordReset`, `ChangePassword` (INV-IA-1/2);
- tabelas `identity_access.admin_user` + `identity_access.password_reset_token`;
- importação única: `config.email` → `AdminUser.email` (lowercase); `config.senha` (texto puro) → hash Argon2id **no ato da importação** (o texto puro nunca entra no Postgres);
- login + modal de recuperação + confirmar-reset servidos pelo alvo em `/sistema/`; feedback genérico no reset (sem "Email não Cadastrado!!");
- ponte de sessão: guard patchado (P1) valida `rs_session` via `/api/auth/session/verify`;
- roteamento: `FF_AUTH` liga `location = /sistema/`, `=/sistema/index.php`, `=/sistema/autenticar.php`, `=/sistema/recuperar.php`, `=/sistema/painel/logout.php`, `=/sistema/painel`, `=/sistema/painel/security` e o prefixo `/sistema/recuperar/` → alvo, com alvo por rota (páginas no web `rust-web:3000`, endpoints na API `rust-api:4000`); o nginx legado proxya `/auth/` e `/pkg/` para o web.

**Feature flags**: `FF_AUTH=on` (rollback em segundos). App: nenhuma.

**Coexistência**: painel de conteúdo continua PHP com guard já patchado (P1) aceitando `rs_session`. O form de contato e o site público não são afetados.

**Fonte da verdade**: **Alvo** para credencial e sessão a partir do cutover. `config.senha` vira campo morto no legado (mantido, não sincronizado — ver restrição de rollback em §5/Fase 1-rollback).

**T09 — Impacto**: processos = operador ganha reset de senha por token (hoje recebe senha em claro); sistemas = rota de login + 4 endpoints legados desligados; dados = 1 row `config` importada parcialmente (email; senha re-hashed); segurança = elimina RN-001/RN-008/RN-015 do fluxo ativo; testes = testes de integração SQLx de auth + smoke manual de login/reset; prazo = 1 sprint; riscos = operador trancado fora (mitigado: `ConfirmPasswordReset` + reset via console SQL documentado; 1 admin).

**Exit criteria**:
- [ ] login/logout/reset testados (unit + integração + E2E manual);
- [ ] 100% do tráfego de `/sistema/` (login) passando pelo nginx para o Rust por 7 dias sem rollback;
- [ ] ponte de sessão validada: operador loga no alvo e acessa páginas PHP restantes do painel;
- [ ] nenhuma leitura de `config.senha` restante no caminho ativo (`grep` no legado + tráfego nginx);
- [ ] CI com cobertura ≥ 95% em domain+application do módulo.

**Critérios de desligamento do legado (BC Identity)**:
- [ ] 30 dias estáveis com `FF_AUTH=on`;
- [ ] `autenticar.php`/`recuperar.php` removidos do container (ou bloqueados por `location` permanente com 410);
- [ ] rollback de auth não é mais necessário → restrição de "sem mudança de senha" encerrada.

**Rollback**: `flagctl off FF_AUTH` + reload → login volta ao PHP. Pré-condição do rollback: a senha do operador **não pode ter sido trocada no alvo** durante a coexistência (restrição documentada; se trocada, o procedimento de emergência é redefinir `config.senha` no MySQL via console e reabrir a rota legada — PEND-M005).

---

### Fase 2 — Site Settings + Contact (Supporting)

**Escopo**: quebra do God Row `config` (DEC-003) e do endpoint de contato.

**Entregas**:
- módulo `site-settings`: agregado singleton `SiteSettings` (INV-SS-1/2, `whatsapp_link()` INV-SS-3, SocialLinks renomeadas `githubUrl`/`wakatimeUrl` — RN-014), use cases `GetSiteSettings`, `UpdateSiteSettings`, `UpdateSectionHeading`, `UploadBrandAsset`;
- módulo `contact`: VO `ContactMessage` (validação server-side), use case `SendContactMessage`, `MailerPort` com adapter SMTP/TLS (PEND-002) + `ContactMessageSent/Failed` (INV-CT-1/2);
- migração das 22 colunas públicas de `config` → `site_settings.site_settings` (credencial **não** migra — Fase 1);
- `MediaStoragePort` + adapter `LegacySharedMediaStorage`: durante a coexistência, uploads de logo/ícone são gravados **no caminho legado** (`img/logo.png`/`img/icone.png`) para o site PHP continuar renderizando;
- roteamento: `FF_SETTINGS` (`=/sistema/painel/index.php` → `/sistema/painel/config`; `=/sistema/painel/scripts/salvar-config.php` + `salvar-{servicos,trabalhos,equipe}.php` → API de settings/títulos) e `FF_CONTACT` (`=/enviar.php` → `POST /api/contact`).

**Feature flags**: `FF_SETTINGS`, `FF_CONTACT`. App: `LEGACY_SYNC_DIRECTION=target_to_legacy` (replica Postgres → MySQL `config`).

**Coexistência**: o form de contato da home legada (`action="enviar.php"`) passa a ser atendido pelo alvo **sem alterar a home**; o site público continua lendo `config` do MySQL — que passa a ser **espelhada pelo alvo** após o cutover desta fase.

**Fonte da verdade**: a partir do cutover, **Alvo** (Postgres); MySQL `config` vira réplica descartável (mantida só para o PHP público legado).

**T09 — Impacto**: processos = operador edita config em tela nova; seção "Contato" ganha feedback real de falha de e-mail (PEND-012); sistemas = 5 endpoints legados de settings desligados; dados = 22 colunas transformadas (2 renomeações semânticas!); segurança = fecha header-injection de `enviar.php:9` (DT-010) e validação client-only (DEF-003); testes = E2E de contato com mailer fake + diff de render da home (tema/rodapé/widgets); prazo = 1–2 sprints; riscos = SMTP indisponível (mitigado: adapter + log + caminho manual de reset já documentado na Fase 1); dados fictícios do dump com URLs inválidas rejeitadas pelo VO (relatório de exceções).

**Exit criteria**:
- [ ] edição de settings + títulos de seção pelos 3 forms legados de títulos redirecionando ao alvo e refletindo na home legada (via sync) em ≤ 1 minuto;
- [ ] mensagem de contato entregue por SMTP real com log (ou mailer de staging com prova de envio);
- [ ] `diff-render` da home (tema, rodapé, widgets, contato) sem divergência por 7 dias;
- [ ] nenhuma escrita legada na tabela `config` detectada pelo `legacy-replay` (exceto a coluna morta `senha`).

**Critérios de desligamento do legado (BC Site Settings + Contact)**:
- [ ] 30 dias estáveis; réplica MySQL de `config` comprovadamente dispensável para o render (home ainda legada usa apenas títulos/cor/rodapé via sync — desligar junto com a Fase 5 quando a home migrar);
- [ ] endpoints `salvar-config.php`/`salvar-*.php` (títulos) e `enviar.php` removidos do container.

**Rollback**: `flagctl off FF_SETTINGS FF_CONTACT` + reload. Dados: como o alvo espelhava para o MySQL, **as escritas do operador já estão no MySQL** → rollback de dados gratuito. Exceção: contatos enviados ao alvo não reentram no fluxo legado (aceitável — sem perda de negócio, apenas notificação duplicada potencial).

---

### Fase 3 — Catalog (Core, com Parallel Run)

**Escopo**: `Service` + `PortfolioItem` (DEC-002), incluindo os títulos de seção de `#services`/`#portfolio` (persistidos no Site Settings).

**Entregas**:
- módulo `catalog`: agregados `Service`/`PortfolioItem` com shared kernel de mídia (INV-CAT-1..4, escape correto elimina RN-011), repositórios SQLx, use cases CRUD;
- telas do painel para serviços e trabalhos (rota alvo `/sistema/painel/services` e `/sistema/painel/portfolio`) com componente de CRUD compartilhado (elimina a duplicação 2× herdada — DT-007);
- **Parallel Run**: `SHADOW_RENDER_CATALOG=on` + jobs `diff-render` (seções `#services`/`#portfolio` da home + listagens) e `legacy-replay`;
- roteamento: `FF_CATALOG` liga `location = /sistema/painel/servicos.php`, `= /sistema/painel/trabalhos.php`, `^~ /sistema/painel/servicos/`, `^~ /sistema/painel/trabalhos/`, `= /sistema/painel/scripts/salvar-servicos.php`, `= /sistema/painel/scripts/salvar-trabalhos.php` → Rust.

**Sequência interna da fase**: (3a) replicação MySQL → Postgres + shadow (1 sprint); (3b) cutover do admin + inversão da replicação para Postgres → MySQL (as seções da home legada continuam lendo `servicos`/`trabalhos` do MySQL espelhado).

**Feature flags**: `FF_CATALOG` (só em 3b), `SHADOW_RENDER_CATALOG`. App: inversão de `LEGACY_SYNC_DIRECTION` em 3b.

**Coexistência**: home legada renderiza `#services`/`#portfolio` a partir do MySQL espelhado; uploads novos do alvo usam `LegacySharedMediaStorage` (mesmos diretórios `sistema/img/{servicos,trabalhos}/`) para o carrossel/grid legado continuar encontrando os arquivos.

**Fonte da verdade**: até 3b = **MySQL**; após 3b = **Alvo**, com espelho para MySQL.

**T09 — Impacto**: processos = CRUDs do operador migram para tela nova; dados = 4 serviços + 3 trabalhos no dump (validar produção — PEND-008), limpeza de eventuais `**` corrompidos (RN-011/PEND-009) e de `''` → NULL; segurança = fecha SQL injection dos 6 endpoints e XSS dos `listar.php`; testes = diff de render das 2 seções + replay; prazo = 2 sprints + 1 de Parallel Run; riscos = escrita no cutover divergir do espelho (mitigado: inversão atômica da sync + replay diário).

**Exit criteria (do cutover 3b)**:
- [ ] Parallel Run: 7 dias sem divergência no `diff-render` e no `legacy-replay`;
- [ ] admin do 100% das operações de serviços/trabalhos no alvo por 7 dias, com home legada refletindo (espelho);
- [ ] imagens novas visíveis na home legada (validação de `LegacySharedMediaStorage`);
- [ ] workflow de inversão da sync exercitado (simulação de rollback executada com sucesso em staging).

**Critérios de desligamento do legado (BC Catalog)**:
- [ ] 30 dias estáveis após 3b;
- [ ] endpoints PHP de `servicos`/`trabalhos` removidos do container;
- [ ] leitura legada das tabelas encerrada (quando a home migrar na Fase 5, o espelho `target_to_legacy` deste BC é desligado).

**Rollback**: `flagctl off FF_CATALOG` (admin volta ao PHP) + `LEGACY_SYNC_DIRECTION=legacy_to_target` (MySQL volta a ser fonte). Como o espelho mantinha o MySQL atualizado, as escritas do alvo já estão no MySQL. Janela de risco: entre a inversão e a primeira sync completa — mitigada por sync de baixa latência (on-change) + trava de "somente um lado escreve por vez" (o flagctl garante que as rotas de escrita de um lado só existem quando o flag está on).

---

### Fase 4 — Content Publishing (Core, com Parallel Run)

**Escopo**: `Banner` (coleção), `AboutPage` (singleton — INV-CP-1), `TeamMember` (coleção) — DEC-001.

**Entregas**:
- módulo `content-publishing` com os 3 agregados, repositórios, use cases e telas do painel (`/sistema/painel/banner`, `/about`, `/team`);
- **Parallel Run** idem à Fase 3 (`SHADOW_RENDER_CONTENT`, `diff-render` das seções `#intro`/`#about`/`#team`);
- roteamento: `FF_CONTENT` liga `location = /sistema/painel/banner.php`, `= /sistema/painel/sobre.php`, `= /sistema/painel/equipe.php`, `^~ /sistema/painel/banner/`, `^~ /sistema/painel/equipe/`, `= /sistema/painel/scripts/salvar-sobre.php`, `= /sistema/painel/scripts/salvar-equipe.php` → Rust.

**Sequência interna**: (4a) shadow (1 sprint); (4b) cutover + inversão da replicação.

**Feature flags**: `FF_CONTENT` (em 4b), `SHADOW_RENDER_CONTENT`.

**Coexistência**: home legada renderiza `#intro`/`#about`/`#team` do MySQL espelhado; `LegacySharedMediaStorage` cobre `sistema/img/{banners,equipe}/` e o arquivo `sobre`.

**Fonte da verdade**: até 4b = MySQL; após 4b = Alvo + espelho.

**T09 — Impacto**: processos = 3 CRUDs/ forms migram; dados = 3 banners + 1 sobre (singleton com HTML nicEdit — sanitizar sem quebrar render, PEND-017) + 4 equipe; ordenações especiais preservadas (banner desc, equipe asc — RN-010/INV-CP-4); segurança = fecha SQLi/XSS dos endpoints restantes; testes = diff das 3 seções; prazo = 2 sprints + 1 Parallel Run; riscos = singleton `sobre` com UPDATE sem WHERE no legado durante a janela de cutover (mitigado: cutover do admin primeiro e sync única).

**Exit criteria (do cutover 4b)**: idem Fase 3, para as 3 seções; além disso: **todo o painel administrativo opera no alvo** (nenhuma tela PHP de CRUD restante).

**Critérios de desligamento do legado (BC Content Publishing)**:
- [ ] 30 dias estáveis; endpoints PHP de banner/sobre/equipe removidos;
- [ ] após 4b, os únicos caminhos PHP vivos são o **render da home** (`index.php`) e seus includes — pré-condição da Fase 5.

**Rollback**: idem à Fase 3 (`flagctl off FF_CONTENT` + inversão da sync).

---

### Fase 5 — Cutover do Site Público e Desligamento do Legado

**Escopo**: a home one-page passa a ser servida pelo alvo; o PHP sai de cena.

**Entregas**:
- render da home no alvo (composição dos 5 BCs — camada de composição em `interfaces::http`, conforme contexto estratégico), seletiva por RN-002 (PEND-019), tema dinâmico, widgets, redes sociais, lightbox;
- roteamento: `FF_HOME` liga `location /` → Rust (substitui o `try_files ... /index.php`); redirecionamentos 301 das URLs legadas de painel para as rotas novas;
- encerramento: `LEGACY_SYNC_DIRECTION=off`, remoção da ACL (adapters/mappers/ports legados removidos do código — exit criteria de toda ACL), arquivamento (`portfolio-final-<data>.sql` sem credenciais) e parada dos containers `app` (PHP-FPM) e `db` (MySQL) do compose legado; `dbdata` preservado em backup externo;
- mídia: `MediaStoragePort` final (decisão PEND-004 — filesystem do container ou S3) substitui `LegacySharedMediaStorage`; imagens legadas copiadas para o destino final (mesmos nomes, para não quebrar URLs já indexadas).

**Feature flags**: `FF_HOME` (única ativa no cutover; as demais removidas).

**Coexistência**: termina. nginx permanece só como proxy para o Rust.

**Fonte da verdade**: **Alvo exclusivamente**.

**T09 — Impacto**: processos = visita pública passa pelo render novo (paridade visual validada por diff de screenshots); sistemas = PHP-FPM e MySQL desligados (fim do risco EOL); dados = dump final arquivado + tables de log de migração; segurança = elimina DT-013 (stack EOL) e a superfície de ~20 endpoints PHP; testes = smoke completo público+admin; prazo = 0,5 sprint; riscos = diferença sutil de render (mitigada por diff de screenshot e aprovação visual do dono).

**Exit criteria**:
- [ ] `diff-render` da home completa sem divergência estrutural + aprovação visual do operador;
- [ ] smoke público (home, contato) e admin (login, todos os CRUDs) verde;
- [ ] 14 dias com `FF_HOME=on` e nenhum acesso a PHP registrado no access log do nginx.

**Critérios globais de desligamento do legado** (todos obrigatórios):
- [ ] Fases 1–4 com critérios de desligamento por BC satisfeitos (30 dias estáveis cada);
- [ ] nenhum rollback executado nos últimos 30 dias;
- [ ] backup final do MySQL verificado (restore testado em staging);
- [ ] credenciais e dump sem senha versionada (PEND-015/PEND-008 encerradas);
- [ ] pendências T07 críticas (§9) encerradas ou com aceite explícito do usuário.

**Rollback**: `flagctl off FF_HOME` (home volta ao PHP) — só é possível **enquanto** PHP+MySQL continuarem de pé; por isso a remoção dos containers é passo posterior e separado do flip (≥ 14 dias). Depois disso, rollback = restore do backup do MySQL + re-habilitação do compose legado (procedimento documentado e testado no staging antes).

---

## 6. Migração de Dados MySQL → Postgres

### 6.1 — Script de conversão

- Ferramenta: bin **`legacy-import`** no workspace do alvo (`crates/migration-tool`), escrito em Rust com SQLx (driver MySQL somente-SELECT + driver Postgres).
- **Reaproveita os mesmos `LegacyXxxMapper` da ACL** (`acl-design.md`): a importação única e a sincronização de coexistência traduzem com a mesma lógica — uma fonte única de verdade para as regras de tradução (elimina o risco de o import e o sync divergirem).
- Usuário MySQL dedicado de migração: `GRANT SELECT ON portfolio.*` (nunca escrita a partir do alvo no import).
- Modos: `--dry-run` (relatório de exceções, sem gravar), `--phase <n>` (importa só as tabelas da fase), `--full`.
- Relatório de exceções obrigatório por execução: linhas rejeitadas/normalizadas com motivo (URL inválida, `''` → NULL, valor `**` suspeto, charset).

### 6.2 — Mapeamento de tipos (dump real: `scripts-data/portfolio.sql`)

| MySQL/MariaDB (legado) | Exemplo no dump | Postgres (alvo) | Regra de conversão |
|---|---|---|---|
| `int(11) NOT NULL AUTO_INCREMENT` | `banner.id` (`portfolio.sql:31`, `230`) | `INTEGER NOT NULL PRIMARY KEY` (identity) | **Preservar o id legado** (paridade de referência durante a coexistência); sequence ajustada via `setval` (§6.4). `AdminUser.id` é UUID novo (sem origem legada). |
| `varchar(N)` | `titulo varchar(50)` (`:32`) | `varchar(N)` | N é em caracteres nos dois — sem truncamento; o alvo tem validação de tamanho nos VOs que o legado não tinha. |
| `text` | `descricao text` (`servicos:117`) | `text` | — |
| `DEFAULT NULL` vs `''` implícito | `video ''` (`servicos:129`), `link ''` (`trabalhos:178`) | `NULL` | Mapper converte string vazia → `None` (ex.: `MediaRef::Image` quando `exibir='Imagem'`). |
| `'Imagem'/'Vídeo'` | `exibir varchar(20)` (`:120`) | `media_mode` enum (`image`/`video`) | Tradução explícita no mapper; valor fora do par → exceção no relatório. |
| `config.senha` (texto puro) | `'123'` (`:83`) | `admin_user.password_hash` (argon2id) | Hash **na importação**; o texto puro nunca é gravado no Postgres; após import, rotacionar (Fase 0/P8). |
| colunas repurposadas | `instagram`, `twitter` (`:61-62`) | `github_url`, `wakatime_url` | Renomeação semântica obrigatória (RN-014) — só no mapper, nunca no domínio. |
| (inexistente) | — | `created_at`/`updated_at timestamptz` | Colunas novas do alvo; preenchidas na import com `now()`; armazenar em **UTC** (o legado fixava `America/Sao_Paulo` no DSN — `conexao.php:9`). |

### 6.3 — Collation / UTF-8

- Legado: `CHARSET=utf8` (3-byte) com collation case-insensitive padrão (`portfolio.sql:35` etc.); conexão com `SET NAMES utf8mb4` no dump (`:18`) — inconsistente com o charset do banco (DT-014).
- Alvo: **UTF-8 nativo do Postgres (4-byte)** — emojis e 4-bytes passam a ser aceitos (RNF-011).
- Importação: validar bytes inválidos antes do load (o dump de produção pode conter dados gravados sob `utf8` 3-byte; conversão é aditiva, sem perda — só o que já era gravado).
- Case-insensitivity: o único ponto sensível é a comparação de e-mail (`recuperar.php:5` dependia de ci). Mitigação: o VO `Email` **normaliza para lowercase** na importação e em qualquer entrada futura — a igualdade no Postgres (case-sensitive) fica equivalente. Demais colunas não participam de comparações.
- Opcional (PEND-M007): extensão `citext` para `admin_user.email` se algum consumo futuro exigir ci sem normalização.

### 6.4 — Sequências e unicidade

- Após cada load: `SELECT setval(pg_get_serial_sequence('<tabela>','id'), (SELECT COALESCE(MAX(id),1) FROM <tabela>));` para as 6 tabelas de conteúdo (ids máximos do dump: banner=8→próximo 9, equipe=6→7, servicos=5→6, sobre=1, trabalhos=4→5, config→singleton id=1 fixo, sem sequence).
- `site_settings` e `about_page` são singletons com `id` fixo 1 (INV-SS-1/INV-CP-1) — sem sequence; constraint de unicidade (`CHECK (id = 1)`) para garantir o singleton no banco.

### 6.5 — Cutover do dump (procedimento)

1. **Antes**: validar que o dump reflete produção (PEND-008) — gerar dump novo do MySQL em produção com o usuário de migração e comparar contagens com o dump versionado.
2. Janela de manutenção curta (~5 min, site pode ficar com dados defasados, sem downtime de leitura):
   1. pausar escritas do admin (não há — ou o operador é instruído a pausar; single operator);
   2. rodar `legacy-import --full` (com `--dry-run` aprovado no passo anterior);
   3. validação: contagem de linhas por tabela, checksum por linha (normalizado), singletons conferidos, relatório de exceções revisado;
   4. ativar a sincronização da fase (se já estiver no pós-cutover);
   5. smoke test.
3. **Após**: manter o MySQL intacto (fonte de rollback) até os critérios globais de desligamento; na Fase 5, exportar `portfolio-final-<data>.sql` **sem credenciais** e arquivar.

### 6.6 — Validação contínua (coexistência)

- `legacy-replay`: relê tabelas legadas pelo ACL e compara com o Postgres (detecta escrita perdida) — roda diário + antes de cada cutover.
- `diff-render`: compara snapshots HTTP do legado com view models do alvo — roda diário durante Parallel Run e semanalmente no pós-cutover de cada BC.

---

## 7. Sincronização Durante a Coexistência — Fonte da Verdade por Fase

| Fase | Fonte da verdade | Direção da sync (`LEGACY_SYNC_DIRECTION`) | Tabelas sincronizadas | Mídia |
|---|---|---|---|---|
| 0 | MySQL | `off` | — | — |
| 1 (pós-cutover) | **Alvo (auth)** + MySQL (conteúdo) | `off` (auth não é lido pelo site legado) | — | — |
| 2 (pós-cutover) | **Alvo** (settings/contato) | `target_to_legacy` | `config` (22 colunas públicas) | `LegacySharedMediaStorage` grava logo/ícone no caminho legado |
| 3a (Parallel Run) | MySQL | `legacy_to_target` | `servicos`, `trabalhos` | somente leitura |
| 3b (pós-cutover) | **Alvo** (catalog) | `target_to_legacy` | `servicos`, `trabalhos` | uploads novos → diretório legado (leitura da home) |
| 4a (Parallel Run) | MySQL | `legacy_to_target` | `banner`, `sobre`, `equipe` | somente leitura |
| 4b (pós-cutover) | **Alvo** (content) | `target_to_legacy` | `banner`, `sobre`, `equipe` + (`servicos`,`trabalhos`,`config` continuam) | idem |
| 5 | **Só Alvo** | `off` (replicação desligada) | — | `MediaStoragePort` final (PEND-004); arquivos copiados mantendo nomes |

Regras da sincronização:
- **Um único lado escreve por vez** — garantido pelo flagctl: a rota de escrita de um lado só existe quando o flag correspondente está on; o sync propaga para o outro lado em seguida (on-change, latência ≤ 1 min).
- Sync é **idempotente** e **reversível**; falha = retry + alerta; nunca escreve na fonte da verdade.
- A coluna morta `config.senha` **não é sincronizada** em nenhuma direção (ver restrição de rollback da Fase 1).

---

## 8. Registro de Dúvidas e Pendências (T07 — desta fase)

| ID | Descrição | Tipo | Origem | Impacto se não resolver | Responsável | Prazo/Marco | Status |
|---|---|---|---|---|---|---|---|
| PEND-M001 | **O dump tem 6 tabelas** (`banner`, `config`, `equipe`, `servicos`, `sobre`, `trabalhos`), mas o contexto informou 7 — confirmar a tabela faltante (produção pode ter mais uma) | Validação | Dump vs contexto | Alto — escopo de migração de dados incompleto | Usuário | Antes da Fase 0 | Aberta |
| PEND-M002 | Definir como o nginx do compose legado alcança o Rust (`network_mode`, rede compartilhada via overlay compose, ou `host.docker.internal`) | Técnica | Topologia | Alto — bloqueia flagctl | Usuário | Fase 0 | Aberta |
| PEND-M003 | Aprovar os patches quick-win no legado (P1/P2/P8 — ver `risks.md`) | Decisão | Risks | Crítico — sem eles a exposição pública persiste durante toda a migração | Usuário | Fase 0 | Aberta |
| PEND-M004 | Aceitar/definir janela de manutenção do cutover do dump (~5 min) e regra de "sem edições do admin durante o cutover" | Decisão | §6.5 | Médio | Usuário | Fase 1 (import inicial) | Aberta |
| PEND-M005 | Procedimento de emergência de rollback de auth (senha não pode mudar durante a coexistência; definir console de reset) | Regra | Fase 1 rollback | Alto — operador trancado fora no rollback | Usuário | Fase 1 | Aberta |
| PEND-M006 | Confirmar que o dump de produção (não o versionado) será a base da import (PEND-008) | Validação | §6.5 | Alto — importar dados fictícios | Usuário | Fase 1 | Aberta |
| PEND-M007 | Decidir `citext` vs normalização lowercase para `admin_user.email` | Técnica | §6.3 | Baixo | Usuário | Fase 1 | Aberta |
| PEND-M008 | Definir N de dias de estabilidade para "desligar flag" (recomendado: 7 p/ saída de Parallel Run, 30 p/ desligamento de BC, 14 p/ remoção dos containers) | Regra | §5 | Médio — sem isso, desligamento prematuro | Usuário | Fase 3 | Aberta |
| PEND-M009 | Definir dono e data das flags (toda flag precisa de critério de remoção) | Governança | §3.1 | Médio | Usuário | Fase 0 | Aberta |

> Pendências de domínio/entrega anteriores (PEND-002 SMTP, PEND-004 storage, PEND-011 stack web, PEND-017 rich text, PEND-019 seções vazias etc.) permanecem válidas e são pré-condições das fases indicadas no texto.

---

## 9. Próximos Passos

1. Resolver PEND-M001/M002/M003 (bloqueios da Fase 0).
2. Executar quick wins P1/P2/P8 no legado (com aprovação — `risks.md`).
3. Bootstrap do `portfolio-rs` (`config-project-rs` + `config-shared-core-rs`) e scaffold dos 5 módulos (`config-new-module-rs`).
4. Gerar `delivery-profile.md` (resolver PEND-011: Leptos vs Vue) e backlog por fase (`req-agile-planning`).
5. Iniciar Fase 0.

---

*Estratégia de migração definida. Documentos irmãos: `acl-design.md` (tradução de modelo + roteamento) e `risks.md` (riscos + quick wins). Nenhum arquivo do legado foi alterado.*
