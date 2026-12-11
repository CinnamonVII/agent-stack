# Installed stack upgrade — 2026-11-06

Implemented from the [Notion report](https://app.notion.com/p/4108a5b36c3981f0b9f1f227c7138faa). Account-dependent integrations remain disabled at the user's request.

## Installed tools

| Tool | Pin | Current activation |
| --- | --- | --- |
| Serena | `ede329aaf0c824bea75455a2926f01420d7aa620` | Enabled in both agents; explicit project activation; tools interface; memory and onboarding excluded |
| Microsoft PostgreSQL MCP | `0.3.0` | Disabled; no read-only database account/profile configured |
| Railway CLI / MCP | `5.71.0` | Disabled; `railway whoami` reports logged out |
| Sentry MCP | hosted `https://mcp.sentry.dev/mcp` | Disabled; OAuth/instrumentation not configured or tested |
| rust-analyzer MCP | `6b0e839d06017a5a5ac6b4e28a4a5bf389e53993` | Installed with rust-analyzer toolchain component; disabled in core profile |
| Grafana MCP | `2.2.0` | Disabled; no endpoint or read-only service account; launch uses `--disable-write` |
| Docker MCP Gateway | `0.44.3` | Plugin installed; disabled because Docker is absent; Podman preserved |
| MCP Inspector | `2.14.0` | Separate CLI/web/TUI utility; not registered as an MCP server |

The deprecated `@railway/mcp-server` package was replaced by the supported CLI `railway mcp`. The Railway binary is installed directly, avoiding vulnerable npm installer dependencies. Binary archive SHA-256 pins and source URLs are in `data/tools/binary-provenance.json`. npm dependencies have a complete package lock; `npm audit` reported zero vulnerabilities for this installed utility set. This is not an audit of all pre-existing MCP packages.

Serena is installed through uv; the Rust MCP through Cargo. Their upstream commits are pinned; transitive build/runtime dependencies and the installed Rust toolchain are not fully hermetic. Hosted services cannot be frozen to a local version. Existing local master-mcp/Semgrep/REA installations retain their own build/version management.

## Skills

Eight external additions are pinned in `data/skills.lock.tsv`: BeautifulRust's `rust-best-practices`, `rust-review`, `rust-port`; Superpowers' `test-driven-development`, `verification-before-completion`, `using-git-worktrees`, `receiving-code-review`; official GitHub CLI `gh`.

Six custom skills live under `skills/`, are installed for both agents, and are linked from each relevant existing checkout's `.agents/skills/`. The two reports used different names for the same proposals; one maintained skill implements each pair:

| Installed name | Notion proposal name | Repositories |
| --- | --- | --- |
| gdt-release-guardian | gdt-es5-release-gate | gdt-mod |
| gdt-economy-auditor | gdt-financial-idempotency-audit | gdt-mod |
| study-pipeline-qa | study-rust-pipeline | study-platform |
| reverse-engineering-safety | aquafix-safe-re | aquafix, aquapark-re |
| mcp-stack-validator | agent-stack-mcp-onboarding | agent-stack, master-mcp |
| spade-db-deployment-debug | same | Spade-Bot |

The RE skill explicitly distinguishes Aquafix's pinned build/runtime workflow from aquapark-re's different binary and static-only rules. Study commands were verified against the repository's actual README and Cargo workspace. The skills themselves do not run builds, sync private Notion pages, patch binaries, deploy services or publish changes.

## Reproduce, select profiles, roll back

```sh
./install.sh --tools --dry-run
./install.sh --tools                 # Linux x86_64; npm, uv, cargo, rustup required
./install.sh --dry-run
./install.sh                        # skills + agent config; preserves existing definitions
python3 scripts/pin-runtime.py --dry-run
python3 scripts/pin-runtime.py       # updates known floating launch tokens; preserves auth/env
python3 scripts/profile.py core --dry-run
python3 scripts/profile.py core
./verify.sh
```

Profiles `core`, `rust`, `web`, `game-re`, `mcp-dev`, `all` toggle only the seven newly added domain servers. Existing servers remain configured and master-mcp remains the memory authority. `rust` enables the Rust MCP alongside Serena for comparison. All domain services still require their prerequisites. Existing MCP overrides and other settings survive selection; backups are printed when files change. Reinstallation preserves profile choices.

Configuration renderers save `config.toml.bak.*` and `opencode.json[c].bak.*`; profile and pin updates make their own timestamped backups. Restore the desired complete backup file to roll back. `uninstall.sh --mcp` removes catalog-named MCP entries, including pre-existing entries with those names: use backups when preserving the prior configuration is the goal. Tool binaries and repository skill links are not removed by that command.

## Later account setup

Do not enable these merely because installation succeeded:

- PostgreSQL: create a dedicated database role with SELECT-only privileges; configure the connection through the Microsoft server with `accessMode: ro` (stored as `access_mode: ro`). Store its password using `postgres-mcp connection set-password <profile>` and the OS keyring. Verify all allowed profiles and role grants, then create `~/.config/agent-stack/postgres-readonly.ready`. Never reuse the bot's application credentials. The marker records a human verification; it does not enforce DB privileges. Changing a profile later requires rechecking those grants.
- Railway: run `railway login`, verify the intended account/project, then create `~/.config/agent-stack/railway.ready`. Deployment, restart and environment mutations still need deliberate task authorization.
- Sentry: authenticate each agent using its OAuth flow when ready, choose scoped project access and create `~/.config/agent-stack/sentry.ready`. Instrumentation is a separate application change.
- Grafana: supply `GRAFANA_URL` and `GRAFANA_SERVICE_ACCOUNT_TOKEN` in the agent process environment. Use a read-only service account; no token is stored in this repository.
- Docker Gateway: install/configure Docker only if desired, prepare its catalog, then create `~/.config/agent-stack/docker-gateway.ready`. Installing this optional tool did not replace Podman or install Docker Desktop.

After setup, explicitly select the desired profile. None of the above steps was performed on the user's accounts.

## Verification evidence

- Offline installer/profile tests cover fresh install, dry run, missing dependencies, idempotency, user settings, comments, profile persistence and context preservation.
- Custom skills pass the skill-creator validator; external skills were installed using the skill-installer helper at pinned SHAs.
- Inspector performed actual MCP initialize and tools/list for Serena, PostgreSQL, rust-analyzer and Grafana. Serena's 16 advertised tools contain no memory, onboarding or REPL tool. No database queries, production API calls, patches or deployment tools were invoked.
- Grafana's handshake used an unreachable loopback endpoint: protocol compatibility only, not live observability evidence. PostgreSQL's handshake did not establish database access.
- Railway CLI and Docker Gateway pass help/version checks. Railway account access, Sentry OAuth, Docker daemon/container isolation and live Grafana/Postgres operations remain unverified and disabled.
