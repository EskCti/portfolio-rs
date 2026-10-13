# Requisitos — Sistema Portfólio EskCti

**Fonte**: `/home/eskokado/Projetos/EskCti/portfolio` (código) + `http://localhost/` e `http://localhost/sistema/` (curl, somente leitura)
**Data da análise**: 2026-10-11
**Método**: combinado (leitura de código + inspeção de HTML via curl + integração das análises especialistas `analysis/legacy-code-analysis.md` e `analysis/architecture-assessment.md`)
**Convenção**: `arquivo:linha` para origem no código legado; IDs RF/RNF/RN/PEND consolidados com deduplicação das análises especialistas.

---

## Visão Geral

O Sistema Portfólio EskCti é um site institucional "one-page" de uma consultoria, com painel administrativo embutido. O site público renderiza, em página única, seções de banner (carrossel), sobre, serviços, portfólio de trabalhos, equipe, contato e widgets — tudo alimentado por 6 tabelas MySQL. O painel admin (`sistema/`) permite login, recuperação de senha por e-mail, edição de configurações gerais (incluindo a senha do próprio site) e CRUDs de banner, equipe, serviços, trabalhos e conteúdo "sobre".

O sistema é um monólito PHP procedural sem framework, sem testes e com dívidas críticas de segurança (endpoints de mutação sem autenticação, SQL injection, credencial em texto puro). O público-alvo é o dono da consultoria (usuário único administrador) e visitantes do site.

**Decisão de arquitetura-alvo (já tomada)**: migração para UM único app Rust (Axum) com duas superfícies — site público e painel admin em `/sistema`; stack web a definir no delivery-profile (Leptos ou Vue); persistência SQLx + Postgres; migração incremental Strangler Fig (sem big bang). Os requisitos abaixo descrevem o comportamento a ser **preservado/reimplementado** no alvo.

---

## Stack Tecnológica

| Camada | Legado (observado) | Alvo (decidido) |
|---|---|---|
| Frontend | HTML estático + Bootstrap 5, jQuery, DataTables, nicEdit (CDN) + PHP embutido | A definir (Leptos ou Vue) — `delivery-profile` |
| Backend | PHP 8.0.0rc1-fpm (procedural, sem framework) | Rust + Axum |
| Banco de Dados | MySQL 5.7 / MariaDB 10.4 (charset `utf8` 3-byte) | PostgreSQL (SQLx) |
| Infra | docker compose (nginx:alpine + php-fpm + mysql) | Docker (a detalhar no delivery-profile) |
| E-mail | `mail()` nativo do PHP (sem SMTP/TLS) | A definir (PEND-002/PEND-012) |

---

## Módulos Identificados

### Módulo 1 — Site Público (Conteúdo Institucional)

**Descrição**: página única `index.php` que renderiza todas as seções do site com dados do MySQL.

#### Requisitos Funcionais

- **RF-001**: Renderizar site institucional one-page com navegação por âncoras (`#intro`, `#about`, `#services`, `#portfolio`, `#team`, `#contact`, `#bottom-widget`)
  - Tela/Endpoint: `index.php` (curl: HTTP 200, 24 KB) — origem: `index.php:2`, `index.php:97-618`
- **RF-002**: Carrossel de banners dinâmico (primeiro slide `active`; imagens de `sistema/img/banners/`)
  - Origem: `index.php:159-196` | Regras: RN-002, RN-010
- **RF-003**: Seção "Sobre" com alternância Imagem/Vídeo conforme coluna `exibir`
  - Origem: `index.php:213-238`, `conexao.php:58-70` | Regras: RN-003, RN-012
- **RF-004**: Seção de serviços (carrossel com indicadores; título, descrição, imagem OU vídeo)
  - Origem: `index.php:242-327` | Regras: RN-002, RN-003, RN-010
- **RF-005**: Portfólio de trabalhos com links externos e atributo GitHub (`data-git`), com lightbox de imagem/vídeo
  - Origem: `index.php:331-391`, `index.php:625-634` | Regras: RN-010, RN-011
- **RF-006**: Seção de equipe (cards com foto, nome, cargo; ordenação **asc**)
  - Origem: `index.php:395-436` | Regras: RN-002, RN-010
- **RF-007**: Formulário de contato público — campos: `nome` (required, min 4), `email` (required, formato email), `telefone` (opcional), `mensagem` (required) → POST `enviar.php`
  - Origem: `index.php:451-498` (confirmado via curl: `data-rule="minlen:4"`, `data-rule="email"`)
- **RF-008**: Envio de e-mail de contato — monta corpo com nome/telefone/mensagem, `From:` = e-mail do visitante, destino = e-mail do site, envia via `mail()` e responde com `alert("Enviado com Sucesso!")`
  - Origem: `enviar.php:2-13` | Regras: RN-008
- **RF-009**: Widgets de contato e link WhatsApp (endereço condicional; telefone vira link `api.whatsapp.com/send?phone=55...`; e-mail)
  - Origem: `index.php:501-536`, `conexao.php:54` | Regras: RN-009
- **RF-010**: Redes sociais condicionais (Facebook, Instagram→Github, Twitter→Wakatime, YouTube, LinkedIn — `<li>` só se URL não vazia)
  - Origem: `index.php:542-581` | Regras: RN-014
- **RF-011**: Rodapé e tema com cor dinâmica (~12 blocos CSS inline interpolam `cor`; rodapé exibe `texto_rodape`)
  - Origem: `index.php:26-95`, `index.php:590-599`

### Módulo 2 — Autenticação e Recuperação de Senha

**Descrição**: login do painel e recuperação de senha por e-mail.

- **RF-012**: Autenticação do painel administrativo — login com `email` + `senha` comparados por `==` às variáveis globais carregadas do banco; sucesso define `$_SESSION['nome']` e redireciona para `painel`
  - Tela/Endpoint: `sistema/index.php` (form POST `autenticar.php`) — origem: `sistema/index.php:28-45`, `sistema/autenticar.php:4-13`
  - Estados (curl): falha → `alert("Dados Incorretos")` + redirect `index.php`; sessão ausente nas páginas do painel → `<script>window.location="../index.php"</script>` (ver RF-025)
  - Regras: RN-001
- **RF-013**: Recuperação de senha por e-mail — modal no login; AJAX POST com e-mail; se cadastrado, envia `"Sua senha é: " + senha` em texto puro; senão responde "Email não Cadastrado!!"
  - Origem: `sistema/index.php:49-136`, `sistema/recuperar.php:3-22` (confirmado via curl) | Regras: RN-008
- **RF-025**: Proteção das páginas do painel por sessão — páginas HTML do painel redirecionam (via JS) para o login quando `$_SESSION['nome']` está vazio
  - Origem (curl): `sistema/painel/*.php` retornam `<script>window.location="../index.php"</script>` sem cookie de sessão; guard copiado em `painel/index.php:2-7` (+5 cópias)
  - **NOTA**: a proteção vale só para as páginas HTML; os endpoints AJAX (`listar/salvar/excluir/scripts`) NÃO têm essa checagem (DEF-001/PEND-014)
- **RF-024**: Encerramento de sessão (logout) — `session_destroy()` + redirecionamento
  - Origem: `painel/logout.php:2-4`

### Módulo 3 — Painel Administrativo: CRUDs de Conteúdo

**Descrição**: telas AJAX (pattern: página + `listar.php` + `salvar.php` + `excluir.php` por módulo, dirigidas por `js/ajax.js` com a variável global `pag`).

- **RF-014**: CRUD de banners — inserir/editar/excluir com upload de imagem; listagem via DataTables
  - Tela: `painel/banner.php` (curl autenticado: campos `titulo`, `subtitulo`, `foto` [file]) — origem: `painel/banner.php:15-96`, `banner/listar.php:5-61`, `banner/salvar.php:43-47`, `banner/excluir.php:6`
  - Regras: RN-004, RN-005, RN-006
- **RF-015**: CRUD de equipe — campos `nome`, `cargo`, `foto`
  - Tela: `painel/equipe.php` (curl: confirmado) — origem: `painel/equipe.php`, `equipe/salvar.php:44-48`, `equipe/excluir.php:6`
  - Regras: RN-004, RN-005, RN-006
- **RF-016**: CRUD de serviços — campos `titulo`, `descricao` (HTML via nicEdit), `video` (URL embed), `exibir` ∈ {Imagem, Vídeo}, `foto`
  - Tela: `painel/servicos.php` (curl: confirmado; 2 formulários: seção + CRUD) — origem: `painel/servicos.php`, `servicos/salvar.php:45-49`
  - Regras: RN-003, RN-004, RN-011
- **RF-017**: CRUD de trabalhos — como RF-016 + campos `link` (link externo) e `git` (repositório)
  - Tela: `painel/trabalhos.php` (curl: confirmado) — origem: `painel/trabalhos.php`, `trabalhos/salvar.php:47-51`
  - Regras: RN-003, RN-004, RN-011
- **RF-018**: Edição singleton da seção "Sobre" — formulário com `titulo`, `subtitulo`, `descricao` (nicEdit), `exibir`, `video`, `foto`; gravação sempre `UPDATE sobre ...` sem WHERE (linha única)
  - Tela: `painel/sobre.php` (curl: confirmado) — origem: `painel/sobre.php:12-82`, `scripts/salvar-sobre.php:46`
  - Regras: RN-003, RN-012
- **RF-023**: Listagem administrativa com DataTables (paginação/busca `stateSave`) — fragmento HTML carregado por AJAX
  - Origem: `banner/listar.php:5-80` (padrão nos 4 módulos), `js/ajax.js:6-18`

### Módulo 4 — Painel Administrativo: Configurações e Títulos

- **RF-019**: Configurações gerais do site — editar `nome`, `email`, **`senha` (a própria credencial do painel)**, `telefone`, `endereco`, redes sociais (5 URLs), `cor`, `titulo_contato`, `subtitulo_contato`, `texto_rodape`, `logo` (file, PNG) e `icone` (file, PNG)
  - Tela: `painel/index.php` (curl autenticado: todos os campos confirmados; placeholders "Github se Houver" no campo `instagram`, "Wakatime se Houver" no campo `twitter`) — origem: `painel/index.php:12-175`, `scripts/salvar-config.php:52`
  - Regras: RN-007, RN-013, RN-014
- **RF-020**: Edição dos títulos/subtítulos das seções — `UPDATE config SET titulo_X, subtitulo_X` a partir dos forms de cada módulo do painel
  - Origem: `scripts/salvar-servicos.php:6`, `scripts/salvar-trabalhos.php:6`, `scripts/salvar-equipe.php:6`
  - Regras: RN-013

### Módulo 5 — Infraestrutura de Conteúdo (Upload/Seed)

- **RF-021**: Upload de imagens com filtro de extensão — nomeia com `date('d-m-Y H:i:s')-nomeOriginal`, valida extensão por `pathinfo`, apaga a imagem anterior, usa `sem-foto.jpg` como padrão
  - Origem: `banner/salvar.php:17-41` (+ 5 cópias) | Regras: RN-004, RN-005, RN-006
- **RF-022**: Seed automático de dados iniciais — se `config`/`sobre` vazias, insere registros default (inclui senha `'123'`) em todo request que inclui `conexao.php`
  - Origem: `conexao.php:26-30`, `conexao.php:58-62` | Regras: RN-015

---

## Registro de Regras de Negócio (T05)

| ID | Nome | Descrição da Condição/Limite | Origem (código) | Exceções | Requisitos Relacionados | Validador | Vigência |
|---|---|---|---|---|---|---|---|
| RN-001 | Credencial única do administrador | O par e-mail+senha **é a própria configuração pública do site** (linha `config` singleton); comparados com `==`; default `'123'` | `sistema/autenticar.php:7`, `conexao.php:24,32-36`, `portfolio.sql:83` | Nenhuma (sem lockout, hash ou MFA) | RF-012, RF-019 | Dono do sistema | Ativa (Crítica — DT-003) |
| RN-002 | Seção condicional por existência de registros | Seções/nav só aparecem se a tabela correspondente tiver registros (`total_reg > 0`) | `index.php:122,133,142,162,245,334,398` | — | RF-002…RF-006 | Dono do sistema | Ativa |
| RN-003 | Alternância Imagem/Vídeo por registro | `exibir` ∈ {'Imagem', 'Vídeo'} decide entre `<img>` e `<iframe>` (URL embed) | `index.php:226-230,292-296`, `painel/sobre.php:65-68` | Sem validação de URL do vídeo | RF-003, RF-004, RF-016, RF-017, RF-018 | Dono do sistema | Ativa |
| RN-004 | Extensões de imagem permitidas (inconsistente) | Banner: `png\|jpg\|jpeg\|gif\|webp`; equipe/serviços/trabalhos/sobre: `png\|jpg\|jpeg\|gif`; logo/ícone: só `png` — comparação case-sensitive | `banner/salvar.php:27`, `equipe/salvar.php:28`, `servicos/salvar.php:29`, `trabalhos/salvar.php:31`, `scripts/salvar-sobre.php:29`, `scripts/salvar-config.php:27,44` | `.PNG` (maiúsculo) rejeitado | RF-014…RF-018, RF-021 | Dono do sistema | Ativa (divergente — PEND-003) |
| RN-005 | Imagem padrão e remoção da anterior | Novo registro usa `sem-foto.jpg`; ao substituir, a anterior é removida (exceto `sem-foto.jpg`) | `banner/salvar.php:11-14,30-32` (+ cópias) | `salvar-config.php` não remove (sobrescreve `logo.png`/`icone.png`) | RF-014…RF-018, RF-021 | Dono do sistema | Ativa |
| RN-006 | Nome do arquivo = timestamp + nome original | `date('d-m-Y H:i:s')-nomeOriginal` com `preg_replace('/[ :]+/', '-')` — mantém nome do cliente no arquivo servido | `banner/salvar.php:18-19` (+ 5 cópias) | — | RF-021 | Dono do sistema | Ativa (risco — DT-005) |
| RN-007 | Logo/ícone sempre no mesmo caminho fixo | Upload salva sempre como `../../img/logo.png` / `icone.png` (sobrescreve, sem versionamento) | `scripts/salvar-config.php:20-21,37-38` | — | RF-019 | Dono do sistema | Ativa |
| RN-008 | Recuperação/envio em texto claro | Contato e recuperação usam `@mail()` sem TLS; a senha vai literal no corpo do e-mail | `enviar.php:11`, `sistema/recuperar.php:21` | — | RF-008, RF-013 | Dono do sistema | Ativa (Crítica — DT-003/DT-010) |
| RN-009 | Número do WhatsApp derivado do telefone | `'55' . preg_replace('/[ ()-]+/', '', $telefone)` — assume DDD brasileiro | `conexao.php:54`, `index.php:521-524` | — | RF-009 | Dono do sistema | Ativa |
| RN-010 | Ordenação por seção | Banner/serviços/trabalhos: `order by id desc`; equipe: `order by id asc` | `index.php:159,242,331,395` | — | RF-002, RF-004, RF-005, RF-006 | Dono do sistema | Ativa |
| RN-011 | Escape improvisado de aspas em descrições | `str_replace('"', ' ** ', $descricao)` antes de injetar em atributos JS/HTML; revertido no painel — **corrompe dados que contenham `*`** | `index.php:365`, `servicos/listar.php:36,91-97`, `trabalhos/listar.php:42,99-105` | — | RF-005, RF-016, RF-017 | Dono do sistema | Ativa (workaround — PEND-009) |
| RN-012 | "Sobre" é registro único | Apenas um registro; gravação `UPDATE ...` sem WHERE; leitura assume `$res[0]` | `scripts/salvar-sobre.php:46`, `conexao.php:58-70` | — | RF-003, RF-018 | Dono do sistema | Ativa |
| RN-013 | "Config" é registro único (God Row) | Gravações `UPDATE config SET ...` globais sem WHERE (todas as 23 colunas num registro) | `scripts/salvar-config.php:52`, `scripts/salvar-{servicos,trabalhos,equipe}.php:6` | — | RF-019, RF-020 | Dono do sistema | Ativa (DDD-003) |
| RN-014 | Semântica repurposada de colunas de redes sociais | Coluna `instagram` guarda URL do **Github**; coluna `twitter` guarda **Wakatime** (labels dos forms e ícones do site confirmados via curl) | `painel/index.php:59-66`, `index.php:550-564` | — | RF-010, RF-019 | Dono do sistema | Ativa (PEND-010) |
| RN-015 | Seed com credencial default | Seed insere `senha = '123'` e dados fictícios quando `config` vazia | `conexao.php:24,30` | — | RF-022 | Dono do sistema | Ativa (Crítica) |

---

## Requisitos Não-Funcionais

| ID | RNF | Origem/Evidência |
|---|---|---|
| RNF-001 | Persistência MySQL 5.7 via PDO (`utf8`, não `utf8mb4`) | `conexao.php:12`, `docker-compose.yml:16` |
| RNF-002 | Runtime PHP **8.0.0rc1**-fpm (release candidate; 8.0 EOL desde dez/2023) | `Dockerfile:1` |
| RNF-003 | Web server nginx:alpine porta 80; PHP-FPM via FastCGI | `nginx/conf.d/default.conf:2,10` |
| RNF-004 | Fuso `America/Sao_Paulo` fixado na conexão | `conexao.php:9` |
| RNF-005 | Assets de terceiros por CDN (Bootstrap 5.0.2, jQuery 3.6.1, jquery.mask, nicEdit, Google Fonts) + DataTables local | `painel/cabecalho.php:10-33` |
| RNF-006 | Porta do MySQL publicada no host (`3350:3306`) | `docker-compose.yml:18-19` |
| RNF-007 | Sem framework, sem testes, sem CI | `composer.json` (5 linhas, sem require) |
| RNF-008 | Sem HTTPS/TLS no nginx (só `listen 80`) | `nginx/conf.d/default.conf:2` |
| RNF-009 | Deploy artifacts divergentes do stack real (`.htaccess` Apache + `Procfile` Heroku com nginx) | `.htaccess`, `Procfile` |
| RNF-010 | Volume de dados persistido em bind mount `./dbdata` | `docker-compose.yml:30` |
| RNF-011 | `[inferido — alvo]` Conteúdo deve suportar charset completo `utf8mb4` (emojis/4-bytes falham hoje silenciosamente) | DT-014, `conexao.php:12` |
| RNF-012 | `[inferido — alvo]` O site público deve permanecer disponível durante toda a migração (Strangler Fig, sem big bang — decisão do usuário) | Decisão de arquitetura-alvo |
| RNF-013 | `[inferido — alvo]` Comunicação por e-mail deve usar canal configurável (SMTP/TLS), com log de falhas — hoje `@mail()` silencia erros | DT-009/DT-010, PEND-002/PEND-012 |

---

## Integrações

| Sistema | Tipo | Descrição |
|---|---|---|
| MySQL/MariaDB | Persistência | Único banco, 6 tabelas (`banner`, `config`, `equipe`, `servicos`, `sobre`, `trabalhos`) |
| SMTP do servidor (`mail()`) | E-mail | Envio de contato (`enviar.php`) e recuperação de senha (`recuperar.php`) — sem configuração, sem log |
| YouTube | Conteúdo externo | URLs embed em `video` (sobre, serviços, trabalhos) renderizadas em `<iframe>` |
| WhatsApp | Link externo | Link derivado do telefone (RN-009) |
| CDNs (Bootstrap, jQuery, Google Fonts) | Assets | Carregados por CDN no browser |

---

## Perfis de Acesso

| Perfil | Permissões (observadas) |
|---|---|
| Visitante | Visualiza site público; envia formulário de contato |
| Admin (usuário único) | Login no painel; edita config gerais (incluindo a própria senha); CRUD completo de banner/equipe/serviços/trabalhos; edição de "sobre"; logout |
| `[defeito]` Anônimo | Hoje consegue listar/salvar/excluir via endpoints AJAX sem sessão (DEF-001) — não é perfil legítimo |

---

## Fluxos Principais

### Fluxo 1: Contato público
```
Home (#contact) → preenche nome/email/telefone/mensagem → POST enviar.php → mail() para e-mail do site → alert("Enviado com Sucesso!")
```

### Fluxo 2: Login do painel
```
/sistema/ → email+senha → POST autenticar.php → OK: $_SESSION['nome'] + redirect painel/ | Falha: alert("Dados Incorretos") + redirect index.php
```

### Fluxo 3: Recuperação de senha
```
Login → modal "Recuperar Senha" → e-mail → AJAX recuperar.php → cadastrado: e-mail com senha em claro + "Sua Senha foi enviada para seu email!" | não cadastrado: "Email não Cadastrado!!"
```

### Fluxo 4: CRUD genérico (banner/equipe/serviços/trabalhos)
```
Painel/{módulo} → DataTables (listar.php via AJAX) → "Novo" abre modal → salvar.php (INSERT/UPDATE + upload) → recarrega listar | "Excluir" → modal confirmação → excluir.php (DELETE)
```

### Fluxo 5: Edição de configurações
```
Painel → Configurações → form-config → scripts/salvar-config.php (UPDATE global + upload logo/ícone PNG) → mensagem de sucesso via AJAX
```

---

## Registro de Dúvidas e Pendências (T07)

> **Nota de proveniência**: as análises especialistas referenciam explicitamente PEND-003, PEND-005, PEND-006 e PEND-007 (`legacy-code-analysis.md:230,370`, `architecture-assessment.md:149`), mas o registro completo PEND-001..010 não foi localizado em arquivo; os demais IDs 001–010 abaixo foram **reconstruídos** a partir do contexto das análises e aguardam confirmação do usuário (ver PEND-018). PEND-011+ são novas, originadas desta fase de discovery.

| ID | Descrição da Dúvida/Pendência | Tipo | Origem | Impacto se não resolver | Responsável | Prazo | Status |
|---|---|---|---|---|---|---|---|
| PEND-001 | `[reconstruída]` Confirmar stakeholder/validador único das regras de negócio e escopo do MVP da migração | Decisão | Análises | Médio | Usuário | — | Aberta |
| PEND-002 | `[reconstruída]` Definir política de e-mail do alvo (SMTP transacional vs `mail()`) e provedor | Técnica | DT-010, RNF-013 | Alto | Usuário | — | Aberta |
| PEND-003 | Unificar extensões de imagem permitidas (banner aceita `webp`, os demais não; logo/ícone só `png`) — decidir lista única no alvo | Regra | `legacy-code-analysis.md:230` (RN-004) | Médio | Usuário | — | Aberta |
| PEND-004 | `[reconstruída]` Definir destino das imagens no alvo (filesystem local do container vs storage/S3) e como servir `/sistema/img/*` | Técnica | RF-021, DT-005 | Alto | Usuário | — | Aberta |
| PEND-005 | Decidir sobre artefatos Apache/Heroku do legado (`.htaccess`, `Procfile`): remover ou registrar decisão de manter | Decisão | `legacy-code-analysis.md:370` (DT-011) | Baixo | Usuário | — | Aberta |
| PEND-006 | Modelo de credencial admin no alvo: coluna `senha_hash` vs nova tabela `admin_user` | Decisão | `architecture-assessment.md:149` (M7, DDD-003) | Alto | Usuário | — | Aberta |
| PEND-007 | Upgrade de stack legada (PHP 8.0rc→8.2, MySQL 5.7→8): aplicável só se houver período prolongado de coexistência antes do corte | Técnica | `legacy-code-analysis.md:370` (DT-013) | Médio | Usuário | — | Aberta (impacto reduzido pela decisão de migração total) |
| PEND-008 | `[reconstruída]` Validar se o dump `scripts-data/portfolio.sql` reflete produção (contém dados fictícios e senha `'123'`) vs dados reais do site no ar | Validação | Dump `portfolio.sql:42-44,83,128-131` | Alto | Usuário | — | Aberta |
| PEND-009 | `[reconstruída]` Decidir tratamento do workaround RN-011: limpar descrições corrompidas por `**` na migração de dados | Regra | RN-011, DT-006 | Médio | Usuário | — | Aberta |
| PEND-010 | `[reconstruída]` Decidir semântica correta das redes sociais no alvo (`instagram` hoje = Github, `twitter` hoje = Wakatime) — renomear campos | Regra | RN-014, DT-015 | Médio | Usuário | — | Aberta |
| PEND-011 | Escolher stack web do app Axum: **Leptos** vs **Vue** (define SSR/CSR e esforço do painel admin) | Decisão | Decisão de arquitetura-alvo | Crítico (bloqueia delivery-profile) | Usuário | — | Aberta |
| PEND-012 | Definir comportamento do envio de contato no alvo quando o e-mail falhar (hoje falha silenciosa com `@mail()`; UX atual só mostra sucesso) | Regra | RF-008, DT-009 | Médio | Usuário | — | Aberta |
| PEND-013 | Definir URLs de assets no alvo (hoje imagens servidas de `sistema/img/{banners,equipe,servicos,trabalhos}/` e `/img/logo.png|icone.png`) | Técnica | RF-021, RN-007 | Médio | Usuário | — | Aberta |
| PEND-014 | **Segurança crítica**: bloquear endpoints AJAX sem autenticação no legado JÁ (guard + prepared statements) antes/concomitante à migração — o sistema está exposto (confirmado por curl: `listar.php` responde sem sessão) | Ação | DEF-001/DT-001/DT-002 | Crítico | Usuário | — | Aberta |
| PEND-015 | Rotacionar credencial default `'123'`, remover senha do dump versionado e do form de configurações | Ação | DT-003/RN-015 | Crítico | Usuário | — | Aberta |
| PEND-016 | Decidir rotas do admin no app alvo: manter `/sistema/...` (paridade de URL) ou novo prefixo | Decisão | Decisão de arquitetura-alvo | Baixo | Usuário | — | Aberta |
| PEND-017 | Decidir formato do texto rico (nicEdit → HTML) no alvo: HTML sanitizado vs Markdown | Decisão | RF-016…RF-018 | Médio | Usuário | — | Aberta |
| PEND-018 | Validar reconstrução de PEND-001..010 (confirmar ou corrigir IDs 001, 002, 004, 008, 009, 010 reconstruídos nesta fase) | Validação | Gap desta análise | Médio | Usuário | — | Aberta |

---

## Defeitos Observados (comportamento verificado — não são requisitos)

- **DEF-001**: Endpoints AJAX de mutação/listagem sem autenticação — `curl` a `sistema/painel/banner/listar.php` retorna dados completos (incl. ações editar/excluir) sem cookie de sessão (DT-002; todos os `salvar/excluir/listar/scripts` idem).
- **DEF-002**: `autenticar.php`, `recuperar.php` e `enviar.php` respondem com `Warning`s de PHP em GET (inputs ausentes não validados) — DT-010.
- **DEF-003**: SQL injection e XSS armazenado confirmados no código (DT-001, DT-006) — ver `analysis/legacy-code-analysis.md`.

---

## Lacunas e Observações

- O site não tem páginas internas: tudo é one-page com âncoras (não há rotas `/sobre`, `/servicos` etc.).
- Não há app mobile, nem API pública, nem jobs/crons, nem multi-tenant, nem roles de usuário (usuário único).
- Conteúdo de "sobre" e "config" é singleton (RN-012/RN-013) — no alvo, modelar como agregados singleton explícitos, não como tabelas coleção.
- A senha do admin aparece preenchida no formulário de configurações (`painel/index.php:31`) — comportamento a NÃO replicar no alvo.
