# Mapa de Riscos — Migração do Sistema Portfólio EskCti

**Baseado em**: `migration-strategy.md`, `acl-design.md` + `docs/discovery/portfolio/analysis/{legacy-code-analysis,architecture-assessment}.md` (dívidas DT-XXX, quick wins P1..P8) + `docs/modeling/portfolio/ddd-operational-notes.md`
**Data**: 2026-10-11
**Skills aplicadas**: `analyse/migration-strategy-advisor` + `req-migration-strategy` (T07 para pendências/dependências)

---

## 1. Mapa de Riscos (severidade × mitigação)

Legenda de severidade: **Crítica** (exposição ativa ou perda de dado) · **Alta** · **Média** · **Baixa**.

| ID | Risco | Fase(s) | Severidade | Prob. | Mitigação | Dono | Detecção |
|---|---|---|---|---|---|---|---|
| **R-01** | **Exposição pública do painel**: endpoints AJAX de mutação/listagem sem autenticação (DT-002/DEF-001 — `listar.php` responde sem sessão, confirmado por curl) + SQL injection (DT-001) — perda total de banco por qualquer visitante | Todas (pré-migração) | **Crítica** | Alta (está acontecendo) | Quick wins **P1 + P2** antes da Fase 0 (ver §3); portas MySQL só em `127.0.0.1` | Usuário | Smoke test + access log |
| **R-02** | **Credencial default `'123'` em texto puro**, comparada com `==`, exibida no form de config e **versionada no dump** (DT-003/RN-015, `conexao.php:24`, `portfolio.sql:83`) | Todas | **Crítica** | Alta | Quick win **P8** + rotação da senha (PEND-015); nunca reutilizar no alvo; regra: sem troca de senha durante coexistência (rollback de auth — `migration-strategy.md` Fase 1) | Usuário | Auditoria de `config.senha` |
| **R-03** | **Stack EOL sem patches**: MySQL 5.7 EOL, PHP 8.0 EOL desde dez/2023 e imagem `php:8.0.0rc1` (release candidate!) — DT-013, RNF-002 | Todas (até Fase 5) | **Alta** | Média | Aceitar risco **curto e com exposição reduzida** (P1/P2 reduzem a superfície) + P7 de higiene (`php:8.2-fpm`; upgrade do MySQL 5.7→8 só se a coexistência passar de ~6 meses — PEND-007); eliminar quanto antes na Fase 5 | Usuário | — |
| **R-04** | **Divergência de dados na coexistência** (escritas em dois lados, sync falhando silenciosamente → home legada mostra dado velho ou alvo perde escrita) | 2–5 | **Alta** | Média | Um lado escreve por vez (garantido pelo flagctl); sync on-change idempotente com alerta; `legacy-replay` diário + `diff-render`; Parallel Run obrigatório nos Core (exit criteria: 7 dias sem divergência) | Dev | Jobs de sync/replay |
| **R-05** | **Importação perde ou corrompe dados**: dump versionado contém dados fictícios (PEND-008), senhas, URLs inválidas (`'aaaa'`/`'gff'` em redes — dump `:83`), descrições com resquício do workaround `**` (RN-011/PEND-009), charset utf8 3-byte (DT-014) | 0–1 (import) | **Alta** | Média | Validar dump de produção vs versionado (PEND-M006); `legacy-import --dry-run` com relatório de exceções obrigatório; checksums por linha; limpeza `**` + reversão de `' ** '`→`"` apenas com backup; UTF-8 validado (§6.3 da estratégia) | Dev+Usuário | Relatório do import |
| **R-06** | **Quebra do login/trava de acesso do operador** durante o cutover de auth ou rollback com senha divergente | 1, rollback | **Alta** | Média | Ponte de sessão testada em staging; procedimento de reset via console documentado (PEND-M005); trava "sem mudança de senha" na coexistência; flag de rollback exercitada antes do cutover real | Usuário+Dev | Smoke de login pós-cutover |
| **R-07** | **Configuração nginx errada derruba o site inteiro** (sintaxe, precedência de location, include quebrando o bloco server) | 0–5 | **Alta** | Baixa | `nginx -t` obrigatório no `flagctl` antes do reload; config gerada, não editada à mão; testado em staging com cópia do compose; fallback: rollback por flag em segundos; **não** depender de erro 5xx do Rust cair no PHP | Dev | `nginx -t`, healthcheck `/` |
| **R-08** | **Imagens novas invisíveis para a home legada** (alvo grava mídia em destino novo; PHP continua referenciando `sistema/img/*`) | 2–4 | **Média** | Alta (se não mitificado) | `LegacySharedMediaStorage` grava uploads no diretório legado durante a coexistência; cópia final para o storage definitivo na Fase 5 (PEND-004) | Dev | Smoke pós-upload |
| **R-09** | **SMTP indisponível/não definido** (PEND-002): contato do visitante falha e admin não reseta senha no alvo | 2+ | **Média** | Média | `MailerPort` com adapter substituível; log de falha (INV-CT-2) + feedback honesto (PEND-012); caminho manual de reset (console) enquanto 1 admin; definir provedor antes do cutover da Fase 2 | Usuário | Logs do mailer |
| **R-10** | **Paridade de render imperfeita** no cutover da home (0% de testes no legado; CSS inline dinâmico, carrossel, lightbox) | 5 | **Média** | Média | `diff-render` + diff de screenshots; aprovação visual do dono como exit criterion; rollback por `FF_HOME` mantendo PHP+MySQL de pé por ≥ 14 dias após o flip | Usuário | Diff visual |
| **R-11** | **Curva de aprendizado Rust/Axum atrasa fases** (dev solo, stack nova — risco de bus factor) | Todas | **Média** | Média | Aderência aos padrões/scaffolds `-rs` deste repositório; monólito modular (DEC-005) reduz superfície; decisões documentadas (DEC-001..007) | Dev | Velocidade por sprint |
| **R-12** | **Spam/abuso nos novos endpoints públicos** (login com força bruta, form de contato com spam — o legado não tinha proteção alguma, agora o alvo terá) | 1–2+ | **Média** | Média | Rate-limit + CSRF no login e no contato (PEND-023); lockout progressivo no login | Dev | Logs de rate-limit |
| **R-13** | **LGPD**: dados pessoais de contato (nome/e-mail/telefone) e log de auditoria sem política de retenção | 2+ | **Média** | Baixa | Decidir PEND-021 (persistir log?) e PEND-024 (retenção); aviso no form; nunca logar credencial (o legado já expôs dump — não repetir) | Usuário | — |
| **R-14** | **Perda do conhecimento do workaround RN-011** (`**` reverso) — dados legados que dependem da reversão exibirem aspas erradas ou `*` a mais | 3–4 | **Baixa** | Média | Regra do mapper: relatório de linhas com `' ** '` antes da reversão; PEND-009 decidida antes do cutover do Catalog | Usuário | Relatório do import/replay |

### 1.1 — Top 5 riscos (ordem de atenção)

1. **R-01** endpoints abertos + SQLi (exposição ativa — agir **antes** da Fase 0);
2. **R-02** credencial `'123'`/texto puro/dump versionado;
3. **R-04** divergência de dados na coexistência (mitigação: sync unidirecional por vez + replay + Parallel Run);
4. **R-05** perda/corrupção na importação (dump ≠ produção, dados fictícios, `**`);
5. **R-06** operador trancado fora (auth + rollback).

---

## 2. Dependências Críticas (T07)

| ID | Descrição | Tipo | Origem | Impacto se não resolver | Responsável | Prazo/Marco | Status |
|---|---|---|---|---|---|---|---|
| **DEPEND-001** | **Stack EOL**: MySQL 5.7 + PHP 8.0 (rc1 em produção) sem patches de segurança — DT-013, RNF-002 | Dependência | `Dockerfile:1`, `docker-compose.yml:16` | Crítico se a migração se arrastar: janela de exposição a CVEs conhecidas | Usuário | Reduzir com P1/P2; eliminar na Fase 5 | Aberta |
| **DEPEND-002** | **`listar.php` (e 16 endpoints) expostos sem sessão** — DEF-001/DT-002, confirmado por curl | Dependência | `painel/*/listar.php` etc. | Crítico — leitura/escrita/exclusão públicas do site | Usuário | **Imediato** (P1) | Aberta |
| **DEPEND-003** | **Senha default `'123'`** em texto puro, no dump versionado e no seed em-runtime (RN-015/DT-003) | Dependência | `conexao.php:24`, `portfolio.sql:83` | Crítico — compromete produção e repo | Usuário | **Imediato** (P8 + rotação) | Aberta |
| **DEPEND-004** | **Provedor SMTP transacional** (PEND-002) — `mail()` sem TLS/log não pode ser herdado | Dependência técnica | `enviar.php:11`, `recuperar.php:21` | Alto — bloqueia cutover de Contact (Fase 2) e reset de senha do alvo | Usuário | Antes da Fase 2 | Aberta |
| **DEPEND-005** | **Destino da mídia no alvo** (PEND-004) — define `MediaStoragePort` e a cópia final na Fase 5 | Dependência técnica | RF-021, DT-005 | Alto — bloqueia uploads do Content Publishing (Fase 4) e a saída da coexistência | Usuário | Antes da Fase 4 | Aberta |
| **DEPEND-006** | **Stack web** (PEND-011: Leptos vs Vue) — define SSR/CSR das duas superfícies | Decisão | modelagem | Crítico para o delivery-profile e para as telas das Fases 2–5 | Usuário | Antes da Fase 2 | Aberta |
| **DEPEND-007** | **Dump reflete produção?** (PEND-006/M006) — o versionado tem dados fictícios e senha `'123'` | Validação | `portfolio.sql` | Alto — importar base errada invalida todas as fases | Usuário | Antes do import (Fase 0/1) | Aberta |
| **DEPEND-008** | **7ª tabela?** — o dump contém 6 tabelas (`banner`, `config`, `equipe`, `servicos`, `sobre`, `trabalhos`); o contexto do projeto mencionou 7 | Validação | dump vs contexto | Alto — tabela não mapeada quebra paridade de dados | Usuário | Imediato (PEND-M001) | Aberta |
| **DEPEND-009** | **Aprovação dos patches no legado** (PEND-M003) — quick wins P1/P2/P8 exigem alterar o repositório legado | Decisão | §3 | Crítico — sem aprovação, R-01/R-02 permanecem ativos durante toda a migração | Usuário | Imediato | Aberta |
| **DEPEND-010** | **Conectividade nginx ↔ Rust** (PEND-M002: rede docker/overlay/`host.docker.internal`) | Técnica | topologia | Alto — bloqueia flagctl/Fase 0 | Usuário | Fase 0 | Aberta |

---

## 3. Quick Wins de Segurança Aplicáveis AO LEGADO (antes da migração)

> **Ordem recomendada: P1 → P2 → P8** (e P7 como higiene paralela). Cada patch é pequeno, testável manualmente e com rollback por git. A execução depende da aprovação do usuário (DEPEND-009/PEND-M003) — nenhum arquivo foi alterado nesta análise.

### P1 — Guard de autenticação centralizado (1–2 h · risco baixo) — **PRIMEIRO**

- **O que**: criar `sistema/painel/auth-guard.php` com `session_start()` + checagem de `$_SESSION['nome']` + `http_response_code(403)`; exigir o include nos **17 endpoints** (`painel/*/` e `painel/scripts/`) e substituir as 6 cópias de guard das páginas HTML pelo mesmo include.
- **Fecha**: DT-002/DEF-001 (DEPEND-002) — elimina a exposição pública de listagem/mutação **hoje**.
- **Por que é o primeiro**: é o menor diff com o maior efeito de contenção; reduz a superfície enquanto as demais correções (P2/P8) e a migração acontecem; **é também o alicerce da ponte de sessão da migração** (Fase 1 valida `rs_session` neste mesmo guard — `acl-design.md` §5.4).
- **Validação**: curl nos 17 endpoints **sem** cookie → 403; com sessão → 200; smoke do painel.
- **Rollback**: git revert do include.

### P2 — Prepared statements nos pontos de escrita/leitura perigosos (2–4 h · risco baixo) — **SEGUNDO**

- **O que**: `PDO::prepare/execute` em `sistema/recuperar.php:5` (SQLi por `$_POST['email']`), nos 4 `painel/*/excluir.php:6` (`WHERE id = '$id'`), INSERT/UPDATE dos 4 `salvar.php` e dos `scripts/salvar-{config,sobre,servicos,trabalhos,equipe}.php`; `$tabela` vira constante whitelist por módulo.
- **Fecha**: ~80% de DT-001 (DEPEND-002 é o gatilho remoto; P2 remove o payload).
- **Por que depois do P1**: P1 nega o acesso anônimo; P2 nega a injeção mesmo para sessão comprometida (defesa em profundidade) — mas P1 primeiro porque é mais rápido e fecha o vetor explorável sem autenticação.
- **Validação**: payloads clássicos de SQLi nos forms (`' OR '1'='1`, `'; --`) não alteram comportamento; CRUDs continuam funcionando.
- **Rollback**: git revert.

### P8 — Hash de senha + recuperação por token (≈1 dia · risco médio) — **TERCEIRO**

- **O que**: coluna nova `senha_hash` (ou tabela `admin_user` — PEND-006) com `password_hash`/`password_verify` (Argon2id/bcrypt); `autenticar.php` passa a usar `password_verify`; fluxo de recuperação por **token de uso único expirado** (remove o envio de senha em claro e a mensagem "Email não Cadastrado!!"); remover o valor da senha do form de config (`painel/index.php:31`); rotacionar a credencial real (PEND-015) e **remover a senha do dump versionado**.
- **Fecha**: DT-003/RN-001/RN-008/RN-015 (DEPEND-003).
- **Por que terceiro**: é o maior patch (novo fluxo de e-mail/token) e toca UX do operador; P1/P2 já blindaram a borda. Bônus: é um **protótipo da Fase 1 do alvo** — o modelo de token/fluxo validado no legado reduz o risco da primeira extração (Identity).
- **Validação**: login com hash; recuperar senha → token no e-mail → troca de senha; senha antiga deixa de funcionar; dump sem credencial.
- **Rollback**: manter fallback: enquanto `senha_hash` não existir para o usuário, comparar com a coluna antiga (transição por ~1 release) e então remover.

### Ordem e racional (resumo)

```
P1 (guard)          →  horas   →  mata a exposição anônima HOJE  →  alicerce da ponte de sessão da migração
P2 (prepared stmts) →  horas   →  mata a SQLi                    →  defesa em profundidade sob P1
P8 (hash + token)   →  1 dia   →  mata a credencial em claro     →  protótipo da Fase 1 (Identity)
```

**Onda 2 (opcional, recomendada se a coexistência for longa)**: P4 (escape de saída `e()` — meio dia, mata XSS armazenado DT-006), P3 (helper de upload com `finfo` — mata o RCE potencial DT-005), P7 (higiene: porta 3350 só em `127.0.0.1`, remover `default.php.old.php`/`Procfile`, PHP 8.2). P5/P6 (seed e camada de dados) perdem prioridade — a migração os supersede.

---

## 4. Riscos Aceitos (registro explícito)

| Risco aceito | Justificativa | Revisão |
|---|---|---|
| PHP 8.0rc + MySQL 5.7 permanecem EOL até a Fase 5 | Sistema pequeno, exposição reduzida por P1/P2; custo de upgrade do MySQL 5.7→8 não compensa se a coexistência for curta (PEND-007) | A cada fase; se coexistência > 6 meses, reavaliar upgrade |
| Sem HTTPS no nginx legado durante a migração (RNF-008) | Fora do escopo da migração; alvo deve nascer com TLS no deploy final (decisão de infra) | Antes do go-live da Fase 5 |
| Dados fictícios do dump entram no alvo se produção não for validada | Mitigado por DEPEND-007/PEND-M006 — **condição**: import só com dump de produção aprovado | Antes do import |

---

*Mapa de riscos da migração — nenhum arquivo do legado foi alterado; os patches P1/P2/P8 estão propostos, aguardando aprovação (DEPEND-009).*
