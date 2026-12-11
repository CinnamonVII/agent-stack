import importlib.util
import json
from pathlib import Path
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('pins', ROOT / 'scripts/pin-runtime.py')
pins = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pins)


class RuntimePinsTests(unittest.TestCase):
    def test_toml_only_launch_tokens_with_literal_quotes_and_multiline_arrays(self):
        original = '''# "mcp-remote" stays here
model="mcp-remote"
[mcp_servers.mine]
command='mcp-remote'
args=[
  'mcp-remote', # "mcp-remote" stays in comments
]
[mcp_servers.mine.env]
PACKAGE="mcp-remote"
'''
        result = pins.pin_toml(original, {'mcp-remote': 'mcp-remote@0.16.1'})
        cfg = tomllib.loads(result)
        self.assertEqual(cfg['mcp_servers']['mine']['command'], 'mcp-remote@0.16.1')
        self.assertEqual(cfg['mcp_servers']['mine']['args'], ['mcp-remote@0.16.1'])
        self.assertEqual(cfg['mcp_servers']['mine']['env']['PACKAGE'], 'mcp-remote')
        self.assertEqual(cfg['model'], 'mcp-remote')
        self.assertIn('# "mcp-remote" stays in comments', result)
        self.assertEqual(result, pins.pin_toml(result, {'mcp-remote': 'mcp-remote@0.16.1'}))

    def test_jsonc_direct_nested_tokens_preserve_env_and_comments(self):
        original = '''{"model":"mcp-remote","mcp":{"mine":{"type":"local","command":["npx", /* "mcp-remote" comment */ "mcp-remote",],"environment":{"PACKAGE":"mcp-remote"}},"servers":{"other":{"command":["mcp-remote"]}}}}'''
        result = pins.pin_jsonc(original, {'mcp-remote': 'mcp-remote@0.16.1'})
        cfg = pins.render.parse_jsonc(result)
        self.assertEqual(cfg['mcp']['mine']['command'], ['npx', 'mcp-remote@0.16.1'])
        self.assertEqual(cfg['mcp']['servers']['other']['command'], ['mcp-remote@0.16.1'])
        self.assertEqual(cfg['mcp']['mine']['environment']['PACKAGE'], 'mcp-remote')
        self.assertEqual(cfg['model'], 'mcp-remote')
        self.assertIn('/* "mcp-remote" comment */', result)


if __name__ == '__main__':
    unittest.main()
