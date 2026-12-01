#!/usr/bin/env bash
# Check that every pinned skill is installed, valid, and wired into each agent,
# and that both configs still parse and contain the expected MCP servers.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)"
# shellcheck source=lib/common.sh
source "$ROOT/lib/common.sh"

CODEX_HOME="${CODEX_HOME:-$HOME/.codex}"
OPENCODE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/opencode"
AGY_CONFIG_DIR="${AGY_CONFIG_DIR:-$HOME/.gemini/config}"
DATA_DIR="${AGENT_STACK_HOME:-$HOME/.local/share/agent-skills}"
OPENCODE_CFG="$OPENCODE_DIR/opencode.jsonc"
[[ -f "$OPENCODE_CFG" ]] || OPENCODE_CFG="$OPENCODE_DIR/opencode.json"

fail=0
printf '%-24s %-8s %-8s %-8s %-8s %s\n' "SKILL" "FILES" "CODEX" "OPENCODE" "AGY" "DESCRIPTION"

check_skill() {
  local id="$1"
  local dest="$DATA_DIR/$id"

  local files="ok"; [[ -f "$dest/SKILL.md" ]] || { files="MISSING"; fail=1; }

  local desc=""
  if [[ -f "$dest/SKILL.md" ]]; then
    desc="$(python3 - "$dest/SKILL.md" <<'PY'
import sys, re
t = open(sys.argv[1], encoding="utf-8", errors="ignore").read()
m = re.match(r"---\s*\n(.*?)\n---", t, re.S)
if not m:
    print("no-frontmatter"); raise SystemExit
lines = m.group(1).splitlines()
desc = None
for i, line in enumerate(lines):
    if line.startswith("description:"):
        v = line.split(":", 1)[1].strip()
        if v in (">", ">-", "|", "|-", ""):
            buf = []
            for nxt in lines[i + 1:]:
                if nxt.startswith((" ", "\t")):
                    buf.append(nxt.strip())
                else:
                    break
            v = " ".join(buf)
        desc = v.strip().strip('"').strip("'")
        break
print((desc or "no-description")[:60])
PY
)"
    [[ "$desc" == no-* ]] && { files="BAD-FM"; fail=1; }
  fi

  local codex="ok"
  [[ -e "$CODEX_HOME/skills/$id/SKILL.md" ]] || { codex="MISSING"; fail=1; }
  local oc="ok"
  [[ -e "$OPENCODE_DIR/skills/$id/SKILL.md" ]] || { oc="MISSING"; fail=1; }
  local agy="ok"
  [[ -e "$AGY_CONFIG_DIR/skills/$id/SKILL.md" ]] || { agy="MISSING"; fail=1; }

  printf '%-24s %-8s %-8s %-8s %-8s %s\n' "$id" "$files" "$codex" "$oc" "$agy" "$desc"
}

while IFS=$'\t' read -r id repo commit path license; do
  [[ -z "${id:-}" || "$id" == \#* ]] && continue
  check_skill "$id"
done < "$ROOT/data/skills.lock.tsv"

if [[ -d "$ROOT/skills" ]]; then
  for dir in "$ROOT/skills"/*/; do
    dir="${dir%/}"; id="$(basename "$dir")"
    [[ -f "$dir/SKILL.md" ]] || continue
    check_skill "$id"
  done
fi

echo
info "MCP configs"
python3 - "$CODEX_HOME/config.toml" "$OPENCODE_CFG" "$AGY_CONFIG_DIR/mcp_config.json" "$ROOT/data/mcp.json" <<'PY'
import json, re, sys
from pathlib import Path

codex_path, oc_path, agy_path, catalog_path = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
catalog = json.loads(Path(catalog_path).read_text())["servers"]

def check_expected(agent, servers):
    expected = {s["name"] for s in catalog if agent in s.get("agents", ["codex", "opencode"])}
    missing = expected - set(servers)
    if missing:
        raise ValueError("missing catalog servers: " + ", ".join(sorted(missing)))

# --- Codex ---------------------------------------------------------------
try:
    import tomllib
    with open(codex_path, "rb") as fh:
        cfg = tomllib.load(fh)
    servers = cfg.get("mcp_servers", {})
    check_expected("codex", servers)
    print(f"  codex:    parses, {len(servers)} mcp_servers ({', '.join(sorted(servers)) or 'none'})")
except FileNotFoundError:
    print("  codex:    no config.toml (skipped)")
except Exception as exc:
    print(f"  codex:    INVALID ({exc})")
    raise SystemExit(1)

# --- OpenCode ------------------------------------------------------------
raw = Path(oc_path).read_text(encoding="utf-8")
out = list(raw); i = 0; n = len(raw); instr = esc = False
while i < n:
    c = raw[i]
    if instr:
        if esc: esc = False
        elif c == "\\": esc = True
        elif c == '"': instr = False
        i += 1; continue
    if c == '"': instr = True; i += 1; continue
    if c == "/" and i + 1 < n and raw[i + 1] == "/":
        while i < n and raw[i] != "\n": out[i] = " "; i += 1
        continue
    if c == "/" and i + 1 < n and raw[i + 1] == "*":
        out[i] = out[i + 1] = " "; i += 2
        while i + 1 < n and not (raw[i] == "*" and raw[i + 1] == "/"):
            if raw[i] != "\n": out[i] = " "
            i += 1
        if i + 1 < n: out[i] = out[i + 1] = " "; i += 2
        continue
    i += 1
masked = "".join(out)

# tolerate trailing commas, then parse
stripped = re.sub(r",(\s*[}\]])", r"\1", masked)
try:
    cfg = json.loads(stripped)
    mcp = cfg.get("mcp", {})
    servers = {key: value for key, value in mcp.items() if key != "servers"}
    servers.update(mcp.get("servers", {}))
    check_expected("opencode", servers)
    print(f"  opencode: parses, {len(servers)} servers ({', '.join(sorted(servers)) or 'none'})")
except Exception as exc:
    print(f"  opencode: INVALID ({exc})")
    raise SystemExit(1)

# --- Antigravity ----------------------------------------------------------
try:
    cfg = json.loads(Path(agy_path).read_text(encoding="utf-8"))
    servers = cfg.get("mcpServers", {})
    check_expected("agy", servers)
    print(f"  agy:      parses, {len(servers)} mcpServers ({', '.join(sorted(servers)) or 'none'})")
except FileNotFoundError:
    print("  agy:      no mcp_config.json (skipped)")
except Exception as exc:
    print(f"  agy:      INVALID ({exc})")
    raise SystemExit(1)
PY
mcp_rc=$?
[[ $mcp_rc -ne 0 ]] && fail=1

echo
if [[ "$fail" -ne 0 ]]; then
  die "verification failed"
fi
ok "everything checks out"
