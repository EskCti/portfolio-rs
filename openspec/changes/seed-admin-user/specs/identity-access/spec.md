## ADDED Requirements

### Requirement: Seed explícito do administrador
O sistema SHALL prover o comando explícito `seed-admin` para criar o administrador inicial a partir de `SEED_ADMIN_EMAIL` e `SEED_ADMIN_PASSWORD`, gerando hash Argon2id, e MUST NOT criar administrador automaticamente no boot ou em requisições HTTP.

#### Scenario: Banco sem administrador
- **WHEN** o comando `seed-admin` é executado com e-mail e senha válidos e não existe administrador cadastrado
- **THEN** cria um administrador ativo com e-mail normalizado em lowercase e senha persistida apenas como hash Argon2id

#### Scenario: Sem seed automático
- **WHEN** a API sobe normalmente ou recebe requisições HTTP sem executar o comando explícito
- **THEN** nenhum administrador é criado automaticamente

#### Scenario: Configuração ausente
- **WHEN** `SEED_ADMIN_EMAIL` ou `SEED_ADMIN_PASSWORD` não está definido
- **THEN** o comando falha com erro claro e nenhum administrador é gravado

#### Scenario: E-mail inválido
- **WHEN** o e-mail informado não passa na validação
- **THEN** o comando falha e nenhum administrador é gravado

### Requirement: Seed idempotente e respeita administrador único
O comando `seed-admin` SHALL ser idempotente e SHALL respeitar a invariante de administrador único ativo (INV-IA-3): se o e-mail já existe ou se já existe outro administrador ativo, MUST NOT criar nem alterar registros e SHALL reportar que o seed foi ignorado.

#### Scenario: Execução repetida com o mesmo e-mail
- **WHEN** o comando é executado novamente com um e-mail que já existe
- **THEN** nenhum registro novo é criado, a credencial existente permanece intacta e o comando reporta que o administrador já existe

#### Scenario: Já existe outro administrador ativo
- **WHEN** o comando é executado com um e-mail diferente e já existe um administrador ativo
- **THEN** nenhum segundo administrador ativo é criado e o comando reporta que o seed foi ignorado

#### Scenario: Administrador existente permanece intacto
- **WHEN** o e-mail informado já existe, ativo ou inativo
- **THEN** senha, status e demais campos não são alterados pelo seed

### Requirement: Política de senha no seed
O comando `seed-admin` SHALL recusar senha vazia, com menos de 8 caracteres ou igual à credencial default `'123'`, e MUST NOT persistir nem exibir a senha em texto puro.

#### Scenario: Senha fraca ou default
- **WHEN** a senha é `'123'` ou tem menos de 8 caracteres
- **THEN** o comando falha com erro de validação e nenhum administrador é gravado

#### Scenario: Senha nunca exposta
- **WHEN** o comando cria ou ignora o administrador
- **THEN** a saída, os logs e o banco não contêm a senha em texto puro; o banco contém apenas o hash Argon2id
