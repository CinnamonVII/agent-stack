#!/usr/bin/env python3
"""Render MCP server definitions into Codex (TOML) and OpenCode (JSONC) configs.

Text-preserving: comments, ordering and unrelated user settings survive. Only
servers that are missing get inserted; existing definitions are reported and
left alone (use --force to replace agent-stack's own previous block).

Stdlib only. Python 3.8+.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import sys
import time

BEGIN = "# >>> agent-stack managed (regenerate with install.sh --mcp) >>>"
END = "# <<< agent-stack managed <<<"


# --------------------------------------------------------------------------
# JSONC helpers
# --------------------------------------------------------------------------
def mask_jsonc(text: str) -> str:
    """Blank out // and /* */ comments, preserving length and newlines.

    Keeping byte offsets stable lets us insert text into the original file
    without reformatting it.
    """
    out = list(text)
    i, n = 0, len(text)
    in_str = esc = False
    while i < n:
        c = text[i]
        if in_str:
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            in_str = True
            i += 1
            continue
        if c == "/" and i + 1 < n and text[i + 1] == "/":
            while i < n and text[i] != "\n":
                out[i] = " "
                i += 1
            continue
        if c == "/" and i + 1 < n and text[i + 1] == "*":
            out[i] = out[i + 1] = " "
            i += 2
            while i + 1 < n and not (text[i] == "*" and text[i + 1] == "/"):
                if text[i] != "\n":
                    out[i] = " "
                i += 1
            if i + 1 < n:
                out[i] = out[i + 1] = " "
                i += 2
            continue
        i += 1
    return "".join(out)


def match_brace(masked: str, open_idx: int) -> int:
    depth = 0
    i, n = open_idx, len(masked)
    in_str = esc = False
    while i < n:
        c = masked[i]
        if in_str:
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            in_str = True
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unbalanced braces")


def parse_jsonc(text: str) -> dict:
    """Validate JSONC comments and trailing commas without touching strings."""
    masked = mask_jsonc(text)
    out = list(masked)
    i = 0
    while i < len(masked):
        if masked[i] == '"':
            i = skip_string(masked, i) + 1
            continue
        if masked[i] == ',':
            j = i + 1
            while j < len(masked) and masked[j].isspace():
                j += 1
            if j < len(masked) and masked[j] in '}]':
                out[i] = ' '
        i += 1
    return json.loads(''.join(out))


def object_keys(masked: str, open_idx: int) -> list[str]:
    """Top-level keys of the object whose '{' is at open_idx."""
    keys: list[str] = []
    depth = 0
    i, n = open_idx, len(masked)
    in_str = esc = False
    while i < n:
        c = masked[i]
        if in_str:
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            j = i + 1
            while j < n:
                if masked[j] == "\\":
                    j += 2
                    continue
                if masked[j] == '"':
                    break
                j += 1
            if depth == 1:
                k = j + 1
                while k < n and masked[k] in " \t\r\n":
                    k += 1
                if k < n and masked[k] == ":":
                    keys.append(json.loads(masked[i : j + 1]))
            i = j + 1
            continue
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                break
        i += 1
    return keys


def find_object(masked: str, key: str, within: tuple[int, int] | None = None) -> tuple[int, int] | None:
    """Locate `"key": { ... }` and return (open_brace, close_brace)."""
    pat = re.compile(r'"%s"\s*:\s*\{' % re.escape(key))
    start = within[0] if within else 0
    end = within[1] if within else len(masked)
    for m in pat.finditer(masked, start, end):
        open_idx = m.end() - 1
        try:
            close_idx = match_brace(masked, open_idx)
        except ValueError:
            continue
        if close_idx < end:
            return open_idx, close_idx
    return None


def indent_of(text: str, idx: int) -> int:
    """Column of the first non-space char on idx's line."""
    line_start = text.rfind("\n", 0, idx) + 1
    return idx - line_start


def render_jsonc_entry(name: str, obj: dict, indent: int) -> str:
    body = json.dumps(obj, indent=2, ensure_ascii=False)
    body = body.replace("\n", "\n" + " " * indent)
    return " " * indent + json.dumps(name) + ": " + body


def insert_into_object(text: str, masked: str, open_idx: int, close_idx: int, entries: list[tuple[str, dict]]) -> str:
    indent = indent_of(text, close_idx) + 2
    rendered = [render_jsonc_entry(n, o, indent) for n, o in entries]
    tail = "\n" + " " * (indent - 2)
    inner_empty = masked[open_idx + 1 : close_idx].strip() == ""
    if inner_empty:
        return text[:close_idx] + "\n" + ",\n".join(rendered) + tail + text[close_idx:]

    # Attach the separating comma to the previous member, then re-indent.
    k = close_idx - 1
    while k > open_idx and masked[k] in " \t\r\n":
        k -= 1
    separator = "" if masked[k] == "," else ","
    suffix = text[k + 1:close_idx].rstrip()
    return text[: k + 1] + separator + suffix + "\n" + ",\n".join(rendered) + tail + text[close_idx:]


def json_root_merge(text: str, key: str, servers: list[tuple[str, dict]]) -> tuple[str, list[str], list[str]]:
    """Add servers to a top-level object, preserving the rest of the JSON text."""
    masked = mask_jsonc(text)
    obj = find_object(masked, key)
    if obj is None:
        root = masked.find("{")
        if root < 0:
            raise ValueError("config does not look like a JSON object")
        payload = {n: o for n, o in servers}
        entry = render_jsonc_entry(key, payload, 2)
        inner_empty = masked[root + 1 : masked.rfind("}")].strip() == ""
        sep = "" if inner_empty else ","
        block = sep + "\n" + entry
        end = masked.rfind("}")
        text = text[:end].rstrip().rstrip(",") + block + "\n" + text[end:]
        return text, [n for n, _ in servers], []
    existing = set(object_keys(masked, obj[0]))
    todo = [(n, o) for n, o in servers if n not in existing]
    skipped = [n for n, _ in servers if n in existing]
    if todo:
        text = insert_into_object(text, masked, obj[0], obj[1], todo)
    masked2 = mask_jsonc(text)
    obj2 = find_object(masked2, key)
    keys = set(object_keys(masked2, obj2[0]))
    missing = [n for n, _ in todo if n not in keys]
    if missing:
        raise ValueError("insertion failed for: %s" % ", ".join(missing))
    return text, [n for n, _ in todo], skipped


def jsonc_merge(text: str, servers: list[tuple[str, dict]]) -> tuple[str, list[str], list[str]]:
    masked = mask_jsonc(text)
    added: list[str] = []

    mcp = find_object(masked, "mcp")
    if mcp is None:
        # No mcp block at all: insert one before the root closing brace.
        root = masked.rfind("}")
        if root < 0:
            raise ValueError("config does not look like a JSON object")
        root_open = masked.find("{")
        inner_empty = masked[root_open + 1 : root].strip() == ""
        payload = {n: o for n, o in servers}
        body = json.dumps({"servers": payload}, indent=2).replace("\n", "\n  ")
        sep = "" if inner_empty else ","
        block = sep + '\n  "mcp": ' + body
        text = text[:root].rstrip().rstrip(",") + block + "\n" + text[root:]
        return text, [n for n, _ in servers], []

    servers_obj = find_object(masked, "servers", within=mcp)
    direct = set(object_keys(masked, mcp[0])) - {"servers"}
    if servers_obj is None:
        todo = [(n, o) for n, o in servers if n not in direct]
        skipped = [n for n, _ in servers if n in direct]
        if todo:
            text = insert_into_object(text, masked, mcp[0], mcp[1], [("servers", dict(todo))])
        return text, [n for n, _ in todo], skipped

    # Older configs can mix direct MCP entries with a nested servers object.
    # Do not create a second entry for an already configured direct server.
    existing = set(object_keys(masked, servers_obj[0])) | direct
    todo = [(n, o) for n, o in servers if n not in existing]
    skipped = [n for n, _ in servers if n in existing]
    if todo:
        text = insert_into_object(text, masked, servers_obj[0], servers_obj[1], todo)
        added = [n for n, _ in todo]

    # Structural sanity check: braces balance and every new key landed.
    masked2 = mask_jsonc(text)
    servers_obj2 = find_object(masked2, "servers", within=find_object(masked2, "mcp"))
    keys = set(object_keys(masked2, servers_obj2[0]))
    missing = [n for n in added if n not in keys]
    if missing:
        raise ValueError("insertion failed for: %s" % ", ".join(missing))
    return text, added, skipped


# --------------------------------------------------------------------------
# TOML helpers
# --------------------------------------------------------------------------
def toml_str(value: str) -> str:
    return json.dumps(value, ensure_ascii=False)


def toml_entry(name: str, server: dict, npx: str | None, uvx: str | None) -> str:
    lines = ["[mcp_servers.%s]" % name]
    if server["type"] == "remote":
        lines.append("url = %s" % toml_str(server["url"]))
        auth = server.get("auth") or {}
        if auth.get("env"):
            lines.append("bearer_token_env_var = %s" % toml_str(auth["env"]))
    else:
        cmd = server["command"]
        if cmd == "npx" and npx:
            cmd = npx
        elif cmd == "uvx" and uvx:
            cmd = uvx
        lines.append("command = %s" % toml_str(os.path.expanduser(cmd)))
        args = [os.path.expanduser(a) for a in server.get("args") or []]
        if args:
            lines.append("args = [%s]" % ", ".join(toml_str(a) for a in args))
        if server.get("startup_timeout_sec", 120.0) is not None:
            lines.append("startup_timeout_sec = %s" % server.get("startup_timeout_sec", 120.0))
    if server.get("enabled") is False:
        lines.append("enabled = false")
    env = server.get("env") or {}
    if env:
        lines.append("")
        lines.append("[mcp_servers.%s.env]" % name)
        for k, v in env.items():
            lines.append("%s = %s" % (k, toml_str(os.path.expanduser(str(v)))))
    for name, settings in server.get("tools", {}).items():
        lines.extend(["", "[mcp_servers.%s.tools.%s]" % (server["name"], name)])
        for key, value in settings.items():
            lines.append("%s = %s" % (key, toml_str(value)))
    return "\n".join(lines)


def strip_managed_block(text: str) -> str:
    return re.sub(
        r"\n?" + re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n?",
        "\n",
        text,
        flags=re.S,
    )


def toml_merge(text: str, servers: list[tuple[str, dict]], npx: str | None, uvx: str | None) -> tuple[str, list[str], list[str]]:
    original = text
    text = strip_managed_block(text)
    defined = set(re.findall(r"^\[mcp_servers\.([A-Za-z0-9_.-]+)\]", text, flags=re.M))
    todo = [(n, s) for n, s in servers if n not in defined]
    skipped = [n for n, _ in servers if n in defined]

    if todo:
        block = "\n".join(
            [BEGIN] + [toml_entry(n, s, npx, uvx) + "\n" for n, s in todo] + [END]
        )
        text = text.rstrip("\n") + "\n\n" + block + "\n"

    if text == original:
        return text, [], [n for n, _ in servers]

    # Validate when tomllib is available (3.11+).
    try:
        import tomllib  # type: ignore

        tomllib.loads(text)
    except ImportError:
        pass
    except Exception as exc:  # noqa: BLE001
        raise ValueError("generated TOML does not parse: %s" % exc)
    return text, [n for n, _ in todo], skipped


# --------------------------------------------------------------------------
# Server shaping
# --------------------------------------------------------------------------
def shape_opencode(server: dict, uvx: str | None = None) -> dict:
    out: dict = {"type": server["type"]}
    if server["type"] == "remote":
        out["url"] = server["url"]
        auth = server.get("auth") or {}
        if auth.get("env"):
            out["headers"] = {"Authorization": "Bearer {env:%s}" % auth["env"]}
            out["oauth"] = False
    else:
        command = uvx if server["command"] == "uvx" and uvx else server["command"]
        cmd = [os.path.expanduser(command)] + [os.path.expanduser(a) for a in server.get("args") or []]
        out["command"] = cmd
        if server.get("env"):
            out["environment"] = {k: os.path.expanduser(str(v)) for k, v in server["env"].items()}
    if server.get("enabled") is False:
        out["enabled"] = False
    return out


def shape_agy(server: dict, npx: str | None, uvx: str | None) -> dict:
    """Antigravity's mcp_config.json uses a flat per-server entry."""
    out: dict = {}
    if server["type"] == "remote":
        out["serverUrl"] = server["url"]
        # AGY has no env expansion for headers. Auth-bearing entries keep any
        # existing local configuration; fresh installs need `agy mcp add`.
    else:
        command = server["command"]
        if command == "npx" and npx:
            command = npx
        elif command == "uvx" and uvx:
            command = uvx
        out["command"] = os.path.expanduser(command)
        args = server.get("args") or []
        if args:
            out["args"] = list(args)
        env = server.get("env") or {}
        if env:
            out["env"] = {k: os.path.expanduser(str(v)) for k, v in env.items()}
    out["disabled"] = server.get("enabled") is False
    return out


def shape_codex(server: dict) -> dict:
    return server


# --------------------------------------------------------------------------
def requirement_ok(req: str) -> bool:
    if req.startswith("env:"):
        return bool(os.environ.get(req[4:]))
    if req == "node":
        return shutil.which("npx") is not None
    if req == "uv":
        return shutil.which("uvx") is not None or shutil.which("uv") is not None
    if req.startswith("path:"):
        return os.path.exists(os.path.expanduser(req[len("path:"):]))
    if req.startswith("command:"):
        return shutil.which(req[len("command:"):]) is not None
    return True


def requirement_hint(req: str) -> str:
    if req.startswith("env:"):
        return "%s is not set" % req[4:]
    if req == "node":
        return "npx not found (install Node.js)"
    if req == "uv":
        return "uvx not found (install uv)"
    if req.startswith("path:"):
        return "missing %s" % req[len("path:"):]
    if req.startswith("command:"):
        return "%s not found" % req[len("command:"):]
    return "missing %s" % req


def skip_string(m: str, i: int) -> int:
    j = i + 1
    while j < len(m):
        if m[j] == "\\":
            j += 2
            continue
        if m[j] == '"':
            return j
        j += 1
    return len(m) - 1


def skip_value(m: str, i: int) -> int:
    if m[i] == "{":
        return match_brace(m, i)
    if m[i] == "[":
        depth = 0
        while i < len(m):
            c = m[i]
            if c == '"':
                i = skip_string(m, i)
            elif c == "[":
                depth += 1
            elif c == "]":
                depth -= 1
                if depth == 0:
                    return i
            i += 1
        return len(m) - 1
    if m[i] == '"':
        return skip_string(m, i)
    while i < len(m) and m[i] not in ",}]":
        i += 1
    return i - 1


def entry_spans(masked: str, open_idx: int, close_idx: int) -> list[tuple[str, int, int]]:
    """(key, key_start, value_end) for each top-level member of an object."""
    spans: list[tuple[str, int, int]] = []
    i = open_idx + 1
    while i < close_idx:
        if masked[i] != '"':
            i += 1
            continue
        key_end = skip_string(masked, i)
        key = json.loads(masked[i : key_end + 1])
        j = key_end + 1
        while j < close_idx and masked[j] in " \t\r\n":
            j += 1
        if j >= close_idx or masked[j] != ":":
            i = key_end + 1
            continue
        j += 1
        while j < close_idx and masked[j] in " \t\r\n":
            j += 1
        value_end = skip_value(masked, j)
        spans.append((key, i, value_end))
        i = value_end + 1
    return spans


def jsonc_remove(text: str, names: set[str], key_path: tuple[str, ...] = ("mcp", "servers")) -> tuple[str, list[str]]:
    masked = mask_jsonc(text)
    obj = find_object(masked, key_path[0])
    if obj is None:
        return text, []
    for key in key_path[1:]:
        obj = find_object(masked, key, within=obj)
        if obj is None:
            return text, []
    servers = obj

    removed: list[str] = []
    spans = entry_spans(masked, servers[0], servers[1])
    for key, key_start, value_end in reversed(spans):
        if key not in names:
            continue
        masked = mask_jsonc(text)
        # remove the member plus one adjacent comma and the whitespace around it
        j = value_end + 1
        while j < len(text) and masked[j] in " \t\r\n":
            j += 1
        if j < len(text) and masked[j] == ",":
            start = key_start
            while start > 0 and masked[start - 1] in " \t\r\n":
                start -= 1
            text = text[:start] + text[j + 1 :]
        else:
            k = key_start - 1
            while k >= 0 and masked[k] in " \t\r\n":
                k -= 1
            if k >= 0 and masked[k] == ",":
                k -= 1
            text = text[: k + 1] + text[value_end + 1 :]
        removed.append(key)
    return text, removed


def toml_remove(text: str, names: set[str]) -> tuple[str, list[str]]:
    # Keep non-target servers from the managed block during profile changes.
    text = text.replace(BEGIN, "").replace(END, "")
    parts = re.split(r"(?m)^(?=\[)", text)
    keep, removed = [], []
    for part in parts:
        m = re.match(r"\[mcp_servers\.([A-Za-z0-9_-]+)(?:\.[^\]]+)?\]", part)
        if m and m.group(1) in names:
            removed.append(m.group(1))
            continue
        keep.append(part)
    return "".join(keep), sorted(set(removed))


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--agent", required=True, choices=["codex", "opencode", "agy"])
    ap.add_argument("--config", required=True)
    ap.add_argument("--mcp", required=True)
    ap.add_argument("--npx", default=None)
    ap.add_argument("--uvx", default=None)
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--print", dest="print_only", action="store_true")
    ap.add_argument("--remove", default=None, help="comma-separated server names to delete")
    args = ap.parse_args()

    catalog = json.load(open(args.mcp, encoding="utf-8"))
    servers = []
    unmet: list[list[str]] = []
    for s in catalog["servers"]:
        if args.agent not in s.get("agents", ["codex", "opencode", "agy"]):
            continue
        s = dict(s)
        s.update(s.pop("overrides", {}).get(args.agent, {}))
        for req in s.get("requires", []):
            if not requirement_ok(req):
                s["enabled"] = False
                unmet.append([s["name"], requirement_hint(req)])
                break
        servers.append((s["name"], s))

    path = os.path.expanduser(args.config)
    text = ""
    if os.path.exists(path):
        text = open(path, encoding="utf-8").read()
    elif args.agent == "opencode":
        text = '{\n  "$schema": "https://opencode.ai/config.json"\n}\n'
    elif args.agent == "agy":
        text = '{\n  "mcpServers": {}\n}\n'

    if args.remove:
        names = {n.strip() for n in args.remove.split(",") if n.strip()}
        if args.agent == "opencode":
            new_text, removed = jsonc_remove(text, names)
        elif args.agent == "agy":
            new_text, removed = jsonc_remove(text, names, ("mcpServers",))
        else:
            new_text, removed = toml_remove(text, names)
        result = {"agent": args.agent, "config": path, "removed": removed, "backup": None}
        if args.dry_run or new_text == text:
            result["dry_run"] = args.dry_run
            print(json.dumps(result, indent=2))
            return 0
        if os.path.exists(path):
            backup = "%s.bak.%s" % (path, time.strftime("%Y%m%d-%H%M%S"))
            shutil.copy2(path, backup)
            result["backup"] = backup
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(new_text)
        print(json.dumps(result, indent=2))
        return 0

    if args.agent == "opencode":
        payload = [(n, shape_opencode(s, args.uvx)) for n, s in servers]
        new_text, added, skipped = jsonc_merge(text, payload)
    elif args.agent == "agy":
        payload = [(n, shape_agy(s, args.npx, args.uvx)) for n, s in servers]
        new_text, added, skipped = json_root_merge(text, "mcpServers", payload)
    else:
        payload = [(n, shape_codex(s)) for n, s in servers]
        new_text, added, skipped = toml_merge(text, payload, args.npx, args.uvx)

    result = {"agent": args.agent, "config": path, "added": added, "skipped": skipped, "unmet": unmet, "backup": None}

    if args.print_only:
        result["rendered"] = new_text
        print(json.dumps(result, indent=2))
        return 0

    if new_text == text:
        print(json.dumps(result, indent=2))
        return 0

    if args.dry_run:
        result["dry_run"] = True
        print(json.dumps(result, indent=2))
        return 0

    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    if os.path.exists(path):
        backup = "%s.bak.%s" % (path, time.strftime("%Y%m%d-%H%M%S"))
        shutil.copy2(path, backup)
        result["backup"] = backup
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as fh:
        fh.write(new_text)
    os.replace(tmp, path)
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:  # noqa: BLE001
        print(json.dumps({"error": str(exc)}), file=sys.stderr)
        sys.exit(1)
