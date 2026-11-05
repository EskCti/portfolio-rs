#!/usr/bin/env bash
# Smoke test do tools/flagctl.sh — não requer nginx real.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
FLAGCTL="$ROOT/tools/flagctl.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

export STRANGLER_STATE_DIR="$TMP/strangler"
export STRANGLER_OUT_DIR="$TMP/conf.d"
export NGINX_TEST_CMD=true
export NGINX_RELOAD_CMD=true

cp -r "$ROOT/nginx/strangler" "$TMP/strangler"
# O smoke é determinístico: parte de todas as flags off, independente do estado local.
awk -F'\t' -v OFS='\t' '$1 !~ /^#/ && $1 != "flag" { $2 = "off" } { print }' \
  "$TMP/strangler/flags.tsv" >"$TMP/flags.tsv"
mv "$TMP/flags.tsv" "$TMP/strangler/flags.tsv"
mkdir -p "$TMP/conf.d"

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

echo "==> list: 6 flags off"
output="$("$FLAGCTL" list)"
grep -q "FF_AUTH" <<<"$output" || fail "FF_AUTH ausente"
grep -q "FF_HOME" <<<"$output" || fail "FF_HOME ausente"
count_off="$(grep -c " off " <<<"$output" || true)"
[[ "$count_off" -eq 6 ]] || fail "esperadas 6 flags off, obtidas $count_off"

echo "==> render: sem flags ativas, só cabeçalho"
"$FLAGCTL" render >/dev/null
grep -q "AUTO-GERADO" "$STRANGLER_OUT_DIR/strangler.conf" || fail "cabeçalho AUTO-GERADO ausente"
if grep -q "location" "$STRANGLER_OUT_DIR/strangler.conf"; then
  fail "render sem flags não deveria gerar location"
fi
grep -q "try_files" "$STRANGLER_OUT_DIR/root-try-files.inc" || fail "try_files legado ausente com FF_HOME=off"
if grep -q "^proxy_pass" "$STRANGLER_OUT_DIR/home.inc"; then
  fail "home.inc não deveria ter proxy_pass com FF_HOME=off"
fi

echo "==> on FF_AUTH: gera locations exatas"
"$FLAGCTL" on FF_AUTH >/dev/null
grep -q "location = /sistema/autenticar.php" "$STRANGLER_OUT_DIR/strangler.conf" \
  || fail "location de login ausente"
grep -q "proxy_pass http://rust-web:3000/auth/login;" "$STRANGLER_OUT_DIR/strangler.conf" \
  || fail "proxy_pass de login ausente"

echo "==> off FF_AUTH: remove locations"
"$FLAGCTL" off FF_AUTH >/dev/null
if grep -q "location" "$STRANGLER_OUT_DIR/strangler.conf"; then
  fail "off não removeu as locations"
fi

echo "==> FF_HOME: cutover via home.inc e desliga try_files legado"
"$FLAGCTL" on FF_HOME >/dev/null
grep -q "^proxy_pass http://rust-web:3000;" "$STRANGLER_OUT_DIR/home.inc" || fail "proxy_pass de home ausente"
if grep -q "^try_files" "$STRANGLER_OUT_DIR/root-try-files.inc"; then
  fail "try_files deveria estar desativado com FF_HOME=on"
fi
"$FLAGCTL" off FF_HOME >/dev/null
grep -q "^try_files" "$STRANGLER_OUT_DIR/root-try-files.inc" || fail "try_files não voltou com FF_HOME=off"

echo "==> config inválida: aborta e restaura os três arquivos"
before_conf="$(md5sum "$STRANGLER_OUT_DIR/strangler.conf" | cut -d' ' -f1)"
before_home="$(md5sum "$STRANGLER_OUT_DIR/home.inc" | cut -d' ' -f1)"
before_root="$(md5sum "$STRANGLER_OUT_DIR/root-try-files.inc" | cut -d' ' -f1)"
if NGINX_TEST_CMD=false "$FLAGCTL" on FF_AUTH >/dev/null 2>&1; then
  fail "config inválida deveria falhar"
fi
[[ "$(md5sum "$STRANGLER_OUT_DIR/strangler.conf" | cut -d' ' -f1)" == "$before_conf" ]] \
  || fail "strangler.conf anterior não foi restaurado"
[[ "$(md5sum "$STRANGLER_OUT_DIR/home.inc" | cut -d' ' -f1)" == "$before_home" ]] \
  || fail "home.inc anterior não foi restaurado"
[[ "$(md5sum "$STRANGLER_OUT_DIR/root-try-files.inc" | cut -d' ' -f1)" == "$before_root" ]] \
  || fail "root-try-files.inc anterior não foi restaurado"

echo "==> governança: flag sem dono é rejeitada"
awk -F'\t' -v OFS='\t' '$1 == "FF_AUTH" { $3 = "" } { print }' \
  "$STRANGLER_STATE_DIR/flags.tsv" >"$TMP/flags.tsv"
mv "$TMP/flags.tsv" "$STRANGLER_STATE_DIR/flags.tsv"
if "$FLAGCTL" on FF_AUTH >/dev/null 2>&1; then
  fail "flag sem dono deveria ser rejeitada"
fi

echo "PASS: flagctl smoke"
