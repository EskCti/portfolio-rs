#!/usr/bin/env bash
# Arch lint: limites de dependência entre crates do workspace.
# 1. shared-kernel não depende de axum/tower/sqlx/reqwest/leptos (só primitivas de domínio).
# 2. api e web-leptos não se importam entre si (comunicação só via HTTP).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
fail=0

check_absent() {
  local crate="$1" pattern="$2" label="$3"
  if grep -REn "$pattern" "crates/$crate/Cargo.toml" >/dev/null 2>&1; then
    echo "FAIL [$crate]: $label"
    grep -REn "$pattern" "crates/$crate/Cargo.toml" || true
    fail=1
  fi
}

# 1. shared-kernel: domínio puro — sem infra/web framework.
check_absent shared-kernel '^(axum|tower|sqlx|reqwest|leptos|tokio)[[:space:]]*=' \
  "dependência de framework/infra em domínio puro"

# 2. crates não podem se importar diretamente.
if grep -E '^api[[:space:]]*=' crates/web-leptos/Cargo.toml >/dev/null 2>&1; then
  echo "FAIL [web-leptos]: importa 'api' diretamente (comunicação deve ser via HTTP)"
  fail=1
fi
if grep -E '^web-leptos[[:space:]]*=' crates/api/Cargo.toml >/dev/null 2>&1; then
  echo "FAIL [api]: importa 'web-leptos' diretamente"
  fail=1
fi

if [[ "$fail" -ne 0 ]]; then
  exit 1
fi
echo "PASS: arch lint"
