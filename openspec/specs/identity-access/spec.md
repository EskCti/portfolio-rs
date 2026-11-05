# Identity Access

## Purpose

Credencial única do administrador no alvo: autenticação, sessão httpOnly, logout, recuperação e troca de senha, e importação da credencial legada com upgrade transparente de hash.

## Requirements

### Requirement: Autenticação do administrador
O sistema SHALL autenticar o administrador ativo por e-mail e senha e SHALL iniciar uma sessão apenas quando as credenciais forem válidas.

#### Scenario: Login válido
- **WHEN** o administrador submete e-mail e senha corretos
- **THEN** a sessão é criada, o cookie `rs_session` é definido e o acesso ao painel é liberado

#### Scenario: Credenciais inválidas
- **WHEN** o e-mail não existe, a senha está errada ou o usuário está inativo
- **THEN** a resposta é o erro genérico "Dados Incorretos", sem revelar o campo e sem criar sessão

#### Scenario: Credencial default recusada
- **WHEN** a senha `'123'` é usada
- **THEN** o login é recusado

### Requirement: Sessão httpOnly e guard único no alvo
O sistema SHALL manter a sessão em cookie httpOnly/secure com expiração e SHALL validar toda rota `/sistema/painel/*` por um único guard.

#### Scenario: Acesso sem sessão
- **WHEN** uma rota do painel é acessada sem cookie válido
- **THEN** o usuário é redirecionado para `/sistema/`

#### Scenario: Sessão expirada
- **WHEN** o cookie apresenta um token expirado ou revogado
- **THEN** o acesso é recusado e o usuário volta ao login

#### Scenario: Sessão válida
- **WHEN** o cookie apresenta um token válido e não expirado
- **THEN** a rota do painel é servida

#### Scenario: Logout
- **WHEN** o administrador aciona Sair
- **THEN** a sessão é invalidada no servidor, o cookie é limpo e há redirecionamento para `/sistema/`

### Requirement: Recuperação de senha por token
O sistema SHALL recuperar a senha por token aleatório de uso único com expiração, enviado por link; a resposta MUST NOT revelar se o e-mail existe e a senha MUST NOT ser enviada.

#### Scenario: E-mail inexistente
- **WHEN** a recuperação é solicitada para um e-mail não cadastrado
- **THEN** a resposta é a mensagem genérica "Se o e-mail existir, você receberá instruções"

#### Scenario: E-mail cadastrado
- **WHEN** a recuperação é solicitada para o administrador
- **THEN** um token de 32 bytes com expiração de 30 minutos é gerado, persistido e enviado por link, sem a senha atual

#### Scenario: Confirmação válida
- **WHEN** o token válido é usado com nova senha que atende à política mínima
- **THEN** a senha é re-hasheada, o token é consumido e o evento de auditoria `PasswordResetCompleted` é registrado

#### Scenario: Token reutilizado ou expirado
- **WHEN** um token já consumido ou expirado é apresentado
- **THEN** a troca é recusada com "link inválido ou expirado" e um novo token deve ser solicitado

#### Scenario: Token nunca aparece em claro no armazenamento
- **WHEN** o armazenamento de tokens é inspecionado
- **THEN** apenas o hash do token é persistido, nunca o valor enviado por e-mail

### Requirement: Troca de senha autenticada
O administrador autenticado SHALL poder trocar a própria senha informando a senha atual e uma nova senha válida.

#### Scenario: Troca válida
- **WHEN** a senha atual confere e a nova senha atende à política mínima
- **THEN** a senha é re-hasheada, persistida e o evento de auditoria `PasswordChanged` é registrado

#### Scenario: Senha atual incorreta
- **WHEN** a senha atual não confere
- **THEN** a troca é recusada sem alterar a credencial

#### Scenario: Nova senha inválida
- **WHEN** a nova senha tem menos de 8 caracteres ou a confirmação não confere
- **THEN** a troca é recusada com erro de validação

### Requirement: Import da credencial legada
O import fase 1 SHALL criar o administrador a partir de `config.email` e `config.senha` do legado, normalizar o e-mail para lowercase e MUST NOT persistir senha em texto puro.

#### Scenario: Import de credencial com hash bcrypt
- **WHEN** o import lê a credencial legada
- **THEN** cria o administrador com o e-mail lowercase e o hash bcrypt preservado como credencial legada

#### Scenario: Upgrade transparente no primeiro login
- **WHEN** o administrador faz login com a senha legada correta
- **THEN** o hash bcrypt é verificado e a credencial é re-hasheada com Argon2id, mantendo o login válido

#### Scenario: E-mail inválido
- **WHEN** o e-mail legado não passa na validação
- **THEN** nenhuma linha é gravada e a exceção é reportada no relatório do import

#### Scenario: Texto puro nunca persiste
- **WHEN** o Postgres é inspecionado após o import
- **THEN** não existe senha em texto puro em nenhuma tabela

### Requirement: Administrador único ativo
O sistema SHALL manter no máximo um administrador ativo; o modelo aceita N usuários, mas apenas um pode estar ativo.

#### Scenario: Segundo ativo é rejeitado
- **WHEN** uma operação tenta ativar um segundo administrador
- **THEN** a operação é recusada pela constraint de unicidade

#### Scenario: Modelo suporta evolução
- **WHEN** novos usuários inativos são criados
- **THEN** eles podem existir sem violar a unicidade do ativo
