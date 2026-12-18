---
name: gdt-mod-guard
description: Validate gdt-mod ES5 releases, deterministic bundles, and runtime evidence, and audit gdt-mod ledger settlement, retries, save migrations, and double charging. Covers gdt-es5-release-gate and gdt-financial-idempotency-audit.
---

# gdt-mod Guard (Release Gate & Economy Audit)

Single hub for `gdt-mod` release validation and financial/ledger idempotency audits.

Read `AGENTS.md` first, then its linked contracts and `.agents/rules/gdt-mod-guidelines.md`. Those remain authoritative if commands or paths change.

## 1. ES5 Release Gate (formerly `gdt-release-guardian`)

- Before rebuilding on a release or source change, record pre-change bundle drift with `node scripts/verify-bundle.js`.
- Run `node scripts/lint.js`, `node scripts/es5-compat.js src main.js`, and `node --test --test-concurrency=1`.
- After `src/` changes: rebuild with `node scripts/build.js`, rerun the ES5 gate and `verify-bundle`, and run `node scripts/release-proof.js` to bind proof to the final bundle. Never hand-edit `main.js` or `release-proof.json`.
- Compare hashes from two builds when determinism is in question. Keep `package.json` and `changelog.txt` versions synchronized.
- Always use explicit `git add <paths>` so untracked `.agents/skills/` symlinks are never staged.
- Before merging a pushed branch into `main` (even if asked to merge), check `gh run list --branch <branch> --limit 5`; if any workflow is failing or running, pause and inspect logs with `gh run view <id> --log-failed`.
- Removed APK/Netflix research assets in `/home/deck/Documents/gdt-mod-stuff` are read-only reference only; never import copyrighted APK assets into `src/` or `main.js`.
- Report evidence separately: static/parser checks, Node vm harness tests, real Chromium pointer/layout checks, and actual Game Dev Tycoon runtime validation. A passing harness or browser check does not prove the old NW.js game host works. Record unperformed live checks explicitly.
- Deploy using the repository installer only when deployment is in scope; preserve its `.previous` rollback.
- Constraints: ES5-only `src/`, one `CS.define` per file, no bare `Math.random`, no cash adjustment outside the ledger, flexbox/inline-block only (no CSS grid or gap for old NW.js).

## 2. Economy & Ledger Idempotency Audit (formerly `gdt-economy-auditor`)

- Read `docs/CONTRACTS.md` settlement rules, `src/core/05_ledger.js`, `src/core/07_economic_commands.js`, and the affected domain processor (plus `docs/SAVE_SCHEMA.md` and `docs/MIGRATIONS.md` for persistence changes).
- Trace each external effect through its key, cash move, state advance, and retry: weekly keys identify service/entity/week; durable keys protect one-time effects.
- Repeated work must not double-pay. State advances only after successful settlement or a verified duplicate. A thrown processor retries next tick and must not block neighbors.
- Check ambiguous host failures, reloads, week boundaries, expired offers (`currentWeek >= expiresWeek`), and migrations of already-settled saves.
- For a suspected bug, add a focused fault-injection regression using `tests/harness/env.js`, drive weeks with `env.setWeek` and `scheduler.runDue`, inspect `env.cashJournal`, and require zero `console.error`. Compare cross-realm values by fields or JSON.
- Test retries before/after host effects, partial failures, duplicate events, and hostile save rows. Migrations clone/validate/commit, quarantine junk, and remain idempotent.
- Streamer broadcast revenue is a native sales-reserve injection, not a second ledger credit. Bounded ledger journals are not durable per-title ROI truth. Confirm authoritative domain state before inferring balances from UI projections.
- Run the repository `test:faults` command and affected tests; follow the ES5 Release Gate above for any changed `src/`.
