# Agent stack upgrade implementation plan

Goal: install the full report and Notion proposal, keeping credentials private and existing configuration intact.

Source: https://app.notion.com/p/4108a5b36c3981f0b9f1f227c7138faa

Execution: native in this session, as requested by the user.

- [x] Pin upstream sources and package versions; install eight external skills using the skill-installer helper. Extend data/skills.lock.tsv.
- [x] Add six maintained custom skills under skills/, map both report naming variants, install links for Codex/OpenCode and existing target repositories. Derive instructions from actual repository entrypoints; study workspace was inspected through GitHub and then located at /home/deck/study-platform.
- [x] Extend data/mcp.json with Serena (memory excluded), PostgreSQL, Railway, Sentry, rust-analyzer, Grafana and Docker Gateway. Install Inspector separately. Install binaries/packages; preserve Podman and leave missing-account integrations disabled.
- [x] Add explicit profile selection, preserving unrelated settings, with backup/rollback and secret-free setup documentation. Pin floating package references in existing live entries without replacing their environment/authentication.
- [x] Validate skills, render/merge/idempotency/dry-run/profile behavior in temporary homes, and perform MCP initialize/tools-list checks. Record unavailable account-dependent checks honestly.

Review focus: existing user entries survive; read-only Postgres is enforced by its profile/DB role; missing credentials do not cause startup failure; Inspector is not globally loaded; switching profiles does not duplicate servers or enable missing dependencies.
