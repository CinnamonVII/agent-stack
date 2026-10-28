# agent-stack

Portable installer for coding-agent **skills** and **MCP servers**, wired into
**Codex** and **OpenCode** from one pinned manifest.

No dotfile copying, no hand-edited JSON, no secrets in the repo. One command
puts the same setup on a fresh machine; another takes it away.

```bash
git clone https://github.com/CinnamonVII/agent-stack && cd agent-stack
./install.sh
```

## What you get

**13 skills**, pinned by commit (see [`data/skills.lock.tsv`](data/skills.lock.tsv)):

| Skill | What it's for |
|---|---|
| `systematic-debugging` | root-cause debugging instead of patch-spam |
| `codebase-orientation` | map an unfamiliar repo before changing it |
| `writing-plans` | turn a big job into small testable chunks |
| `requesting-code-review` | review a change with fresh eyes before merging |
| `senior-architect` | boundaries, trade-offs, ADRs before a rewrite |
| `frontend-design` | art direction that doesn't look templated |
| `frontend-ui-engineering` | responsive, accessible, production-grade UI |
| `ui-ux-pro-max` | searchable UX/design knowledge base (79 styles, 192 palettes, 119 UX rules) |
| `accessibility-auditor` | WCAG / ARIA / keyboard / screen-reader audit |
| `react-best-practices` | Vercel's React/Next performance rules |
| `game-ui-frontend` | HUDs, menus, overlays that keep the playfield readable |
| `gh-fix-ci` | inspect failing GitHub Actions checks and fix them |
| `error-resolver` | reproduce → isolate → fix a concrete failure |

**11 MCP servers**, gated on what the machine actually has:

| Server | Type | Needs |
|---|---|---|
| `context7` | remote | — |
| `github` | remote | `GITHUB_MCP_PAT` |
| `todoist` | remote | OAuth on first use |
| `chrome-devtools` | local | Node / `npx` |
| `playwright` | local | Node / `npx` |
| `task-manager` | local | Node / `npx` |
| `semgrep` | local | `uvx` |
| `blender` | local | `uvx` + Blender add-on (off by default) |
| `rea` | local | local binary (off by default) |
| `ghidra` | local | local binary + JDK (off by default) |
| `node-repl` | local | Node / `npx` (Codex only, off by default) |

Missing a dependency is not an error: the server is written **disabled**, with
the reason printed. Nothing else fails.

## Usage

```
./install.sh                     # skills + MCP, both agents
./install.sh --skills            # skills only
./install.sh --mcp               # MCP only
./install.sh --agent codex       # one agent only
./install.sh --dry-run           # print the plan, change nothing
./install.sh --force             # re-download skills already present
./verify.sh                      # frontmatter, wiring, config parse
./uninstall.sh                   # remove what this installed
./uninstall.sh --purge           # ... and delete the skill store
```

Environment:

| Var | Default | Meaning |
|---|---|---|
| `AGENT_STACK_HOME` | `~/.local/share/agent-skills` | where skill files live |
| `CODEX_HOME` | `~/.codex` | Codex home |
| `XDG_CONFIG_HOME` | `~/.config` | OpenCode config parent |
| `GITHUB_MCP_PAT` | — | GitHub MCP token, read at runtime only |
| `NO_COLOR` | — | disable colour |

## How it works

```
~/.local/share/agent-skills/<skill-id>/     real files (one copy, not two)
        ├── SKILL.md
        └── PROVENANCE.md                 upstream repo, commit, path, licence
~/.codex/skills/<skill-id>                  symlink  ─┐
~/.config/opencode/skills/<skill-id>        symlink  ─┴─ both agents, same bytes
```

Skills are downloaded as tarballs from `codeload.github.com` at a pinned SHA —
no `git` needed at install time, no drift between machines. The tarball's
`<repo>-<sha>/` prefix is stripped, so the skill dir contains exactly the
upstream subtree.

Configs are **merged, not replaced**:

- **Codex** — a marked block (`# >>> agent-stack managed`) is appended to
  `config.toml` and rewritten on each run. Servers you already defined yourself
  are detected first and left untouched.
- **OpenCode** — servers are inserted into `mcp.servers` by scanning braces
  while respecting strings and `//` / `/* */` comments. Your comments, key
  order, formatting and unrelated settings survive. Backups are written to
  `<config>.bak.<timestamp>` before any change.

Every edit is validated before it lands: TOML is parsed with `tomllib`, JSONC is
brace-checked and every inserted key is re-read to confirm it exists.

## Secrets

`GITHUB_MCP_PAT` is **never written to disk**. Codex gets
`bearer_token_env_var = "GITHUB_MCP_PAT"`; OpenCode gets
`Authorization: Bearer {env:GITHUB_MCP_PAT}`, which OpenCode expands at runtime.

If your current config has a literal token in it, rotate it and replace it with
the env reference — the installer will not do that for you.

## Adding a skill

```bash
# 1. pin it
printf '%s\t%s\t%s\t%s\t%s\n' my-skill owner/repo <sha> path/to/skill MIT >> data/skills.lock.tsv
# 2. (only if upstream hardcodes a path) add a literal fixup
printf '%s\t%s\t%s\n' my-skill 'old/literal/path' 'new/path' >> data/fixups.tsv
# 3. install
./install.sh --skills && ./verify.sh
```

`data/fixups.tsv` exists because a few upstream skills reference files outside
their own directory or hardcode `${CLAUDE_PLUGIN_ROOT}`. Each replacement is a
literal string swap, applied to text files only, idempotent, and recorded in the
skill's `PROVENANCE.md`.

## Requirements

`bash`, `curl`, `tar`, `python3` (3.8+; `tomllib` validation needs 3.11+).
Linux, macOS, WSL. No root.

## Licence

The installer is MIT (see [`LICENSE`](LICENSE)). The skills it installs keep
their own licences — see each `PROVENANCE.md` and `data/skills.lock.tsv`. In
particular `senior-architect` is MIT **with Commons Clause** (no resale) and
`ui-ux-pro-max` is MIT.
