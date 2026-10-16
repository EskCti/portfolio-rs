# Delta Spec — web-admin-shell

## Purpose

Shell do frontend Leptos SSR servindo a one-page pública e o painel admin sob `/sistema`, com AdminShell e login placeholder até EP-001.

## ADDED Requirements

### Requirement: Duas superfícies no mesmo app SSR
O app Leptos SHALL servir SSR as rotas públicas (placeholder da one-page, a partir de EP-006) e o painel admin sob `/sistema`, apontando para a API via `API_BASE_URL`.

#### Scenario: home pública responde
- **WHEN** `GET /` é chamado
- **THEN** a página placeholder do portfólio é renderizada (SSR)

#### Scenario: admin sem sessão
- **WHEN** o usuário acessa `/sistema` sem sessão válida
- **THEN** a página de login do admin é exibida (guard completa em EP-001)

### Requirement: AdminShell com navegação do painel
O admin SHALL renderizar o `AdminShell` (tema fuchsia, mode dark) com sidebar contendo Painel, Configurações, Banner, Sobre, Serviços, Trabalhos, Equipe e Sair; topbar; e rodapé.

#### Scenario: sidebar lista os recursos
- **WHEN** `/sistema` é renderizado
- **THEN** a sidebar exibe os itens de navegação do painel com links sob `/sistema/...`

### Requirement: Página de login placeholder
A rota `/sistema` SHALL exibir card de login (e-mail, senha, botão) que, sem backend de identidade (EP-001), informa que a autenticação está indisponível.

#### Scenario: submit sem backend
- **WHEN** o formulário de login é submetido antes de EP-001
- **THEN** uma mensagem inline indica que a autenticação será conectada no EP-001 (sem `alert()` JS)
