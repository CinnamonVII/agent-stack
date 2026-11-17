#!/usr/bin/env bash
# Remove what agent-stack installed. Your own MCP entries and skills are left alone.
#
#   ./uninstall.sh              # unlink skills + drop managed MCP entries
#   ./uninstall.sh --skills     # only unlink skills
#   ./uninstall.sh --mcp        # only remove MCP entries
#   ./uninstall.sh --purge      # also delete the skill store
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)"
# shellcheck source=lib/common.sh
source "$ROOT/lib/common.sh"

DO_SKILLS=1; DO_MCP=1; PURGE=0
CODEX_HOME="${CODEX_HOME:-$HOME/.codex}"
OPENCODE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/opencode"
AGY_CONFIG_DIR="${AGY_CONFIG_DIR:-$HOME/.gemini/config}"
DATA_DIR="${AGENT_STACK_HOME:-$HOME/.local/share/agent-skills}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --skills) DO_SKILLS=1; DO_MCP=0 ;;
    --mcp) DO_SKILLS=0; DO_MCP=1 ;;
    --purge) PURGE=1 ;;
    -h|--help) sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) die "unknown flag: $1" ;;
  esac
  shift
done

if [[ "$DO_SKILLS" == "1" ]]; then
  info "Unlinking skills"
  removed=0
  for t in "$CODEX_HOME/skills" "$OPENCODE_DIR/skills" "$AGY_CONFIG_DIR/skills"; do
    [[ -d "$t" ]] || continue
    for link in "$t"/*; do
      [[ -L "$link" ]] || continue
      target="$(readlink "$link")"
      case "$target" in
        "$DATA_DIR"/*) rm -f "$link"; removed=$((removed + 1)) ;;
      esac
    done
  done
  ok "removed $removed symlink(s)"
  if [[ "$PURGE" == "1" ]]; then
    rm -rf "$DATA_DIR"
    ok "deleted $DATA_DIR"
  else
    dim "  skill files kept in $DATA_DIR (use --purge to delete)"
  fi
fi

if [[ "$DO_MCP" == "1" ]]; then
  info "Removing MCP entries"
  names="$(python3 - "$ROOT/data/mcp.json" <<'PY'
import json, sys
print(",".join(s["name"] for s in json.load(open(sys.argv[1]))["servers"]))
PY
)"
  python3 "$ROOT/lib/render.py" --agent codex --config "$CODEX_HOME/config.toml" \
    --mcp "$ROOT/data/mcp.json" --remove "$names" >/dev/null 2>&1 || true
  ok "codex: managed block + matching servers removed"

  cfg="$OPENCODE_DIR/opencode.jsonc"
  [[ -f "$cfg" ]] || cfg="$OPENCODE_DIR/opencode.json"
  if [[ -f "$cfg" ]]; then
    python3 "$ROOT/lib/render.py" --agent opencode --config "$cfg" \
      --mcp "$ROOT/data/mcp.json" --remove "$names" >/dev/null
    ok "opencode: managed servers removed from $(basename "$cfg") (backup kept)"
  fi
fi

echo
ok "done — restart the agents"
