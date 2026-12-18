---
name: code-review-and-qa
description: Code review, TDD, test pruning, and completion verification gates: requesting and receiving code review feedback, red-green-refactor TDD, removing tests that guard no behavior, and requiring fresh evidence before claiming done.
---

# Code Review & QA

Single hub for quality gates across implementation, testing, code review, and completion.

## Mode Routing

| Mode | Reference | Use when |
| --- | --- | --- |
| **Test-driven development** | `references/test-driven-development.md` | Writing new features or bugfixes test-first (RED-GREEN-REFACTOR) |
| **Prune low-value tests** | `references/prune-tests.md` | Auditing or trimming tests that guard no real behavior |
| **Request code review** | `references/requesting-code-review.md` | Finishing a task, major feature, or pre-merge review |
| **Receive code review** | `references/receiving-code-review.md` | Evaluating and acting on review feedback with technical rigor |
| **Verification before completion** | `references/verification-before-completion.md` | Before claiming anything is fixed, passing, or ready to merge |

## Non-Negotiable Rules
- Never claim done, fixed, or passing without running the relevant verification command in this turn and inspecting its output.
- Verify review feedback technically before implementing it; push back with evidence when a suggestion is wrong or out of scope.
- Keep tests focused on observable behavior rather than implementation trivia.
