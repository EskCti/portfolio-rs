# Inventário de entrega — Sistema Portfólio EskCti

**Fonte**: discovery 2026-10-11 (código + curl)
**Legado**: `/home/eskokado/Projetos/EskCti/portfolio` em `http://localhost/` e `http://localhost/sistema/`

---

## Resumo

| Superfície | Presente no legado? | Observação |
|---|---|---|
| Site web público | **Sim** | one-page `index.php` + endpoint `enviar.php` (contato) |
| Painel web admin | **Sim** | PHP `sistema/` (login + painel em `sistema/painel/`) |
| App mobile / PDV campo | **Não** | nenhum artefato, rota ou menção no repo |
| API/integrações only | **Não** | os endpoints AJAX do painel são internos (retornam fragmentos HTML para `js/ajax.js`), **não** são APIs REST; não há contrato JSON, versionamento nem consumo externo |
| Jobs/crons/filas | **Não** | nenhum |
| Multi-tenant/roles | **Não** | usuário admin único (credencial na `config`) |

---

## Telas web por área de negócio

| Área (≈ BC futuro) | Telas / rotas principais | CRUD? | Relatórios? |
|---|---|---|---|
| **Site Público (Content Rendering)** | `/` (home one-page: banner, sobre, serviços, trabalhos, equipe, contato, widgets, rodapé) | Não (somente leitura) | Não |
| **Contact** | form em `/#contact` → POST `/enviar.php` | Não | Não |
| **Identity & Access** | `/sistema/` (login), modal recuperar senha, `/sistema/autenticar.php`, `/sistema/recuperar.php`, `/sistema/painel/logout.php` | Não (usuário único) | Não |
| **Site Settings** | `/sistema/painel/index.php` (config: identidade, contatos, redes, cor, textos, logo/ícone, senha) | Update singleton | Não |
| **Content Publishing — Banner** | `/sistema/painel/banner.php` + AJAX `banner/{listar,salvar,excluir}.php` | **Sim** | Não (DataTables com busca/paginação) |
| **Content Publishing — Sobre** | `/sistema/painel/sobre.php` + AJAX `scripts/salvar-sobre.php` | Update singleton | Não |
| **Content Publishing — Equipe** | `/sistema/painel/equipe.php` + AJAX `equipe/{listar,salvar,excluir}.php` + `scripts/salvar-equipe.php` (títulos) | **Sim** | Não |
| **Catalog — Serviços** | `/sistema/painel/servicos.php` + AJAX `servicos/{listar,salvar,excluir}.php` + `scripts/salvar-servicos.php` (títulos) | **Sim** | Não |
| **Catalog — Trabalhos** | `/sistema/painel/trabalhos.php` + AJAX `trabalhos/{listar,salvar,excluir}.php` + `scripts/salvar-trabalhos.php` (títulos) | **Sim** | Não |

> Contagem de superfícies PHP expostas pelo nginx: 1 site + ~20 endpoints PHP executáveis diretos (sem front controller — CLN-004).

## Formulários (detalhamento)

| Formulário | Campos | Upload? | Endpoint |
|---|---|---|---|
| Contato público | nome*, email*, telefone, mensagem* | Não | `enviar.php` |
| Login | email*, senha* | Não | `autenticar.php` |
| Recuperar senha | email* | Não | `recuperar.php` (AJAX) |
| Configurações | nome, email, senha, telefone, endereco, logo, icone, 5 redes, cor, titulo/subtitulo_contato, texto_rodape | **Sim** (logo, icone — PNG) | `scripts/salvar-config.php` |
| Sobre | titulo, subtitulo, descricao (nicEdit), exibir, video, foto | **Sim** | `scripts/salvar-sobre.php` |
| Banner | titulo, subtitulo, foto | **Sim** | `banner/salvar.php` |
| Serviços (CRUD) | titulo, descricao (nicEdit), exibir, video, foto | **Sim** | `servicos/salvar.php` |
| Trabalhos (CRUD) | titulo, descricao (nicEdit), exibir, video, foto, link, git | **Sim** | `trabalhos/salvar.php` |
| Equipe (CRUD) | nome, cargo, foto | **Sim** | `equipe/salvar.php` |
| Títulos de seção ×3 | titulo, subtitulo | Não | `scripts/salvar-{servicos,trabalhos,equipe}.php` |

## Uploads

- **6 blocos duplicados** de upload (DT-007): banner, equipe, serviços, trabalhos, sobre, config (logo/ícone).
- Destinos: `sistema/img/{banners,equipe,servicos,trabalhos}/`, `img/logo.png`, `img/icone.png`.
- Validação por extensão string case-sensitive (RN-004, divergente); logo/ícone: validação no-ops (DT-005).
- Nome do arquivo derivado do cliente + timestamp (RN-006).

## Autenticação

- Login por formulário (`email`+`senha` contra colunas da `config`), sessão PHP nativa, guard copiado 6× só nas páginas HTML do painel.
- **Endpoints AJAX de mutação/listagem: SEM autenticação** (DEF-001) — confirmado por curl.
- Recuperação de senha envia a senha em texto claro por e-mail.
- Sem CSRF, sem rate limit, sem MFA, sem hash.

## E-mail de contato (`enviar.php`)

- POST com nome/telefone/mensagem; `From:` = e-mail do visitante (header injection possível, DT-010); destino = e-mail do site; envio via `@mail()` (falha silenciosa); resposta = `alert("Enviado com Sucesso!")`.

## Ausências relevantes para o alvo

- **Sem API JSON/REST** — não há superfície de integração a preservar; o novo app Axum pode introduzir API versionada se desejar, sem restrição de compatibilidade.
- **Sem mobile** — nenhuma paridade MVP mobile exigida.
- **Sem offline/PWA**.

---

## Próximo passo

→ `req-ddd-modeling` deve espelhar colunas **API | Web | Mobile** por BC (Mobile: Não para todos; API: a definir).
→ `req-agile-planning` cria `planning/<projeto>/delivery-profile.md` antes do `backlog.md` — decisão pendente: Leptos vs Vue (PEND-011).
