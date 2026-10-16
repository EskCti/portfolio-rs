# Tracker Profile — Portfolio EskCti (Rust)

**Data**: 2026-10-13
**Contexto**: definido na geração do AGENTS.md raiz (skill `config-agents-md`, Fase 0.1).

## Decisão

| Item | Valor |
|------|-------|
| Tracker | GitHub Issues |
| Transporte | CLI `gh` — MCP github apresenta falha ao criar projeto no GitHub |
| Direção | 1 via (OpenSpec → tracker) |
| Modo GitHub | single-issue (1 issue por change, `.md` embutidos + checklist de tasks) |
| Labels | `openspec` |
| Label de triagem | `ready-for-agent` |
| Bloqueios | texto no corpo da issue (sem relação nativa) |
| Jira project | — |
| GitHub repo | `EskCti/portfolio-rs` (privado; provisionado em 2026-10-16) |
| GitHub Projects | **nº 2** — "Portfolio EskCti (Rust)" (`PVT_kwDOB-q1qM4BnYwp`), linkado ao repo |

## Provisionamento (feito em 2026-10-16)

| Recurso | Valor / ID |
|---|---|
| Repo | `EskCti/portfolio-rs` (privado) |
| Project | nº 2, id `PVT_kwDOB-q1qM4BnYwp` |
| Campo Status | `PVTSSF_lADOB-q1qM4BnYwpzhl9oRY` |
| Opção Backlog | `f75ad846` |
| Opção Em desenvolvimento | `47fc9ee4` |
| Opção Revisão | `92fa7b65` |
| Opção Concluído | `98236657` |
| Labels | `openspec`, `openspec:<change>` |
| ID map | `.openspec-sync.json` na raiz |

## Fluxo de status (ciclo de vida)

| Evento OpenSpec | Status da issue | Quem transiciona |
|---|---|---|
| Change proposta + sync | Backlog | `openspec-sync-issues` |
| `opsx-apply` inicia | Em desenvolvimento | `openspec-sync-issues` (início do apply) |
| PR aberto / CI validando | Revisão | agente, ao abrir o PR |
| Archive (DoD OK, merge) | Concluído + fechar (`state_reason=completed`) | `openspec-sync-issues` (Fase 5) |

Roadmap dos épicos (EP-000…EP-006) vive como **itens draft** do Project nº 2 em Backlog; cada épico vira issue quando sua change for proposta.

## Bloco `tracking` (referência para `skills.config.json` / openspec-sync-issues)

```yaml
tracking:
  trackers: [github]
  transport: gh
  direction: one-way
  id_map: .openspec-sync.json

  github:
    repo: EskCti/portfolio-rs
    labels: [openspec]
    mode: single-issue
    embed_artifacts: true
    triage_labels: [ready-for-agent]
    native_blocking: false
    project: "2"
    status_field_id: PVTSSF_lADOB-q1qM4BnYwpzhl9oRY
    status_options:
      backlog: f75ad846
      in_development: 47fc9ee4
      review: 92fa7b65
      done: 98236657
```

## Fluxo

1. Change OpenSpec criada/alterada em `openspec/changes/` (`.md` canônico).
2. `openspec-sync-issues` (transporte `gh`) espelha a change → 1 issue com artefatos + checklist de tasks.
3. Tasks prontas recebem `ready-for-agent`.
4. No archive da change, a issue é fechada com `state_reason=completed`.
5. ID map persistido em `.openspec-sync.json` (na raiz do repo).

## Observações

- Usar `gh` autenticado; se ausente, avise o usuário antes de qualquer operação.
- Commits continuam atômicos via `git-organized-commits`; o tracker espelha o OpenSpec, não substitui o `docs/planning/portfolio/backlog.md` (backlog é o plano de execução por US/épico).
