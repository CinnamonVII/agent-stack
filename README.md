# agent-stack

Portable installer for coding-agent **skills** and **MCP servers**, wired into
**Codex** and **OpenCode** from one pinned manifest.

No dotfile copying, no hand-edited JSON, no secrets in the repo. One command
puts the same setup on a fresh machine; another takes it away.

```bash
git clone git@github.com:CinnamonVII/agent-stack.git
cd agent-stack
./install.sh
```

The repo is **private** (it encodes your personal stack), so the clone uses SSH.
If you make it public, the one-liner works too:

```bash
curl -fsSL https://raw.githubusercontent.com/CinnamonVII/agent-stack/main/install.sh | bash
```

`install.sh` works either way: run from a checkout, or standalone — it clones
itself into a temp dir when `data/` is missing.

## What you get

**80 skills**: 71 pinned by commit (see [`data/skills.lock.tsv`](data/skills.lock.tsv)) and 9 bundled under [`skills/`](skills/):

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
| `prune-tests` | prune tests that guard no behavior |
| `error-resolver` | reproduce → isolate → fix a concrete failure |
| `antialgorithm` | move away from the first, most average creative pick |
| `webgpu-headless-chromium` | bundled local: headless WebGPU compute in Chromium |
| `restrained-design` | bundled local: hard limits for restrained UI design |
| `anti-slop-design` | bundled local: the same limits as a cleanup pass |
| `draw-better-svg` | iterative SVG review: pin comments, background toggles, animation scrubbing |
| `svg-skill` | production SVG markup, icons, charts and React/Vue exports |
| `logo-design-skill` | brand marks and identity kits with a 3-concept approval gate |
| `diagram-design` | brand-matched editorial diagrams, no Mermaid slop |
| `svg-diagram` | strict technical/CJK-friendly SVG diagrams in one house style |
| `svg-animations` | SMIL vs. CSS, path morphing, reduced-motion rules |
| `icon-system-skill` | cohesive icon systems: `currentColor`, optical sizing, ARIA |
| `svg-generator` | QuiverAI text/image-to-SVG, paired with the `svg-generator` MCP |

See [the SVG stack](docs/svg-stack.md) for the full set, the use-case picks and
how to enable the vector servers.

**29 MCP catalog entries**, synchronized with the local configuration and gated on local dependencies:

| Server | Type | Needs |
|---|---|---|
| `context7` | remote | — |
| `github` | remote | `GITHUB_MCP_PAT` |
| `todoist` | remote | OAuth on first use |
| `chrome-devtools` | local | Node / `npx` |
| `playwright` | local | Node / `npx` |
| `task-manager` | local | Node / `npx` |
| `semgrep` | local | `uvx` |
| `blender` | local | `uvx` + Blender add-on on port 9876 (enabled) |
| `rea` | local | local binary (enabled when present) |
| `ghidra` | local | local binary + JDK (enabled in OpenCode, disabled in Codex) |
| `node_repl` | local | Node / `npx` (Codex only, enabled) |
| `Roblox_Studio` | local | Vinegar Flatpak + running Roblox Studio (disabled: Vinegar not installed) |
| `notion` | remote | Separate OAuth login in each agent |
| `canva` | remote | Separate OAuth login in each agent |
| `cua_repl` | local | ChatGPT desktop app at `/usr/lib/chatgpt/ChatGPT` (Codex only, disabled) |
| `recraft` | remote | OAuth sign-in (disabled) |
| `ideogram` | remote | OAuth sign-in (disabled) |
| `svg-generator` | local | `uvx` + `QUIVER_API_KEY` (disabled) |
| `svggenie` | remote | OAuth or `sgak_` key (disabled) |
| `svgmaker` | remote | OAuth sign-in (disabled) |
| `figma` | remote | OAuth sign-in (disabled) |

The original 13 shared skills retain their installed provenance commits. Eight external skills and six repository-maintained skills were added on 2026-11-06; see [the upgrade inventory](docs/stack-upgrade.md). Eight more SVG skills were pinned on 2026-12-18; see [the SVG stack](docs/svg-stack.md). This snapshot
excludes the deleted custom revision-sheet skill and app/plugin-managed skills.
Skill pins are reproducible snapshots, not automatic upstream updates. Local npm
commands using `@latest` or unversioned package names resolve at launch time.
Codex tool approval settings for Blender `get_scene_info` and Roblox
`execute_luau` are preserved in the catalog's per-agent overrides.

The bundled `scripts/roblox-studio-mcp` launcher is installed to
`~/.local/bin/roblox-studio-mcp` when Flatpak is available and that file does not
already exist. It enters the running Vinegar Studio namespace. Other local
binaries (REA, Ghidra and the app-provided CUA entry) remain prerequisites;
the installer does not download them. Uninstall leaves the Roblox launcher in
place. Notion OAuth credentials and GitHub tokens are never copied into this repo.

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
| `AGENT_STACK_URL` | — | override the clone URL used by the standalone bootstrap |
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
  while respecting strings and `//` / `/* */` comments. Existing direct
  `mcp.<name>` entries are also recognized to avoid duplicates. Your comments, key
  order, formatting and unrelated settings survive. Backups are written to
  `<config>.bak.<timestamp>` before any change.
- **Antigravity** — servers are inserted into `mcpServers` in
  `$AGY_CONFIG_DIR/mcp_config.json` with the same text-preserving merge. Existing
  entries, including ones you added with `agy mcp add`, are left untouched. AGY
  has no env expansion for auth headers, so remote servers needing a token must
  be authenticated with `agy mcp add --header` on a fresh machine.

Every edit is validated before it lands: TOML is parsed with `tomllib`, JSON is
brace-checked and every inserted key is re-read to confirm it exists.

## Secrets

`GITHUB_MCP_PAT` is **never written to disk**. Codex gets
`bearer_token_env_var = "GITHUB_MCP_PAT"`; OpenCode gets
`Authorization: Bearer {env:GITHUB_MCP_PAT}`, which OpenCode expands at runtime.

If your current config has a literal token in it, rotate it and replace it with
the env reference — the installer will not do that for you.

## Adding a skill

```bash
# 1. pin it (use "." as the path for a single-skill repo root)
printf '%s\t%s\t%s\t%s\t%s\n' my-skill owner/repo <sha> path/to/skill MIT >> data/skills.lock.tsv
# 2. (only if upstream hardcodes a path) add a literal fixup
printf '%s\t%s\t%s\n' my-skill 'old/literal/path' 'new/path' >> data/fixups.tsv
# 3. install
./install.sh --skills && ./verify.sh
```

Locally authored skills go under `skills/<id>/` instead, with no lock entry.
The installer copies them into the skill store, writes local provenance, and
links them into every agent. To update one, edit `skills/<id>/` and run
`./install.sh --skills --force`.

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

## Validation

`python3 -B -m unittest discover -s tests -p 'test_*.py'` runs focused offline
renderer and installer tests. `./verify.sh` checks the installed skill wiring,
configuration parsing and presence of every catalog MCP. These are configuration
checks; connecting to each service still requires its runtime dependencies and
authentication.

## Full stack upgrade

[Installed tools, profiles, authentication steps and rollback](docs/stack-upgrade.md). Use `./install.sh --tools` to install the pinned local toolchain, then `./install.sh` for skills and MCP configuration. Account-dependent services default to disabled. `python3 scripts/profile.py core` selects the currently active baseline.
