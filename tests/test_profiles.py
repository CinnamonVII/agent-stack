"""Profile transitions exercise real renders while preserving user settings."""
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('profile', ROOT / 'scripts/profile.py')
profile = importlib.util.module_from_spec(spec)
spec.loader.exec_module(profile)


class ProfileTests(unittest.TestCase):
    def test_indented_toml_flags_and_jsonc_trailing_commas(self):
        original = '[mcp_servers.serena]\ncommand="custom"\n  enabled = false\n'
        with patch.object(profile.render, 'requirement_ok', return_value=True):
            result, _ = profile.apply(original, 'codex', profile.PROFILES['core'])
        self.assertTrue(tomllib.loads(result)['mcp_servers']['serena']['enabled'])
        original = '{"mcp":{"serena":{"type":"local","command":["custom"], /* inside comment */},"mine":{"command":["echo"]}}}'
        with patch.object(profile.render, 'requirement_ok', return_value=True):
            result, _ = profile.apply(original, 'opencode', profile.PROFILES['core'])
        self.assertTrue(profile.render.parse_jsonc(result)['mcp']['serena']['enabled'])
        self.assertIn('/* inside comment */', result)
        self.assertEqual(profile.render.parse_jsonc('{"text":",}",}'), {'text': ',}'})

    def test_preserves_owned_server_overrides_and_comment_commas(self):
        original = '{"mcp":{"serena":{"type":"local","command":["custom"],"environment":{"KEY":"kept"}} /* keep */, "mine":{"type":"local","command":["echo"]}}}'
        with patch.object(profile.render, 'requirement_ok', return_value=True):
            result, _ = profile.apply(original, 'opencode', profile.PROFILES['core'])
        cfg = json.loads(profile.render.mask_jsonc(result))
        self.assertEqual(cfg['mcp']['serena']['command'], ['custom'])
        self.assertEqual(cfg['mcp']['serena']['environment'], {'KEY': 'kept'})
        self.assertIn('/* keep */', result)
        original = '[mcp_servers.serena]\ncommand="custom"\nstartup_timeout_sec=321\n[mcp_servers.serena.env]\nKEY="kept"\n'
        with patch.object(profile.render, 'requirement_ok', return_value=True):
            result, _ = profile.apply(original, 'codex', profile.PROFILES['core'])
        cfg = tomllib.loads(result)['mcp_servers']['serena']
        self.assertEqual(cfg['command'], 'custom')
        self.assertEqual(cfg['startup_timeout_sec'], 321)
        self.assertEqual(cfg['env'], {'KEY': 'kept'})

    def test_profile_survives_regular_reinstall_and_keeps_other_managed_servers(self):
        catalog = json.loads((ROOT / 'data/mcp.json').read_text())['servers']
        with patch.object(profile.render, 'requirement_ok', return_value=True):
            initial, _, _ = profile.render.toml_merge('', [(s['name'], s) for s in catalog], None, None)
            rust, _ = profile.apply(initial, 'codex', profile.PROFILES['rust'])
            reinstalled, _, _ = profile.render.toml_merge(rust, [(s['name'], s) for s in catalog], None, None)
        cfg = tomllib.loads(reinstalled)['mcp_servers']
        self.assertTrue(cfg['rust-analyzer']['enabled'])
        self.assertEqual(set(cfg), {s['name'] for s in catalog})

    def test_codex_transition_preserves_user_server_and_settings(self):
        original = 'model="mine"\n# user comment\n[mcp_servers.mine]\ncommand="echo"\n'
        with patch.object(profile.render, 'requirement_ok', return_value=True):
            rust, _ = profile.apply(original, 'codex', profile.PROFILES['rust'])
            self.assertTrue(tomllib.loads(rust)['mcp_servers']['rust-analyzer'].get('enabled', True))
            core, _ = profile.apply(rust, 'codex', profile.PROFILES['core'])
            again, _ = profile.apply(core, 'codex', profile.PROFILES['core'])
        cfg = tomllib.loads(core)
        self.assertEqual(cfg['model'], 'mine')
        self.assertEqual(cfg['mcp_servers']['mine']['command'], 'echo')
        self.assertFalse(cfg['mcp_servers']['rust-analyzer'].get('enabled', True))
        self.assertTrue(cfg['mcp_servers']['serena'].get('enabled', True))
        self.assertIn('# user comment', core)
        self.assertEqual(core, again)

    def test_open_code_transition_supports_direct_and_nested(self):
        for original in ['{"model":"mine","mcp":{"serena":{"type":"local","command":["old"]},"mine":{"type":"local","command":["echo"]}}}',
                         '{"model":"mine","mcp":{"servers":{"mine":{"type":"local","command":["echo"]},"serena":{"type":"local","command":["old"]}}}}']:
            with self.subTest(original=original), patch.object(profile.render, 'requirement_ok', return_value=True):
                rust, _ = profile.apply(original, 'opencode', profile.PROFILES['rust'])
                core, _ = profile.apply(rust, 'opencode', profile.PROFILES['core'])
                again, _ = profile.apply(core, 'opencode', profile.PROFILES['core'])
                cfg = json.loads(profile.render.mask_jsonc(core))
                servers = {**{k: v for k, v in cfg['mcp'].items() if k != 'servers'}, **cfg['mcp'].get('servers', {})}
                self.assertFalse(servers['rust-analyzer'].get('enabled', True))
                self.assertEqual(servers['mine']['command'], ['echo'])
                self.assertEqual(cfg['model'], 'mine')
                self.assertEqual(core, again)

    def test_unavailable_services_never_enabled(self):
        with patch.object(profile.render, 'requirement_ok', return_value=False):
            rendered, unavailable = profile.apply('', 'codex', profile.PROFILES['all'])
        servers = tomllib.loads(rendered)['mcp_servers']
        self.assertEqual(set(servers), profile.OWNED)
        self.assertTrue(all(s['enabled'] is False for s in servers.values()))
        self.assertEqual({n for n, _ in unavailable}, profile.OWNED)

    def test_missing_env_dependency_checked_without_serializing_secret(self):
        with patch.dict(os.environ, {'GRAFANA_SERVICE_ACCOUNT_TOKEN': 'secret-test'}, clear=True):
            self.assertTrue(profile.render.requirement_ok('env:GRAFANA_SERVICE_ACCOUNT_TOKEN'))
            self.assertFalse(profile.render.requirement_ok('env:GRAFANA_URL'))
            rendered, _ = profile.apply('', 'codex', profile.PROFILES['web'])
        self.assertNotIn('secret-test', rendered)


if __name__ == '__main__':
    unittest.main()
