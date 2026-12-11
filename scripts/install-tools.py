#!/usr/bin/env python3
"""Install the pinned local toolchain; does not log in or enable hosted services."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
SERENA = 'ede329aaf0c824bea75455a2926f01420d7aa620'
RUST_MCP = '6b0e839d06017a5a5ac6b4e28a4a5bf389e53993'


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--dry-run', action='store_true')
    args = ap.parse_args()
    store = Path.home() / '.local/share/agent-stack-tools'
    records = json.loads((ROOT / 'data/tools/binary-provenance.json').read_text())
    commands = [
        ['npm', 'ci', '--ignore-scripts', '--prefix', str(store)],
        ['uv', 'tool', 'install', '--from', 'git+https://github.com/oraios/serena@' + SERENA, 'serena-agent'],
        ['cargo', 'install', '--git', 'https://github.com/zeenix/rust-analyzer-mcp', '--rev', RUST_MCP, '--locked', 'rust-analyzer-mcp'],
        ['rustup', 'component', 'add', 'rust-analyzer'],
    ]
    for command in commands:
        print(' '.join(command), flush=True)
    for record in records:
        print('download + SHA256 verify:', record['url'], record['sha256'], flush=True)
    if args.dry_run:
        return
    if platform.system() != 'Linux' or platform.machine() not in ('x86_64', 'AMD64'):
        raise SystemExit('Binary pins currently cover Linux x86_64. Add verified asset pins for this platform first.')
    for command in ('npm', 'uv', 'cargo', 'rustup'):
        if shutil.which(command) is None:
            raise SystemExit('Missing dependency: ' + command)
    store.mkdir(parents=True, exist_ok=True)
    for name in ('package.json', 'package-lock.json'):
        shutil.copy2(ROOT / 'data/tools' / name, store / name)
    for command in commands:
        subprocess.run(command, check=True)
    for record in records:
        with urllib.request.urlopen(record['url'], timeout=120) as response:
            data = response.read()
        if hashlib.sha256(data).hexdigest() != record['sha256']:
            raise SystemExit('Binary archive hash mismatch: ' + record['repo'])
        dest = Path(record['installed'].replace('/home/deck', str(Path.home()), 1))
        with tarfile.open(fileobj=io.BytesIO(data)) as archive:
            members = [m for m in archive if m.isfile() and Path(m.name).name == dest.name]
            if len(members) != 1:
                raise SystemExit('Ambiguous archive binary: ' + record['repo'])
            content = archive.extractfile(members[0]).read()
        dest.parent.mkdir(parents=True, exist_ok=True)
        temporary = dest.with_name(dest.name + '.tmp')
        temporary.write_bytes(content)
        temporary.chmod(0o755)
        temporary.replace(dest)
    for name in ('mcp-inspector', 'inspector', 'mcpdo', 'postgres-mcp'):
        dest = Path.home() / '.local/bin' / name
        if not dest.exists():
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.symlink_to(store / 'node_modules/.bin' / name)
    print('Installed. Hosted integrations remain disabled until configured.')


if __name__ == '__main__':
    main()
