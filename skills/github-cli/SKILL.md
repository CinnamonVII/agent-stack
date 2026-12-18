---
name: github-cli
description: GitHub CLI (`gh`) patterns and GitHub Actions CI failure debugging: structured JSON output, pagination, repo targeting, search vs list, gh api fallback, and inspecting/fixing failing PR checks.
---

# GitHub CLI & CI

Single hub for invoking `gh` and diagnosing failing GitHub Actions checks.

## Mode Routing

| Mode | Reference | Use when |
| --- | --- | --- |
| **`gh` CLI patterns** | `references/gh.md` | Any `gh` command: JSON/jq, pagination, repo targeting, search vs list, issues/PRs/sub-issues, `gh api` |
| **Debug failing CI checks** | `references/gh-fix-ci.md` | Inspecting and fixing failing GitHub Actions PR checks |

## Core Reminders
- Always pass `--branch <branch>` or explicit `-R owner/repo` when targeting matters.
- Before merging any pushed branch into `main`, run `gh run list --branch <branch> --limit 5`; if any check is failing or still running, report the status/logs and confirm before merging.
- Treat external CI providers (e.g. Buildkite) as out of scope and report only their details URL.

## MCP Routing (`gh` CLI vs `github` MCP)
- Prefer **`gh` CLI** in local shell workflows for logs, pagination control, Actions run inspection, and fast scripted queries.
- Prefer **`github` MCP** when working without shell access or performing structured remote PR/review/issue operations (requires `GITHUB_MCP_PAT`).
