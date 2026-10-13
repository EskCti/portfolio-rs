# Mapeamento de Telas — Sistema Portfólio EskCti

**Fonte**: curl somente leitura em `http://localhost/` (2026-10-11) + leitura de código
**Método**: requisições GET (e POST de login apenas para obter cookie de sessão, sem mutação de dados) + extração de campos/elementos do HTML servido.

---

## Parte A — Site Público

### A.1 Home (one-page): `/`

**URL**: `http://localhost/` (HTTP 200, ~24 KB)
**Tipo**: landing page institucional única com âncoras

#### Navegação (menu superior por âncoras)

`#intro` | `#about` | `#services` | `#portfolio` | `#team` | `#contact` | link "Área Restrita" → `sistema`

#### Seções

| Âncora | Conteúdo | Campos/elementos | Estados observados |
|---|---|---|---|
| `#intro` | Carrossel de banners (`#introCarousel`) — título (`h2`) + subtítulo por slide | slides vindos da tabela `banner` (3 registros no ar) | Se 0 banners → carrossel não emitido (RN-002); primeiro slide com classe `active` |
| `#about` | "Nossa Consultoria" — título, subtítulo, descrição rica + mídia | modo `exibir`: `<img>` ou `<iframe>` YouTube | Registro singleton; vídeo embutido ativo no dado atual |
| `#services` | Carrossel de serviços (`#carousel-service`) com indicadores | cards com título, descrição, mídia | 4 serviços no ar; seção some se vazia |
| `#portfolio` | Grid `og-grid` de trabalhos | card com imagem; clique abre mídia (`onclick chamarImg`); links externos e `data-git` | 3 trabalhos; 1 com link externo (`http://google.com`) |
| `#team` | Cards de equipe | foto (`img/equipe/`), nome, cargo | 4 integrantes; ordenação asc |
| `#contact` | Formulário de contato | ver A.2 | — |
| `#bottom-widget` | Widgets de contato | endereço (se presente), telefone com link WhatsApp `api.whatsapp.com/send?phone=55...`, e-mail | endereço presente ('dfdfdfdfd') |
| rodapé | Texto do rodapé + redes sociais | `texto_rodape`; `<li>` por rede só se URL não vazia | Instagram real; twitter/linkedin/facebook/youtube com valores fictícios ('aaaa','gff','aaa') renderizando links quebrados |

- **Cor dinâmica**: tema `#00c1c1` aplicada via ~12 blocos CSS inline.

### A.2 Formulário de contato (seção `#contact`)

**Tipo**: formulário → POST `enviar.php`

| Campo | name | Tipo | Validação visível (data-rule) | Obrigatório |
|---|---|---|---|---|
| Seu Nome | `nome` | text | `required`, `minlen:4` | Sim |
| Seu Email | `email` | email | `required`, `email` | Sim |
| Seu Telefone (Opcional) | `telefone` | text | — | Não |
| Messagem *(sic)* | `mensagem` | textarea | `required` | Sim |

**Ações**: botão enviar → POST `enviar.php` → `alert("Enviado com Sucesso!")` (sem redirecionamento; falhas de envio são silenciosas — DEF-003/PEND-012). Mensagens de erro do form via `#errormessage`/`#sendmessage` (client-side).

---

## Parte B — Autenticação (`/sistema/`)

### B.1 Login: `/sistema/`

**URL**: `http://localhost/sistema/` (HTTP 200, ~4 KB)
**Tipo**: formulário de autenticação (card Bootstrap)

#### Elementos

- `img/logo.png` (logo do site, carregada de `SiteSettings`)
- Campo `email` (type=email, required, placeholder "Email")
- Campo `senha` (type=password, required, placeholder "Senha")
- Botão "Login" → POST `autenticar.php`
- Link "Recuperar Senha" → abre modal (ver B.2)

#### Estados

| Estado | Comportamento |
|---|---|
| Credencial correta | `$_SESSION['nome']` definida → redirect para `painel/` |
| Credencial incorreta | `alert("Dados Incorretos")` + redirect `index.php` (`autenticar.php:9,12`) |
| GET direto em `autenticar.php` | Warnings PHP + "Dados Incorretos" (DEF-002) |

### B.2 Modal "Recuperar Senha" (em `/sistema/`)

**Tipo**: modal Bootstrap + AJAX

#### Elementos

- Campo `email` (required, placeholder "Digite seu Email")
- Botão "Recuperar" → AJAX POST `recuperar.php`
- Área `#mensagem-recuperar` (feedback textual)

#### Estados (feedback exatamente como no legado)

| Resposta do servidor | Mensagem exibida |
|---|---|
| `"Recuperado com Sucesso"` | "Sua Senha foi enviada para seu email!" (verde) |
| Qualquer outra | mensagem em vermelho (ex.: "Email não Cadastrado!!") |

> A senha é enviada em texto puro por e-mail (RN-008 — NÃO replicar no alvo).

---

## Parte C — Painel Administrativo (`/sistema/painel/`)

**Guard**: todas as páginas exigem `$_SESSION['nome']`; sem sessão retornam `<script>window.location="../index.php"</script>` (curl confirmado).

### C.0 Layout comum (todas as telas do painel)

- Navbar: brand + links **Configurações** (`index.php`), **Banner**, **Sobre**, **Serviços**, **Trabalhos**, **Equipe**, **Sair** (`logout.php`)
- Assets: Bootstrap 5, Bootstrap Icons, DataTables, jQuery, `js/ajax.js`, `js/mascaras.js`
- Comunicação com backend: AJAX dirigido pela variável global JS `pag` → `{pag}/listar.php`, `{pag}/salvar.php`, `{pag}/excluir.php`
- Feedback de mutações: string mágica ("Salvo com Sucesso" / "Excluído com Sucesso") em `#mensagem` (DT-016)

### C.1 Configurações gerais: `painel/index.php`

**URL**: `http://localhost/sistema/painel/index.php`
**Tipo**: formulário singleton (`form-config`)

| Campo | name | Tipo | Observação |
|---|---|---|---|
| Nome do Site | `nome` | text | |
| Email do Site | `email` | email | usado como destino do contato |
| Senha do Site | `senha` | password | **é a credencial do painel** (aparece preenchida — DT-003) |
| Telefone do Site | `telefone` | text | máscara telefone; base do WhatsApp |
| Endereço se Houver | `endereco` | text | opcional |
| Logo | `logo` | file | só PNG, salva fixo `img/logo.png` (RN-007) |
| Ícone | `icone` | file | só PNG, salva fixo `img/icone.png` |
| Github se Houver | `instagram` | text | **semântica repurposada** (RN-014) |
| Wakatime se Houver | `twitter` | text | **semântica repurposada** (RN-014) |
| Linkedin se Houver | `linkedin` | text | |
| Facebook se Houver | `facebook` | text | |
| Youtube se Houver | `youtube` | text | |
| cor | `cor` | text | placeholder `#00c1c1` |
| Título da área de Contato | `titulo_contato` | text | |
| Texto Subtítulo contato se Houver | `subtitulo_contato` | text | |
| Texto do Rodapé se Houver | `texto_rodape` | text | |

**Ações**: submit → AJAX `scripts/salvar-config.php` (UPDATE global + uploads logo/ícone) → `#mensagem`.

### C.2 Banner: `painel/banner.php`

**Tipo**: listagem DataTables + modal inserir/editar + modal excluir

- **Listagem** (AJAX `banner/listar.php`): colunas Título, Subtítulo, Imagem (thumb), Ações (editar/excluir com `onclick` passando os campos inline)
- **Modal CRUD**: `titulo` (text), `subtitulo` (text), `foto` (file); hidden `id`
- **Modal excluir**: confirmação → `banner/excluir.php`
- **Ações**: Novo / Editar / Excluir — todas via AJAX sem reload

### C.3 Sobre: `painel/sobre.php`

**Tipo**: formulário singleton (sem CRUD/listagem)

| Campo | name | Tipo |
|---|---|---|
| Título Sobre | `titulo` | text |
| Subtítulo se Houver | `subtitulo` | text |
| (editor rich-text) | `descricao` | textarea + nicEdit |
| (select) | `exibir` | select: Imagem / Vídeo (selecionado atual) |
| Url Incorporada do Vídeo | `video` | text |
| Foto | `foto` | file |

**Ações**: submit → AJAX `scripts/salvar-sobre.php` (SELECT + upload + UPDATE sem WHERE).

### C.4 Serviços: `painel/servicos.php`

**Tipo**: 2 formulários na mesma tela

1. **Form de seção** (`form-config`): `titulo` (placeholder "Título Serviços"), `subtitulo` → AJAX `scripts/salvar-servicos.php`
2. **CRUD** (`form-serv` + DataTables `#listar`):
   - Modal CRUD: `titulo`, `descricao` (rich-text), `exibir` (select Imagem/Vídeo), `video` (URL embed), `foto` (file); hidden `id`
   - Modal excluir → `servicos/excluir.php`

### C.5 Trabalhos: `painel/trabalhos.php`

**Tipo**: como C.4 + campos extras

1. **Form de seção**: `titulo` ("Título Trabalhos"), `subtitulo` → `scripts/salvar-trabalhos.php`
2. **CRUD**: `titulo`, `descricao`, `exibir`, `video`, `foto`, **`link`** (placeholder "Link Externo se Houver"), **`git`** (placeholder "Git Externo se Houver"); hidden `id`

### C.6 Equipe: `painel/equipe.php`

**Tipo**: como C.4 (sem rich-text/mídia alternável)

1. **Form de seção**: `titulo` ("Título Equipe"), `subtitulo` → `scripts/salvar-equipe.php`
2. **CRUD**: `nome` (placeholder "Nome Integrante Equipe"), `cargo`, `foto` (file); hidden `id`

### C.7 Logout: `painel/logout.php`

`session_destroy()` → redirect via `<script>` para o login.

---

## Fluxos mapeados (resumo)

| # | Fluxo | Telas |
|---|---|---|
| 1 | Navegação pública | Home âncoras (A.1) |
| 2 | Contato | Form `#contact` → `enviar.php` → alert (A.2) |
| 3 | Login admin | Login → autenticar → painel (B.1 → C.*) |
| 4 | Recuperação de senha | Modal → recuperar.php → feedback (B.2) |
| 5 | CRUDs do painel | listagem → modal salvar/excluir via AJAX (C.2/C.4/C.5/C.6) |
| 6 | Configurações | form singleton → salvar-config (C.1) |
| 7 | Conteúdo Sobre | form singleton → salvar-sobre (C.3) |
| 8 | Títulos de seção | forms de C.4/C.5/C.6 → scripts salvar-* (RF-020) |

## Estados globais observados

- **Sem sessão** nas páginas do painel → redirect JS para login (C.*).
- **Endpoints AJAX sem sessão** → respondem normalmente (listar.php devolve dados; salvar/excluir/executam) — DEF-001, **não é estado legítimo**.
- **Seções vazias** no site público → seção inteira omitida (RN-002).
- **Falha de `mail()`** → silenciada; usuário vê sempre "Enviado com Sucesso!" (DEF-003/PEND-012).
