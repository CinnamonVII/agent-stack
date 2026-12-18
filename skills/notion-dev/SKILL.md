---
name: notion-dev
description: Build, debug, and validate Notion Apps, Notion Workers, syncs, workflows, custom blocks, connections, Notion-as-Code, and Notion CLI (`ntn`) automation.
---

# Notion Dev (CLI, Apps & Workers)

Single hub for building on the Notion developer platform with `ntn`, the Notion Apps SDK, and Notion Workers.

## Workflow Routing

Read only the relevant reference file(s):

### CLI & App Scaffolding
| Need | Reference |
| --- | --- |
| Run `ntn` CLI (API calls, workers, uploads) | `references/notion-cli.md` |
| Scaffold a new Notion App | `references/notion-apps.md` |
| Declare pages, DBs, teamspaces, agents in code | `references/notion-app-notion-as-code.md` |
| Shared app-level OAuth/Calendar/Mail/Slack connections | `references/notion-app-connections.md` |
| Sketch an App workflow diagram before building | `references/notion-app-sketch.md` |
| Third-party auth / brokered credentials for workers | `references/notion-worker-auth-guide.md` |

### Custom Blocks
| Need | Reference |
| --- | --- |
| Browser custom blocks declared by a Notion App | `references/notion-app-custom-blocks.md` |
| Interactive custom blocks connected to workspace data | `references/notion-worker-custom-blocks.md` |

### Syncs (App & Worker)
| Need | Reference |
| --- | --- |
| App database syncs (stable keys, resumable pagination) | `references/notion-app-sync.md` |
| Scaffold a Worker sync capability | `references/notion-worker-sync.md` |
| Architecture guide (backfill+delta, replace, cursors, pacers) | `references/notion-worker-sync-guide.md` |
| Debug a failing sync from run logs | `references/notion-worker-sync-debug.md` |
| Validate sync for cursor/pagination/state bugs | `references/notion-worker-sync-validate.md` |

### Workflows (App & Worker)
| Need | Reference |
| --- | --- |
| Build/review App workflows (typed triggers, idempotency) | `references/notion-app-workflow.md` |
| Scaffold a Worker workflow | `references/notion-worker-workflow.md` |
| Reference for durable steps & replay safety | `references/notion-worker-workflow-guide.md` |
| Validate workflow triggers & retry safety | `references/notion-worker-workflow-validate.md` |

## Shared Rules
- Keep sync keys stable and pagination resumable; persist cursors only after batch completion.
- Keep workflow steps replay-safe and external effects idempotent.
- Never hardcode third-party API tokens; use brokered credentials or documented secret storage.
