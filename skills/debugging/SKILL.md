---
name: debugging
description: Systematic root-cause debugging and first-principles error resolution for any bug, test failure, stack trace, or unexpected behavior.
---

# Debugging

Single hub for root-cause investigation and concrete error diagnosis before proposing any fix.

## Mode Routing

| Mode | Reference | Use when |
| --- | --- | --- |
| **Systematic investigation** | `references/systematic-debugging.md` | Multi-layer bugs, flaky tests, regressions, unexpected behavior |
| **Error classification & trace analysis** | `references/error-resolver.md` | Concrete error messages, stack traces, build/runtime exceptions |

## The Iron Law
No fixes without root-cause investigation first:
1. Reproduce and read the full error/stack trace.
2. Isolate the failing layer and gather evidence.
3. Form one testable hypothesis and verify it.
4. Make the smallest fix addressing the root cause, then rerun verification.

## MCP & Plugin Routing
- **Live web/DOM/network/console/memory debugging**: use `chrome-devtools` MCP (and its plugin skills `troubleshooting`, `memory-leak-debugging`, `debug-optimize-lcp`, `a11y-debugging`).
- **End-to-end automated repro**: use `playwright` MCP.
- **Static security/bug scanning**: use `semgrep` MCP.
- **Production errors/metrics/logs** (disabled until configured): `sentry` / `grafana` / `postgres` (read-only) / `railway`.
- **Spade-Bot DB/Discord/Railway failures**: use standalone `spade-db-deployment-debug`.
