# Delta Spec — shared-kernel

## Purpose

Primitivas de domínio compartilhadas por todos os BCs: `Result` com lista de erros, traits base (Entity, ValueObject, UseCase) e os VOs comuns do DEC-006.

## ADDED Requirements

### Requirement: Result acumula lista de erros de domínio
O crate `shared-kernel` SHALL expor `Result<T>` tipado como `Ok(T) | Err(Vec<DomainError>)`, de modo que falhas de validação apresentem todos os erros, nunca apenas o primeiro.

#### Scenario: validação com múltiplos erros
- **WHEN** um value object recebe entrada inválida em vários atributos
- **THEN** o `Result` retornado contém um `DomainError` para cada violação encontrada

#### Scenario: operação bem-sucedida
- **WHEN** todos os invariantes são satisfeitos
- **THEN** o `Result` retorna `Ok` com o valor construído

### Requirement: Traits base de domínio
O crate SHALL fornecer as traits `Entity` (identidade), `ValueObject` (imutabilidade: `Clone + PartialEq + Eq + Debug`) e `UseCase<I, O>` assíncrona, como base para todos os BCs.

#### Scenario: use case assíncrono
- **WHEN** uma implementação de `UseCase` é invocada
- **THEN** a execução é assíncrona (async_trait) e retorna `Result<O>`

### Requirement: VOs compartilhados do DEC-006
O crate SHALL expor os value objects `Email` (normalizado lowercase), `PhoneNumberBr` (com `whatsapp_link()` → `https://api.whatsapp.com/send?phone=55<digitos>`), `PersonName` (1–50), `RichText` (HTML sanitizado por allowlist), `MediaMode` (Image|Video), `MediaRef` (invariante de coerência imagem/arquivo ou vídeo/URL) e `ImageFileName` (allowlist png|jpg|jpeg|gif|webp).

#### Scenario: email é normalizado
- **WHEN** `Email` é construído com `Foo@Bar.com`
- **THEN** o valor armazenado é `foo@bar.com`

#### Scenario: telefone gera link whatsapp
- **WHEN** `PhoneNumberBr` é construído com `(11) 99999-8888`
- **THEN** `whatsapp_link()` retorna `https://api.whatsapp.com/send?phone=5511999998888`

#### Scenario: rich text rejeita script
- **WHEN** `RichText` é construído com `<script>alert(1)</script><p>ok</p>`
- **THEN** o HTML sanitizado resultante não contém `script`

#### Scenario: extensão fora da allowlist
- **WHEN** `ImageFileName` é construído com `foto.bmp`
- **THEN** o resultado é `Err` com erro listando as extensões permitidas
