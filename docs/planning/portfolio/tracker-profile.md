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
| GitHub repo | `EskCti/portfolio-rs` |
| GitHub Projects | criar via `gh project` quando necessário; campo `project` preenchido após criação |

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
    project: ""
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
