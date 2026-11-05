## ADDED Requirements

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
