# Legacy Security

## Purpose

Endurecimento de segurança do sistema legado PHP durante a migração: fechar a exposição pública dos endpoints AJAX, eliminar SQL injection por interpolação e remover a credencial em texto puro, preservando o comportamento funcional do painel.

## Requirements

### Requirement: Guard central de sessão no legado
O legado SHALL validar sessão em um único guard reutilizado por todas as páginas e endpoints AJAX do painel; requisições sem sessão válida MUST ser recusadas.

#### Scenario: Endpoint AJAX sem sessão é recusado
- **WHEN** qualquer endpoint AJAX de listagem, escrita ou exclusão é chamado sem cookie de sessão
- **THEN** a resposta é `401` (JSON) ou redirecionamento para o login, sem retornar dados nem executar a operação

#### Scenario: Endpoint AJAX com sessão continua funcionando
- **WHEN** o operador autenticado chama o mesmo endpoint
- **THEN** o comportamento é o mesmo de antes do patch

#### Scenario: Página do painel sem sessão redireciona
- **WHEN** uma página do painel é acessada sem sessão
- **THEN** o usuário é redirecionado para o login

#### Scenario: Guard único substitui as cópias
- **WHEN** o código do painel é inspecionado
- **THEN** existe um único guard compartilhado, sem as múltiplas cópias divergentes

### Requirement: Queries parametrizadas no legado
Todas as queries do legado que recebem entrada do usuário SHALL usar parâmetros vinculados, e nomes de tabela MUST vir de uma lista fixa por módulo.

#### Scenario: Payload de injeção não altera a query
- **WHEN** um formulário recebe payloads como `' OR '1'='1` ou `'; --` em campos usados em query
- **THEN** o comportamento é o de um valor literal inválido, sem alterar a consulta nem expor dados

#### Scenario: CRUD continua operando
- **WHEN** o operador executa criação, leitura, atualização e exclusão nos módulos do painel
- **THEN** todas as operações funcionam como antes do patch

### Requirement: Armazenamento e verificação de senha com hash
O legado SHALL armazenar a credencial do administrador apenas como hash e SHALL verificar a senha de login por comparação de hash.

#### Scenario: Login verifica hash
- **WHEN** o operador informa a senha correta
- **THEN** o login é aceito por verificação de hash; com senha incorreta, é recusado com mensagem genérica

#### Scenario: Texto puro não é persistido nem versionado
- **WHEN** o schema, o seed e o dump versionado são inspecionados
- **THEN** não há senha em texto puro, e a credencial default `'123'` não existe mais

#### Scenario: Credencial default é rotacionada
- **WHEN** o operador usa a credencial `'123'` após a rotação
- **THEN** o login é recusado

### Requirement: Recuperação de senha por token
O legado SHALL recuperar senha por token aleatório de uso único com expiração, enviado por e-mail; a senha em texto puro MUST NOT ser enviada por e-mail nem exibida.

#### Scenario: Solicitação gera token
- **WHEN** o operador solicita recuperação para um e-mail cadastrado
- **THEN** um token de uso único com expiração é gerado e enviado por link, sem revelar a senha atual

#### Scenario: Token expirado é recusado
- **WHEN** um token expirado é usado
- **THEN** a troca de senha é recusada e um novo token deve ser solicitado

#### Scenario: Token não é reutilizável
- **WHEN** um token já utilizado é reapresentado
- **THEN** a troca de senha é recusada

#### Scenario: Senha em claro não aparece na interface
- **WHEN** a tela de configurações do painel é aberta
- **THEN** a senha não é exibida em nenhum campo

### Requirement: Preservação dos fluxos do painel após os patches
Após aplicar os patches, os fluxos operacionais do painel SHALL continuar funcionando.

#### Scenario: Smoke manual aprovado
- **WHEN** o roteiro de verificação é executado (login, CRUD de banner, exclusão, formulário de contato, recuperação de senha)
- **THEN** todos os fluxos passam e as evidências ficam registradas

### Requirement: Rollback dos patches
Cada patch do legado SHALL ser reversível por `git revert` sem perda de dados, e o procedimento MUST ser documentado com data de aplicação.

#### Scenario: Reversão documentada
- **WHEN** um patch precisa ser revertido
- **THEN** o commit correspondente é revertido e o painel volta ao comportamento anterior, conforme checklist registrado

### Requirement: Ponte de sessão com o alvo
O guard PHP patchado SHALL aceitar uma sessão válida do alvo, validando o cookie `rs_session` em `GET /api/auth/session/verify` com segredo compartilhado, durante a coexistência do `FF_AUTH`.

#### Scenario: Sessão do alvo aceita no painel PHP
- **WHEN** o operador autenticado no alvo acessa uma página PHP restante do painel
- **THEN** o guard valida o cookie `rs_session` no alvo e libera a página

#### Scenario: Sessão do alvo inválida ou expirada
- **WHEN** o cookie `rs_session` está ausente, expirado ou revogado
- **THEN** o guard redireciona para o login, sem liberar a página

#### Scenario: Alvo indisponível
- **WHEN** o endpoint de verificação está indisponível
- **THEN** o guard não libera acesso apenas com base no cookie do alvo; uma sessão PHP válida existente continua aceita para preservar o rollback

#### Scenario: Segredo não é exposto
- **WHEN** o HTML e o JavaScript servidos são inspecionados
- **THEN** o segredo compartilhado não aparece no navegador; a chamada é feita server-side pelo PHP
