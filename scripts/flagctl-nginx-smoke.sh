#!/usr/bin/env bash
# Smoke real do tools/flagctl.sh: valida a configuração gerada com nginx -t
# (imagem nginx:alpine) nos estados off, on por flag e todas on.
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

cat >"$TMP/nginx.conf" <<'EOF'
events {}

http {
    server {
        listen 8080;
        location / {
            include /etc/nginx/strangler/home.inc;
            include /etc/nginx/strangler/root-try-files.inc;
        }
        include /etc/nginx/strangler/strangler.conf;
    }
}
EOF

command -v docker >/dev/null 2>&1 || {
  echo "FAIL: docker é necessário para o smoke com nginx real" >&2
  exit 1
}

nginx_test() {
  docker run --rm \
    -v "$TMP/nginx.conf:/etc/nginx/nginx.conf:ro" \
    -v "$TMP/conf.d:/etc/nginx/strangler:ro" \
    --add-host rust-api:127.0.0.1 \
    --add-host rust-web:127.0.0.1 \
    nginx:alpine nginx -t >/dev/null
}

mapfile -t flags < <(awk -F'\t' '$1 !~ /^#/ && $1 != "flag" { print $1 }' "$STRANGLER_STATE_DIR/flags.tsv")
[[ "${#flags[@]}" -eq 6 ]] || {
  echo "FAIL: esperadas 6 flags, encontradas ${#flags[@]}" >&2
  exit 1
}

echo "==> todas as flags off"
"$FLAGCTL" render >/dev/null
nginx_test

for flag in "${flags[@]}"; do
  echo "==> on $flag"
  "$FLAGCTL" on "$flag" >/dev/null
  nginx_test
  "$FLAGCTL" off "$flag" >/dev/null
  nginx_test
done

echo "==> todas as flags on"
for flag in "${flags[@]}"; do
  "$FLAGCTL" on "$flag" >/dev/null
done
nginx_test

echo "PASS: flagctl nginx smoke"
