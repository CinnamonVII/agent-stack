#!/usr/bin/env bash
# MCP config installation: one renderer, two agent formats.

install_mcp() {
  if [[ "$DRY_RUN" != "1" ]]; then
    mkdir -p "$HOME/.serena/contexts"
    if [[ ! -e "$HOME/.serena/contexts/agent-stack.yml" ]]; then
      cp "$ROOT/data/serena-context.yml" "$HOME/.serena/contexts/agent-stack.yml"
    fi
  fi
  # Preserve an existing launcher; install the bundled Vinegar helper on Linux.
  local roblox_launcher="$HOME/.local/bin/roblox-studio-mcp"
  if [[ ! -e "$roblox_launcher" ]] && have flatpak; then
    if [[ "$DRY_RUN" == "1" ]]; then
      info "  would install Roblox Studio launcher: $roblox_launcher"
    else
      mkdir -p "$(dirname "$roblox_launcher")"
      install -m 755 "$ROOT/scripts/roblox-studio-mcp" "$roblox_launcher"
    fi
  fi
  local npx_path="" uvx_path=""
  have npx && npx_path="$(command -v npx)"
  have uvx && uvx_path="$(command -v uvx)"

  local rc=0
  if [[ "$TARGET_CODEX" == "1" ]]; then
    render_agent codex "$CODEX_HOME/config.toml" "$npx_path" "$uvx_path" || rc=1
  fi
  if [[ "$TARGET_OPENCODE" == "1" ]]; then
    local cfg="$OPENCODE_DIR/opencode.jsonc"
    [[ -f "$cfg" ]] || cfg="$OPENCODE_DIR/opencode.json"
    render_agent opencode "$cfg" "$npx_path" "$uvx_path" || rc=1
  fi
  if [[ "$TARGET_AGY" == "1" ]]; then
    render_agent agy "$AGY_CONFIG_DIR/mcp_config.json" "$npx_path" "$uvx_path" || rc=1
  fi
  return $rc
}

render_agent() {
  local agent="$1" config="$2" npx_path="$3" uvx_path="$4"
  local args=(--agent "$agent" --config "$config" --mcp "$ROOT/data/mcp.json")
  [[ -n "$npx_path" ]] && args+=(--npx "$npx_path")
  [[ -n "$uvx_path" ]] && args+=(--uvx "$uvx_path")
  [[ "$DRY_RUN" == "1" ]] && args+=(--dry-run)

  local out
  if ! out="$(python3 "$ROOT/lib/render.py" "${args[@]}")"; then
    warn "  $agent: render failed"
    printf '%s\n' "$out" >&2
    return 1
  fi

  local tmp
  tmp="$(mktemp)"
  printf '%s' "$out" > "$tmp"
  python3 - "$agent" "$config" "$tmp" <<'PY'
import json, sys
d = json.load(open(sys.argv[3], encoding="utf-8"))
added, skipped = d["added"], d["skipped"]
unmet = d.get("unmet", [])
if d.get("dry_run"):
    print(f"  {sys.argv[1]}: would add {len(added)} server(s) to {sys.argv[2]}")
else:
    print(f"  {sys.argv[1]}: added {len(added)}, kept {len(skipped)} -> {sys.argv[2]}")
if added:
    print("    + " + ", ".join(added))
if skipped:
    print("    = " + ", ".join(skipped) + " (already defined, untouched)")
for name, why in unmet:
    print(f"    ! {name} disabled: {why}")
PY
  rm -f "$tmp"
}
