#!/usr/bin/env bash
# flagctl — gera e aplica o roteamento do Strangler Fig no nginx.
#
# Uso:
#   tools/flagctl.sh list
#   tools/flagctl.sh on  <FF_*>
#   tools/flagctl.sh off <FF_*>
#   tools/flagctl.sh render
#
# Arquivos gerados (AUTO-GERADOS):
#   nginx/conf.d/strangler.conf       locations de cutover (include no server)
#   nginx/conf.d/home.inc             proxy_pass do FF_HOME (include no location /)
#   nginx/conf.d/root-try-files.inc   try_files legado (include no location /)
#
# Variáveis de ambiente:
#   STRANGLER_STATE_DIR  diretório de flags.tsv/routes.tsv (default: nginx/strangler)
#   STRANGLER_OUT_DIR    diretório dos arquivos gerados (default: nginx/conf.d)
#   STRANGLER_UPSTREAM   upstream default para rotas sem target (default: http://rust-api:4000)
#   NGINX_TEST_CMD       comando de validação (default: nginx -t, se existir)
#   NGINX_RELOAD_CMD     comando de reload (default: nginx -s reload, se existir)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

STATE_DIR="${STRANGLER_STATE_DIR:-$ROOT_DIR/nginx/strangler}"
OUT_DIR="${STRANGLER_OUT_DIR:-$ROOT_DIR/nginx/conf.d}"
FLAGS_FILE="$STATE_DIR/flags.tsv"
ROUTES_FILE="$STATE_DIR/routes.tsv"
OUT_FILE="$OUT_DIR/strangler.conf"
OUT_HOME_FILE="$OUT_DIR/home.inc"
OUT_ROOT_FILE="$OUT_DIR/root-try-files.inc"
UPSTREAM="${STRANGLER_UPSTREAM:-http://rust-api:4000}"

die() {
  echo "flagctl: $*" >&2
  exit 1
}

usage() {
  cat <<'EOF'
Uso: flagctl <comando> [flag]

Comandos:
  list            lista as flags com estado e governança
  on <FF_*>       liga a flag, regenera os arquivos, valida e recarrega o nginx
  off <FF_*>      desliga a flag, regenera os arquivos, valida e recarrega o nginx
  render          apenas regenera os arquivos (sem validar/recarregar)
EOF
}

require_files() {
  [[ -f "$FLAGS_FILE" ]] || die "arquivo de flags não encontrado: $FLAGS_FILE"
  [[ -f "$ROUTES_FILE" ]] || die "tabela de rotas não encontrada: $ROUTES_FILE"
}

is_data_row() {
  [[ -n "$1" && "$1" != "flag" && "$1" != "#"* ]]
}

flag_exists() {
  awk -F'\t' -v f="$1" '
    $1 !~ /^#/ && $1 != "flag" && $1 == f { found = 1 }
    END { exit(found ? 0 : 1) }
  ' "$FLAGS_FILE"
}

flag_state() {
  awk -F'\t' -v f="$1" '
    $1 !~ /^#/ && $1 != "flag" && $1 == f { print $2 }
  ' "$FLAGS_FILE"
}

home_flag() {
  awk -F'\t' '
    $1 !~ /^#/ && $1 != "flag" && $2 == "home" { print $1; exit }
  ' "$ROUTES_FILE"
}

home_target() {
  awk -F'\t' '
    $1 !~ /^#/ && $1 != "flag" && $2 == "home" { print $4; exit }
  ' "$ROUTES_FILE"
}

validate_governance() {
  local bad invalid_state
  bad="$(awk -F'\t' '
    $1 !~ /^#/ && $1 != "flag" && ($3 == "" || $4 == "" || $5 == "") { print $1 }
  ' "$FLAGS_FILE")"
  [[ -z "$bad" ]] || die "flags sem governança (owner/activated_at/removal_criteria): $bad"

  invalid_state="$(awk -F'\t' '
    $1 !~ /^#/ && $1 != "flag" && $2 != "on" && $2 != "off" { print $1 }
  ' "$FLAGS_FILE")"
  [[ -z "$invalid_state" ]] || die "flags com estado inválido: $invalid_state"
}

set_state() {
  local flag="$1" state="$2" tmp
  validate_governance
  tmp="$(mktemp "${FLAGS_FILE}.XXXXXX")"
  awk -F'\t' -v OFS='\t' -v f="$flag" -v s="$state" -v d="$(date -u +%Y-%m-%d)" '
    $1 !~ /^#/ && $1 != "flag" && $1 == f { $2 = s; if (s == "on") $4 = d }
    { print }
  ' "$FLAGS_FILE" >"$tmp"
  chmod 644 "$tmp"
  mv "$tmp" "$FLAGS_FILE"
}

active_routes() {
  local flag kind legacy target upstream
  while IFS=$'\t' read -r flag kind legacy target upstream; do
    if ! is_data_row "$flag"; then
      continue
    fi
    if [[ "$kind" == "home" ]]; then
      continue
    fi
    if [[ "$(flag_state "$flag")" == "on" ]]; then
      printf '%s\t%s\t%s\t%s\t%s\n' "$flag" "$kind" "$legacy" "$target" "$upstream"
    fi
  done <"$ROUTES_FILE"
}

check_duplicates() {
  local dup
  dup="$(active_routes | awk -F'\t' '{ print $2 "\t" $3 }' | sort | uniq -d)"
  [[ -z "$dup" ]] || die "locations duplicadas entre flags ativas: $dup"
}

render_location() {
  local flag="$1" kind="$2" legacy="$3" target="$4" upstream="$5"
  local location effective_target="${target:-$UPSTREAM}"

  case "$kind" in
    exact)
      location="location = $legacy"
      ;;
    prefix)
      location="location ^~ $legacy"
      ;;
    *)
      die "kind inválido '$kind' na rota '$legacy'"
      ;;
  esac

  printf '# %s\n' "$flag"
  printf '%s {\n' "$location"
  printf '    proxy_pass %s%s;\n' "$effective_target" "$upstream"
  printf '    proxy_http_version 1.1;\n'
  printf "    proxy_set_header Host \$host;\n"
  printf "    proxy_set_header X-Real-IP \$remote_addr;\n"
  printf "    proxy_set_header X-Forwarded-Proto \$scheme;\n"
  printf '    proxy_connect_timeout 3s;\n'
  printf '    proxy_read_timeout 10s;\n'
  printf '    proxy_intercept_errors on;\n'
  printf '}\n\n'
}

render_header() {
  local generated_at="$1"
  printf '# AUTO-GERADO por tools/flagctl.sh — NÃO EDITAR MANUALMENTE.\n'
  printf '# Fonte: nginx/strangler/routes.tsv + nginx/strangler/flags.tsv\n'
  if [[ -n "$generated_at" ]]; then
    printf '# Gerado em: %s\n' "$generated_at"
  fi
}

render() {
  local out_file="$1" out_home="$2" out_root="$3"
  local flag kind legacy target upstream generated_at home home_target_value
  generated_at="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  home="$(home_flag)"
  home_target_value="$(home_target)"

  {
    render_header "$generated_at"
    printf '\n'
    while IFS=$'\t' read -r flag kind legacy target upstream; do
      if ! is_data_row "$flag"; then
        continue
      fi
      if [[ "$kind" == "home" ]]; then
        continue
      fi
      if [[ "$(flag_state "$flag")" == "on" ]]; then
        render_location "$flag" "$kind" "$legacy" "$target" "$upstream"
      fi
    done <"$ROUTES_FILE"
  } >"$out_file"

  {
    render_header ""
    if [[ -n "$home" && "$(flag_state "$home")" == "on" ]]; then
      printf '\nproxy_pass %s;\n' "${home_target_value:-$UPSTREAM}"
    else
      printf '\n# FF_HOME=off: sem proxy_pass; o try_files legado permanece ativo.\n'
    fi
  } >"$out_home"

  {
    render_header ""
    if [[ -n "$home" && "$(flag_state "$home")" == "on" ]]; then
      printf '\n# FF_HOME=on: try_files legado desativado (cutover para o alvo).\n'
    else
      printf "\ntry_files \$uri \$uri/ /index.php?\$query_string;\n"
    fi
  } >"$out_root"
}

nginx_test() {
  if [[ -n "${NGINX_TEST_CMD:-}" ]]; then
    bash -c "$NGINX_TEST_CMD"
  elif command -v nginx >/dev/null 2>&1; then
    nginx -t
  else
    echo "flagctl: aviso — nginx ausente; validação ignorada (defina NGINX_TEST_CMD)" >&2
    return 0
  fi
}

nginx_reload() {
  if [[ -n "${NGINX_RELOAD_CMD:-}" ]]; then
    bash -c "$NGINX_RELOAD_CMD"
  elif command -v nginx >/dev/null 2>&1; then
    nginx -s reload
  else
    echo "flagctl: aviso — nginx ausente; reload ignorado (defina NGINX_RELOAD_CMD)" >&2
    return 0
  fi
}

apply() {
  local tmp_conf tmp_home tmp_root
  local had_conf=0 had_home=0 had_root=0
  mkdir -p "$OUT_DIR"
  check_duplicates

  tmp_conf="$(mktemp "${OUT_FILE}.XXXXXX")"
  tmp_home="$(mktemp "${OUT_HOME_FILE}.XXXXXX")"
  tmp_root="$(mktemp "${OUT_ROOT_FILE}.XXXXXX")"
  render "$tmp_conf" "$tmp_home" "$tmp_root"

  if [[ -f "$OUT_FILE" ]]; then had_conf=1; cp "$OUT_FILE" "${OUT_FILE}.bak"; fi
  if [[ -f "$OUT_HOME_FILE" ]]; then had_home=1; cp "$OUT_HOME_FILE" "${OUT_HOME_FILE}.bak"; fi
  if [[ -f "$OUT_ROOT_FILE" ]]; then had_root=1; cp "$OUT_ROOT_FILE" "${OUT_ROOT_FILE}.bak"; fi

  chmod 644 "$tmp_conf" "$tmp_home" "$tmp_root"
  mv "$tmp_conf" "$OUT_FILE"
  mv "$tmp_home" "$OUT_HOME_FILE"
  mv "$tmp_root" "$OUT_ROOT_FILE"

  if ! nginx_test; then
    if [[ "$had_conf" -eq 1 ]]; then mv "${OUT_FILE}.bak" "$OUT_FILE"; else rm -f "$OUT_FILE"; fi
    if [[ "$had_home" -eq 1 ]]; then mv "${OUT_HOME_FILE}.bak" "$OUT_HOME_FILE"; else rm -f "$OUT_HOME_FILE"; fi
    if [[ "$had_root" -eq 1 ]]; then mv "${OUT_ROOT_FILE}.bak" "$OUT_ROOT_FILE"; else rm -f "$OUT_ROOT_FILE"; fi
    die "configuração inválida; arquivos anteriores restaurados"
  fi
  rm -f "${OUT_FILE}.bak" "${OUT_HOME_FILE}.bak" "${OUT_ROOT_FILE}.bak"

  nginx_reload || die "reload do nginx falhou"
  echo "flagctl: arquivos atualizados em $OUT_DIR"
}

cmd_list() {
  printf '%-12s %-4s %-20s %-12s\n' "FLAG" "EST" "DONO" "ATIVADA_EM"
  awk -F'\t' '
    $1 !~ /^#/ && $1 != "flag" { printf "%-12s %-4s %-20s %-12s\n", $1, $2, $3, $4 }
  ' "$FLAGS_FILE"
}

cmd_toggle() {
  local action="$1" flag="${2:-}" state
  [[ -n "$flag" ]] || die "informe a flag: flagctl $action <FF_*>"
  flag_exists "$flag" || die "flag desconhecida: $flag"

  case "$action" in
    on) state="on" ;;
    off) state="off" ;;
    *) die "ação inválida: $action" ;;
  esac

  validate_governance
  set_state "$flag" "$state"
  apply
  echo "flagctl: $flag=$state"
}

main() {
  require_files
  local command="${1:-}"
  case "$command" in
    list) cmd_list ;;
    on | off) cmd_toggle "$command" "${2:-}" ;;
    render)
      mkdir -p "$OUT_DIR"
      check_duplicates
      render "$OUT_FILE" "$OUT_HOME_FILE" "$OUT_ROOT_FILE"
      echo "flagctl: arquivos gerados em $OUT_DIR"
      ;;
    -h | --help | help | "") usage ;;
    *) usage >&2; exit 2 ;;
  esac
}

main "$@"
