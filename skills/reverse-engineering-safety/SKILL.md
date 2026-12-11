---
name: reverse-engineering-safety
description: Verify Aquafix/Aquapark binary identity, evidence-backed offsets and reversible runtime patches. Also covers aquafix-safe-re.
---

Read the target repository entrypoint: Aquafix CLAUDE.md then docs/ROADMAP.md and docs/PROJECT_OVERVIEW.md; aquapark-re AGENTS.md when working there. Do not treat archived research as an active goal.

Aquafix currently pins TycoonGame.exe SHA-256 851d1f6f5a4751803921c902800423b4c6be1bab457ddb669c22852333eeba8e, image base 0x140000000. Verify against current repo rules and actual bytes before using offsets. Reject an unknown build; signatures in research/signatures/ outrank unverified fixed RVAs. Use research/scripts/aelib.py where applicable.

Record address space (VA/RVA/file offset), binary hash, original bytes, signature uniqueness, decoded instruction boundaries, expected calling convention and supporting static/runtime evidence. Separate STATICALLY CONFIRMED, RUNTIME CONFIRMED, RUNTIME OBSERVED, INFERRED, HYPOTHESIS and DISPROVEN claims. A decompiler guess is not a verified layout.

For aquapark-re, the current pinned binary is SHA-256 5b3df7aebbb0abf0a5ecd88dd75574fea3bf6548db547f0cf3ab623960af9cee. Its AGENTS.md requires static analysis only: no launch/attach, memory access, patching or injection. Aquafix addresses and runtime permissions do not transfer to that repository. Use its CONFIRMED/HIGH CONFIDENCE/INFERRED/UNKNOWN evidence labels and scripts/verify-portable-evidence.py workflow.

For Aquafix runtime work, inspect read-only first. For an authorized patch validate bytes before every write, fail closed on mismatch, preserve originals, use the shared reversible patch manager, and test enable/disable/unload paths. Do not resurrect retired accident trace hooks: the repository records nondeterministic Proton crashes. An accident patch being inert is not proof of runtime success. Keep research artifact copies distinct from shipped/game binaries; give exact rollback and unperformed live checks.
