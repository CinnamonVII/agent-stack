#!/usr/bin/env bash
# End-to-end smoke test: install into a throwaway HOME, verify, uninstall.
# Uses the network (downloads the pinned skill tarballs). ~30s.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "== install =="
HOME="$TMP" "$ROOT/install.sh" | tail -6

echo
echo "== verify =="
HOME="$TMP" "$ROOT/verify.sh" | tail -4

echo
echo "== idempotency =="
HOME="$TMP" "$ROOT/install.sh" --mcp --agent opencode | grep -E "opencode:"

echo
echo "== merge preserves user config =="
cat > "$TMP/.config/opencode/opencode.jsonc" <<'EOF'
{
  // keep me
  "model": "x/y",
  "mcp": { "servers": { "mine": { "type": "local", "command": ["echo"] } } }
}
EOF
HOME="$TMP" "$ROOT/install.sh" --mcp --agent opencode >/dev/null
grep -q "// keep me" "$TMP/.config/opencode/opencode.jsonc" || { echo "comment lost"; exit 1; }
grep -q '"mine"' "$TMP/.config/opencode/opencode.jsonc" || { echo "user server lost"; exit 1; }
grep -q '"context7"' "$TMP/.config/opencode/opencode.jsonc" || { echo "server not added"; exit 1; }
python3 - "$TMP/.config/opencode/opencode.jsonc" <<'PY'
import json, re, sys
raw = open(sys.argv[1], encoding="utf-8").read()
out = list(raw); i = 0; instr = esc = False
while i < len(raw):
    c = raw[i]
    if instr:
        if esc: esc = False
        elif c == "\\": esc = True
        elif c == '"': instr = False
    elif c == '"': instr = True
    elif c == "/" and i + 1 < len(raw) and raw[i + 1] == "/":
        while i < len(raw) and raw[i] != "\n": out[i] = " "; i += 1
        continue
    i += 1
json.loads(re.sub(r",(\s*[}\]])", r"\1", "".join(out)))
PY
echo "  ok: comments + user server preserved, config still parses"

echo
echo "== uninstall =="
HOME="$TMP" "$ROOT/uninstall.sh" | tail -3
[[ -z "$(ls -A "$TMP/.codex/skills" 2>/dev/null)" ]] || { echo "codex links left behind"; exit 1; }
echo
echo "smoke test passed"
