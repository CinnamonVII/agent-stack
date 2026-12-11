#!/usr/bin/env python3
"""Select optional domain MCPs without replacing unrelated configuration."""
import argparse
import importlib.util
import json
import os
import re
from pathlib import Path
import shutil
import time
import tomllib

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('render', ROOT / 'lib/render.py')
render = importlib.util.module_from_spec(spec)
spec.loader.exec_module(render)
OWNED = {'serena', 'postgres', 'railway', 'sentry', 'rust-analyzer', 'grafana', 'docker-gateway'}
PROFILES = {
    'core': {'serena'},
    'rust': {'serena', 'rust-analyzer'},
    'web': {'serena', 'postgres', 'railway', 'sentry', 'grafana'},
    'game-re': {'serena'},
    'mcp-dev': {'serena', 'docker-gateway'},
    'all': OWNED,
}


def apply(text, agent, selected):
    catalog = json.loads((ROOT / 'data/mcp.json').read_text())
    servers = []
    unavailable = []
    for server in catalog['servers']:
        name = server['name']
        if name not in OWNED:
            continue
        server['enabled'] = name in selected
        missing = [render.requirement_hint(req) for req in server.get('requires', []) if not render.requirement_ok(req)]
        if missing:
            server['enabled'] = False
            if name in selected:
                unavailable.append((name, missing))
        servers.append((name, server))
    if agent == 'codex':
        # Keep the existing definition verbatim; change only its activation flag.
        result = text.replace(render.BEGIN, '').replace(render.END, '')
        missing = []
        for name, server in servers:
            pattern = re.compile(r'(?ms)^\[mcp_servers\.' + re.escape(name) + r'\]\n(.*?)(?=^\[|\Z)')
            match = pattern.search(result)
            if not match:
                missing.append((name, server))
                continue
            body = match.group(1)
            enabled = 'true' if server['enabled'] else 'false'
            if re.search(r'(?m)^[ \t]*enabled\s*=', body):
                body = re.sub(r'(?m)^([ \t]*enabled\s*=\s*)(true|false)', lambda m: m[1] + enabled, body)
            else:
                body = 'enabled = ' + enabled + '\n' + body
            result = result[:match.start(1)] + body + result[match.end(1):]
        if missing:
            result, _, _ = render.toml_merge(result, missing, shutil.which('npx'), shutil.which('uvx'))
    else:
        result = text
        missing = []
        for name, server in servers:
            masked = render.mask_jsonc(result)
            mcp = render.find_object(masked, 'mcp')
            locations = []
            if mcp:
                locations.append(mcp)
                nested = render.find_object(masked, 'servers', within=mcp)
                if nested:
                    locations.append(nested)
            found = False
            # Target actual top-level members, never a name inside command/env strings.
            for location in locations:
                for key, start, end in render.entry_spans(masked, *location):
                    if key != name:
                        continue
                    obj_start = masked.find('{', start, end + 1)
                    if obj_start < 0:
                        raise ValueError('MCP entry must be an object: ' + name)
                    obj_end = render.match_brace(masked, obj_start)
                    enabled = server['enabled']
                    for prop, prop_start, prop_end in render.entry_spans(masked, obj_start, obj_end):
                        if prop == 'enabled':
                            colon = masked.index(':', prop_start, prop_end)
                            value_start = colon + 1
                            while masked[value_start].isspace():
                                value_start += 1
                            value = re.match(r'true|false', masked[value_start:])
                            if value is None:
                                raise ValueError('enabled must be boolean: ' + name)
                            result = result[:value_start] + json.dumps(enabled) + result[value_start + len(value[0]):]
                            break
                    else:
                        result = render.insert_into_object(result, masked, obj_start, obj_end, [('enabled', enabled)])
                    found = True
                    break
                if found:
                    break
            if not found:
                missing.append((name, render.shape_opencode(server, shutil.which('uvx'))))
        if missing:
            result, _, _ = render.jsonc_merge(result, missing)
    # Persist flags outside the regenerated block so reinstall preserves them.
    if agent == 'codex':
        result = result.replace(render.BEGIN, '').replace(render.END, '')
        tomllib.loads(result)
    else:
        render.parse_jsonc(result)
    return result, unavailable


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('profile', choices=PROFILES)
    ap.add_argument('--agent', choices=['codex', 'opencode', 'both'], default='both')
    ap.add_argument('--dry-run', action='store_true')
    args = ap.parse_args()
    configs = {
        'codex': Path(os.environ.get('CODEX_HOME', str(Path.home() / '.codex'))) / 'config.toml',
        'opencode': Path(os.environ.get('XDG_CONFIG_HOME', str(Path.home() / '.config'))) / 'opencode/opencode.jsonc',
    }
    if not configs['opencode'].exists():
        configs['opencode'] = configs['opencode'].with_suffix('.json')
    changes = []
    for agent, path in configs.items():
        if args.agent not in [agent, 'both']:
            continue
        original = path.read_text() if path.exists() else ('{}' if agent == 'opencode' else '')
        result, unavailable = apply(original, agent, PROFILES[args.profile])
        changes.append((path, original, result))
        print(agent, args.profile, '(dry run)' if args.dry_run else '')
        for name, reasons in unavailable:
            print('  disabled:', name, '; '.join(reasons))
    # All renders must succeed before writing either file.
    if not args.dry_run:
        for path, original, result in changes:
            if result == original:
                continue
            path.parent.mkdir(parents=True, exist_ok=True)
            if path.exists():
                backup = str(path) + '.bak.profile.' + str(time.time_ns())
                shutil.copy2(path, backup)
                print('  backup:', backup)
            temp = path.with_name(path.name + '.tmp')
            temp.write_text(result)
            if path.exists():
                temp.chmod(path.stat().st_mode & 0o777)
            temp.replace(path)


if __name__ == '__main__':
    main()
