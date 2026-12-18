---
name: rust-suite
description: Write, review, refactor, debug, and port idiomatic Rust code. Covers ownership, API design, error handling, async, unsafe/FFI, Cargo.toml, clippy/rustfmt, prioritized code review reports, and porting from C/C++/Python/Go/JS/TS into Rust.
---

# Rust Suite

Single hub for Rust authoring, auditing/review, and porting (consolidated from BeautifulRust).

## Mode Routing

Read the reference matching your task:

| Mode | Reference | Use when |
| --- | --- | --- |
| **Write / Idioms / Debug** | `references/rust-best-practices.md` | Writing, refactoring, debugging, or designing crates, traits, errors, async, unsafe/FFI |
| **Review / Audit** | `references/rust-review.md` | Auditing a crate, module, `.rs` file, diff, or PR with prioritized rule-backed findings |
| **Port to Rust** | `references/rust-port.md` | Translating C, C++, Python, Go, JS, or TS into idiomatic Rust while preserving behavior |

## Core Reminders
- Prefer ownership, enums, and `Result` over manual flags, magic strings, or panic paths.
- Run `cargo test`, `cargo clippy`, and `cargo fmt --check` before handing back changes.
- For `study-platform` specifically, also consult the standalone `study-pipeline-qa` skill.

## MCP Routing (Rust Code Intelligence)
- **`serena` MCP** (enabled): default cross-language symbol navigation & refactoring. Activate the target project explicitly; memory/onboarding tools are excluded (`master-mcp` owns memory).
- **`rust-analyzer` MCP** (disabled in core profile): enable only in the `rust` profile when deep rust-analyzer diagnostics/comparison against Serena is needed.
