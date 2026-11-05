## MODIFIED Requirements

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
