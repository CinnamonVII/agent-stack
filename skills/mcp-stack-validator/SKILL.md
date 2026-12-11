---
name: mcp-stack-validator
description: Onboard and validate MCP servers and skills in agent-stack/master-mcp, including provenance, permissions, pins and rollback. Also covers agent-stack-mcp-onboarding.
---

Inspect data/mcp.json, data/skills.lock.tsv, lib/render.py and the target agent config. Read master-mcp context when available. Preserve unrelated settings and environment-based secrets.

Verify publisher provenance and current upstream launch syntax before adding a tool. Pin exact npm/PyPI versions, git SHAs, and downloadable binary checksums. A hosted remote service cannot be version-pinned locally; document that limit. Keep Inspector as a separate utility. Serena memory tools stay excluded because master-mcp owns engineering memory.

Use install.sh --dry-run before applying. Test fresh install, second-run idempotency, missing dependencies, profile transitions, user entry preservation and rollback in temporary homes. Exercise actual MCP initialize and tools/list with bounded timeouts; launch/help output alone does not establish protocol compatibility. Do not call mutation tools merely to test connectivity.

Postgres requires both access_mode: ro and a DB role with read-only privileges; never silently reuse application credentials. Railway deployment/env mutations need deliberate task authorization. Disable optional integrations until prerequisites are present. Record installed/configured/authenticated/live-tested as separate statuses. Use renderer backups for rollback; uninstall removes stack-owned entries, not arbitrary user tools.
