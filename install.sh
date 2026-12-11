#!/usr/bin/env bash
#
# agent-stack — portable installer for coding-agent skills + MCP servers.
#
#   ./install.sh                     # skills + MCP, both agents
#   ./install.sh --skills            # skills only
#   ./install.sh --mcp               # MCP only
#   ./install.sh --agent codex       # one agent only
#   ./install.sh --dry-run           # show the plan, change nothing
#   ./install.sh --force             # re-download skills even if present
#
# Portable: Linux, macOS, WSL. Needs bash, curl, tar, python3.
set -euo pipefail

REPO_SLUG="${AGENT_STACK_REPO:-CinnamonVII/agent-stack}"
REPO_URL="https://github.com/$REPO_SLUG"

# --- locate ourselves (works from a checkout or `curl | bash`) -------------
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd || true)"
if [[ -z "$ROOT" || ! -f "$ROOT/data/skills.lock.tsv" ]]; then
  command -v git >/dev/null || { echo "git is required for the bootstrap install" >&2; exit 1; }
  _tmp="$(mktemp -d)"
  _ok=0
  for _url in "${AGENT_STACK_URL:-}" "git@github.com:$REPO_SLUG.git" "$REPO_URL"; do
    [[ -z "$_url" ]] && continue
    if git clone --depth 1 "$_url" "$_tmp/agent-stack" >/dev/null 2>&1; then _ok=1; break; fi
    rm -rf "$_tmp/agent-stack"
  done
  [[ "$_ok" == "1" ]] || { echo "could not clone $REPO_SLUG (set AGENT_STACK_URL)" >&2; exit 1; }
  ROOT="$_tmp/agent-stack"
  trap 'rm -rf "$_tmp"' EXIT
fi

# shellcheck source=lib/common.sh
source "$ROOT/lib/common.sh"
# shellcheck source=lib/skills.sh
source "$ROOT/lib/skills.sh"
# shellcheck source=lib/mcp.sh
source "$ROOT/lib/mcp.sh"

DO_SKILLS=1
DO_MCP=1
DO_TOOLS=0
FORCE=0
DRY_RUN=0
TARGET_CODEX=1
TARGET_OPENCODE=1
TARGET_AGY=1
CODEX_HOME="${CODEX_HOME:-$HOME/.codex}"
OPENCODE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/opencode"
AGY_CONFIG_DIR="${AGY_CONFIG_DIR:-$HOME/.gemini/config}"
DATA_DIR="${AGENT_STACK_HOME:-$HOME/.local/share/agent-skills}"

usage() {
  sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
  cat <<'EOF'

Flags:
  --skills | --mcp       restrict what gets installed (default: both)
  --tools               install pinned tool binaries/packages only (Linux x86_64)
  --agent <name>         codex | opencode | agy | both | all (default: all)
  --dry-run              print the plan, touch nothing
  --force                re-download skills that are already installed
  -h, --help             this text

Env:
  AGENT_STACK_HOME       skill store (default ~/.local/share/agent-skills)
  CODEX_HOME             Codex home (default ~/.codex)
  XDG_CONFIG_HOME        OpenCode config parent (default ~/.config)
  GITHUB_MCP_PAT         GitHub MCP token (never written to disk)
  NO_COLOR               disable colour
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --skills)   DO_SKILLS=1; DO_MCP=0 ;;
    --mcp)      DO_SKILLS=0; DO_MCP=1 ;;
    --tools)    DO_SKILLS=0; DO_MCP=0; DO_TOOLS=1 ;;
    --agent)    shift; case "${1:-}" in
                  codex) TARGET_CODEX=1; TARGET_OPENCODE=0; TARGET_AGY=0 ;;
                  opencode) TARGET_CODEX=0; TARGET_OPENCODE=1; TARGET_AGY=0 ;;
                  agy) TARGET_CODEX=0; TARGET_OPENCODE=0; TARGET_AGY=1 ;;
                  both) TARGET_CODEX=1; TARGET_OPENCODE=1; TARGET_AGY=0 ;;
                  all) TARGET_CODEX=1; TARGET_OPENCODE=1; TARGET_AGY=1 ;;
                  *) die "--agent expects codex|opencode|agy|both|all" ;;
                esac ;;
    --dry-run)  DRY_RUN=1 ;;
    --force)    FORCE=1 ;;
    -h|--help)  usage; exit 0 ;;
    *)          die "unknown flag: $1 (try --help)" ;;
  esac
  shift
done

command -v python3 >/dev/null || die "python3 is required"
command -v curl >/dev/null || die "curl is required"

log "${C_BLU}agent-stack${C_RESET} — $REPO_SLUG"
dim  "root:  $ROOT"
dim  "store: $DATA_DIR"
[[ "$DRY_RUN" == "1" ]] && warn "dry run: nothing will be written"
log ""

if [[ "$DO_TOOLS" == "1" ]]; then
  tool_args=()
  [[ "$DRY_RUN" == "1" ]] && tool_args+=(--dry-run)
  python3 "$ROOT/scripts/install-tools.py" "${tool_args[@]}"
fi

if [[ "$DO_SKILLS" == "1" ]]; then
  info "Skills"
  install_skills || warn "some skills failed — see above"
  log ""
fi

if [[ "$DO_MCP" == "1" ]]; then
  info "MCP servers"
  install_mcp || warn "some MCP configs failed — see above"
  log ""
fi

if [[ "$DRY_RUN" != "1" ]]; then
  if [[ "$TARGET_CODEX" == "1" && ! -n "${GITHUB_MCP_PAT:-}" ]]; then
    if grep -q "GITHUB_MCP_PAT" "$CODEX_HOME/config.toml" 2>/dev/null; then
      warn "GITHUB_MCP_PAT is not set — the github MCP server will fail to authenticate"
      dim  "  export GITHUB_MCP_PAT=github_pat_...   (fine-grained token, read-only is enough)"
    fi
  fi
  info "Next"
  log "  restart the agent, then check:  ./verify.sh"
  log "  remove everything:              ./uninstall.sh"
fi
