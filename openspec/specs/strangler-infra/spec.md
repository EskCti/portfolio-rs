# Strangler Infra

## Purpose

Ponto de extensão e ferramentas do Strangler Fig que permitem cortar rotas do legado BC a BC (por feature flag no nginx), sem downtime e com rollback em segundos.

## Requirements

### Requirement: Feature flags de roteamento
O sistema SHALL manter uma tabela declarativa das 6 flags de roteamento (`FF_AUTH`, `FF_SETTINGS`, `FF_CONTACT`, `FF_CATALOG`, `FF_CONTENT`, `FF_HOME`), todas iniciando `off`, e SHALL expor `flagctl list`, `flagctl on <flag>` e `flagctl off <flag>`.

#### Scenario: Estado inicial com todas as flags off
- **WHEN** `flagctl list` é executado após instalar as ferramentas
- **THEN** as 6 flags aparecem com estado `off` e nenhuma `location` de cutover é gerada

#### Scenario: Ativar uma flag
- **WHEN** `flagctl on FF_AUTH` é executado
- **THEN** as `location` exatas do mapeamento de `FF_AUTH` passam a existir no `strangler.conf` e o estado da flag fica `on`

#### Scenario: Reverter uma flag
- **WHEN** `flagctl off FF_AUTH` é executado
- **THEN** as `location` do mapeamento de `FF_AUTH` deixam de existir no `strangler.conf` e o tráfego volta ao legado

### Requirement: Geração e validação segura do strangler.conf
O sistema SHALL gerar `nginx/conf.d/strangler.conf` como arquivo AUTO-GERADO a partir das flags ativas, diferenciando URLs legadas (`location =`, exato) de prefixos novos do alvo (`location ^~`), usando o alvo declarado por rota (frontend `rust-web` ou API `rust-api`), e SHALL validar a configuração antes de recarregar.

#### Scenario: Configuração gerada é válida
- **WHEN** qualquer flag é ligada ou desligada
- **THEN** a ferramenta regenera o `strangler.conf`, valida com `nginx -t` e só então recarrega o nginx com zero downtime

#### Scenario: Rota de página usa o frontend
- **WHEN** uma rota de página do `FF_AUTH` é gerada
- **THEN** o `proxy_pass` aponta para `rust-web` no caminho da página

#### Scenario: Rota de endpoint usa a API
- **WHEN** uma rota de endpoint (ex.: `/api/auth/login`) é gerada
- **THEN** o `proxy_pass` aponta para `rust-api` no caminho do endpoint

#### Scenario: Configuração inválida não é aplicada
- **WHEN** a configuração gerada falha na validação do nginx
- **THEN** o reload é abortado, a configuração anterior permanece ativa e o erro é reportado

#### Scenario: Cabeçalho de arquivo gerado
- **WHEN** o `strangler.conf` é aberto
- **THEN** o conteúdo indica que é AUTO-GERADO e não deve ser editado manualmente

### Requirement: Ponto de extensão no nginx legado
O nginx do compose legado SHALL incluir `/etc/nginx/strangler/*.conf` no `server :80` e SHALL encaminhar `/api/` para `rust-api:4000` e `/auth/` para `rust-web:3000`, preservando os blocos PHP e o `try_files` existentes.

#### Scenario: Inclusão sem alterar o legado
- **WHEN** o nginx legado sobe com o `include` adicionado
- **THEN** `nginx -t` passa e todas as rotas PHP continuam funcionando (flags `off`)

#### Scenario: API do alvo acessível pelo nginx
- **WHEN** `GET /api/health` é chamado pelo nginx legado
- **THEN** a requisição é encaminhada ao Rust e retorna `200` com `{"status":"ok"}`

#### Scenario: Handlers de auth acessíveis pelo nginx
- **WHEN** o frontend alvo posta em `/auth/login` ou `/auth/password-reset/request` através do nginx legado
- **THEN** a requisição é encaminhada ao web (`rust-web:3000`) e o handler responde

#### Scenario: Falha do Rust não cai silenciosamente no PHP
- **WHEN** o Rust responde `5xx` em uma rota proxiada
- **THEN** o nginx não encaminha a mesma requisição ao PHP (erro é exposto para decisão de rollback)

### Requirement: Governança das flags
Toda flag SHALL ter dono, data de ativação e critério de remoção registrados no arquivo de flags.

#### Scenario: Flag sem governança é rejeitada
- **WHEN** uma flag é ativada sem dono, data ou critério de remoção registrados
- **THEN** a operação é rejeitada com indicação do campo faltante
