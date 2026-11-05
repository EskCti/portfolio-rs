## MODIFIED Requirements

### Requirement: Duas superfícies no mesmo app SSR
O app Leptos SHALL servir SSR as rotas públicas (placeholder da one-page, a partir de EP-006) e o painel admin sob `/sistema`, apontando para a API via `API_BASE_URL`; as rotas do painel SHALL exigir sessão válida.

#### Scenario: home pública responde
- **WHEN** `GET /` é chamado
- **THEN** a página placeholder do portfólio é renderizada (SSR)

#### Scenario: admin sem sessão
- **WHEN** o usuário acessa `/sistema/painel/*` sem sessão válida
- **THEN** é redirecionado para `/sistema/`

#### Scenario: admin com sessão
- **WHEN** o usuário acessa `/sistema/painel/*` com sessão válida
- **THEN** a tela do painel é renderizada

### Requirement: AdminShell com navegação do painel
O admin SHALL renderizar o `AdminShell` (tema fuchsia, mode dark) com sidebar contendo Painel, Configurações, Segurança, Banner, Sobre, Serviços, Trabalhos, Equipe e Sair; topbar; e rodapé.

#### Scenario: sidebar lista os recursos
- **WHEN** `/sistema/painel` é renderizado
- **THEN** a sidebar exibe os itens de navegação do painel com links sob `/sistema/...`

#### Scenario: Sair disponível
- **WHEN** o operador aciona Sair na sidebar
- **THEN** o logout é chamado e a navegação volta para `/sistema/`

## REMOVED Requirements

### Requirement: Página de login placeholder
**Reason**: O placeholder é substituído pelo login real do EP-001.
**Migration**: Usar a página de login real em `/sistema/` com autenticação contra a API.

## ADDED Requirements

### Requirement: Login e logout reais no AdminShell
A rota `/sistema` SHALL exibir o card de login (logo, e-mail, senha, botão Login e link Recuperar Senha) e SHALL autenticar contra a API, exibindo erros inline.

#### Scenario: Login com sucesso
- **WHEN** o operador submete credenciais válidas
- **THEN** navega para `/sistema/painel`

#### Scenario: Login inválido
- **WHEN** o operador submete credenciais inválidas
- **THEN** a mensagem "Dados Incorretos" é exibida inline, sem `alert()` JS

#### Scenario: Logout
- **WHEN** o operador aciona Sair
- **THEN** a sessão é encerrada e ele volta para `/sistema/`

### Requirement: Recuperação e troca de senha no painel
O admin SHALL oferecer o modal de recuperação em `/sistema/`, a página `/sistema/recuperar/{token}` e a página `/sistema/painel/security`, com feedback genérico e validação inline.

#### Scenario: Solicitação de recuperação
- **WHEN** o operador submete um e-mail no modal
- **THEN** vê a mensagem genérica "Se o e-mail existir, você receberá instruções"

#### Scenario: Confirmação de reset
- **WHEN** o operador acessa `/sistema/recuperar/{token}` com token válido e define a nova senha
- **THEN** vê o sucesso e é levado ao login; token inválido/expirado mostra erro claro

#### Scenario: Troca de senha autenticada
- **WHEN** o operador acessa `/sistema/painel/security` e informa a senha atual e a nova
- **THEN** a troca é confirmada com feedback inline

#### Scenario: Nova senha inválida
- **WHEN** a nova senha tem menos de 8 caracteres ou a confirmação não confere
- **THEN** o formulário exibe erro de validação sem submeter
