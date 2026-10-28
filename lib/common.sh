#!/usr/bin/env bash
# Shared helpers for install.sh / verify.sh / uninstall.sh
set -euo pipefail

C_RESET=""; C_DIM=""; C_RED=""; C_GRN=""; C_YEL=""; C_BLU=""
if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
  C_RESET=$'\033[0m'; C_DIM=$'\033[2m'; C_RED=$'\033[31m'
  C_GRN=$'\033[32m'; C_YEL=$'\033[33m'; C_BLU=$'\033[34m'
fi

log()  { printf '%s\n' "$*"; }
info() { printf '%s%s%s\n' "$C_BLU" "$*" "$C_RESET"; }
ok()   { printf '%s✓%s %s\n' "$C_GRN" "$C_RESET" "$*"; }
warn() { printf '%s!%s %s\n' "$C_YEL" "$C_RESET" "$*" >&2; }
die()  { printf '%s✗%s %s\n' "$C_RED" "$C_RESET" "$*" >&2; exit 1; }
dim()  { printf '%s%s%s\n' "$C_DIM" "$*" "$C_RESET"; }

have() { command -v "$1" >/dev/null 2>&1; }

# expand ~ and $HOME in a manifest path
expand_path() { printf '%s' "${1/#\~/$HOME}"; }

# Check a `requires` token: node | uv | path:<file>
requirement_ok() {
  local req="$1"
  case "$req" in
    node) have npx ;;
    uv)   have uvx || have uv ;;
    path:*) [[ -e "$(expand_path "${req#path:}")" ]] ;;
    *)    true ;;
  esac
}

requirement_hint() {
  case "$1" in
    node) echo "install Node.js (npx not found)" ;;
    uv)   echo "install uv (uvx not found)" ;;
    path:*) echo "missing ${1#path:}" ;;
    *)    echo "missing $1" ;;
  esac
}

json_get() { # json_get <file> <python-expression over `d`>
  python3 - "$1" "$2" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
print(eval(sys.argv[2], {"d": d}))
PY
}
