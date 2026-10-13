# Avaliação de Arquitetura — Sistema Portfólio EskCti

> **Skill:** `architecture-assessment` | **Baseline:** Clean Architecture (4 camadas + regra da dependência), Arquitetura Hexagonal (Ports & Adapters), DDD tático
> **Alvo:** monólito PHP procedural (~3.100 LOC PHP, 32 arquivos), MySQL 5.7, nginx + PHP-FPM via docker compose
> **Restrição respeitada:** sem sugestão de reescrita total; recomendações incrementais. Todas as evidências foram verificadas por leitura direta (`arquivo:linha`).
> **Documento complementar:** `legacy-code-analysis.md` (RF/RN/RNF/dívidas) — os IDs DT-XXX referenciados abaixo estão lá.

---

## 1. Camadas: Real vs Alvo

| Camada (alvo Clean/Hexagonal) | Onde está hoje (real) | Evidência | Situação |
|---|---|---|---|
| **Entities / Domain** | **Inexistente.** Não há classes; o "modelo" são tabelas e as regras estão embutidas nos templates e scripts | `index.php:226` (`$exibir == 'Imagem'`), `conexao.php:54` (regra do WhatsApp) | ❌ Ausente |
| **Use Cases / Application Services** | **Inexistentes.** Cada request = 1 script ad-hoc que faz tudo | `banner/salvar.php` (SELECT + upload + INSERT/UPDATE + resposta) | ❌ Ausente |
| **Interface Adapters (controllers/repositories/presenters)** | Controllers = páginas `painel/*.php` + endpoints `*/salvar.php`; Repositories = `$pdo->query` inline em 21+ arquivos; Presenters = HTML no próprio PHP | `index.php:119-395`, `servicos/salvar.php:10-49` | ⚠️ Colapsado |
| **Frameworks & Drivers (infra)** | PDO, `mail()`, `move_uploaded_file`, Bootstrap/jQuery/DataTables — todos chamados **diretamente do "topo"** (templates e endpoints) | `conexao.php:12`, `enviar.php:11`, `banner/salvar.php:36` | ❌ Sem inversão |
| **Cross-cutting (auth/config)** | Guard de sessão copiado 6×; config global carregada por side-effect | `painel/index.php:2-7` (+5 cópias), `conexao.php:26-55` | ⚠️ Duplicado |
| **Presentation (público)** | `index.php` mistura layout + 7 queries + regras de render | `index.php` inteiro (663 linhas) | ⚠️ God page |

**Diagrama de dependências atual (viola a regra da dependência):**

```
  [index.php (HTML+PHP)]──►[PDO/MySQL]
         │                   ▲
         ▼                   │
  [enviar.php]──►[mail()]    │
                             │
  [painel/*.php (HTML)]──►[globals de conexao.php]──┘
         │
         ▼ (AJAX via global JS `pag`)
  [*/salvar.php | excluir.php | listar.php]──►[PDO/MySQL] + [filesystem upload] + [mail()]
```

Tudo aponta **para fora** (infraestrutura), não há núcleo protegido — ou seja, não existe camada de domínio para a qual as dependências pudessem ser invertidas hoje.

**Alvo incremental (Strangler Fig, sem reescrita):**

```
  [templates index.php / painel/*.php] (finais, só HTML + chamadas)
         │
         ▼
  [lib/ repositories + use cases]  ←── único ponto que conhece SQL
         │
         ▼
  [PDO] [Filesystem] [Mail]  (adapters, injetados ou via factories)
```

---

## 2. Violações por Categoria

### 2.1 Clean Architecture

| ID | Violação | Severidade | Evidência (arquivo:linha) |
|---|---|---|---|
| **CLN-001** | **Regra da dependência violada: templates dependem do banco diretamente.** A camada de apresentação executa SQL | **Alta** | `index.php:2` requer `conexao.php`; 7 queries no template: `index.php:119,130,139,159,242,331,395`; `painel/cabecalho.php:2` também requer infraestrutura |
| **CLN-002** | **Lógica de negócio em apresentação.** Condições de exibição (RN-002, RN-003) decididas dentro do HTML | **Alta** | `index.php:122,133,142,162,245,334,398` (`if($total_reg > 0)`), `index.php:226-230,292-296` (`if($exibir == 'Imagem')`) |
| **CLN-003** | **Script de aplicação = controller+service+repository+view num arquivo só** (viola SRP na camada de adapters) | **Alta** | `banner/salvar.php`: leitura (`8-14`), regra de negócio/validação (`25-41`), persistência (`43-47`), apresentação (`51`); idem `equipe/salvar.php`, `servicos/salvar.php`, `trabalhos/salvar.php` |
| **CLN-004** | **Endpoint de entrada expõe infraestrutura sem casca**: nenhum front controller; 20+ endpoints PHP acessíveis direto pelo nginx | **Alta** | `nginx/conf.d/default.conf:7-15` executa qualquer `*.php`; endpoints sem auth confirmados (DT-002) |
| **CLN-005** | **Efeito colateral na camada de infraestrutura ("config como código")**: `conexao.php` não é apenas driver — faz seed, carrega dados e publica estado global | **Alta** | `conexao.php:26-30,58-62` (INSERTs condicionais), `conexao.php:32-55` (globais) — DT-004/DT-008 |
| **CLN-006** | **Ausência total de testes unitários/integração** (impossível testar sem bootar MySQL + nginx) | **Média** | `composer.json` sem require-dev; nenhum diretório `tests/` no repo |
| **CLN-007** | **Redirecionamento/resposta via JavaScript em string** — controlador não usa semântica HTTP | **Baixa** | `autenticar.php:9,12`, `painel/index.php:5`, `logout.php:4` |

### 2.2 Arquitetura Hexagonal (Ports & Adapters)

| ID | Violação | Severidade | Evidência |
|---|---|---|---|
| **HEX-001** | **Zero ports (interfaces).** Nenhum `interface` no código; nenhum ponto de inversão | **Alta** | grep: 0 ocorrências de `interface`/`implements` em `*.php` do sistema |
| **HEX-002** | **Driving adapter (HTTP POST) acoplado straight-through ao driven adapter (MySQL)** — o caso de uso "criar banner" é literalmente o script HTTP | **Alta** | `banner/salvar.php:4` (`$_POST`) → `:44` (`$pdo->query("INSERT...")`) — mesma função, sem fronteira |
| **HEX-003** | **Adapters de infra no núcleo**: filesystem (`move_uploaded_file`) e transporte (`mail()`) chamados sem abstração | **Alta** | `banner/salvar.php:36`, `scripts/salvar-config.php:28,45`, `enviar.php:11`, `recuperar.php:21` |
| **HEX-004** | **Service Locator global**: `$pdo` + ~25 variáveis globais como contrato entre camadas | **Média** | `conexao.php:20-55`; consumo em `index.php:8,28`, `painel/index.php:17-117`, `enviar.php:4-5` |
| **HEX-005** | **Cliente HTTP do painel acoplado por convenção de string** (`pag + "/salvar.php"`) em vez de rotas | **Média** | `banner.php:99` (`var pag = "<?=$pag?>"`), `js/ajax.js:8,38,77` |
| **HEX-006** | **Persistência de "sessão" como estado global mutável** sem módulo de autenticação próprio | **Baixa** | `autenticar.php:8` (`$_SESSION['nome'] = $nome_sistema`), guards copiados |

### 2.3 DDD (tático/estratégico)

| ID | Violação | Severidade | Evidência |
|---|---|---|---|
| **DDD-001** | **Modelo anêmico**: entidades não existem como objetos; registros são arrays `FETCH_ASSOC` sem comportamento | **Alta** | `index.php:160` (`fetchAll(PDO::FETCH_ASSOC)`), `banner/salvar.php:9`, todos os `listar.php:6` |
| **DDD-002** | **Invariantes espalhadas fora do domínio**: "sobre é singleton", "config é singleton", "exibir ∈ {Imagem,Vídeo}" só existem como efeitos colaterais de SQL/UI | **Alta** | `scripts/salvar-sobre.php:46` (UPDATE sem WHERE), `scripts/salvar-config.php:52` (idem), `painel/sobre.php:66-67` (opções do select) |
| **DDD-003** | **God Entity "config"**: 23 colunas misturando identidade do site, credencial de admin, redes, textos e tema — **vários contextos distintos numa tabela** | **Alta** | `portfolio.sql:52-76`; escrita global em `scripts/salvar-config.php:52` |
| **DDD-004** | **Sem limites de contexto claros** — "conteúdo do site", "identidade/admin" e "catálogo (serviços/trabalhos)" dividem o mesmo esquema sem separação | **Média** | dump: `config` (identidade+admin+textos) vs `servicos`/`trabalhos` (catálogo) vs `sobre`/`banner`/`equipe` (conteúdo); todos acoplados via `$titulo_*_sistema` em `conexao.php:44-52` |
| **DDD-005** | **Domain event/rule duplicada e divergente**: RN-004 (extensões) já divergiu entre módulos — sem fonte única de verdade | **Média** | `banner/salvar.php:27` (aceita `webp`) vs `servicos/salvar.php:29` (não aceita) |
| **DDD-006** | **Sem ubíquito language consistente**: coluna `instagram` = Github, `twitter` = Wakatime (repurpose) | **Baixa** | `painel/index.php:59-66`, `index.php:550-564` (RN-014/DT-015) |

---

## 3. Métricas de Acoplamento e Coesão por Módulo

> Métricas por inspeção estática determinística (contagens de grep + leitura). "Responsabilidades" = temas distintos executados pelo mesmo arquivo (critério SRP simplificado).

### 3.1 Tabela-resumo

| Módulo (arquivos) | LOC (aprox.) | Fan-in | Fan-out | Nº resp. | Coesão (LCOM-ish) | Risco |
|---|---|---|---|---|---|---|
| `sistema/conexao.php` | 73 | **≈23** (todos os PHP) | 1 (PDO) | **5**: criar conexão, defaults hardcoded, seed config, seed sobre, carregar globais | Muito baixa | Crítico (ponto único) |
| `index.php` (público) | 663 | 1 (nginx/entry) | 2 (conexao, enviar.php) | **8**: layout, banner, sobre, serviços, trabalhos, equipe, contato/widgets, CSS dinâmico | Baixa | Alto (god page) |
| `painel/cabecalho.php` | 80 | 6 (páginas painel) | 1 (conexao) | 2: layout/nav + assets | Média | Baixo |
| `painel/index.php` (config) | 224 | 1 | 2 (conexao, cabecalho) | 3: guard sessão, form, AJAX | Média | Médio |
| `painel/{banner,equipe,servicos,trabalhos}.php` | 102-260 c/u | 1 (browser via nav) | 2 (conexao+cabecalho) + 3 endpoints via AJAX | 3 c/u: guard, form, modais | Média | Médio (4× duplicado) |
| `painel/{módulo}/salvar.php` ×4 | 53-57 c/u | 1 (ajax.js) | 2 (conexao, filesystem) | **4**: parse POST, SELECT imagem anterior, upload, INSERT/UPDATE | Muito baixa | Alto |
| `painel/{módulo}/excluir.php` ×4 | 10 c/u | 1 (ajax.js) | 1 (conexao) | 1 (DELETE) — coeso, mas **sem auth** | Alta | Alto (segurança) |
| `painel/{módulo}/listar.php` ×4 | 112-142 c/u | 1 (ajax.js) | 1 (conexao) | **5**: SELECT, montar HTML, DataTables init, JS editar, JS excluir/limpar | Baixa | Médio |
| `painel/scripts/salvar-config.php` | 56 | 1 | 2 (conexao, filesystem) | **3**: uploads logo/ícone, UPDATE global, validação | Baixa | Alto (DT-002/005) |
| `painel/scripts/salvar-sobre.php` | 50 | 1 | 2 | 3: SELECT, upload, UPDATE global | Baixa | Alto |
| `painel/scripts/salvar-{servicos,trabalhos,equipe}.php` | 10 c/u | 1 | 1 | 1 (UPDATE 2 colunas de config) | Alta | Médio |
| `sistema/autenticar.php` | 15 | 1 (form login) | 2 (conexao, session) | 2: comparar credencial, gerenciar sessão | Alta | Crítico (RN-001) |
| `sistema/recuperar.php` | 25 | 1 (AJAX) | 2 (conexao, mail) | 3: lookup, montar e-mail, responder | Média | Crítico (DT-003) |
| `enviar.php` | 15 | 1 (form index) | 2 (conexao, mail) | 2: montar, enviar | Alta | Alto (XSS/header injection) |

### 3.2 Destaques das métricas

- **`conexao.php` é o maior ponto de acoplamento do sistema**: fan-in ≈ 23 (≈72% dos arquivos PHP). Qualquer mudança nele (ex.: upgrade PDO/charset) propaga para 100% do comportamento.
- **Fan-out dos endpoints de escrita**: 3 responsabilidades em 1 arquivo × 6 arquivos = **18 ocorrências** de lógica de upload/persistência misturada (DT-007).
- **Coesão baixa em `index.php`**: 8 responsabilidades num arquivo de 663 linhas; 7 consultas SQL intercaladas com HTML.
- **Duplicação estrutural 4× nos módulos CRUD** (salvar/listar/excluir/tela): qualquer correção de regra exige 4+ edits e já gerou divergência real (RN-004).
- **Ciclos**: nenhum ciclo de include formal (PHP `require_once` é acíclico), mas há **ciclo lógico navegador↔servidor por contrato de string** (`ajax.js` depende de endpoints que dependem do formato do form renderizado pela mesma tela).

---

## 4. Ranking das Violações por Impacto na Modernização

| # | Violação | Categoria | Impacto | Esforço de mitigação | Por quê primeiro |
|---|---|---|---|---|---|
| 1 | DT-002 (endpoints sem auth) + DT-001 (SQLi) | Segurança/infra | **Crítico** — exposição pública imediata | Baixo (guard + prepared statements) | Qualquer modernização parte de um sistema que **não pode ser exposto**; correção contida em ~17 arquivos com diff pequeno |
| 2 | DT-003 + RN-001/RN-015 (credencial em texto puro, default `'123'`, dump versionado) | Segurança/Dados | **Crítico** | Baixo-Médio (hash + rotação + fluxo de token) | Compromete também o banco de produção atual |
| 3 | CLN-005/HEX-004/DT-008 (`conexao.php` god file + globais) | Clean/Hexagonal | **Alto** — bloqueia testabilidade e qualquer extração de camadas | Médio (extrair `db()` + repositories) | É o alicerce; sem ele, refatorações locais não escalam |
| 4 | CLN-003/HEX-002 (endpoints straight-through) + DT-007 (duplicação 4-6×) | Clean/Hexagonal | **Alto** — custo de manutenção e divergência já materializada | Médio (helper de upload + CRUD genérico por módulo) | Maior ROI de redução de LOC duplicado |
| 5 | CLN-001/CLN-002 (SQL e regras no template `index.php`) | Clean/DDD | **Alto** — impede cache, testes de render, troca de BD | Médio (repositórios leves; template mantido) | Passo final do strangler; faz o "núcleo" nascer |
| 6 | DDD-003 (God Row `config` com 23 colunas) | DDD | **Médio-Alto** — múltiplos contextos numa tabela | Médio (separar `site_identity`, `site_content`, `admin_credential`) | Pré-requisito para auth saudável (itens 1-2) |
| 7 | DT-005/HEX-003 (upload inseguro, validação no-ops em `salvar-config.php:26-32`) | Segurança/Hexagonal | **Alto** (RCE potencial em `sistema/img/`) | Baixo (helper único com `finfo`) | Junta-se ao item 4 |
| 8 | DDD-001/002 (modelo anêmico, invariantes em SQL) | DDD | **Médio** | Médio (mover invariantes para funções de domínio puras) | Só faz sentido após item 3 |
| 9 | DT-006 (XSS armazenado) | Segurança/Presentation | **Médio-Alto** | Baixo (helper `e()`) | Barato, alto ganho |
| 10 | DT-012/DT-013 (lixo versionado, stack EOL) | Infra | **Médio** | Baixo | Higiene paralela |

---

## 5. Primeiros Movimentos de Baixo Risco (roadmap incremental)

Cada movimento é **independente, reversível e não reescreve domínio** — segue o princípio Strangler Fig preservando comportamento observado:

1. **M1 — Guard de autenticação centralizado (horas):** criar `sistema/painel/auth-guard.php` (`session_start` + checagem + 403) e exigir nos 17 endpoints (`painel/*/` e `painel/scripts/`). Elimina DT-002. Zero mudança de UX.
2. **M2 — Prepared statements nas escritas (horas):** `recuperar.php:5`, os 4 `excluir.php:6`, e INSERT/UPDATE dos `salvar.php`/`scripts/*.php` com whitelist de `$tabela`. Elimina ~80% de DT-001.
3. **M3 — Helper de upload único (meio dia):** `sistema/lib/upload_image.php` com `finfo` MIME + nome aleatório + normalização de extensão; substituir os 6 blocos copiados (DT-005/DT-007). Corrige também a validação no-ops de `salvar-config.php`.
4. **M4 — Escape de saída (meio dia):** helper `e()` e aplicação nos echos de `index.php` e heredocs dos `listar.php` (DT-006); em seguida remover o workaround RN-011 (`**`).
5. **M5 — Seed fora do request (horas):** mover os INSERTs condicionais de `conexao.php:29-30,61-62` para `scripts-data/seed.sql` (já é montado no init do MySQL, `docker-compose.yml:31`).
6. **M6 — Camada de dados mínima (1-2 dias):** `sistema/lib/db.php` (`db(): PDO`) + `config_repository.php` + `conteudo_repository.php`; `index.php` e endpoints consomem funções — primeiro passo real de inversão (HEX-001) sem tocar nos templates.
7. **M7 — Credencial forte (1 dia):** `password_hash`/`password_verify`, migração da coluna `senha`→`senha_hash` (ou nova tabela `admin_user` — ver PEND-006), recuperação por token de uso único expirado.
8. **M8 — Higiene contínua:** remover `default.php.old.php`/`Procfile` (ou registrar decisão), migrar `php:8.0.0rc1`→`8.2-fpm`, `mysql:5.7`→`8.0`, publicar porta 3350 só em `127.0.0.1`, charset `utf8mb4`.

> **Explícito fora de escopo:** reescrever o site em framework (Laravel/Symfony), separar front/back em apps distintos ou introduzir DDD estratégico completo com bounded contexts formais — desproporcional para um portfólio de consultoria com 6 tabelas e um único operador. O alvo recomendado é **monólito modular bem fatiado** (camadas finas + repositórios + auth sólido), não microserviços nem reescrita.

---

*Avaliação baseada exclusivamente em leitura do código; nenhuma alteração foi feita no legado.*
