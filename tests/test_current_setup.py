"""Offline checks for the current-stack catalog and configuration merge."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('render', ROOT / 'lib/render.py')
render = importlib.util.module_from_spec(spec)
spec.loader.exec_module(render)
CATALOG = ROOT / 'data/mcp.json'


class CurrentSetupTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.home = Path(self.tmp.name)
        self.bin = self.home / 'bin'
        self.bin.mkdir()
        for command in ('npx', 'uvx', 'flatpak'):
            file = self.bin / command
            file.write_text('#!/bin/sh\nexit 0\n')
            file.chmod(0o755)
        for file in ('.local/bin/ghidra-mcp', '.local/opt/rea/target/release/rea'):
            path = self.home / file
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('#!/bin/sh\nexit 0\n')
            path.chmod(0o755)
        self.env = dict(os.environ, HOME=str(self.home),
                        CODEX_HOME=str(self.home / '.codex'),
                        XDG_CONFIG_HOME=str(self.home / '.config'),
                        AGENT_STACK_HOME=str(self.home / 'skills'),
                        PATH=str(self.bin) + os.pathsep + os.environ.get('PATH', ''),
                        PYTHONDONTWRITEBYTECODE='1', GITHUB_MCP_PAT='test-secret-never-serialize')

    def install(self, *args):
        return subprocess.run(['bash', str(ROOT / 'install.sh'), '--mcp', *args],
                              env=self.env, check=True, capture_output=True, text=True)

    def test_fresh_install_matches_agent_specific_defaults(self):
        self.install()
        codex_text = (self.home / '.codex/config.toml').read_text()
        codex = tomllib.loads(codex_text)['mcp_servers']
        oc_text = (self.home / '.config/opencode/opencode.json').read_text()
        oc = json.loads(oc_text)['mcp']['servers']
        agy_path = self.home / '.gemini/config/mcp_config.json'
        agy = json.loads(agy_path.read_text())['mcpServers']
        self.assertEqual(len(codex), 29)
        self.assertEqual(len(oc), 27)
        self.assertEqual(len(agy), 27)
        self.assertEqual(codex['notion']['url'], 'https://mcp.notion.com/mcp')
        self.assertEqual(codex['canva']['url'], 'https://mcp.canva.com/mcp')
        self.assertEqual(agy['canva']['serverUrl'], 'https://mcp.canva.com/mcp')
        self.assertNotIn('node_repl', agy)
        self.assertNotIn('cua_repl', agy)
        self.assertFalse(codex['ghidra']['enabled'])
        self.assertTrue(oc['ghidra'].get('enabled', True))
        self.assertTrue(codex['node_repl'].get('enabled', True))
        self.assertNotIn('node-repl', codex)
        self.assertFalse(codex['cua_repl']['enabled'])
        self.assertEqual(codex['recraft']['url'], 'https://mcp.recraft.ai/mcp')
        self.assertFalse(codex['recraft']['enabled'])
        self.assertFalse(oc['figma']['enabled'])
        self.assertFalse(codex['svg-generator']['enabled'])
        self.assertEqual(agy['svggenie']['serverUrl'], 'https://svggenie.com/mcp')
        self.assertEqual(codex['Roblox_Studio']['tools']['execute_luau']['approval_mode'], 'approve')
        self.assertEqual(codex['blender']['tools']['get_scene_info']['approval_mode'], 'approve')
        self.assertNotIn('tools', oc['blender'])
        self.assertNotIn('node_repl', oc)
        self.assertEqual(oc['blender']['command'][0], str(self.bin / 'uvx'))
        self.assertEqual(oc['semgrep']['command'][0], str(self.bin / 'uvx'))
        self.assertNotIn('test-secret-never-serialize', codex_text + oc_text)
        launcher = self.home / '.local/bin/roblox-studio-mcp'
        self.assertEqual(launcher.read_bytes(), (ROOT / 'scripts/roblox-studio-mcp').read_bytes())
        self.assertTrue(os.access(launcher, os.X_OK))

    def test_rerun_preserves_configs_and_existing_helper(self):
        self.install()
        helper = self.home / '.local/bin/roblox-studio-mcp'
        helper.write_text('#!/bin/sh\necho user-launcher\n')
        paths = [self.home / '.codex/config.toml', self.home / '.config/opencode/opencode.json',
                 self.home / '.gemini/config/mcp_config.json']
        before = [p.read_bytes() for p in paths]
        self.install()
        self.assertEqual(before, [p.read_bytes() for p in paths])
        self.assertIn('user-launcher', helper.read_text())

    def test_dry_run_creates_no_configuration_or_helper(self):
        self.install('--dry-run')
        self.assertFalse((self.home / '.codex').exists())
        self.assertFalse((self.home / '.config').exists())
        self.assertFalse((self.home / '.gemini/config').exists())
        self.assertFalse((self.home / '.local/bin/roblox-studio-mcp').exists())

    def test_serena_context_customization_survives_reinstall(self):
        self.install()
        context = self.home / '.serena/contexts/agent-stack.yml'
        context.write_text('# custom context\n')
        self.install()
        self.assertEqual(context.read_text(), '# custom context\n')

    def test_missing_local_binaries_disable_optional_servers(self):
        (self.home / '.local/bin/ghidra-mcp').unlink()
        (self.home / '.local/opt/rea/target/release/rea').unlink()
        self.install()
        codex = tomllib.loads((self.home / '.codex/config.toml').read_text())['mcp_servers']
        oc = json.loads((self.home / '.config/opencode/opencode.json').read_text())['mcp']['servers']
        self.assertFalse(codex['rea']['enabled'])
        self.assertFalse(oc['ghidra']['enabled'])
        self.assertFalse(codex['cua_repl']['enabled'])

    def test_existing_direct_roblox_is_not_duplicated(self):
        text = '{\n// keep\n"mcp":{"Roblox_Studio":{"type":"local","command":["mine"]},"servers":{}}}'
        output, added, skipped = render.jsonc_merge(text, [
            ('Roblox_Studio', {'type': 'local', 'command': ['new']}),
            ('notion', {'type': 'remote', 'url': 'https://mcp.notion.com/mcp'})])
        cfg = json.loads(render.mask_jsonc(output))
        self.assertEqual(cfg['mcp']['Roblox_Studio']['command'], ['mine'])
        self.assertNotIn('Roblox_Studio', cfg['mcp']['servers'])
        self.assertEqual(added, ['notion'])
        self.assertEqual(skipped, ['Roblox_Studio'])
        self.assertIn('// keep', output)

    def test_disabled_remote_and_user_entries_survive(self):
        server = {'name': 'notion', 'type': 'remote', 'url': 'https://mcp.notion.com/mcp', 'enabled': False}
        text, _, skipped = render.toml_merge('[mcp_servers.mine]\ncommand="echo"\n', [('notion', server)], None, None)
        cfg = tomllib.loads(text)['mcp_servers']
        self.assertFalse(cfg['notion']['enabled'])
        self.assertEqual(cfg['mine']['command'], 'echo')
        self.assertEqual(skipped, [])

    def test_direct_only_roblox_preserves_disabled_setting(self):
        text = '{"mcp":{"Roblox_Studio":{"type":"local","command":["mine"],"enabled":false}}}'
        output, added, skipped = render.jsonc_merge(text, [
            ('Roblox_Studio', {'type': 'local', 'command': ['new']}),
            ('notion', {'type': 'remote', 'url': 'https://mcp.notion.com/mcp'})])
        cfg = json.loads(output)['mcp']
        self.assertEqual(cfg['Roblox_Studio']['command'], ['mine'])
        self.assertFalse(cfg['Roblox_Studio']['enabled'])
        self.assertNotIn('Roblox_Studio', cfg['servers'])
        self.assertEqual(added, ['notion'])
        self.assertEqual(skipped, ['Roblox_Studio'])
        unchanged, added, skipped = render.jsonc_merge(text, [('Roblox_Studio', {})])
        self.assertEqual(unchanged, text)
        self.assertEqual(added, [])
        self.assertEqual(skipped, ['Roblox_Studio'])

    def test_uninstall_removes_new_catalog_entries(self):
        self.install()
        subprocess.run(['bash', str(ROOT / 'uninstall.sh'), '--mcp'], env=self.env,
                       check=True, capture_output=True, text=True)
        self.assertFalse(tomllib.loads((self.home / '.codex/config.toml').read_text()).get('mcp_servers'))
        oc = json.loads((self.home / '.config/opencode/opencode.json').read_text())
        self.assertEqual(oc['mcp']['servers'], {})
        self.assertTrue((self.home / '.local/bin/roblox-studio-mcp').exists())


if __name__ == '__main__':
    unittest.main()
