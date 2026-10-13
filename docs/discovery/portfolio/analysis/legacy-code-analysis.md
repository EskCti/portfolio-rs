# Análise de Código Legado — Sistema Portfólio EskCti

> **Skill:** `legacy-code-analyzer` | **Template base:** T03 (Ficha de Requisito) e T05 (Regra de Negócio) de `templates-luiza-silva.md`
> **Alvo:** monólito PHP 8.0 + nginx + MySQL 5.7 (docker compose) em `/home/eskokado/Projetos/EskCti/portfolio`
> **Metodologia:** leitura estática de todo arquivo PHP executável do sistema (32 arquivos PHP, ~3.100 LOC PHP + dump SQL). Nenhum arquivo do legado foi alterado.
> **Convenção de citação:** `arquivo:linha` — todas as linhas foram verificadas por leitura direta.

---

## 1. Inventário de Módulos e Papel

### 1.1 Site público (front-end)

| Arquivo | Linhas | Papel |
|---|---|---|
| `index.php` | 663 | Página única ("one-page") que renderiza todas as seções do site (banner, sobre, serviços, trabalhos, equipe, contato, widgets, rodapé) com dados do MySQL e cor dinâmica via CSS inline |
| `enviar.php` | 15 | Endpoint de recebimento do formulário de contato; monta e envia e-mail via `mail()` |
| `default.php` | 194 | Página HTML estática de fallback da Hostinger — **zero tags PHP** (`grep -c "<?php"` = 0). Sem ligação com o sistema |
| `default.php.old.php` | 194 | Cópia de backup de `default.php`, versionada no repositório |

### 1.2 Autenticação (sistema/)

| Arquivo | Linhas | Papel |
|---|---|---|
| `sistema/index.php` | 137 | Tela de login + modal de recuperação de senha (Bootstrap 5 + AJAX) |
| `sistema/autenticar.php` | 15 | Endpoint de login: compara `$_POST` com variáveis globais carregadas do banco |
| `sistema/recuperar.php` | 25 | Endpoint de recuperação: consulta e-mail e envia a **senha em texto puro** por e-mail |

### 1.3 Painel administrativo (sistema/painel/)

| Arquivo | Linhas | Papel |
|---|---|---|
| `cabecalho.php` | 80 | Layout base do painel (nav + assets). Requer `conexao.php` de novo |
| `index.php` | 224 | Formulário de **Configurações gerais** (nome, e-mail, senha do site, contatos, redes, cor, logo, ícone, textos) |
| `logout.php` | 5 | Destroi sessão e redireciona |
| `banner.php` | 102 | Tela CRUD de banners (modais de inserção/edição/exclusão) |
| `sobre.php` | 133 | Formulário do conteúdo "Sobre" (singleton) com editor nicEdit |
| `servicos.php` | 241 | Tela CRUD de serviços + edição dos títulos da seção |
| `trabalhos.php` | 260 | Tela CRUD de trabalhos (portfólio) + títulos da seção |
| `equipe.php` | 221 | Tela CRUD de equipe + títulos da seção |
| `js/ajax.js` | 121 | Cliente AJAX genérico: `listar()/salvar/excluir` dirigido pela variável global JS `pag` |
| `js/mascaras.js` | — | Máscaras de input (telefone) |

### 1.4 Endpoints AJAX (backend do painel)

| Arquivo | Papel |
|---|---|
| `painel/{banner,equipe,servicos,trabalhos}/listar.php` | SELECT * e renderiza HTML de tabela (DataTables) via `echo <<<HTML` |
| `painel/{banner,equipe,servicos,trabalhos}/salvar.php` | INSERT/UPDATE + upload de imagem (bloco copiado 4×) |
| `painel/{banner,equipe,servicos,trabalhos}/excluir.php` | `DELETE FROM $tabela WHERE id = '$id'` (10 linhas cada) |
| `painel/scripts/salvar-config.php` | UPDATE global da tabela `config` + upload logo/ícone (só PNG, sobrescreve fixo) |
| `painel/scripts/salvar-sobre.php` | UPDATE global da tabela `sobre` + upload de imagem |
| `painel/scripts/salvar-{servicos,trabalhos,equipe}.php` | UPDATE dos pares título/subtítulo da seção na tabela `config` |

### 1.5 Infraestrutura e dados

| Arquivo | Papel |
|---|---|
| `sistema/conexao.php` | **Arquivo "god"**: cria PDO, define ~25 variáveis globais, faz seed automático de `config` e `sobre` a cada request |
| `scripts-data/portfolio.sql` | Dump phpMyAdmin (MariaDB 10.4): 6 tabelas, 23 colunas em `config` |
| `docker-compose.yml` | Serviços `app` (PHP-FPM), `db` (mysql:5.7, porta 3350 exposta), `nginx` (porta 80) |
| `Dockerfile` | `FROM php:8.0.0rc1-fpm` (**release candidate** em produção) + `pdo_mysql` |
| `nginx/conf.d/default.conf` | PHP via FastCGI; fallback para `index.php` |
| `.htaccess` + `Procfile` | Regras Apache/Rewrite e entrypoint Heroku — **incompatíveis com o runtime nginx real** |

### 1.6 Entidades de dados (do dump `scripts-data/portfolio.sql`)

| Tabela | Colunas | Observação |
|---|---|---|
| `banner` | id, titulo(50), subtitulo(255), imagem(100) | portfolio.sql:30-35 |
| `config` | 23 colunas (God Row: identidade + contatos + redes + textos + **senha do admin**) | portfolio.sql:52-76 |
| `equipe` | id, nome(50), cargo(50), imagem(100) | portfolio.sql:91-96 |
| `servicos` | id, titulo(100), descricao(text), imagem, video, exibir | portfolio.sql:114-121 |
| `sobre` | id, titulo, subtitulo, descricao(text), imagem, video, exibir | portfolio.sql:139-147 |
| `trabalhos` | id, titulo, descricao, imagem, video, exibir, link, git | portfolio.sql:162-171 |

> **Nota:** não existe tabela `trabalho` (singular) — a tabela real é `trabalhos`. Todos os IDs são `AUTO_INCREMENT`; a tabela `sobre` é *de facto* singleton (UPDATE sem WHERE).

---

## 2. Requisitos Funcionais (RF — Template T03)

### RF-001 — Renderizar site institucional one-page
- **Tipo:** Funcional | **Origem (código):** `index.php:2`, `index.php:97-618`
- **Necessidade:** apresentar a consultoria em página única com navegação por âncoras
- **Descrição:** `index.php` requer `conexao.php` e emite HTML com seções `#intro`, `#about`, `#services`, `#portfolio`, `#team`, `#contact`, `#bottom-widget` e rodapé
- **Critérios de aceite:** página responde 200 com todas as seções renderizadas
- **Dependências:** RF-019 (config), RF-022 (seed) | **Prioridade:** Must | **Status:** em produção

### RF-002 — Carrossel de banners dinâmico
- **Tipo:** Funcional | **Origem:** `index.php:159-196`
- **Descrição:** `SELECT * FROM banner order by id desc`; primeiro item recebe classe `active`; imagem servida de `sistema/img/banners/`
- **Regras:** RN-002 (seção some se vazia), RN-010 (ordem desc)
- **Critérios:** com 0 banners, o carrossel não é emitido; com N≥1, N slides
- **Prioridade:** Must | **Status:** em produção

### RF-003 — Seção "Sobre" com alternância Imagem/Vídeo
- **Tipo:** Funcional | **Origem:** `index.php:213-238`, `conexao.php:58-70`
- **Descrição:** renderiza `titulo/subtitulo/descrição` da tabela `sobre`; se `exibir == 'Imagem'` mostra `<img>`, senão `<iframe>` com `$video_sobre`
- **Regras:** RN-003, RN-012 | **Prioridade:** Must | **Status:** em produção

### RF-004 — Seção de serviços (carrossel com indicadores)
- **Tipo:** Funcional | **Origem:** `index.php:242-327`
- **Descrição:** lista serviços com título, descrição, imagem OU vídeo (RN-003); gera indicadores de carrossel (`index.php:308-320`)
- **Regras:** RN-002, RN-010 (desc) | **Prioridade:** Must | **Status:** em produção

### RF-005 — Portfólio de trabalhos com links externos
- **Tipo:** Funcional | **Origem:** `index.php:331-391`
- **Descrição:** grid `og-grid` com imagem, `link` externo, atributo `data-git` e `onclick="chamarImg(exibir, video)"` (JS em `index.php:625-634`)
- **Regras:** RN-011 (aspas → `**`), RN-010 | **Prioridade:** Must | **Status:** em produção

### RF-006 — Seção de equipe
- **Tipo:** Funcional | **Origem:** `index.php:395-436`
- **Descrição:** cards com foto (`img/equipe/`), nome e cargo; ordenação **asc** (diferente das demais seções)
- **Regras:** RN-002, RN-010 (asc) | **Prioridade:** Should | **Status:** em produção

### RF-007 — Formulário de contato público
- **Tipo:** Funcional | **Origem:** `index.php:451-498`
- **Descrição:** campos `nome` (min 4 via `data-rule`), `email`, `telefone` (opcional), `mensagem` (required) → POST para `enviar.php`
- **Dependências:** RF-008 | **Prioridade:** Must | **Status:** em produção

### RF-008 — Envio de e-mail de contato
- **Tipo:** Funcional | **Origem:** `enviar.php:2-13`
- **Descrição:** monta corpo com nome/telefone/mensagem, `From:` = e-mail do visitante, destino = e-mail do site (`$email_sistema`), envia via `@mail()` e responde com `<script>alert("Enviado com Sucesso!")`
- **Regras:** RN-008 (sem validação server-side) | **Prioridade:** Must | **Status:** em produção

### RF-009 — Widgets de contato e link WhatsApp
- **Tipo:** Funcional | **Origem:** `index.php:501-536`, `conexao.php:54`
- **Descrição:** exibe endereço (condicional), telefone com link `api.whatsapp.com/send?phone=$whatsapp_sistema`, e-mail
- **Regras:** RN-009 (derivacao do número) | **Prioridade:** Should | **Status:** em produção

### RF-010 — Redes sociais condicionais
- **Tipo:** Funcional | **Origem:** `index.php:542-581`
- **Descrição:** emite `<li>` por rede somente se a URL não for vazia (Facebook, Instagram→ícone Github, Twitter→ícone Wakatime, YouTube, LinkedIn)
- **Regras:** RN-014 (semântica repurposada dos campos) | **Prioridade:** Could | **Status:** em produção

### RF-011 — Rodapé e tema com cor dinâmica
- **Tipo:** Funcional | **Origem:** `index.php:26-95`, `index.php:590-599`
- **Descrição:** ~12 blocos CSS inline interpolam `$cor_sistema`; rodapé exibe `$texto_rodape`
- **Prioridade:** Should | **Status:** em produção

### RF-012 — Autenticação do painel administrativo
- **Tipo:** Funcional | **Origem:** `sistema/index.php:28-45`, `sistema/autenticar.php:4-13`
- **Descrição:** login com `email`+`senha` comparados por `==` às variáveis globais ($email_sistema, $senha_sistema); sucesso define `$_SESSION['nome']` e redireciona para `painel`
- **Regras:** RN-001 | **Prioridade:** Must | **Status:** em produção (com dívidas DT-002/DT-003)

### RF-013 — Recuperação de senha por e-mail
- **Tipo:** Funcional | **Origem:** `sistema/index.php:49-136`, `sistema/recuperar.php:3-22`
- **Descrição:** AJAX POST com e-mail; se cadastrado, envia `"Sua senha é: ".$senha` por `mail()`; senão responde "Email não Cadastrado!!"
- **Regras:** RN-008 | **Prioridade:** Should | **Status:** em produção

### RF-014 — CRUD de banners
- **Tipo:** Funcional | **Origem:** `painel/banner.php:15-96`, `banner/listar.php:5-61`, `banner/salvar.php:43-47`, `banner/excluir.php:6`
- **Descrição:** inserir/editar/excluir banners com upload de imagem; listagem via AJAX com DataTables
- **Regras:** RN-004, RN-005, RN-006 | **Prioridade:** Must | **Status:** em produção

### RF-015 — CRUD de equipe
- **Tipo:** Funcional | **Origem:** `painel/equipe.php`, `equipe/salvar.php:44-48`, `equipe/excluir.php:6`
- **Descrição:** mesmo padrão de RF-014 para `nome`, `cargo`, `imagem`
- **Regras:** RN-004, RN-005, RN-006 | **Prioridade:** Must | **Status:** em produção

### RF-016 — CRUD de serviços
- **Tipo:** Funcional | **Origem:** `painel/servicos.php`, `servicos/salvar.php:45-49`
- **Descrição:** CRUD com `descricao` (HTML via nicEdit), `video`, `exibir` ∈ {Imagem, Vídeo}
- **Regras:** RN-003, RN-004, RN-011 | **Prioridade:** Must | **Status:** em produção

### RF-017 — CRUD de trabalhos
- **Tipo:** Funcional | **Origem:** `painel/trabalhos.php`, `trabalhos/salvar.php:47-51`
- **Descrição:** CRUD como RF-016 + campos `link` e `git`
- **Regras:** RN-003, RN-004, RN-011 | **Prioridade:** Must | **Status:** em produção

### RF-018 — Edição singleton da seção "Sobre"
- **Tipo:** Funcional | **Origem:** `painel/sobre.php:12-82`, `scripts/salvar-sobre.php:46`
- **Descrição:** formulário que sempre faz `UPDATE sobre SET ...` **sem cláusula WHERE** (linha única)
- **Regras:** RN-012 | **Prioridade:** Must | **Status:** em produção

### RF-019 — Configurações gerais do site
- **Tipo:** Funcional | **Origem:** `painel/index.php:12-175`, `scripts/salvar-config.php:52`
- **Descrição:** editar nome, e-mail, **senha do site**, telefone, endereço, redes, cor, textos de contato/rodapé e logo/ícone
- **Regras:** RN-007, RN-013 | **Prioridade:** Must | **Status:** em produção

### RF-020 — Edição dos títulos/subtítulos das seções
- **Tipo:** Funcional | **Origem:** `scripts/salvar-servicos.php:6`, `scripts/salvar-trabalhos.php:6`, `scripts/salvar-equipe.php:6`
- **Descrição:** `UPDATE config SET titulo_X = ..., subtitulo_X = ...` a partir dos forms de cada módulo do painel
- **Regras:** RN-013 | **Prioridade:** Should | **Status:** em produção

### RF-021 — Upload de imagens com filtro de extensão
- **Tipo:** Funcional | **Origem:** `banner/salvar.php:17-41` (e cópias em equipe/servicos/trabalhos/salvar.php e scripts/salvar-sobre.php:19-43, scripts/salvar-config.php:19-50)
- **Descrição:** nomeia o arquivo com `date('d-m-Y H:i:s')-nomeOriginal`, valida extensão por `pathinfo`, apaga a imagem anterior e usa `sem-foto.jpg` como padrão
- **Regras:** RN-004, RN-005, RN-006 | **Prioridade:** Must | **Status:** em produção (com dívida DT-005)

### RF-022 — Seed automático de dados iniciais
- **Tipo:** Funcional | **Origem:** `conexao.php:26-30` (config), `conexao.php:58-62` (sobre)
- **Descrição:** se `config`/`sobre` vazias, insere registros default (inclui **senha '123'**) — executado em **todo request** que inclui `conexao.php`
- **Regras:** RN-015 | **Prioridade:** Must (comportamento observado) | **Status:** em produção (dívida DT-004)

### RF-023 — Listagem administrativa com DataTables
- **Tipo:** Funcional | **Origem:** `banner/listar.php:5-80` (padrão repetido nos 4 módulos)
- **Descrição:** fragmento HTML carregado por AJAX (`js/ajax.js:6-18`), com paginação/busca `stateSave`
- **Prioridade:** Could | **Status:** em produção

### RF-024 — Encerramento de sessão (logout)
- **Tipo:** Funcional | **Origem:** `painel/logout.php:2-4`
- **Descrição:** `session_destroy()` + redirecionamento por `<script>`
- **Prioridade:** Must | **Status:** em produção

---

## 3. Regras de Negócio (RN — Template T05)

### RN-001 — Credencial única do administrador
- **Descrição:** o par e-mail+senha **é a própria configuração pública do site** (linha `config` singleton)
- **Origem/Aplicação:** `sistema/autenticar.php:7` (`$email == $email_sistema and $senha == $senha_sistema`); valores vêm de `conexao.php:32-36`; senha default `'123'` (`conexao.php:24`, seed `portfolio.sql:83`)
- **Exceções:** nenhuma (sem lockout, sem hash, sem MFA)
- **Requisitos:** RF-012, RF-019 | **Validador:** dono do sistema | **Status:** ativa (Crítica — ver DT-003)

### RN-002 — Seção condicional por existência de registros
- **Descrição:** seções/nav só aparecem se a tabela correspondente tiver `total_reg > 0`
- **Origem:** `index.php:122` (serviços), `index.php:133` (trabalhos), `index.php:142` (equipe), `index.php:162` (banner), `index.php:245`, `index.php:334`, `index.php:398`
- **Requisitos:** RF-002…RF-006 | **Status:** ativa

### RN-003 — Alternância Imagem/Vídeo por registro
- **Descrição:** `exibir` ∈ {'Imagem', 'Vídeo'} decide entre `<img src=...>` e `<iframe src=video>`
- **Origem:** `index.php:226-230` (sobre), `index.php:292-296` (serviços), `index.php:625-634` JS (trabalhos); opções em `painel/sobre.php:65-68`
- **Exceções:** sem validação de URL do vídeo | **Requisitos:** RF-003, RF-004, RF-016, RF-017 | **Status:** ativa

### RN-004 — Extensões de imagem permitidas (inconsistente)
- **Descrição:** banner aceita `png|jpg|jpeg|gif|webp` (`banner/salvar.php:27`); equipe/serviços/trabalhos/sobre aceitam só `png|jpg|jpeg|gif` (`equipe/salvar.php:28`, `servicos/salvar.php:29`, `trabalhos/salvar.php:31`, `scripts/salvar-sobre.php:29`); logo/ícone só `png` (`scripts/salvar-config.php:27,44`)
- **Aplicação:** comparação case-sensitive de `pathinfo(PATHINFO_EXTENSION)` — `.PNG` seria rejeitado
- **Status:** ativa (regra implícita divergente — requer decisão, ver PEND-003)

### RN-005 — Imagem padrão e remoção da anterior
- **Descrição:** novo registro usa `sem-foto.jpg`; ao substituir a imagem, a anterior é `unlink`-ada (exceto `sem-foto.jpg`)
- **Origem:** `banner/salvar.php:11-14`, `banner/salvar.php:30-32` (+ cópias idem nos demais módulos)
- **Exceções:** `salvar-config.php` não remove (sobrescreve sempre `logo.png`/`icone.png`) | **Status:** ativa

### RN-006 — Nome do arquivo = timestamp + nome original
- **Descrição:** `date('d-m-Y H:i:s').'-'.name` com `preg_replace('/[ :]+/', '-', ...)` — mantém o nome original do cliente no nome do arquivo servido
- **Origem:** `banner/salvar.php:18-19` (+ 5 cópias) | **Status:** ativa (risco, ver DT-005)

### RN-007 — Logo/ícone sempre no mesmo caminho fixo
- **Descrição:** upload de logo/ícone sempre salva como `../../img/logo.png` / `icone.png` (sobrescreve, sem versionamento)
- **Origem:** `scripts/salvar-config.php:20-21`, `37-38` | **Status:** ativa

### RN-008 — Recuperação/envio em texto claro
- **Descrição:** tanto o contato (`enviar.php:11`) quanto a recuperação (`recuperar.php:21`) usam `@mail()` sem TLS/assinatura; a senha vai literal no corpo
- **Status:** ativa (ver DT-003/DT-010)

### RN-009 — Número do WhatsApp derivado do telefone
- **Descrição:** `$whatsapp_sistema = '55' . preg_replace('/[ ()-]+/', '', $telefone)` — assume DDD brasileiro
- **Origem:** `conexao.php:54`, usado em `index.php:521-524` | **Status:** ativa

### RN-010 — Ordenação por seção
- **Descrição:** banner/serviços/trabalhos `order by id desc`; equipe `order by id asc`
- **Origem:** `index.php:159`, `242`, `331`, `395` | **Status:** ativa

### RN-011 — Escape improvisado de aspas em descrições
- **Descrição:** `str_replace('"', ' ** ', $descricao)` antes de injetar em atributos JS/HTML; no painel o processo é revertido com loop que substitui `' ** '` de volta por `"` — **corrompe dados que contenham `*`**
- **Origem:** `index.php:365`, `servicos/listar.php:36` e `91-97`, `trabalhos/listar.php:42` e `99-105`
- **Status:** ativa (workaround de DT-006)

### RN-012 — "Sobre" é registro único
- **Descrição:** apenas um registro; gravação é `UPDATE ... ` sem WHERE; leitura assume `$res[0]`
- **Origem:** `scripts/salvar-sobre.php:46`, `conexao.php:58-70` | **Status:** ativa

### RN-013 — "Config" é registro único (God Row)
- **Descrição:** todas as gravações são `UPDATE config SET ...` globais sem WHERE (`scripts/salvar-config.php:52`, `salvar-servicos.php:6`, `salvar-trabalhos.php:6`, `salvar-equipe.php:6`)
- **Status:** ativa

### RN-014 — Semântica repurposada de colunas de redes sociais
- **Descrição:** coluna `instagram` guarda a URL do **Github** e `twitter` guarda o **Wakatime** (label do form e ícone do site)
- **Origem:** `painel/index.php:59-66` (inputs), `index.php:550-564` (renderização) | **Status:** ativa

### RN-015 — Seed com credencial default
- **Descrição:** seed insere `senha = '123'` e dados fictícios quando `config` vazia
- **Origem:** `conexao.php:24`, `conexao.php:30` | **Status:** ativa (Crítica)

---

## 4. Requisitos Não Funcionais Observáveis (RNF)

| ID | RNF observado | Evidência |
|---|---|---|
| RNF-001 | Persistência MySQL 5.7 via PDO (`utf8`, não `utf8mb4`) | `conexao.php:12`, `docker-compose.yml:16`, `portfolio.sql:18,35` |
| RNF-002 | Runtime PHP **8.0.0rc1**-fpm (release candidate; 8.0 EOL desde dez/2023) | `Dockerfile:1` |
| RNF-003 | Web server nginx:alpine na porta 80; PHP-FPM via FastCGI | `nginx/conf.d/default.conf:2,10`, `docker-compose.yml:38` |
| RNF-004 | Fuso `America/Sao_Paulo` fixado na conexão | `conexao.php:9` |
| RNF-005 | Assets de terceiros por CDN (Bootstrap 5.0.2, jQuery 3.6.1, jquery.mask 1.14.11, nicEdit, Google Fonts) + DataTables local vendored | `cabecalho.php:10-33`, `sobre.php:132-133`, `index.php:12,604-613` |
| RNF-006 | Porta do MySQL 5.7 publicada no host (`3350:3306`) | `docker-compose.yml:18-19` |
| RNF-007 | Sem framework, sem Composer para app (composer.json só metadados), **zero testes, zero CI** | `composer.json` (5 linhas, sem require) |
| RNF-008 | Sem HTTPS/TLS configurado no nginx (só `listen 80`) | `nginx/conf.d/default.conf:2` |
| RNF-009 | Deploy artifacts divergentes: `.htaccess` Apache + `Procfile` Heroku incompatíveis com o stack nginx real | `.htaccess`, `Procfile` |
| RNF-010 | Volume de dados persistido em bind mount `./dbdata` | `docker-compose.yml:30` |

---

## 5. Mapa de Dependências e Acoplamentos

### 5.1 Grafo de includes (require_once) — medido por grep

| Arquivo (nó) | Fan-in (quantos o requerem) | Fan-out (o que requer) |
|---|---|---|
| `sistema/conexao.php` | **≈23** (todos os PHPs executáveis: `index.php:2`, `enviar.php:2`, `autenticar.php:3`, `sistema/index.php:2`, `recuperar.php:2`, 6 páginas de painel (`*:3`), `cabecalho.php:2`, 12 endpoints (`*:2`)) | 0 PHP / 1 infra (PDO→MySQL) |
| `painel/cabecalho.php` | 6 (páginas do painel, `*:9`) | `conexao.php` (2ª requisição, `cabecalho.php:2`) |
| `painel/js/ajax.js` | 4 (banner/trabalhos/equipe/servicos.php via `<script src>`) | `{pag}/listar.php`, `{pag}/salvar.php`, `{pag}/excluir.php` — **via variável global** `pag` (`banner.php:99`, `ajax.js:8,38,77`) |
| `enviar.php` | 1 (form de `index.php:456` `action="enviar.php"`) | `conexao.php` |
| `sistema/autenticar.php` | 1 (`sistema/index.php:28`) | `conexao.php` |
| `sistema/recuperar.php` | 1 (AJAX em `sistema/index.php:112`) | `conexao.php` |
| `index.php` (público) | 0 (entry) | `conexao.php` + `enviar.php` (via HTTP) |

> Não há **nenhum** include/ciclo entre os 4 módulos CRUD — mas também não há reuso: o acoplamento é feito por **cópia de código**, não por dependência estrutural.

### 5.2 Acoplamento a infraestrutura

| De → Para | Tipo | Evidência |
|---|---|---|
| `index.php` → MySQL | Query embutida no template | 7 chamadas `$pdo->query(...)` (`index.php:119,130,139,159,242,331,395`) |
| Todos os `salvar.php` → MySQL + filesystem | 3 responsabilidades no mesmo arquivo | `banner/salvar.php:8-14` (SELECT), `17-41` (upload), `43-47` (INSERT/UPDATE) |
| `conexao.php` → mundo | **Service Locator global**: cria conexão + carrega/cria dados + exporta ~25 variáveis globais | `conexao.php:12`, `26-55`, `58-70` |
| Templates → variáveis globais | Uso direto sem camada intermediária | `index.php:8` (`$nome_sistema`), `index.php:28` (`$cor_sistema`), `painel/index.php:17-117` (12 variáveis) |
| `mail()` | Infraestrutura chamada direto do endpoint | `enviar.php:11`, `recuperar.php:21` |

### 5.3 Duplicação medida (cópias do mesmo bloco)

| Bloco duplicado | Cópias | Evidência |
|---|---|---|
| Bloco de upload de imagem (~25 linhas) | **6** | `banner/salvar.php:17-41`, `equipe/salvar.php:18-42`, `servicos/salvar.php:19-43`, `trabalhos/salvar.php:21-45`, `scripts/salvar-sobre.php:19-43`, `scripts/salvar-config.php:19-50` |
| Script `listar.php` (SELECT + heredoc + DataTables + JS editar/excluir) | **4** | `banner/listar.php`, `equipe/listar.php`, `servicos/listar.php`, `trabalhos/listar.php` |
| `excluir.php` (10 linhas) | **4** | `painel/{banner,equipe,servicos,trabalhos}/excluir.php` |
| Guard de sessão copiado | **6** | `@session_start(); if(@$_SESSION['nome']==""){...}` em `painel/index.php:2-7`, `banner.php:2-7`, `sobre.php:2-7`, `servicos.php`, `trabalhos.php`, `equipe.php` |
| AJAX submit handler | **5** | `painel/index.php:189-221`, `sobre.php:91-124`, `sistema/index.php:105-136`, `ajax.js:32-65`, `ajax.js:71-100` |
| Form título/subtítulo de seção | **3** | `servicos.php:19-26`, `trabalhos.php:19-26`, `equipe.php:19-26` |

---

## 6. Dívidas Técnicas Priorizadas

| ID | Dívida | Severidade | Evidência (arquivo:linha) | Impacto |
|---|---|---|---|---|
| **DT-001** | **SQL Injection por interpolação direta** em todas as escritas/leituras parametrizáveis | **Crítica** | `recuperar.php:5` (`where email = '$email'` vindo de `$_POST:3`), `excluir.php:6` dos 4 módulos (`WHERE id = '$id'` de `$_POST['id']`), `banner/salvar.php:8,44,46` (+3 cópias), `scripts/salvar-config.php:52`, `scripts/salvar-sobre.php:46`, `banner/listar.php:5` (`$tabela` interpolado) | Perda total de banco por qualquer visitante autenticado ou não (endpoints sem auth — DT-002) |
| **DT-002** | **Endpoints de mutação sem autenticação**: nenhum `salvar.php`/`excluir.php`/`listar.php`/`scripts/*.php` inicia sessão ou verifica sessão | **Crítica** | Confirmado por grep: 17 arquivos sem `_SESSION` — ex.: `banner/salvar.php:1-53` (só `require conexao.php`), `scripts/salvar-config.php:1-56`, `excluir.php` dos 4 módulos | Qualquer pessoa pode alterar/excluir o site e ler o conteúdo do painel; CSRF também ausente |
| **DT-003** | **Credencial admin em texto puro + default fraca** — senha do painel é coluna `config.senha`, comparada com `==`, default `'123'`, exibida no form | **Crítica** | `conexao.php:24` (`$senha_sistema = '123'`), `autenticar.php:7`, `recuperar.php:12-17` (envio em claro), `painel/index.php:31` (`value="<?php echo $senha_sistema ?>"` no `input type=password`), `portfolio.sql:83` (senha `'123'` no dump) | Comprometimento total do painel; dump do repositório já expõe a credencial |
| **DT-004** | **Side effect de seed em todo request** — `conexao.php` faz `SELECT *` + `INSERT` condicional a cada include | **Alta** | `conexao.php:26-30`, `58-62` (executado ~23×/requisição via includes — no máximo 1× por request por `require_once`, mas ainda no caminho de toda requisição) | Latência, corrida em concorrência, mudança implícita de dados em produção |
| **DT-005** | **Upload inseguro**: nome do arquivo deriva do cliente, validação por extensão string (case-sensitive), sem MIME/`finfo`, sem checar `move_uploaded_file` | **Alta** | `banner/salvar.php:18-19,25-36` (+5 cópias); `scripts/salvar-config.php:26-32` (`$nome_img` fixo mas `$ext` calculado de `$nome_img` — **validação é no-ops**: extensão sempre `png`!) | Upload de conteúdo executável/PHP no diretório web (`sistema/img/` é servido pelo nginx em `location ~ \.php$`) → RCE potencial |
| **DT-006** | **XSS armazenado/refletido**: HTML de config/sobre/serviços ecoado sem `htmlspecialchars` | **Alta** | `index.php:185-186,218,220,234,286-287,343-345,406-408,444-446,594`; injeção direta em `onclick` nos `listar.php` (ex.: `banner/listar.php:39-41`, `servicos/listar.php:46`) — quebra de atributo/JS com título contendo `'), ...` | Execução de JS no navegador de visitantes e admins (roubo de sessão no painel) |
| **DT-007** | **Duplicação sistemática** (upload 6×, CRUD 4×, guards 6×, AJAX 5×) — ver seção 5.3 | **Alta** | tabela 5.3 | Correção de bug precisa de até 6 edits; divergência já materializada (RN-004) |
| **DT-008** | **`conexao.php` como god file / service locator**: conexão + seed + ~25 globais | **Alta** | `conexao.php:12-70`; consumo direto em `index.php:8,28`, `painel/index.php:17-117` | Qualquer evolução (testes, multi-tenant, cache) exige tocar em tudo |
| **DT-009** | **`@` silenciando erros** em operações críticas | **Média** | `@session_start()` (6× nos painéis), `@count` (≈20×), `@$_FILES` (`salvar.php:18,23`), `@mail()` (`enviar.php:11`, `recuperar.php:21`) | Falhas viram "silêncio" (ex.: e-mail de contato nunca enviado, sem log) |
| **DT-010** | `utf8_decode()` deprecated (PHP 8.2+); `mail()` sem configuração/validação; sem `filter_var` em POST | **Média** | `enviar.php:7,11`; `recuperar.php:21` | Quebra em upgrade de PHP; spam/header injection no `From:` (`enviar.php:9` usa e-mail do visitante sem sanitizar) |
| **DT-011** | **Artefatos de deploy divergentes** do stack real (nginx) | **Média** | `.htaccess` (Apache rewrite), `Procfile:1` (`vendor/bin/heroku-php-apache2` inexistente), `Dockerfile:14` (copia Composer, sem `vendor/`) | Falsa expectativa de portabilidade; confusão operacional |
| **DT-012** | **Lixo versionado**: `default.php` (HTML Hostinger, 0 PHP) + `default.php.old.php` no root público | **Média** | `default.php`, `default.php.old.php` | Página errada pode ser servida; superfície pública desnecessária |
| **DT-013** | **Stack EOL**: MySQL 5.7, PHP 8.0 EOL, imagem `php:8.0.0rc1` (release candidate) | **Média** | `Dockerfile:1`, `docker-compose.yml:16` | Sem patches de segurança |
| **DT-014** | **Charset `utf8` (3-byte)** no DSN e no schema — corta emoji/4-bytes | **Baixa** | `conexao.php:12`, `portfolio.sql:35,76` etc. | Conteúdo com emoji falha silenciosamente |
| **DT-015** | **Semântica divergente de colunas** (instagram=Github, twitter=Wakatime) | **Baixa** | `painel/index.php:59-66`, `index.php:550-564` (RN-014) | Migração de dados enganosa |
| **DT-016** | Comunicação servidor→cliente por string mágica (`"Salvo com Sucesso"`, `"Excluído com Sucesso"`) e redirecionamento por `echo '<script>'` | **Baixa** | `banner/salvar.php:51`, `excluir.php:8`, `autenticar.php:9,12`, `painel/index.php:203`, `ajax.js:45,83` | Frágil a i18n/encoding; sem contrato de API |
| **DT-017** | Endpoints `scripts/salvar-{equipe,servicos,trabalhos}.php` atualizam `config` mas ficam em pasta `scripts/` — organização por técnica, não por domínio | **Baixa** | `scripts/salvar-equipe.php:6` etc. | Dificulta localizar a API do domínio |

---

## 7. Sugestões de Refatoração Incremental (NUNCA big bang)

Ordem sugerida — cada passo é mergeável e testável manualmente em produção:

1. **P1 — Blindar endpoints (1-2 h, risco baixo):** criar `sistema/painel/auth-guard.php` com `session_start()` + checagem de `$_SESSION['nome']` + `http_response_code(403)`; `require` nos 17 arquivos de `painel/*/` e `painel/scripts/`. Elimina DT-002 sem tocar em regra de negócio.
2. **P2 — Prepared statements nos pontos de escrita (2-4 h, risco baixo):** substituir interpolação por `PDO::prepare/execute` em `recuperar.php:5`, os 4 `excluir.php:6` e `*/salvar.php` (INSERT/UPDATE). Manter `$tabela` como constante whitelist por módulo. Elimina a maior parte de DT-001.
3. **P3 — Helper único de upload (meio dia, risco médio):** extrair `sistema/lib/upload_image.php` com `upload_image(string $destinoDir, string $extensoesPermitidas): string|false` validando com `finfo`/`is_uploaded_file` e gerando nome com `bin2hex(random_bytes(8))` + extensão normalizada (minúscula). Substituir os 6 blocos. Corrige DT-005 + parte de DT-007.
4. **P4 — Escape de saída (meio dia, risco médio):** criar helper `e(?string $v): string` (`htmlspecialchars ENT_QUOTES, 'UTF-8'`) e aplicar nos echos de `index.php` e nos heredocs dos `listar.php`. Reduz DT-006; depois simplificar a RN-011 (eliminar o truque `**`).
5. **P5 — Mover seed para inicialização do banco (1 h, risco baixo):** mover o INSERT condicional de `conexao.php:29-30,61-62` para um script `scripts-data/seed.sql` (já roda via `docker-entrypoint-initdb.d`) e deixar `conexao.php` só com conexão + leitura. Corrige DT-004.
6. **P6 — Camada mínima de dados (1-2 dias, risco médio):** criar `sistema/lib/db.php` com `db(): PDO` (singleton) e `sistema/lib/config_repository.php` / `conteudo_repository.php` com funções `getBanner()`, `getServicos()`, `updateConfig(array)`. `index.php` e endpoints passam a chamá-las — primeira inversão real sem reescrever templates. Ataca DT-008 e prepara solo para hexagonal.
7. **P7 — Higiene de repo/infra (baixo esforço):** remover `default.php.old.php` e o `Procfile`/`.htaccess` (ou registrar a decisão de manter Apache — PEND-005), trocar `php:8.0.0rc1` por `php:8.2-fpm` e `mysql:5.7` por `mysql:8` (PEND-007), restringir a porta 3350 a `127.0.0.1`.
8. **P8 — Hash de senha + recuperação por token (1 dia):** `password_hash/password_verify`, coluna nova `senha_hash`, fluxo de recuperação com token de uso único expirado (remove envio de senha em claro, RN-008/DT-003).

> **Não sugerido:** reescrever o site em framework ou reescrever o painel de uma vez — o sistema é pequeno e estável; o caminho de menor risco é estrangular a camada de dados (P6) e endurecer a borda HTTP (P1/P2), preservando os templates e o modelo de banco.

---

*Fim do relatório — legacy-code-analyzer.*
