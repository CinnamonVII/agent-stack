---
name: gdt-release-guardian
description: Validate gdt-mod ES5 releases, deterministic bundles and runtime evidence. Also covers the Notion gdt-es5-release-gate proposal.
---

Read AGENTS.md first, then its linked contracts and .agents/rules/gdt-mod-guidelines.md. These remain authoritative if commands or paths change.

For a release or source change, establish the pre-change bundle drift with `node scripts/verify-bundle.js` before rebuilding. Run `node scripts/lint.js`, `node scripts/es5-compat.js src main.js`, and `node --test --test-concurrency=1`. After src/ changes, regenerate with `node scripts/build.js`, rerun the ES5 gate and verify-bundle, and use `node scripts/release-proof.js` to bind proof to the final bundle. Never hand-edit main.js or release-proof.json. Compare hashes from two builds when determinism is in question. Keep package.json and changelog.txt versions synchronized. Always use explicit `git add <paths>` so untracked `.agents/skills/` symlinks are never staged.

Before merging a pushed branch into `main` (even if the user asks to merge), check `gh run list --branch <branch> --limit 5` first; if any GitHub Actions workflow is failing or still running, pause and inspect logs with `gh run view <id> --log-failed` before merging. External removed APK/Netflix research assets for inspection live in `/home/deck/Documents/gdt-mod-stuff` (read-only reference only; never import copyrighted APK assets into `src/` or `main.js`).

Report evidence separately: static/parser checks, Node vm harness tests, real Chromium pointer/layout checks, and actual Game Dev Tycoon runtime validation. A passing harness or browser check does not prove the old NW.js game host works. Record unperformed live checks explicitly. Deploy using the repository installer only when deployment is in scope; preserve its .previous rollback.

ES5-only src/, one CS.define per file, no bare Math.random, and no cash adjustment outside the ledger. Old NW.js uses flexbox/inline-block: no CSS grid or gap. Scope tests to the changed subsystem before the full release gate.
