---
name: gdt-economy-auditor
description: Audit gdt-mod ledger settlement, retries, save migrations and double charging. Also covers gdt-financial-idempotency-audit.
---

Read AGENTS.md, docs/CONTRACTS.md settlement rules, src/core/05_ledger.js, src/core/07_economic_commands.js, and the affected domain processor. Read docs/SAVE_SCHEMA.md and docs/MIGRATIONS.md for persistence changes.

Trace each external effect through its key, cash move, state advance and retry. Weekly keys identify service/entity/week; durable keys protect one-time effects. Repeated work must not double-pay. State advances only after successful settlement or a verified duplicate. A thrown processor retries next tick and must not block neighbors. Check ambiguous host failures, reloads, week boundaries, expired offers (currentWeek >= expiresWeek), and migrations of already-settled saves.

For a suspected bug add a focused fault-injection regression using tests/harness/env.js, drive weeks with env.setWeek and scheduler.runDue, inspect env.cashJournal, and require zero console.error. Compare cross-realm values by fields or JSON. Test retries before/after host effects, partial failures, duplicate events and hostile save rows. Migrations clone/validate/commit, quarantine junk, and remain idempotent.

Streamer broadcast revenue is a native sales-reserve injection, not a second ledger credit. Bounded ledger journals are not durable per-title ROI truth. Confirm authoritative domain state before inferring balances from UI projections. Run the repository test:faults command and affected tests; follow the release guardian checks for changed src/.
