#!/usr/bin/env python3
"""Pin MCP launch command/argument tokens without changing other settings."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import time
import tomllib

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('render', ROOT / 'lib/render.py')
render = importlib.util.module_from_spec(spec)
spec.loader.exec_module(render)


def pin_tokens(value, replacements, toml=False):
    """Replace only string values, retaining comments and whitespace."""
    masked = value if toml else render.mask_jsonc(value)
    edits = []
    i = 0
    while i < len(masked):
        if toml and masked[i] == '#':
            end = masked.find('\n', i)
            i = len(masked) if end < 0 else end + 1
            continue
        if masked[i] not in ('"', "'"):
            i += 1
            continue
        quote = masked[i]
        end = i + 1
        while end < len(masked):
            if quote == '"' and masked[end] == '\\':
                end += 2
                continue
            if masked[end] == quote:
                break
            end += 1
        token = value[i:end + 1]
        parsed = tomllib.loads('v=' + token)['v'] if toml else json.loads(token)
        if parsed in replacements:
            edits.append((i, end + 1, json.dumps(replacements[parsed])))
        i = end + 1
    for start, end, updated in reversed(edits):
        value = value[:start] + updated + value[end:]
    return value


def pin_toml(text, replacements):
    blocks = re.split(r'(?m)^(?=[ \t]*\[)', text)
    for index, block in enumerate(blocks):
        # Only root MCP tables; .env/.tools tables are excluded.
        if not re.match(r'[ \t]*\[mcp_servers\.(?:[A-Za-z0-9_-]+|"[^"\n]+"|\'[^\'\n]+\')\]', block):
            continue
        edits = []
        for match in re.finditer(r'(?m)^[ \t]*(?:command|args)[ \t]*=[ \t]*', block):
            start = match.end()
            if block[start] == '[':
                end = start + 1
                quote = None
                while end < len(block):
                    char = block[end]
                    if quote:
                        if quote == '"' and char == '\\':
                            end += 2
                            continue
                        if char == quote:
                            quote = None
                    elif char in ('"', "'"):
                        quote = char
                    elif char == '#':
                        newline = block.find('\n', end)
                        end = len(block) if newline < 0 else newline
                    elif char == ']':
                        end += 1
                        break
                    end += 1
            else:
                end = block.find('\n', start)
                if end < 0:
                    end = len(block)
            edits.append((start, end, pin_tokens(block[start:end], replacements, toml=True)))
        for start, end, updated in reversed(edits):
            block = block[:start] + updated + block[end:]
        blocks[index] = block
    result = ''.join(blocks)
    tomllib.loads(result)
    return result


def pin_jsonc(text, replacements):
    masked = render.mask_jsonc(text)
    mcp = render.find_object(masked, 'mcp')
    if not mcp:
        return text
    locations = [mcp]
    nested = render.find_object(masked, 'servers', within=mcp)
    if nested:
        locations.append(nested)
    edits = []
    for location in locations:
        for name, start, end in render.entry_spans(masked, *location):
            if name == 'servers':
                continue
            obj = masked.find('{', start, end + 1)
            if obj < 0:
                continue
            for key, prop_start, prop_end in render.entry_spans(masked, obj, render.match_brace(masked, obj)):
                if key not in ('command', 'args'):
                    continue
                value_start = masked.index(':', prop_start, prop_end) + 1
                edits.append((value_start, prop_end + 1, pin_tokens(text[value_start:prop_end + 1], replacements)))
    for start, end, updated in sorted(edits, reverse=True):
        text = text[:start] + updated + text[end:]
    render.parse_jsonc(text)
    return text


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--dry-run', action='store_true')
    args = ap.parse_args()
    replacements = json.loads((ROOT / 'data/runtime-pins.json').read_text())
    paths = [Path(os.environ.get('CODEX_HOME', str(Path.home() / '.codex'))) / 'config.toml']
    oc = Path(os.environ.get('XDG_CONFIG_HOME', str(Path.home() / '.config'))) / 'opencode'
    paths += [p for p in (oc / 'opencode.json', oc / 'opencode.jsonc') if p.exists()]
    for path in paths:
        if not path.exists():
            continue
        original = path.read_text()
        updated = pin_toml(original, replacements) if path.suffix == '.toml' else pin_jsonc(original, replacements)
        if original == updated:
            continue
        print(('would pin ' if args.dry_run else 'pinning ') + str(path))
        if not args.dry_run:
            shutil.copy2(path, str(path) + '.bak.pins.' + str(time.time_ns()))
            temp = path.with_name(path.name + '.tmp')
            temp.write_text(updated)
            temp.chmod(path.stat().st_mode & 0o777)
            temp.replace(path)


if __name__ == '__main__':
    main()
